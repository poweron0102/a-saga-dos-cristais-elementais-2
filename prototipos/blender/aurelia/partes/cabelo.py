"""Cabelo comprido e solto: calota sob a coroa, a massa de trás, as têmporas, as mechas da frente e as duas soltas dos lados.

A massa de trás é uma peça só. Da coroa até a cintura as mechas são o mesmo pano, com sulcos rasos entre elas; abaixo de cada fenda
elas se separam e cada uma fecha numa ponta. Assim não há gomos: o que divide as mechas é só o sulco que se aprofunda até virar fenda.
"""
from atelie import *
import medidas as M
from partes.rosto import na_pele

BARRO = '#A08F72'          # só na foto de barro: a cor de verdade some no fundo cinza e estraga a medida da silhueta

# ---------- massa de trás ----------
TOPO = .835
# z, meia largura, y das costas, y do centro, ângulo da beira da frente (0 é o meio das costas)
FORMA = np.array([
    (.835, .155, .146, -.005, 105), (.800, .165, .154, -.005, 105), (.765, .1690, .1545, -.002, 101), (.745, .1720, .1540, .001, 93), (.725, .1740, .1540, .004, 82), (.680, .1800, .1545, .004, 82), (.640, .1895, .1570, .006, 86),
    (.600, .2010, .1660, .014, 88), (.550, .2150, .1870, .040, 90), (.500, .2270, .2080, .064, 91), (.450, .2340, .2210, .084, 91), (.400, .2300, .2120, .096, 91), (.360, .2140, .1880, .098, 91),
    (.320, .1960, .1590, .094, 91), (.285, .1840, .1360, .086, 91)])
_f = curva(FORMA[:, 0], FORMA[:, 1:])
GROSSO = curva([.285, .40, .55, .70, .80, .835], [.014, .021, .017, .012, .010, .006])      # do alto da mecha ao fundo do sulco
FUNDO = curva([.285, .45, .60, .80, .835], [.006, .013, .012, .007, .003])                  # do fundo do sulco ao avesso
LIM = [-1, -.555, -.245, .125, .270, .530, 1]                # divisas entre as mechas
FENDA = [.440, .418, .372, .350, .392, .428, .440]           # altura em que cada divisa vira fenda
RASO = [1, .50, .62, .26, .52, .42, 1]                       # fundura do sulco no alto, de 0 a 1
PONTAS = [(-.60, .332), (-.215, .311), (.000, .292), (.105, .309), (.235, .317), (.590, .330)]
COLUNAS = [11, 10, 12, 6, 9, 11]
SULCOS = np.array([  # sulcos rasos dentro das mechas: divisa, onde nasce e onde morre (z), fundura, largura
    (-.83, .74, .44, .0042, .040), (-.70, .60, .40, .0050, .045), (-.40, .79, .43, .0045, .040), (-.130, .80, .56, .0036, .040), (-.050, .56, .36, .0050, .045), (.045, .79, .47, .0034, .040),
    (.385, .66, .39, .0050, .045), (.660, .80, .52, .0042, .045), (.800, .62, .41, .0052, .045), (.905, .76, .56, .0036, .035)])
SOBE, DESCE = 14, 8


def meio(s, z, recuo=0.):
    """Ponto da massa: s de -1 (beira D) a 1 (beira E), afastado `recuo` para dentro."""
    s, z = np.broadcast_arrays(np.asarray(s, float), np.asarray(z, float))

    def P(s, z):
        W, B, C, g = np.moveaxis(_f(z), -1, 0)
        a = np.radians(g) * np.sign(s) * np.abs(s) ** mistura(1.0, 1.24, suave(.45, .78, z))
        return np.stack([W * np.sin(a), C + (B - C) * np.cos(a), z], -1)
    N = normaliza(np.cross(P(s + .004, z) - P(s - .004, z), P(s, z + .004) - P(s, z - .004)))
    N = N * np.where((N * (P(s, z) - (0, .03, 0)) * (1, 1, 0)).sum(-1) < 0, -1, 1)[..., None]
    return P(s, z) - N * np.asarray(recuo)[..., None]


def lente(w):
    return np.clip(1 - np.abs(2 * w - 1) ** 2.5, 0, 1) ** .62


def folha(k, w):
    """Uma mecha: s, z, quanto está cheia (0 no sulco, 1 no alto) e a fundura dos sulcos rasos, em linhas de cima para baixo."""
    s0, s1, c0, c1, r0, r1 = LIM[k], LIM[k + 1], FENDA[k], FENDA[k + 1], RASO[k], RASO[k + 1]
    zs = c0 + (c1 - c0) * w
    linhas = []
    for i in range(SOBE + 1):
        t = i / SOBE
        z, s = TOPO + (zs - TOPO) * t, s0 + (s1 - s0) * w
        fundo = lambda r: np.where(r >= 1, 1, r * (.55 + .45 * suave(0, .25, t)) + (1 - r) * suave(.45, 1, t) ** 1.4)
        l = .030 + .055 * t
        e = 1 - np.maximum(fundo(r0) * np.exp(-((s - s0) / l) ** 2), fundo(r1) * np.exp(-((s1 - s) / l) ** 2))      # máximo, para as vizinhas concordarem na divisa
        linhas.append((s, z, mistura(np.clip(e, 0, 1), lente(w), suave(.62, 1, t))))
    st, zt = PONTAS[k]
    for i in range(1, DESCE + 1):
        t = i / DESCE
        t = 1 - (1 - t) ** 1.25
        z = zs + (zt - zs) * t
        s = (s0 + s1) / 2 + (st - (s0 + s1) / 2) * t ** 1.5 + (w - .5) * (s1 - s0) * (1 - t ** 1.75)
        linhas.append((s, z, lente(w) * (1 - t ** 2.4)))
    s, z, e = (np.array(q) for q in zip(*linhas))
    raso = np.zeros_like(s)
    for q, z0, z1, h, l in SULCOS:
        if s0 < q < s1:
            onde = q + .006 * np.sin(z * 11 + q * 9)
            raso += h * np.exp(-((s - onde) / l) ** 2) * suave(z0, z0 - .08, z) * suave(z1 - .05, z1 + .03, z)
    return s, z, e, raso * lente(w)


def massa():
    V, F, st, face = [], [], [], []
    q = 0
    for k, n in enumerate(COLUNAS):
        for lado in (0, 1):
            w = np.linspace(0, 1, n + 1) if not lado else np.linspace(0, 1, 4)
            w = .5 - .5 * np.cos(np.pi * w) if not lado else w
            w = .55 * w + .45 * np.linspace(0, 1, len(w))              # um pouco mais juntas nas divisas
            s, z, e, raso = folha(k, w)
            e = e * suave(TOPO, TOPO - .018, z)
            g = GROSSO(z)
            P = meio(s, z, g * (1 - e) + raso if not lado else g + FUNDO(z) * e)
            m, c = s.shape
            V.append(P.reshape(-1, 3))
            for i in range(m - 1):
                for j in range(c - 1):
                    f = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                    f = f[::-1] if lado else f
                    F.append([q + a * c + b for a, b in f])
                    st += [(e[a, b] - raso[a, b] * 60, 2. * lado + (0 if a <= SOBE else (a - SOBE) / DESCE)) for a, b in f]
                    face.append(lado)
            q += m * c
    V = np.vstack(V)
    _, prim, inv = np.unique(np.round(V * 1e5 + .137).astype(int), axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel()
    F2, st2, dono, i = [], [], {}, 0
    for f, l in zip(F, face):
        a = [int(inv[x]) for x in f]
        guarda = [x for x in range(4) if a[x] != a[x - 1]]             # no bico o quadrado vira triângulo
        if len(guarda) >= 3 and len({a[x] for x in guarda}) == len(guarda):
            F2.append(tuple(a[x] for x in guarda))
            st2 += [st[i + x] for x in guarda]
            for x, y in zip(F2[-1], F2[-1][1:] + F2[-1][:1]):
                dono.setdefault((min(x, y), max(x, y)), set()).add(l)
        i += 4
    p = Peca('cabelo_costas', V[prim], F2, np.array(st2), [e for e, l in dono.items() if len(l) > 1], tinta=tinta_massa, dens=.95, cor=BARRO)
    return p.para_fora().sem_soltos()


# ---------- calota: da risca até entrar na coroa ----------
CALOTA = np.array([(.795, .162, -.157, .152), (.830, .1590, -.1560, .1480), (.850, .1500, -.1500, .1410), (.870, .1330, -.1350, .1240), (.890, .1140, -.1160, .1070), (.905, .0950, -.0960, .0880), (.917, .0720, -.0730, .0660), (.9250, .0460, -.0460, .0420), (.9285, .0150, -.0150, .0150)])
RAIOS_CALOTA = [(71, 1), (86, .30), (113, .85), (131, .35), (50, .30), (27, .75), (158, .65), (2, .35), (-24, .6), (-170, .5), (-148, .3)]


def calota():
    n, linhas = 44, [0, .16, .32, .50, .66, .80, .91, 1]
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    A = []
    for t in linhas:
        y = M.contorno(CALOTA, a, .84)[:, 1]
        z0 = M.aro_z(y) - .012
        z = z0 + (.9285 - z0) * (1 - (1 - t) ** 1.7)
        P = M.contorno(CALOTA, a, z, 2.1)
        P[:, 2] -= .0075 * np.exp(-(P[:, 0] / .011) ** 2) * suave(.055, .015, P[:, 1])
        A.append(P)
    p = loft('cabelo_calota', A, (False, True), corte=0, tinta=tinta_calota, dens=.7, cor=BARRO)
    return p if p.volume() > 0 else p.virar()


# ---------- têmporas: o cabelo que sai da risca e cobre os cantos da testa ----------
BEIRA = curva([.735, .750, .775, .800, .8285, .850], [.1262, .1172, .0975, .0730, .0460, .0300])      # x da beira, por altura


def tempora():
    zs, us = np.linspace(.738, .848, 9), np.array([0, .05, .16, .32, .52, .75, 1.])
    Z, U = np.meshgrid(zs, us, indexing='ij')
    X = BEIRA(Z) + (.1265 - BEIRA(Z)) * U
    X = np.minimum(X, .1268)
    alto = np.interp(U, [0, .05, .16, .32, .52, .75, 1], [.0008, .0052, .0085, .0095, .0072, .0090, .0080])
    A, _ = na_pele(X, Z)
    _, N = na_pele(X, Z)
    fora, dentro = A + N * alto[..., None], A - N * .004
    m, n = X.shape
    V = np.vstack([fora.reshape(-1, 3), dentro.reshape(-1, 3)])
    F, st = [], []
    I = np.arange(m * n).reshape(m, n)
    J = I + m * n
    for i in range(m - 1):
        for j in range(n - 1):
            f = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            F.append([I[c] for c in f]); st += [(U[c], Z[c]) for c in f]
            F.append([J[c] for c in f[::-1]]); st += [(U[c], Z[c]) for c in f[::-1]]
    anel = [(0, j) for j in range(n)] + [(i, n - 1) for i in range(1, m)] + [(m - 1, j) for j in range(n - 2, -1, -1)] + [(i, 0) for i in range(m - 2, 0, -1)]
    cost = []
    for a, b in zip(anel, anel[1:] + anel[:1]):
        F.append([I[b], I[a], J[a], J[b]]); st += [(U[c], Z[c]) for c in (b, a, a, b)]
        cost.append((J[a], J[b]))
    return Peca('tempora_E', V, F, np.array(st), cost, tinta=tinta_tempora, dens=1.0, cor=BARRO).para_fora()


# ---------- mechas soltas ----------
def solta(nome, pts, larg, esp, cima, n, volta=12, forma=1.75):
    cima = trilha(cima, n)
    p = mecha(nome, pts, larg, esp, cima, n=n, volta=volta, forma=forma, tinta=tinta_mecha, cor=BARRO)
    p.st = np.stack([p.st[:, 0], p.st[:, 1]], 1)
    return p


def mechas():
    r = [
        solta('mecha_frente_E', [(.1300, -.0500, .838), (.1365, -.0490, .790), (.1350, -.0480, .720), (.1360, -.0450, .650), (.1350, -.0490, .595), (.1230, -.0700, .548), (.1010, -.0980, .507), (.0930, -.1120, .478), (.1030, -.1130, .457)],
              [(0, .0270), (.2, .0300), (.5, .0300), (.68, .0325), (.80, .0260), (.88, .0185), (.94, .0110), (.98, .0050), (1, .004)], [(0, .009), (.3, .0115), (.7, .0135), (.9, .0085), (1, .006)], [(.80, -.60, 0), (.82, -.57, 0), (.75, -.66, .1), (.55, -.80, .2), (.35, -.92, .1)], 27, 14),
        solta('mecha_frente2_E', [(.1250, -.0480, .715), (.1290, -.0540, .640), (.1200, -.0700, .585), (.1010, -.0980, .540), (.0800, -.1230, .505), (.0750, -.1320, .482), (.0820, -.1340, .462)],
              [(0, .004), (.3, .0180), (.6, .0205), (.80, .0150), (.90, .0095), (.96, .0050), (1, .004)], [(0, .004), (.3, .0100), (.7, .0110), (.9, .0070), (1, .006)], [(.75, -.66, 0), (.6, -.8, .1), (.35, -.92, .2), (.25, -.95, .1)], 19),
        solta('mecha_lado_E', [(.1380, .0620, .770), (.1640, .0610, .680), (.1870, .0660, .610), (.2170, .0820, .550), (.2470, .0970, .500), (.2590, .1060, .455), (.2550, .1110, .420), (.2430, .1130, .388)],
              [(0, .008), (.25, .0200), (.5, .0230), (.72, .0190), (.88, .0110), (1, .006)], [(0, .006), (.3, .0100), (.6, .0120), (.85, .0080), (1, .006)], [(1, .3, 0), (.9, .35, .15), (.85, .45, .2), (.9, .45, 0)], 16)]
    return r


# ---------- pintura ----------
def cabelo_cor(c, z, fio, sulco, claro=0.):
    k = M.COR
    r = pintura_base(c, k['cabelo'], k['cabelo_claro'], k['cabelo_escuro'], luz=.30, sombra=.55, mancha=.012)
    r = mistura(r, hexa(k['cabelo_claro']), np.clip(.50 * suave(.50, .80, z) + .28 * suave(.1, .9, fio) + claro, 0, .9))
    r = mistura(r, hexa(k['cabelo_escuro']), np.clip(.10 * suave(-.2, -.9, fio) + sulco, 0, .85))
    return dict(cor=r, rug=M.RUG['cabelo'])


def tinta_massa(c):
    W, B, C, g = np.moveaxis(_f(c.z), -1, 0)
    a = np.arctan2(c.x / W, (c.y - C) / (B - C))
    fio = .6 * ruido(np.stack([a * 9, c.z * 1.6, a * 0], 1), 1., 3) + .5 * ruido(np.stack([a * 21, c.z * 2.4, a * 0], 1), 1., 8)
    avesso = c.t >= 1.99
    ponta = np.where(avesso, 0, c.t)
    r = cabelo_cor(c, c.z, fio, .80 * (1 - np.clip(c.s, 0, 1)) ** 1.4 * ~avesso + .55 * avesso + .10 * ponta)
    r['alt'] = .0006 * fio * ~avesso
    return r


def tinta_calota(c):
    a = np.degrees(np.arctan2(c.y, c.x))
    rai = np.hypot(c.x, c.y)
    sulco = np.zeros(c.n)
    for g, f in RAIOS_CALOTA:
        d = (a - g + 14 * np.sin(rai * 22 + g) * suave(.02, .12, rai) + 180) % 360 - 180          # a linha entorta: não é raio de roda
        sulco = np.maximum(sulco, f * np.exp(-(np.radians(d) * rai / .0045) ** 2))
    sulco = sulco * suave(.035, .075, rai)
    risca = np.exp(-(c.x / .0035) ** 2) * suave(.05, .01, c.y)
    fio = ruido(np.stack([np.radians(a) * 8, rai * 6, rai * 0], 1), 1., 3)
    r = cabelo_cor(c, c.z, fio, .42 * sulco + .55 * risca)
    r['alt'] = -.0014 * sulco - .0010 * risca
    return r


def tinta_tempora(c):
    d = c.x * np.sign(c.x)
    v = np.exp(-((c.s - .55) / .05) ** 2) + .7 * np.exp(-((c.s - .27) / .035) ** 2)
    r = cabelo_cor(c, c.z, ruido(np.stack([c.s * 5, d * 9, c.z * 9], 1), 1., 2), .40 * v + .35 * suave(.80, .835, c.z) + .25 * suave(.05, 0, c.s), .10)
    r['alt'] = -.0010 * v
    return r


def tinta_mecha(c):
    fio = ruido(np.stack([np.cos(c.s * 2 * np.pi) * 2.1, np.sin(c.s * 2 * np.pi) * 2.1, c.t * 1.8], 1), 1., 6)
    onde = .30 + .03 * np.sin(c.t * 7)                     # um sulco comprido no lado de fora e outro mais curto
    v = np.maximum(.9 * np.exp(-((c.s - onde - .22) / .030) ** 2) * suave(.12, .35, c.t), .7 * np.exp(-((c.s - onde - .07) / .026) ** 2) * suave(.45, .60, c.t))
    r = cabelo_cor(c, c.z, fio, .42 * v * suave(1, .85, c.t) + .10 * suave(.8, 1, c.t), .06)
    r['alt'] = -.0014 * v + .0004 * fio
    return r


def construir():
    ps = [tempora(), *mechas()]
    return [massa(), calota()] + ps + [p.espelho() for p in ps]
