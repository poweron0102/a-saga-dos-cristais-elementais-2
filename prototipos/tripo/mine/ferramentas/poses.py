"""De uma lista de poses-chave a um corpo inteiro posado.

Uma pose é um dicionário. Posições em unidades do modelo, ângulos em graus na
ordem (frente, lado E, torce para E). As mãos seguem o peito, a não ser que
`segue*` diga o contrário. Os pés ficam onde a pose manda.
"""
import math
from mathutils import Matrix, Quaternion, Vector
from boneco import Boneco, giro, Molas, MOLAS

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

    def __init__(self, nome, dura, chaves=None, laco=False, parte=None, extra=None, vento=(0, 0, 0), velocidade=0., impacto=None, legenda=''):
        self.nome, self.dura, self.laco, self.extra, self.vento = nome, dura, laco, extra, vento
        self.velocidade, self.impacto, self.legenda = velocidade, impacto, legenda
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
        if self.extra:
            self.extra(p, t, t / self.dura)
        return p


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
        b.alcancar('braco_' + s, 'antebraco_' + s, alvo, q @ Vector(p['cot' + s]))
        ante = (b.ponta('antebraco_' + s) - b.ponto('antebraco_' + s)).normalized()
        if s == 'E':
            alvo3 = base3(q @ Vector(p['dedoE']), q @ Vector(p['palmaE']))
            de = base3(D_E, N_E)
        else:
            u = (q @ Vector(p['cajado'])).normalized()
            f = ante - u * ante.dot(u)
            alt = q @ Vector((.25, .15, -1))
            f = f + (alt - u * alt.dot(u)) * max(0, abs(ante.dot(u)) - .35)
            alvo3 = base3(u, f)
            de = base3((0, -1, 0), D_E * VIRA)
        Q = (alvo3 @ de.transposed()).to_quaternion()
        # O antebraço divide a torção com o pulso, como num braço de verdade.
        n = 'antebraco_' + s
        eixo = (b.fim[n] - b.ini[n]).normalized()
        rel = b.G[n].to_quaternion().inverted() @ Q
        t = 2 * math.atan2(Vector((rel.x, rel.y, rel.z)).dot(eixo), rel.w)
        t = (t + math.pi) % (2 * math.pi) - math.pi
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
    """Devolve [(rotações, deslocamento do quadril, livro)] por quadro, já com as molas."""
    b = Boneco()
    molas = Molas(b, clipe.vento)
    n = max(1, round(clipe.dura * fps))
    presos = [o for o in b.ordem if o not in MOLAS]
    sub = 4
    saida = []

    def quadro(i, guarda):
        p = clipe.pose(i / n * clipe.dura)
        posar(b, p)
        for _ in range(sub):
            molas.passo(1 / fps / sub)
        if guarda:
            # O cajado gira solto na mão, em volta do eixo que aponta para a frente dela.
            m = b.G['mao_D'].to_quaternion()
            roda = m.inverted() @ Quaternion((0, -1, 0), math.radians(p['gira'])) @ m
            saida.append(({o: b.rot[o].copy() for o in b.ordem}, b.desloca['quadril'].copy(), p['livro'], roda))
    posar(b, clipe.pose(0))
    molas.passo(1e-4, True)
    if clipe.laco:
        # Roda até as molas entrarem no ritmo, e só então grava uma volta.
        for i in range(max(n * 2, 45)):
            quadro(i % n if n else 0, False)
        k = max(n * 2, 45) % n
        for i in range(k, n):
            quadro(i, False)
        for i in range(n + 1):
            quadro(i % n, True)
        # O fim encosta no começo.
        for j in range(1, 6):
            f = 1 - j / 6
            if n + 1 - j > 0:
                for o in MOLAS:
                    saida[n + 1 - j][0][o] = saida[n + 1 - j][0][o].slerp(saida[0][0][o], f)
        saida[n] = saida[0]
    else:
        for _ in range(40):
            quadro(0, False)
        for i in range(n + 1):
            quadro(i, True)
    return saida
