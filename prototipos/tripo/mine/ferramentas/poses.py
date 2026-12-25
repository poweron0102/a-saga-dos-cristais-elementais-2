"""De uma lista de poses-chave a um corpo inteiro posado.

Uma pose é um dicionário. Posições em unidades do modelo, ângulos em graus na
ordem (frente, lado E, torce para E). As mãos seguem o peito, a não ser que
`segue*` diga o contrário. Os pés ficam onde a pose manda.
"""
import math
import multiprocessing
import os
from mathutils import Matrix, Quaternion, Vector
import numpy as np
import tecido
import ossos
from boneco import Boneco, giro, Molas, MOLAS, Rajada

BASE = dict(
    corpo=(0, 0, 0), quadril=(0, 0, 0), coluna=(0, 0, 0), peito=(0, 0, 0), pescoco=(0, 0, 0), cabeca=(0, 0, 0),
    ombroE=(0, 0, 0), ombroD=(0, 0, 0),
    maoD=(-.212, -.125, .412), cajado=(-.10, -.10, 1.), cotD=(-1, .7, -.3), segueD=1.,
    maoE=(.196, -.080, .372), dedoE=(.22, -.22, -.95), palmaE=(-.92, .10, -.20), cotE=(1, .7, -.2), segueE=1., fechaE=.35, fechaD=1.,
    peE=(.070, -.052, .060), peD=(-.070, -.052, .060), pisaE=(0, 6), pisaD=(0, -6), joelhoE=(.12, -1, 0), joelhoD=(-.12, -1, 0),
    livro=0., gira=0.,
)
D_E, N_E = Vector((.829, 0, -.559)), Vector((-.559, 0, -.829))
VIRA = Vector((-1, 1, 1))


def base3(d, n):
    """Giro que tem `d` como primeiro eixo e `n` o mais perto possível do segundo."""
    x = Vector(d).normalized()
    y = Vector(n)
    y = (y - x * y.dot(x)).normalized()
    return Matrix((x, y, x.cross(y))).transposed()


def pchip(ts, vs, t, volta=None):
    """Curva suave que passa pelas chaves sem passar do ponto. `volta` fecha o ciclo."""
    n = len(ts)
    if n == 1:
        return vs[0]
    i = max(0, min(n - 2, next((k for k in range(n - 1) if t <= ts[k + 1]), n - 2)))
    h = [ts[k + 1] - ts[k] for k in range(n - 1)]
    s = [(vs[k + 1] - vs[k]) / h[k] for k in range(n - 1)]

    def inclina(k):
        if 0 < k < n - 1:
            a, b, ha, hb = s[k - 1], s[k], h[k - 1], h[k]
        elif volta:
            a, b, ha, hb = s[-1], s[0], h[-1], h[0]
        else:
            return 0.
        if a * b <= 0:
            return 0.
        w1, w2 = 2 * hb + ha, hb + 2 * ha
        return (w1 + w2) / (w1 / a + w2 / b)
    u = max(0, min(1, (t - ts[i]) / h[i]))
    a, b = inclina(i) * h[i], inclina(i + 1) * h[i]
    u2, u3 = u * u, u * u * u
    return vs[i] * (2 * u3 - 3 * u2 + 1) + a * (u3 - 2 * u2 + u) + vs[i + 1] * (3 * u2 - 2 * u3) + b * (u3 - u2)


class Clipe:
    """chaves: [(tempo, {mudanças})]. Cada chave parte de `parte`, não da anterior."""

    def __init__(self, nome, dura, chaves=None, laco=False, parte=None, extra=None, vento=(0, 0, 0), velocidade=0., impacto=None, legenda='', assento=None):
        self.nome, self.dura, self.laco, self.extra, self.vento = nome, dura, laco, extra, vento
        self.velocidade, self.impacto, self.legenda, self.assento = velocidade, impacto, legenda, assento
        molde = {**BASE, **(parte or {})}
        self.chaves = [(t, {**molde, **m}) for t, m in (chaves or [(0, {})])]
        if laco and len(self.chaves) > 1 and self.chaves[-1][0] < dura - 1e-6:
            self.chaves.append((dura, self.chaves[0][1]))
        for _, k in self.chaves:
            falta = set(k) - set(BASE)
            assert not falta, f'{nome}: campo desconhecido {falta}'

    def pose(self, t):
        ts = [c[0] for c in self.chaves]
        p = {}
        for campo, v in BASE.items():
            if isinstance(v, tuple):
                p[campo] = Vector([pchip(ts, [c[1][campo][i] for c in self.chaves], t, self.laco) for i in range(len(v))])
            else:
                p[campo] = pchip(ts, [c[1][campo] for c in self.chaves], t, self.laco)
        # A mão esquerda gira pelo caminho mais curto entre duas chaves.
        q = []
        for _, k in self.chaves:
            r = base3(k['dedoE'], k['palmaE']).to_quaternion()
            q.append(-r if q and q[-1].dot(r) < 0 else r)
        p['giroE'] = Quaternion([pchip(ts, [r[i] for r in q], t, self.laco and q[0].dot(q[-1]) > 0) for i in range(4)]).normalized()
        antes = p['dedoE'].copy(), p['palmaE'].copy()
        if self.extra:
            self.extra(p, t, t / self.dura)
            if (p['dedoE'], p['palmaE']) != antes:
                p['giroE'] = base3(p['dedoE'], p['palmaE']).to_quaternion()
        return p


def da_capsula(p, a, c, raio):
    """Quanto falta para `p` sair do cilindro de pontas redondas a-c."""
    e = c - a
    r = p - (a + e * max(0, min(1, (p - a).dot(e) / e.dot(e))))
    return r * (raio / r.length - 1) if 1e-5 < r.length < raio else Vector()


def da_saia(b, x, folga):
    """Quanto falta para `x` sair do cone da saia parada."""
    G = b.G['quadril']
    q = G.inverted() @ x
    if not .20 < q.z < .47:
        return Vector()
    t = (.44 - max(.262, min(.44, q.z))) / .178
    y = q.y + .055
    r = math.hypot(q.x / (.108 + .082 * t + folga), y / (.088 + .066 * t + folga))
    if not 1e-3 < r < 1:
        return Vector()
    solta = min(1, max(0, (.47 - q.z) / .03), max(0, (q.z - .20) / .05))
    return G.to_3x3() @ Vector((q.x * (1 / r - 1), y * (1 / r - 1), 0)) * solta


def do_livro(b, x, folga):
    """O livro no cinto: a mão passa por fora dele."""
    if not hasattr(ossos, 'LIVRO_EIXOS'):
        return Vector()
    G, E = b.G['quadril'], Matrix(ossos.LIVRO_EIXOS.tolist())
    q = E.transposed() @ (G.inverted() @ x - Vector(ossos.LIVRO))
    janela = lambda v, meio: max(0, min(1, (meio + folga + .03 - abs(v)) / .035))
    falta = .017 + folga - q.y
    if q.y < -.06 or falta <= 0:
        return Vector()
    return G.to_3x3() @ (E @ Vector((0, falta * janela(q.x, .043) * janela(q.z, .056), 0)))


def fora_da_roupa(b, alvo, dedo):
    """Quanto afastar a mão para ela não entrar na saia, na coxa nem no livro. Mede no pulso e no meio da mão."""
    soma = Vector()
    for _ in range(2):
        for k in (0., .045):
            x = alvo + dedo * k
            soma += da_saia(b, x + soma, .032)
            for s in 'ED':
                soma += da_capsula(x + soma, b.ponto('coxa_' + s), b.ponto('canela_' + s), .098)
            soma += do_livro(b, x + soma, .032)
    return soma


def cabo_livre(b, mao, u):
    """Inclina o cajado o bastante para ele passar por fora da saia, das pernas, do tronco e da cabeça."""
    for _ in range(5):
        pior, onde = Vector(), 1.
        for s in (-.35, -.29, -.23, -.17, -.11, .11, .18, .25, .32, .40, .48):
            x = mao + u * s
            f = da_saia(b, x, .020)
            for l in 'ED':
                f += da_capsula(x + f, b.ponto('coxa_' + l), b.ponto('canela_' + l), .078)
                f += da_capsula(x + f, b.ponto('canela_' + l), b.ponto('pe_' + l), .072)
            f += da_capsula(x + f, b.ponto('coluna', (0, -.066, .46)), b.ponto('peito', (0, -.058, .56)), .130)
            f += da_capsula(x + f, b.ponto('cabeca', (0, -.045, .74)), b.ponto('cabeca', (0, -.035, .84)), .185)
            f -= u * f.dot(u)
            if f.length / abs(s) > pior.length / abs(onde):
                pior, onde = f, s
        if pior.length < 1e-4:
            break
        u = (u + pior / onde).normalized()
    return u


def posar(b, p):
    b.zerar()
    b.desloca['quadril'] = Vector(p['corpo'])
    for n in ('quadril', 'coluna', 'peito', 'pescoco', 'cabeca'):
        b.rot[n] = giro(*p[n])
    b.rot['ombro_E'], b.rot['ombro_D'] = giro(*p['ombroE']), giro(*p['ombroD'])
    b.calcular()
    for s in 'ED':
        alvo = Vector(p['pe' + s])
        b.alcancar('coxa_' + s, 'canela_' + s, alvo, b.G['quadril'].to_3x3() @ Vector(p['joelho' + s]))
        ponta, vira = p['pisa' + s]
        b.orientar('pe_' + s, giro(ponta, 0, vira))
    P = b.G['peito']
    for s in 'ED':
        alvo = Vector(p['mao' + s])
        alvo = alvo.lerp(P @ alvo, p['segue' + s])
        q = Quaternion().slerp(P.to_quaternion(), p['segue' + s])
        dedo = q @ Vector(p['dedoE']) if s == 'E' else alvo - b.ponto('braco_D')
        alvo += fora_da_roupa(b, alvo, dedo.normalized())
        b.alcancar('braco_' + s, 'antebraco_' + s, alvo, q @ Vector(p['cot' + s]))
        ante = (b.ponta('antebraco_' + s) - b.ponto('antebraco_' + s)).normalized()
        if s == 'E':
            alvo3 = q.to_matrix() @ p['giroE'].to_matrix() if 'giroE' in p else base3(q @ Vector(p['dedoE']), q @ Vector(p['palmaE']))
            de = base3(D_E, N_E)
        else:
            u = cabo_livre(b, b.ponta('antebraco_D') + ante * .035, (q @ Vector(p['cajado'])).normalized())
            f = ante - u * ante.dot(u)
            alt = q @ Vector((.25, .15, -1))
            f = f + (alt - u * alt.dot(u)) * max(0, abs(ante.dot(u)) - .35)
            b.pega = u, f
            if 'pega' in p:
                f = p['pega']
            alvo3 = base3(u, f)
            de = base3((0, -1, 0), D_E * VIRA)
        Q = (alvo3 @ de.transposed()).to_quaternion()
        # O antebraço divide a torção com o pulso, como num braço de verdade.
        n = 'antebraco_' + s
        eixo = (b.fim[n] - b.ini[n]).normalized()
        rel = b.G[n].to_quaternion().inverted() @ Q
        t = 2 * math.atan2(Vector((rel.x, rel.y, rel.z)).dot(eixo), rel.w)
        t = (t + math.pi) % (2 * math.pi) - math.pi
        # O giro não salta de um lado para o outro quando passa de meia volta.
        t += 2 * math.pi * round((b.torcao.get(n, t) - t) / (2 * math.pi))
        if abs(t) > 1.25 * math.pi:
            t -= math.copysign(2 * math.pi, t)
        b.torcao[n] = t
        b.rot[n] = b.rot[n] @ Quaternion(eixo, t * .55)
        b.calcular([n])
        b.orientar('mao_' + s, Q)
        k = p['fecha' + s]
        sinal = 1 if s == 'E' else -1
        b.rot['dedos_' + s] = giro(0, sinal * 78 * k)
        b.rot['dedos2_' + s] = giro(0, sinal * 84 * k)
        b.rot['polegar_' + s] = giro(-16 * k, sinal * 34 * k, sinal * 18 * k)
    b.calcular()


def gravar(clipe, fps=30):
    """Devolve [(rotações, deslocamento do quadril, livro, giro do cajado, pano)] por quadro.

    `pano` dá a matriz de cada osso de pano, e a da alça do livro, vista do osso que a prende.
    """
    b = Boneco()
    rajada = Rajada(clipe.vento, clipe.dura)
    molas = Molas(b, rajada)
    grades = [tecido.Grade(t, b, rajada, assento=clipe.assento if t == 'saia' else None) for t in ('capa', 'saia')]
    n = max(1, round(clipe.dura * fps))
    sub = 4
    saida, panos = [], [[], []]
    punho = punho_firme(b, clipe, n)
    b.torcao = {}

    def pose(t):
        p = clipe.pose(t)
        k = t / clipe.dura * n
        i = min(int(k), n - 1)
        p['pega'] = Vector(punho[i] * (1 - k + i) + punho[i + 1] * (k - i))
        return p

    def quadro(i, guarda):
        for k in range(sub):
            t = (i - 1 + (k + 1) / sub) / n * clipe.dura
            t = t % clipe.dura if clipe.laco else max(0., t)
            p = pose(t)
            posar(b, p)
            for g in grades:
                g.passo(1 / fps / sub, t)
            molas.passo(1 / fps / sub, t)
        if guarda:
            # O cajado gira solto na mão, em volta do eixo que aponta para a frente dela.
            m = b.G['mao_D'].to_quaternion()
            roda = m.inverted() @ Quaternion((0, -1, 0), math.radians(p['gira'])) @ m
            saida.append(({o: b.rot[o].copy() for o in b.ordem}, b.desloca['quadril'].copy(), p['livro'], roda, {}))
            for g, l in zip(grades, panos):
                l.append(g.do_corpo())
    # Vai de pé até a primeira pose, para a saia ser levada pelas pernas e não nascer debaixo delas.
    alvo = pose(0)
    for i in range(17):
        k = min(1., i / 12)
        k = k * k * (3 - 2 * k)
        p = {c: Vector(v) * (1 - k) + Vector(alvo[c]) * k if isinstance(v, tuple) else v * (1 - k) + alvo[c] * k for c, v in BASE.items()}
        posar(b, p if k < 1 else alvo)
        if not i:
            molas.passo(1e-4, 0., True)
        for _ in range(sub):
            for g in grades:
                g.passo(1 / fps / sub, 0.)
            molas.passo(1 / fps / sub, 0.)
    if clipe.laco:
        # Roda até o pano entrar no ritmo, e só então grava uma volta.
        voltas = -(-max(n, 40) // n)
        for i in range(voltas * n):
            quadro(i % n, False)
        for i in range(n + 1):
            quadro(i % n, True)
        # O fim encosta no começo.
        for j in range(1, 6):
            f = 1 - j / 6
            if n + 1 - j > 0:
                for o in MOLAS:
                    saida[n + 1 - j][0][o] = saida[n + 1 - j][0][o].slerp(saida[0][0][o], f)
                for l in panos:
                    l[n + 1 - j] = l[n + 1 - j] * (1 - f) + l[0] * f
    else:
        for _ in range(5):
            quadro(0, False)
        for i in range(n + 1):
            quadro(i, True)
    for g, l in zip(grades, panos):
        x = np.array(l)
        # Tira o tremor de um quadro só, sem atrasar.
        if n > 3:
            y = x.copy()
            y[1:-1] = (x[2:] + 2 * x[1:-1] + x[:-2]) / 4
            if clipe.laco:
                y[0] = y[-1] = (x[1] + 2 * x[0] + x[-2]) / 4
            x = y
        for q, z in zip(saida, x):
            q[4].update(LEITOR[g.tipo].matrizes(z))
    for q in saida:
        q[4]['cinto_alca'] = alca(q[4])
    if clipe.laco:
        saida[n] = saida[0]
    return saida


def punho_firme(b, clipe, n):
    """Como os dedos se fecham em volta do cajado, quadro a quadro, sem dar volta no cabo.

    O braço só decide isso bem quando está atravessado ao cabo. Quando os dois se alinham,
    a mão segue o que fazia antes e o que fará depois.
    """
    us, fs, ws = [], [], []
    for i in range(n + (0 if clipe.laco else 1)):
        posar(b, clipe.pose(i / n * clipe.dura))
        u, f = b.pega
        us.append(np.array(u))
        ws.append(min(1., f.length) ** 2)
        fs.append(np.array(f.normalized()))
    us, fs, ws = np.array(us), np.array(fs), np.array(ws)[:, None]
    x = fs.copy()

    def leva(v, de, para):
        """Carrega a direção junto com o cabo, sem torcer."""
        e = np.cross(de, para)
        c = (de * para).sum(1, keepdims=True)
        return v + np.cross(e, v) + np.cross(e, np.cross(e, v)) / np.maximum(1 + c, .05)
    a, d = np.roll(us, 1, 0), np.roll(us, -1, 0)
    for _ in range(400):
        va, vd = leva(np.roll(x, 1, 0), a, us), leva(np.roll(x, -1, 0), d, us)
        if not clipe.laco:
            va[0], vd[-1] = x[0], x[-1]
        x = fs * ws * .35 + va + vd
        x -= us * (x * us).sum(1, keepdims=True)
        x /= np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-6)
    return np.concatenate((x, x[:1])) if clipe.laco else x


def _um(clipe):
    # O que vem do Blender não passa de um processo para outro: vira lista.
    return [({o: tuple(r) for o, r in q[0].items()}, tuple(q[1]), q[2], tuple(q[3]), q[4]) for q in gravar(clipe)]


def gravar_todos(lista):
    """Um movimento por processador. Devolve {nome: quadros}."""
    if len(lista) < 2:
        return {c.nome: gravar(c) for c in lista}
    global _LISTA
    _LISTA = sorted(lista, key=lambda c: -c.dura * (3 if c.laco else 1))
    n = max(1, min(len(lista), (os.cpu_count() or 2) - 2))
    with multiprocessing.get_context('fork').Pool(n) as p:
        r = p.map(_pelo_numero, range(len(_LISTA)), chunksize=1)
    return {c.nome: [({o: Quaternion(v) for o, v in a.items()}, Vector(d), l, Quaternion(g), pano) for a, d, l, g, pano in q] for c, q in zip(_LISTA, r)}


def _pelo_numero(i):
    return _um(_LISTA[i])


LEITOR = {t: tecido.Leitor(t) for t in tecido.MEDIDAS}


def alca(pano):
    """O livro acompanha a pele da saia no lugar onde ele encosta."""
    c, l = ossos.LIVRO_EM
    k = (l - 2) / 2                                    # entre a primeira e a segunda linha de nós
    a, d = (pano[f'saia_{l}{chr(97 + c // 2)}'] for l in (1, 2))
    p = np.array((*ossos.LIVRO, 1.))
    q = Matrix(a[:3, :3].tolist()).to_quaternion().slerp(Matrix(d[:3, :3].tolist()).to_quaternion(), k)
    m = np.eye(4)
    m[:3, :3] = [list(l) for l in q.to_matrix()]
    m[:3, 3] = ((a @ p) * (1 - k) + (d @ p) * k)[:3] - m[:3, :3] @ p[:3]
    return m


def matrizes(b, q):
    """Matriz global de todos os ossos num quadro gravado, para medir."""
    b.rot, b.desloca = q[0], {'raiz': Vector(), 'quadril': q[1]}
    b.calcular()
    for n, m in q[4].items():
        b.G[n] = b.G[b.pai[n]] @ Matrix(m.tolist())
    return b.G
