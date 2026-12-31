"""Cabeça da Faísca: um volume macio (crânio, mandíbula, focinho e as pontas das bochechas) medido por raios que saem do centro.

A malha é uma grade em (azimute, elevação) com anéis em volta de cada olho, então piscar é só fechar esses anéis.
"""
from atelie import *
import medidas as M
from partes.util import *

C0 = np.array(M.CENTRO)
O = M.OLHO

# Colunas (graus a partir da frente) e linhas (elevação). As linhas do lado passam pelas pontas da bochecha.
COLS = [0, 4, 9, 14.5, *np.linspace(14.5, 52, 9)[1:], 59, 66, 73, 80, 86, 90, 94, 97.5, 101, 105.5, 113, 124, 137, 151, 166, 180]
LIN_F = np.array([-77, -66, -56, -48, -40.5, -33, -26, *np.linspace(-21, 19, 9), 26, 34, 43, 53, 64, 77], float)
LIN_L = np.array([-76, -63, -52, -43, -36, -30.5, -26, -22.7, -19.6, -17, -14.6, -11.5, -9., -6.5, -2., 5, 14, 25, 37, 50, 63, 77], float)
J0, J1, I0, I1 = 3, 11, 7, 15
PALPEBRA = (.16, .36, .66)


def sdf(P):
    P = np.asarray(P, float)
    Q = P * (1, 1, 1)
    Q[..., 0] = np.abs(Q[..., 0])
    d = elipsoide(Q, (0, -.150, .560), (.258, .223, .232))
    d = smin(d, elipsoide(Q, (0, -.195, .425), (.236, .165, .108)), .05)
    d = smin(d, elipsoide(Q, (0, -.332, .430), (.100, .092, .062)), .052)
    # O tufo turquesa nasce largo, deitado na bochecha, e aponta para trás.
    d = smin(d, elipsoide(Q, (.188, -.178, .488), (.080, .098, .052)), .045)
    d = smin(d, tufo(Q, [(.185, -.180, .515), (.258, -.152, .508), (.334, -.122, .4925)], [.064, .046, .011], .95, (0, 1, 0)), .042)
    d = smin(d, tufo(Q, [(.165, -.185, .430), (.235, -.162, .418), (.3010, -.138, .4225)], [.064, .046, .019], .95, (0, 1, 0)), .034)
    return d


def raio(a, e):
    """Ponto da pele na direção (azimute, elevação), em graus."""
    a, e = np.radians(a), np.radians(e)
    D = np.stack([np.sin(a) * np.cos(e), -np.cos(a) * np.cos(e), np.sin(e)], -1)
    return ao_longo_de(D)


def ao_longo_de(D):
    ts = np.linspace(.46, .06, 81)
    d = np.stack([sdf(C0 + D * t) for t in ts])
    k = np.argmax(d < 0, 0)
    lo, hi = ts[k], ts[np.maximum(k - 1, 0)]
    for _ in range(18):
        m = (lo + hi) / 2
        dentro = sdf(C0 + D * m[..., None]) < 0
        lo, hi = np.where(dentro, m, lo), np.where(dentro, hi, m)
    return C0 + D * lo[..., None]


def de_frente(x, z):
    """Primeiro ponto da pele visto de frente em (x, z)."""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float))
    ys = np.linspace(-.46, -.02, 111)
    f = lambda y: sdf(np.stack([x, y, z], -1))
    d = np.stack([f(np.full(x.shape, y)) for y in ys])
    k = np.argmax(d < 0, 0)
    lo, hi = ys[k], ys[np.maximum(k - 1, 0)]
    for _ in range(18):
        m = (lo + hi) / 2
        q = f(m) < 0
        lo, hi = np.where(q, m, lo), np.where(q, hi, m)
    return np.stack([x, lo, z], -1)


def normal(P, h=.002):
    E = np.eye(3) * h
    return normaliza(np.stack([sdf(P + v) - sdf(P - v) for v in E], -1))


def assenta(P, folga=0.):
    """Leva pontos próximos para a pele."""
    for _ in range(5):
        P = P - normal(P) * (sdf(P) - folga)[..., None]
    return P


def angulos(P):
    d = P - C0
    return np.degrees(np.arctan2(d[..., 0], -d[..., 1])), np.degrees(np.arctan2(d[..., 2], np.hypot(d[..., 0], d[..., 1])))


def oval(f, k=1.):
    """Contorno do olho E, de frente: um ovo um pouco mais largo embaixo."""
    c, s = np.cos(f), np.sin(f)
    return O['x'] + O['rx'] * k * c * (1 - .05 * s), O['z'] + O['rz'] * k * s


def malha():
    A, I = np.meshgrid(np.array(COLS, float), np.arange(len(LIN_F)))
    E = mistura(LIN_F[I], LIN_L[I], suave(50, 78, A))
    ni, nj = A.shape
    P2, F, zona = [np.stack([A, E], -1).reshape(-1, 2)], [], []
    for i in range(ni - 1):
        for j in range(nj - 1):
            if not (I0 <= i < I1 and J0 <= j < J1):
                F.append((i * nj + j, i * nj + j + 1, (i + 1) * nj + j + 1, (i + 1) * nj + j))
                zona.append(1 if i < 4 else 2 if i > 16 else 0 if j < 13 else 3 if j < 23 else 4)
    volta = [(I0, j) for j in range(J0, J1)] + [(i, J1) for i in range(I0, I1)] + [(I1, j) for j in range(J1, J0, -1)] + [(i, J0) for i in range(I1, I0, -1)]
    fora = np.array([(A[p], E[p]) for p in volta])
    m = len(volta)
    u = np.unwrap(np.arctan2((fora[:, 1] - fora[:, 1].mean()) / np.ptp(fora[:, 1]), (fora[:, 0] - fora[:, 0].mean()) / np.ptp(fora[:, 0])))
    u = .5 * u + .5 * np.linspace(u[0], u[0] + 2 * np.pi, m, endpoint=False)
    B = de_frente(*oval(u))
    borda = np.stack(angulos(B), -1)
    ant, q = [i * nj + j for i, j in volta], ni * nj
    for f in PALPEBRA[::-1] + (0.,):
        P2.append(borda + (fora - borda) * f)
        novo = list(range(q, q + m))
        F += [(ant[k], ant[(k + 1) % m], novo[(k + 1) % m], novo[k]) for k in range(m)]
        ant, q = novo, q + m
    P2 = np.vstack(P2)
    V = raio(P2[:, 0], P2[:, 1])
    V[ant] = B
    # Parede da pálpebra, que entra atrás do olho.
    N = normal(V[ant])
    dentro = V[ant] * 1.
    x, z = oval(u, 1.02)
    dentro = de_frente(x, z) + (0, .009, 0)
    V = np.vstack([V, dentro])
    F += [(ant[k], ant[(k + 1) % m], q + (k + 1) % m, q + k) for k in range(m)]
    q += m
    # Os dois polos.
    V = np.vstack([V, raio(np.array([0., 0.]), np.array([-90., 90.]))])
    zona += [0] * (len(F) - len(zona))
    F += [(q, j + 1, j) for j in range(nj - 1)]
    zona += [1] * (nj - 1)
    t = (ni - 1) * nj
    F += [(t + j, t + j + 1, q + 1) for j in range(nj - 1)]
    zona += [2] * (nj - 1)
    V[np.abs(V[:, 0]) < 1e-6, 0] = 0
    usa = np.unique(np.concatenate(F))
    return V[usa], [tuple(np.searchsorted(usa, f)) for f in F], zona


def cabeca():
    V, F, zona = malha()
    n = len(V)
    novo = np.arange(2 * n)
    meio = np.flatnonzero(V[:, 0] == 0)
    novo[meio + n] = meio
    usa = np.unique(novo)
    F2 = F + [tuple(i + n for i in f[::-1]) for f in F]
    dens = np.array([2.1, 1.0, .8, 1.3, .8])
    z2 = zona * 2
    p = Peca('cabeca', np.vstack([V, V * (-1, 1, 1)])[usa], [tuple(np.searchsorted(usa, novo[list(f)])) for f in F2], tinta=tinta_cabeca, dens=dens[z2], objeto='Rosto', cor=M.COR['pelo'])
    if p.volume() < 0:
        p.virar()
    # Tira os degraus da grade em volta das pontas da bochecha.
    x, z = np.abs(p.V[:, 0]), p.V[:, 2]
    p.alisar(1, .45, suave(.215, .250, x) * suave(.36, .39, z) * suave(.575, .545, z))
    lado = [0] * len(F) + [1] * len(F)
    r = [z * 2 + (l if z in (3,) else 0) for z, l in zip(z2, lado)]
    dono = {}
    for f, z in zip(p.F, r):
        for a, b in zip(f, f[1:] + f[:1]):
            dono.setdefault((min(a, b), max(a, b)), set()).add(z)
    p.costura = {e for e, z in dono.items() if len(z) > 1}
    return p


# ---------- olho, nariz e sobrancelha ----------
def disco(nome, contorno, aneis, sobe, n=28, **k):
    """Calota deitada na pele. aneis: (raio, sobe); o último fecha num ponto."""
    f = np.linspace(0, 2 * np.pi, n, endpoint=False)
    V, F = [], []
    for r, h in aneis:
        P = de_frente(*contorno(f, r))
        V.append(P + (normal(P) * h if sobe else np.array((0, -h, 0))))
    q = len(aneis) * n
    c = np.stack(contorno(f, 1e-4)).mean(1)
    P = de_frente(*c)
    V.append((P + (normal(P[None])[0] * aneis[-1][1] if sobe else np.array((0, -aneis[-1][1], 0))))[None])
    F = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(len(aneis) - 1) for j in range(n)]
    F += [(q - n + j, q - n + (j + 1) % n, q) for j in range(n)]
    p = Peca(nome, np.vstack(V), F, objeto='Rosto', **k)
    c = p.V[list(p.F[-1])]
    return p.virar() if np.cross(c[1] - c[0], c[2] - c[0])[1] > 0 else p


def olho():
    return disco('olho_E', oval, [(1.015, -.0040), (.97, -.0014), (.80, .0010), (.45, .0022)], False, tinta=tinta_olho, dens=2.4, cor=M.COR['olho'])


SOBR = dict(x=.0905, z=.6095, rx=.0225, rz=.0122, giro=math.radians(12))


def sobrancelha():
    def c(f, k=1.):
        u, v = SOBR['rx'] * k * np.cos(f), SOBR['rz'] * k * np.sin(f) * (1 + .12 * np.cos(f))
        g = SOBR['giro']
        return SOBR['x'] + u * np.cos(g) - v * np.sin(g), SOBR['z'] + u * np.sin(g) + v * np.cos(g)
    return disco('sobrancelha_E', c, [(1., -.0025), (.97, .0018), (.80, .0040), (.45, .0050)], True, n=20, tinta=tinta_sobrancelha, dens=1.6, cor=M.COR['branco'])


def nariz():
    """Um triângulo gordo de cantos redondos, na ponta do focinho."""
    N = M.NARIZ
    y = de_frente(np.array(0.), np.array(N['z']))[1]
    a = np.linspace(0, 2 * np.pi, 20, endpoint=False)
    A = []
    for t in np.radians([-50, -20, 8, 34, 58, 78]):
        c, s = np.cos(t), np.sin(t)
        x, z = (np.sign(f(a)) * np.abs(f(a)) ** .82 * c for f in (np.cos, np.sin))
        larg = 1 - .42 * suave(.45, -1.05, z)          # estreita para baixo
        A.append(np.stack([x * larg * N['rx'], np.full(20, y) - s * .0135 + .006 * z + .22 * np.abs(x * N['rx']), N['z'] + z * N['rz'] + .0015 * s], 1))
    return loft('nariz', np.array(A), (True, True), corte=5, tinta=tinta_nariz, dens=1.6, objeto='Rosto', cor=M.COR['nariz'])


# ---------- pintura ----------
# Borda do branco, vista de frente (x, z), com o dente fora do olho, e o fim dela atrás da bochecha (z, y).
BRANCO_Z = np.array([(0, .4660), (.020, .4690), (.045, .4745), (.072, .4810), (.100, .4850), (.130, .4850), (.158, .4840), (.180, .4920), (.2035, .5035), (.2075, .5000), (.2055, .4870), (.225, .4870), (.243, .4840), (.262, .4740), (.275, .4610), (.284, .4560), (.320, .4560)])
BRANCO_Y = np.array([(.300, -.170), (.335, -.152), (.352, -.135), (.362, -.140), (.380, -.118), (.390, -.123), (.408, -.096), (.425, -.092), (.442, -.100), (.460, -.125)])


def poligono(pts, x, z):
    """Distância com sinal até um polígono: negativa dentro."""
    q = np.asarray(pts, float)
    d, dentro = np.full(len(x), 9.), np.zeros(len(x), bool)
    for (ax, az), (bx, bz) in zip(q, np.roll(q, -1, 0)):
        ex, ez = bx - ax, bz - az
        h = np.clip(((x - ax) * ex + (z - az) * ez) / max(ex * ex + ez * ez, 1e-12), 0, 1)
        d = np.minimum(d, np.hypot(x - ax - h * ex, z - az - h * ez))
        with np.errstate(divide='ignore', invalid='ignore'):
            dentro ^= ((az > z) != (bz > z)) & (x < ex * (z - az) / ez + ax)
    return np.where(dentro, -d, d)


_topo = np.array(trilha(BRANCO_Z, 90))
_mancha = np.vstack([_topo, [(.42, .456), (.42, .20), (-.20, .20), (-.20, .466)]])


def linha_boca(m):
    """Altura do "w" para |x|."""
    B = M.BOCA
    q = trilha([(-.012, .4130), (0, B['meio']), (.012, .4130), (B['x_fundo'], B['fundo']), (.045, .4110), (B['meia'], B['canto'])], 120)
    return np.interp(m, q[:, 0], q[:, 1])


_boca = np.stack([np.linspace(0, M.BOCA['meia'], 40), linha_boca(np.linspace(0, M.BOCA['meia'], 40))], 1)


def traco(pts, x, z):
    d = np.full(len(x), 9.)
    for (ax, az), (bx, bz) in zip(pts, pts[1:]):
        ex, ez = bx - ax, bz - az
        h = np.clip(((x - ax) * ex + (z - az) * ez) / (ex * ex + ez * ez), 0, 1)
        d = np.minimum(d, np.hypot(x - ax - h * ex, z - az - h * ez))
    return d


AO_EMENDA = .93           # sombra de contato na raiz das orelhas, igual na cabeça e na orelha


def tinta_cabeca(c):
    # Debaixo das orelhas e entre as pontas da bochecha a sombra de contato deixaria mancha.
    c.ao = mistura(c.ao, AO_EMENDA, suave(.545, .585, c.z) * suave(-.30, -.24, c.y))
    c.ao = mistura(c.ao, np.maximum(c.ao, .90), suave(.200, .240, np.abs(c.x)) * suave(.375, .400, c.z))
    m, frente = np.abs(c.x), suave(-.20, -.24, c.y)
    r = pelo(c, sombra=.40)
    y = curva(BRANCO_Y[:, 0], BRANCO_Y[:, 1])(c.z)
    d = np.maximum(poligono(_mancha, m, c.z), (c.y - y) * .9)
    b = c.dentro(d, .0011)
    r = mistura(r, branco(c, sombra=.45), b)
    # Sombra fria e macia sob o queixo, para o branco ter volume.
    r = mistura(r, hexa(M.COR['branco_escuro']), b * .28 * suave(-.35, -1., c.N[:, 2]))
    # Risquinhos da bochecha e boca.
    k = np.minimum(traco([(.1600, .4515), (.1720, .4625)], m, c.z), traco([(.1765, .4500), (.1885, .4610)], m, c.z)) - .0031
    r = mistura(r, hexa(M.COR['risco']), frente * c.dentro(k, .0009))
    q = traco(_boca, m, c.z) - .0033
    r = mistura(r, hexa(M.COR['boca']), frente * c.dentro(q, .0009))
    # Um tom fundo na borda do olho.
    e = np.hypot((m - O['x']) / O['rx'], (c.z - O['z']) / O['rz'])
    r = mistura(r, hexa(M.COR['olho']), frente * suave(1.022, 1.004, e))
    return dict(cor=r, rug=mistura(M.RUG['pelo'], M.RUG['branco'], b), alt=-.0010 * frente * suave(.0022, -.0010, q))


def tinta_olho(c):
    m = np.abs(c.x)
    u, v = (m - O['x']) / O['rx'], (c.z - O['z']) / O['rz']
    r = mistura(c.cheia(M.COR['olho']), hexa('#0D232C'), .7 * suave(.0, .9, v))
    b = np.hypot(u / .70, (v + .52) / .40)
    r = mistura(r, hexa(M.COR['olho_baixo']), suave(1.04, .97, b))
    r = mistura(r, hexa('#3A8C8C'), .55 * suave(1., .2, np.hypot(u / .60, (v + .70) / .24)))
    b1 = np.hypot(((m - .1015) * .97 + (c.z - .5475) * .24) / .0100, ((c.z - .5475) * .97 - (m - .1015) * .24) / .0125)
    r = mistura(r, np.ones(3) * .97, suave(1.06, .96, b1))
    b2 = np.hypot(m - .1290, c.z - .4960) - .0038
    r = mistura(r, hexa('#BFEDEA'), .8 * c.dentro(b2, .0009))
    return dict(cor=r, rug=M.RUG['olho'])


def tinta_nariz(c):
    r = pintura_base(c, M.COR['nariz'], M.COR['nariz_claro'], '#0E222C', luz=.5, sombra=.4)
    return dict(cor=r, rug=M.RUG['nariz'])


def tinta_sobrancelha(c):
    return dict(cor=branco(c, sombra=.35), rug=M.RUG['branco'])


def construir():
    r = [cabeca(), nariz()]
    for p in (olho(), sobrancelha()):
        r += [p, p.espelho()]
    return r
