"""Bermuda com a barra virada, pernas, meias curtas e botinhas."""
from atelie import *
import medidas as M

# ---------- bermuda: altura, meia largura, y da frente, y de trás ----------
QUADRIL = curva([.2460, .2600, .2800, .3000, .3200, .3450, .3650], [(.1105, -.0725, .0600), (.1092, -.0755, .0660), (.1070, -.0825, .0730), (.1045, -.0868, .0755), (.1022, -.0880, .0735), (.0985, -.0860, .0690), (.0950, -.0830, .0650)])
ALTURAS = (.3650, .3450, .3220, .3000, .2800, .2630)
VIRILHA = .2445
PERNA_PANO = np.array([  # altura, x de dentro, x de fora, y da frente, y de trás
    (.2360, .0050, .1115, -.0712, .0575), (.2240, .0078, .1135, -.0695, .0555), (.2110, .0095, .1145, -.0688, .0550), (.1950, .0120, .1130, -.0670, .0535)])
BARRA = dict(x=(.0082, .1192), y=(-.0712, .0582), alto=.2145, baixo=.1755, cai=.095)       # cai: quanto o alto da barra desce para dentro
# ---------- perna, meia, bota (altura, x do centro, meia largura, y da frente, y de trás) ----------
PERNA = np.array([(.2850, .0560, .0400, -.0420, .0420), (.2400, .0580, .0405, -.0430, .0410), (.2050, .0600, .0390, -.0430, .0390), (.1800, .0610, .0372, -.0432, .0370), (.1600, .0613, .0358, -.0428, .0356),
                  (.1400, .0617, .0350, -.0396, .0364), (.1240, .0618, .0348, -.0386, .0376), (.1080, .0620, .0345, -.0380, .0380), (.0900, .0622, .0340, -.0375, .0380)])
MEIA = [(.1285, -.0026), (.1312, -.0002), (.1308, .0022), (.1270, .0034), (.1210, .0026), (.1120, .0022), (.1020, .0026), (.0940, .0020)]           # altura e quanto sai da perna
BOTA = np.array([  # altura, x do centro, meia largura, y da frente, y de trás
    (.0000, .0702, .0425, -.0860, .0385), (.0025, .0705, .0482, -.0915, .0440), (.0080, .0706, .0504, -.0938, .0466), (.0200, .0706, .0508, -.0940, .0470), (.0228, .0704, .0496, -.0928, .0458),
    (.0236, .0700, .0468, -.0898, .0432), (.0320, .0698, .0474, -.0896, .0446), (.0410, .0688, .0468, -.0868, .0458), (.0490, .0672, .0450, -.0800, .0456), (.0550, .0656, .0432, -.0705, .0450), (.0592, .0644, .0422, -.0605, .0448),
    (.0628, .0636, .0418, -.0525, .0450), (.0680, .0630, .0420, -.0486, .0456), (.0800, .0629, .0440, -.0478, .0476), (.0950, .0629, .0455, -.0490, .0494), (.1040, .0629, .0463, -.0500, .0504), (.1068, .0629, .0474, -.0512, .0514),
    (.1100, .0629, .0466, -.0504, .0506), (.1096, .0629, .0418, -.0456, .0458), (.0960, .0629, .0402, -.0440, .0442)])
SOLA, BOCA = 4, 15               # anéis: até onde vai a sola; onde começa o debrum da boca


def oval(a, x, larg, yf, yb, forma=2.15):
    e = 2 / forma
    c, s = np.cos(a), np.sin(a)
    return np.stack([x + larg * np.sign(c) * np.abs(c) ** e, (yf + yb) / 2 + (yb - yf) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def bermuda():
    """Metade E com o meio em x=0, espelhada e soldada: em cima um anel só, embaixo dois, unidos pela virilha."""
    n, k = 15, 5                  # pontos da frente às costas por fora; pontos da virilha
    a = np.linspace(-np.pi / 2, np.pi / 2, n)
    V, F = [], []
    for z in ALTURAS:
        W, yf, yb = QUADRIL(z)
        xy = oval(a, 0, W, yf, yb, 2.35)
        # Perto da virilha o meio afunda: as duas pernas já se separam.
        funda = .0085 * suave(.300, .262, z) * np.exp(-(xy[:, 0] / .020) ** 2)
        xy[:, 1] -= np.sign(xy[:, 1]) * funda
        V.append(np.c_[xy, np.full(n, z)])
    W, yf, yb = QUADRIL(VIRILHA + .004)
    xy = oval(a, 0, W, yf, yb, 2.35)
    xy[:, 1] -= np.sign(xy[:, 1]) * .0150 * np.exp(-(xy[:, 0] / .020) ** 2)
    fora = np.c_[xy, VIRILHA + .0045 * np.exp(-(xy[:, 0] / .018) ** 2)]
    ys = np.linspace(xy[-1, 1], xy[0, 1], k + 2)[1:-1]
    meio = np.c_[np.zeros(k), ys, np.full(k, VIRILHA - .0005)]
    V += [np.vstack([fora, meio])]
    for i in range(len(ALTURAS)):
        F += [(i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j) for j in range(n - 1)]
    q, m = len(ALTURAS) * n, n + k
    # Os anéis da perna começam na frente, do lado de dentro, e dão a volta por fora: a coluna acompanha a de cima.
    ini = np.vstack([fora, meio])
    for z, x0, x1, yf, yb in PERNA_PANO:
        cx, w = (x0 + x1) / 2, (x1 - x0) / 2
        ang = np.unwrap(np.arctan2((ini[:, 1] - (yf + yb) / 2) / ((yb - yf) / 2), (ini[:, 0] - cx) / w))
        reto = np.linspace(ang[0], ang[0] + 2 * np.pi, m, endpoint=False)
        ang = ang + .65 * (reto - ang)
        V.append(np.c_[oval(ang, cx, w, yf, yb, 2.3), np.full(m, z)])
        F += [(q + j, q + (j + 1) % m, q + m + (j + 1) % m, q + m + j) for j in range(m)]
        q += m
    V = np.vstack(V)
    N = len(V)
    F2 = [f[::-1] for f in F] + [tuple(i + N for i in f) for f in F]
    novo = np.arange(2 * N)
    zero = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo[zero + N] = zero
    V2 = np.vstack([V, V * (-1, 1, 1)])
    usa = np.unique(novo)
    F2 = [tuple(np.searchsorted(usa, novo[list(f)])) for f in F2]
    p = Peca('bermuda', V2[usa], F2, tinta=tinta_bermuda, cor=M.COR['bermuda'])
    if p.volume() < 0:
        p.virar()
    # A UV abre no meio das costas, na virilha e por dentro de cada perna.
    def corte(A, B, *_):
        no_meio = abs(A[0]) < 1e-6 and abs(B[0]) < 1e-6
        return no_meio and (min(A[1], B[1]) > .01 or max(A[2], B[2]) < VIRILHA + .0045)
    cortar(p, corte)
    q0 = len(ALTURAS) * n + n + k // 2
    for r in range(len(PERNA_PANO)):
        i, j = q0 + r * m, q0 + (r + 1) * m
        for d in (0, N):
            u, v = (int(np.searchsorted(usa, novo[t + d])) for t in (i, j))
            p.costura.add((min(u, v), max(u, v)))
    return p


def barra():
    """A barra virada: um rolo chato com avesso, que segue para cima por dentro até sumir no pano."""
    (x0, x1), (y0, y1) = BARRA['x'], BARRA['y']
    n = 24
    a = np.arange(n) * 2 * np.pi / n
    perfil = [  # fração da altura (0 embaixo, 1 em cima), quanto sai, marca
        (.80, -.0090, -.3), (1.01, -.0040, 0), (1.03, .0000, .06), (.93, .0024, .18), (.50, .0017, .55), (.08, .0014, .92), (-.02, -.0012, .98), (-.01, -.0050, 1.05), (.35, -.0095, 1.4)]
    A, marca = [], []
    for t, sai, m in perfil:
        xy = oval(a, (x0 + x1) / 2, (x1 - x0) / 2 + sai, y0 - sai, y1 + sai, 2.35)
        alto = BARRA['alto'] + BARRA['cai'] * (xy[:, 0] - (x0 + x1) / 2)
        baixo = BARRA['baixo'] + .35 * BARRA['cai'] * (xy[:, 0] - (x0 + x1) / 2)
        A.append(np.c_[xy, baixo + (alto - baixo) * t])
        marca.append(np.stack([a, np.full(n, m)], 1))
    p = loft('barra_E', A, corte=n // 2, tinta=tinta_barra, cor=M.COR['bermuda'])
    p.st = np.array(marca).reshape(-1, 2)[p.L]
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in (1, 6) for j in range(n)}
    return p if p.volume() > 0 else p.virar()


A18 = np.arange(18) * 2 * np.pi / 18 - np.pi / 2


def perna():
    A = [np.c_[oval(A18, x, w, yf, yb, 2.05), np.full(18, z)] for z, x, w, yf, yb in PERNA[::-1]]
    return loft('perna_E', A, (True, True), corte=9, tinta=tinta_perna, cor=M.COR['pele'])


def meia():
    f = curva(PERNA[:, 0], PERNA[:, 1:])
    A = []
    for z, sai in MEIA:
        x, w, yf, yb = f(z)
        A.append(np.c_[oval(A18, x, w + sai, yf - sai, yb + sai, 2.05), np.full(18, z)])
    p = loft('meia_E', A, corte=9, tinta=tinta_meia, cor=M.COR['meia'])
    return p if p.volume() > 0 else p.virar()


def bota():
    n = 20
    a = np.arange(n) * 2 * np.pi / n - np.pi / 2
    a = a + .10 * np.sin(2 * a)                  # mais colunas no bico e no calcanhar
    A = []
    for i, (z, x, w, yf, yb) in enumerate(BOTA):
        xy = oval(a, x, w, yf, yb, 2.3)
        pe = suave(.062, .045, z)
        y = xy[:, 1]
        meio = .0640 + (x - .0640) * suave(.02, -.05, y)          # o bico abre para fora; o calcanhar fica no eixo da perna
        xy[:, 0] = meio + (xy[:, 0] - x) * (1 - .17 * pe * suave(-.010, .040, y))
        zz = np.full(n, z)
        if i < 3:                                 # o salto: a sola sobe um pouco no meio do pé
            zz = zz + .0055 * np.exp(-((y - .004) / .0085) ** 2) * (1 - i / 3)
        A.append(np.c_[xy, zz])
    p = loft('bota_E', A, (True, False), corte=n // 2, tinta=tinta_bota, cor=M.COR['bota'])
    m = np.r_[np.repeat(np.arange(len(BOTA)), n), 0]
    p.st = np.stack([np.r_[np.tile(a, len(BOTA)), 0], m], 1)[p.L]
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in (SOLA, len(BOTA) - 3) for j in range(n)}
    return p if p.volume() > 0 else p.virar()


# ---------- pintura ----------
def macia(d, meia, px=0.):
    return suave(max(meia, 2.4 * px), 0, np.abs(d))


def brim(c):
    return pintura_base(c, M.COR['bermuda'], M.COR['bermuda_clara'], M.COR['bermuda_escura'], luz=.45, sombra=.75)


def tinta_bermuda(c):
    r = brim(c)
    escuro = hexa(M.COR['bermuda_escura'])
    m = np.abs(c.x)
    r = mistura(r, hexa(M.COR['bermuda_clara']), .22 * np.exp(-((m - .062) / .028) ** 2 - ((c.z - .272) / .030) ** 2))
    # Uma dobra na virilha, como no desenho, e a costura do meio.
    dobra = np.exp(-((c.z - .2560 - .06 * m) / .0024) ** 2) * suave(.024, .010, m) * (np.abs(c.y) > .02)
    r = mistura(r, escuro, .75 * dobra + .45 * macia(m, .0016, c.px) * suave(.330, .320, c.z))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0008 * dobra)


def tinta_barra(c):
    r = brim(c)
    r = mistura(r, hexa(M.COR['bermuda_clara']), .20 * suave(.1, .3, c.t) * suave(.9, .6, c.t))
    r = mistura(r, hexa(M.COR['bermuda_escura']), .65 * suave(1., 1.2, c.t) + .5 * suave(.03, -.1, c.t))
    return dict(cor=r, rug=M.RUG['pano'])


def tinta_perna(c):
    r = pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], luz=.3, sombra=.55, mancha=.012)
    return dict(cor=mistura(r, hexa('#CE8D74'), .45 * suave(.158, .176, c.z)), rug=M.RUG['pele'])


def tinta_meia(c):
    r = pintura_base(c, M.COR['meia'], M.COR['meia_clara'], M.COR['meia_escura'], luz=.4, sombra=.7)
    r = mistura(r, hexa(M.COR['meia_escura']), .40 * np.exp(-((c.z - .1235) / .0016) ** 2) + .35 * suave(.113, .106, c.z))
    return dict(cor=r, rug=M.RUG['pano'])


def tinta_bota(c):
    k = M.COR
    v = c.t
    r = pintura_base(c, k['bota'], k['bota_clara'], k['bota_escura'], luz=.45, sombra=.7, mancha=.03, freq=22)
    m = np.abs(c.x)
    bico = np.exp(-((m - .068) / .024) ** 2 - ((c.y + .066) / .022) ** 2) * suave(.030, .046, c.z)
    r = mistura(r, hexa(k['bota_clara']), .40 * bico)
    # Vinco do tornozelo e debrum da boca.
    vinco = np.exp(-((c.z - .0635 - .10 * (c.y + .049)) / .0020) ** 2) * suave(-.012, -.030, c.y)
    r = mistura(r, hexa(k['bota_escura']), .75 * vinco)
    r = mistura(r, hexa(k['bota_clara']), .35 * suave(BOCA - .2, BOCA + .6, v) * suave(16.9, 16.5, v))
    r = mistura(r, hexa(k['bota_escura']), .65 * macia(v - BOCA + .25, .35) + .85 * suave(16.4, 17.2, v))
    sola = suave(SOLA + .55, SOLA + .45, v)
    r = mistura(r, pintura_base(c, k['sola'], '#4A3227', '#1A0F0B', luz=.3, sombra=.5), sola)
    r = mistura(r, hexa('#1A0F0B'), .7 * macia(v - SOLA - .5, .45))
    return dict(cor=r, rug=M.RUG['bota'] - .06 * bico + .15 * sola, alt=-.0008 * vinco)


def construir():
    r = [bermuda()]
    for p in (barra(), perna(), meia(), bota()):
        r += [p, p.espelho()]
    return r
