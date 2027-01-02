"""Ferramentas das roupas: corpo, chapa sobre o corpo, manga, punho, rolo, botão e a mão que todo tronco leva."""
from atelie import *
import medidas as M
from partes.cranio import bola, pares, por
from partes.rosto import tinta

ROUPA = np.vstack([M.MOLDE[:-1], M.TRONCO[2:]])          # a superfície da roupa larga: molde embaixo, camisa em cima
N = 18
CAMINHO = trilha([(.050, .003, .5560), M.BRACO['ombro'], M.BRACO['cotovelo'], M.BRACO['pulso']], 61)


def volta_toda(n=N):
    return np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2       # a emenda fica atrás


def corpo(nome, zs, folga=0., tab=None, cols=N, dobra=.006, exp=2.2, **k):
    """Casca fechada em volta do corpo, de baixo para cima, com a barra virada para dentro. folga: número ou f(a, z)."""
    tab = ROUPA if tab is None else tab
    a = volta_toda(cols)
    f = folga if callable(folga) else (lambda a, z: folga)
    A = [M.casca(tab, a, z, f(a, z), exp) for z in zs]
    A = [A[0] * (.93, .93, 1) + (0, 0, dobra * 5), A[0] * (.965, .965, 1) + (0, 0, dobra * .3)] + A
    p = loft(nome, np.array(A), **k)
    return p if p.volume() > 0 else p.virar()


def chapa(nome, meia, zs, folga, esp=.005, avesso=0., tab=None, cols=9, atras=False, meio=0., **k):
    """Pano ou couro deitado na frente do corpo (ou atrás), com espessura. meia(z): meia abertura em graus. avesso: altura até onde existe o lado de dentro, que só se vê na barra."""
    tab = ROUPA if tab is None else tab
    zs = np.asarray(zs, float)
    c0 = np.pi / 2 if atras else -np.pi / 2
    u = np.linspace(-1, 1, cols)
    f = folga if callable(folga) else (lambda a, z: folga)
    fora, dentro = [], []
    for z in zs:
        a = c0 + np.radians(meio) + u * np.radians(float(meia(z)))
        fora.append(M.casca(tab, a, z, f(a, z) + esp))
        dentro.append(M.casca(tab, a, z, f(a, z)))
    # Anel por altura: fora numa direção, dentro na outra. Fecha embaixo e em cima com tampas.
    A = np.array([np.vstack([o, i[::-1]]) for o, i in zip(fora, dentro)])
    n = 2 * cols
    p = loft(nome, A, **k)
    F, st = list(p.F), list(np.split(p.st, np.cumsum([len(f) for f in p.F])[:-1]))
    for linha, vira in ((0, True), (len(zs) - 1, False)):
        for j in range(cols - 1):
            q = (linha * n + j, linha * n + j + 1, linha * n + n - 2 - j, linha * n + n - 1 - j)
            F.append(q[::-1] if vira else q)
            st.append(np.tile([j / n, float(linha > 0)], (4, 1)))
    fica = [i for i, f in enumerate(F) if i >= len(p.F) or i % n < cols or i % n == n - 1 or zs[i // n] < avesso]
    F, st = [F[i] for i in fica], [st[i] for i in fica]
    cost = set(p.costura) | {tuple(sorted((i * n + j, (i + 1) * n + j))) for i in range(len(zs) - 1) for j in (cols - 1, cols, n - 1)} | {tuple(sorted((l * n + j, l * n + (j + 1) % n))) for l in (0, len(zs) - 1) for j in range(n)}
    r = Peca(nome, p.V, F, np.vstack(st), cost, **k)
    r.sem_soltos()
    fora_ = np.cross(r.V[r.F[0][1]] - r.V[r.F[0][0]], r.V[r.F[0][2]] - r.V[r.F[0][0]]) @ (r.V[r.F[0][0]] * (1, 1, 0))
    return r if fora_ > 0 else r.virar()


def tubo_braco(nome, perfil, cols=10, achata=1., mat=None, **k):
    """Manga: anéis em volta do braço. perfil: (t de 0 no ombro a 1 no pulso, raio)."""
    P = []
    T, B, Nn = quadros(CAMINHO, (0, -1, 0))
    a = np.linspace(0, 2 * np.pi, cols, endpoint=False) + np.pi / 2
    for t, r in perfil:
        i = min(60, max(0, t * 60))
        j = int(i)
        c = CAMINHO[j] + (CAMINHO[min(j + 1, 60)] - CAMINHO[j]) * (i - j) + T[j] * max(0, (t - 1) * .247)
        P.append(c + (B[j] * np.cos(a)[:, None] * achata + Nn[j] * np.sin(a)[:, None]) * r)
    return loft(nome + '_E', np.array(P), (True, True), corte=0, **k)


def manga(perfil, **k):
    return tubo_braco('manga', perfil, **k)


def rolo(nome, a, W, F, B, z, r, cols=N, seis=4, lombo=0., achata=1., inclina=0., **k):
    """Rolo oval deitado em volta do corpo: gola, barra de pelo, cinto, cachecol."""
    xy = M.anel(W, F, B, a)
    C = np.c_[xy, np.full(len(a), z) + inclina * (xy[:, 1] - (F + B) / 2)]
    T = normaliza(np.roll(C, -1, 0) - np.roll(C, 1, 0))
    U = np.array((0, 0, 1.))
    S = normaliza(np.cross(T, U))
    S = S * np.sign((S * (C - C.mean(0))).sum(1, keepdims=True))
    A = []
    for q in np.linspace(0, 2 * np.pi, seis + 1) + np.pi / 4 * (seis == 4):
        g = r * (1 + (lombo * ruido(C * 1. + U * np.cos(q) * .03, 38., 3) if lombo else 0.))
        A.append(C + S * (np.cos(q) * g)[:, None] * achata + U * (np.sin(q) * g)[:, None] if lombo else C + S * np.cos(q) * r * achata + U * np.sin(q) * r)
    A = np.array(A)
    n = len(a)
    p = loft(nome, A, **k)
    p.F = [tuple(i - seis * n if i >= seis * n else i for i in f) for f in p.F]
    p.V = p.V[:seis * n]
    p.L = np.concatenate([np.asarray(f) for f in p.F])
    p.costura = {tuple(sorted(i - seis * n if i >= seis * n else i for i in e)) for e in p.costura} | {tuple(sorted((j, (j + 1) % n))) for j in range(n)}
    return p if p.volume() > 0 else p.virar()


def cinto(nome, z, folga, r=.011, achata=.5, tab=None, **k):
    W, F, B = curva((ROUPA if tab is None else tab)[:, 0], (ROUPA if tab is None else tab)[:, 1:])(np.array(z))
    return rolo(nome, volta_toda(), W + folga, F - folga, B + folga, z, r, seis=4, achata=achata, **k)


def botoes(nome, zs, folga, r=.0075, a=-90., tab=None):
    ps = []
    for z in zs:
        c = M.casca(ROUPA if tab is None else tab, np.radians(a), z, folga)
        ps.append(bola(nome, c, (r, r * .55, r), 7, 3))
    return junta(nome, ps)


# ---------- mão ----------
def no_braco(V):
    """Distância ao pulso ao longo do braço: negativa para o lado do cotovelo."""
    return (V - M.BRACO['pulso']) @ normaliza(np.array(M.BRACO['pulso']) - M.BRACO['cotovelo'])


_mao = None


def mao(curta=True):
    """Mão e antebraço da Odete no braço dos figurantes, com um quarto da malha. curta: sem o antebraço, que fura a manga comprida no cotovelo."""
    global _mao
    if _mao is None:
        from partes import maos
        p = reduzir(maos.malha().sem_soltos(), 262)
        cortar(p, lambda a, b, n, m: (maos.para_mao(a)[2] - .002) * (maos.para_mao(b)[2] - .002) <= 0 and abs(n @ maos.BASE[2]) < .75)
        p.nome, p.tinta = 'mao_E', maos.tinta_pele
        _mao = p
    p = _mao
    V = p.V.copy()
    if curta:                                       # o toco encolhe até logo atrás do pulso
        eixo = normaliza(np.array(M.BRACO['pulso']) - M.BRACO['cotovelo'])
        t = no_braco(V)
        reto = M.BRACO['pulso'] + t[:, None] * eixo
        V = np.where((t < -.030)[:, None], M.BRACO['pulso'] - eixo * .030 - eixo * ((-.030 - t) * .15)[:, None] + (V - reto) * .85, V)
    q = Peca('mao_E', V, p.F, None, p.costura, p.tinta, .7)
    return por('pele', pares([q]), .7)


def luva():
    p = mao(False)[0]
    n = np.zeros_like(p.V)
    for f in p.F:
        v = p.V[list(f)]
        n[list(f)] += np.cross(v[1] - v[0], v[2] - v[0])
    t = no_braco(p.V)
    V = p.V + normaliza(n) * (.0042 + .0012 * suave(.02, -.02, t))[:, None]
    fica = [f for f in p.F if t[list(f)].max() > -.034]
    return Peca('luva_E', V, fica, None, p.costura, tinta('couro', .7), .6).sem_soltos()
