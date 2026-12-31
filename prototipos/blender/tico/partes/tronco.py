"""Tronco: camisa verde com gola e mangas dobradas, colo, e o colete de couro fechado por um cordão em X.

O colete é uma grade em volta do corpo: cada coluna vai da barra à borda de cima, que na frente é o decote em V e nas costas, o pescoço.
A coluna é o ângulo (0 é +X, -90 graus é a frente); a linha é a altura na tabela M.COLETE.
"""
from atelie import *
import medidas as M

_tab = curva(np.arange(len(M.COLETE)), M.COLETE)
# ---------- colete ----------
BARRA = curva([0, .010, .020, .030, .045, .070, .095, .1120], [.3300, .3175, .3060, .2985, .3005, .3095, .3190, .3270])      # altura da barra na frente, por |x|
BARRA_TRAS = curva([0, .1120], [.3330, .3270])
DECOTE = curva([0, .008, .017, .0275, .0415, .0520, .0620], [.4430, .4480, .4545, .4650, .4840, .5040, .5300])                # V do colete, por |x|
ABERTURA = curva([0, .009, .0170, .0230, .0600], [.4820, .5000, .5190, .5350, .6000])                                        # V da camisa
VIES = dict(alto=.0085, salta=.0032)
FRESTA = dict(x=(.0022, .0078, .0100), salta=.0022, funda=.0030)       # borda dobrada de cada lado do meio
# ---------- mangas ----------
MANGA = np.array([  # vista de frente: x e z do lado de cima, x e z do lado de baixo; y do meio e meia fundura
    (.0600, .5080, .0640, .4360, .0130, .0360), (.0790, .5120, .0820, .4220, .0130, .0400), (.0930, .5085, .0930, .4150, .0132, .0415), (.1090, .5010, .1010, .4100, .0138, .0415),
    (.1270, .4850, .1085, .4050, .0145, .0410), (.1460, .4660, .1170, .3975, .0152, .0405), (.1640, .4480, .1270, .3880, .0160, .0400), (.1720, .4380, .1360, .3790, .0165, .0385)])
DOBRA = dict(ini=(.1478, .0168, .4185), fim=(.1752, .0170, .3893), raio=(.0400, .0345), fundo=(.0435, .0405))    # centro das duas bocas; meia altura e meia fundura em cada uma
# ---------- gola: linha da dobra e linha da beira, da ponta da frente (E) ao meio das costas ----------
GOLA_DOBRA = [(.0160, -.0635, .5190), (.0330, -.0475, .5400), (.0425, -.0130, .5510), (.0375, .0190, .5580), (.0200, .0335, .5610), (0, .0370, .5615)]
GOLA_BEIRA = [(.0450, -.0740, .4800), (.0590, -.0500, .5060), (.0665, -.0100, .5235), (.0590, .0310, .5225), (.0320, .0510, .5200), (0, .0550, .5190)]
# ---------- cordão ----------
ILHOS_X, ILHOS_Z = .0205, (.4270, .4000, .3730, .3460)


def corpo(a, u, sai=0.):
    """Parede do colete: coluna a, linha u da tabela, sai para fora."""
    a, u = np.broadcast_arrays(np.asarray(a, float), np.asarray(u, float))
    zl, zf, zt, W, F, B = np.moveaxis(_tab(u), -1, 0)
    e = 2 / (2.25 + .55 * suave(4.5, 7.5, u))              # ombro mais quadrado
    c, s = np.cos(a), np.sin(a)
    x = (W + sai) * np.sign(c) * np.abs(c) ** e
    y = (F + B) / 2 + ((B - F) / 2 + sai) * np.sign(s) * np.abs(s) ** e
    z = zl + (np.where(s < 0, zf, zt) - zl) * s * s
    return np.stack([x, y, z], -1)


def ate(a, regra, lo=0., hi=None):
    """Linha u em que cada coluna cruza a borda z = regra(|x|); hi se não cruza."""
    hi = len(M.COLETE) - 1. if hi is None else hi
    u = np.linspace(lo, hi, 400)
    P = corpo(a[:, None], u[None])
    d = P[..., 2] - regra(np.abs(P[..., 0]))
    r = np.full(len(a), hi)
    for i in range(len(a)):
        k = np.flatnonzero((d[i, :-1] < 0) & (d[i, 1:] >= 0))
        if len(k):
            r[i] = np.interp(0, d[i, k[0]:k[0] + 2], u[k[0]:k[0] + 2])
    return r


def coluna(x, u=3.):
    """Ângulo da coluna que passa por x na frente, na linha u."""
    t = np.linspace(-np.pi / 2, 0, 600)
    return np.interp(x, corpo(t, np.full(600, u))[:, 0], t)


def grade(nome, A, marca, cortes=(), **k):
    """loft com a marca (dois números por ponto) no lugar do st. cortes: linhas onde a UV abre."""
    A, marca = np.asarray(A, float), np.asarray(marca, float)
    m, n = A.shape[:2]
    p = loft(nome, A, **k)
    p.st = np.vstack([marca.reshape(-1, 2), np.zeros((len(p.V) - m * n, 2))])[p.L]
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in cortes for j in range(n)}
    return p


def colete():
    x0, x1, x2 = FRESTA['x']
    meia = np.r_[-np.pi / 2, coluna(np.array([x0, x1, x2, .020, .030, .043, .057, .070, .083])), np.radians([-28, -12, 6, 24, 42, 60, 76, 90])]
    a = np.r_[meia, np.pi - meia[-2:0:-1]]
    n = len(a)
    frente = np.sin(a) < 0
    x = np.abs(corpo(a, 1.)[:, 0])
    zb = np.where(frente, BARRA(x), BARRA_TRAS(x))
    ub = np.interp(zb, [.2900, .3280, .3450, .3700, .4000], [-1.15, 0, 1, 2, 3])
    fim = len(M.COLETE) - 1.
    ut = mistura(ate(a, DECOTE), fim, suave(-.62, -.10, np.sin(a)))
    k = np.r_[np.arange(len(meia)), np.arange(len(meia) - 2, 0, -1)]            # coluna contada a partir do meio da frente
    meio = np.select([k == 0, k <= 2], [-FRESTA['funda'], FRESTA['salta']], 0.)
    do_centro = np.minimum(np.abs(a - a[0]), 2 * np.pi - np.abs(a - a[0]))
    h, e = VIES['alto'], VIES['salta']
    du = lambda d: d / .0290             # comprimento em linhas da tabela
    q = lambda t: ub + (ut - ub) * t
    linhas = [  # linha, quanto sai, quanto a borda do meio aparece, marca (0 a 1 viés de baixo, 1 a 2 corpo, 2 a 3 viés de cima)
        (ub + du(.012), -.0085, 0, -.2), (ub - du(.0004), -.0030, .4, 0), (ub + du(h * .2), e * .8, .3, .2), (ub + du(h * .72), e, .3, .72), (ub + du(h), 0, 1, 1.),
        (q(.16), 0, 1, 1.15), (q(.29), 0, 1, 1.3), (q(.42), 0, 1, 1.45), (q(.55), 0, 1, 1.6), (q(.67), 0, 1, 1.7), (q(.78), 0, 1, 1.8), (q(.88), 0, 1, 1.9),
        (ut - du(h), 0, 1, 2.), (ut - du(h * .72), e, .3, 2.28), (ut - du(h * .2), e * .8, .3, 2.8), (ut + du(.0004), -.0030, .4, 3.), (ut - du(.007), -.0085, 0, 3.2)]
    A, marca = [], []
    for u, sai, no_meio, v in linhas:
        A.append(corpo_abaixo(a, u, sai + meio * no_meio))
        marca.append(np.stack([do_centro, np.full(n, v)], 1))
    A = np.array(A)
    return grade('colete', A, marca, corte=len(meia) - 1, cortes=(1, len(linhas) - 2), tinta=tinta_colete, dens=1.15, cor=M.COR['couro'])


def corpo_abaixo(a, u, sai):
    """corpo(), com a tabela continuada para baixo da barra."""
    P = corpo(a, np.maximum(u, 0), sai)
    falta = np.minimum(np.broadcast_to(u, a.shape), 0)
    P[:, 2] += falta * .0330
    P[:, 1] -= falta * .0070 * np.maximum(-np.sin(a), 0)             # a ponta da frente cai um pouco para dentro
    return P


def camisa():
    """Frente da camisa, que aparece no decote, e o colo por baixo dela."""
    meia = np.r_[-np.pi / 2, coluna(np.array([.0045, .010, .018, .028, .040, .054, .070]), 6.), np.radians([-20, 10, 50, 90])]
    a = np.r_[meia, np.pi - meia[-2:0:-1]]
    fim = len(M.COLETE) - 1.
    ut = mistura(ate(a, ABERTURA), fim, suave(-.75, -.45, np.sin(a)))
    ub = np.full(len(a), 3.4)
    A = [corpo(a, ub + (ut - ub) * t, sai) for t, sai in ((0, -.0060), (.22, -.0055), (.42, -.0050), (.60, -.0048), (.75, -.0046), (.88, -.0044), (.965, -.0042), (1., -.0055), (.97, -.0095))]
    r = [grade('camisa', A, np.stack([np.tile(np.minimum(np.abs(a - a[0]), 2 * np.pi - np.abs(a - a[0])), (9, 1)), np.repeat(np.linspace(0, 1, 9)[:, None], len(a), 1)], 2), corte=len(meia) - 1, tinta=tinta_camisa, cor=M.COR['camisa'])]
    b = np.linspace(0, 2 * np.pi, 20, endpoint=False) + np.pi / 2
    A = [corpo(b, u, -.0098) for u in (5., 6., 7., 8., 9.)]
    (cx, cy), (rx, ry) = M.PESCOCO['c'], M.PESCOCO['raio']
    # Do colo ao pescoço é uma peça só, que some dentro da cabeça.
    for z, dy, k in ((.5210, .0010, 1.05), (.5310, 0, 1.0), (.5450, -.0030, .98), (.5700, -.0070, 1.), (.6050, -.0100, 1.)):
        A.append(np.stack([cx + rx * k * np.cos(b), cy + dy + ry * k * np.sin(b), np.full(20, z)], 1))
    r.append(loft('colo', A, tinta=tinta_colo, cor=M.COR['pele']))
    return r


def manga():
    n = 20
    cima, baixo = (np.stack([MANGA[:, i], MANGA[:, 4], MANGA[:, i + 1]], 1) for i in (0, 2))
    meio, meia, fundura = (cima + baixo) / 2, (cima - baixo) / 2, MANGA[:, 5:6]
    a = np.arange(n) * 2 * np.pi / n
    e = 2 / 2.15
    c, s = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e
    A = meio[:, None] + meia[:, None] * c[None, :, None] - np.array((0, 1, 0)) * (s[None] * fundura)[..., None]
    return loft('manga_E', A, corte=n // 2, tinta=tinta_manga, cor=M.COR['camisa'])


def eixo_dobra():
    ini, fim = np.array(DOBRA['ini']), np.array(DOBRA['fim'])
    T = normaliza(fim - ini)
    N = normaliza(np.array((0, -1, 0)) + T * T[1])
    return ini, T, np.linalg.norm(fim - ini), np.cross(N, T), N          # B aponta para cima e para fora


def dobra():
    """A barra virada: um rolo grosso, com o avesso escuro em volta do braço."""
    ini, T, comp, B, N = eixo_dobra()
    B = B if B[2] > 0 else -B
    n = 20
    a = np.arange(n) * 2 * np.pi / n
    perfil = [  # distância da boca de cima, quanto sai, marca
        (.0060, -.0085, 0), (-.0004, -.0020, .02), (.0002, .0026, .08), (.0065, .0048, .2), (.0200, .0040, .5), (.0350, .0034, .82), (.0402, .0014, .95), (.0410, -.0022, 1.), (.0380, -.0062, 1.15), (.0180, -.0095, 1.6)]
    A, marca = [], []
    for d, sai, m in perfil:
        t = np.clip(d / comp, 0, 1)
        rb, rn = (DOBRA[k][0] + (DOBRA[k][1] - DOBRA[k][0]) * t for k in ('raio', 'fundo'))
        # O pano enrolado não é um cano: ondula de leve.
        onda = .0014 * np.sin(3 * a + .6) * np.sin(np.pi * np.clip(m, 0, 1))
        A.append(ini + T * d + B * ((rb + sai + onda) * np.cos(a))[:, None] + N * ((rn + sai + onda) * np.sin(a))[:, None])
        marca.append(np.stack([a, np.full(n, m)], 1))
    p = grade('dobra_E', A, marca, cortes=(1, 7), corte=n // 2, tinta=tinta_dobra, cor=M.COR['camisa'])
    return p if p.volume() > 0 else p.virar()


def cava(vest, mg):
    """Debrum do colete em volta da manga, na linha onde uma peça fura a outra."""
    b = vest.bvh()
    n = 20
    A = mg.V[:len(MANGA) * n].reshape(len(MANGA), n, 3)
    pts, nor = [], []
    for j in range(n):
        q = trilha(A[:, j], 60)
        achou = None
        for i in range(59):
            d = q[i + 1] - q[i]
            h = b.ray_cast(Vector(q[i]), Vector(normaliza(d)), float(np.linalg.norm(d)))
            if h[0] is not None:
                achou = h
        pts.append(np.array(achou[0]))
        nor.append(np.array(achou[1]))
    pts, nor = np.array(pts), normaliza(np.array(nor))
    for _ in range(3):
        pts = (np.roll(pts, 1, 0) + 2 * pts + np.roll(pts, -1, 0)) / 4
        nor = normaliza((np.roll(nor, 1, 0) + 2 * nor + np.roll(nor, -1, 0)) / 4)
    T = normaliza(np.roll(pts, -1, 0) - np.roll(pts, 1, 0))
    L = np.cross(T, nor)
    s = np.arange(6) * np.pi / 3 + np.pi / 6
    V = pts[:, None] + L[:, None] * (.0062 * np.cos(s))[None, :, None] + nor[:, None] * (.0050 * np.sin(s))[None, :, None]
    F = [(i * 6 + j, i * 6 + (j + 1) % 6, (i + 1) % n * 6 + (j + 1) % 6, (i + 1) % n * 6 + j) for i in range(n) for j in range(6)]
    cost = [(i * 6 + 4, (i + 1) % n * 6 + 4) for i in range(n)] + [(k * 6 + j, k * 6 + (j + 1) % 6) for k in (0, 10) for j in range(6)]
    return Peca('cava_E', V.reshape(-1, 3), F, None, cost, tinta=tinta_debrum, cor=M.COR['couro']).para_fora()


def gola(apoio):
    """Tira dobrada em volta do pescoço: por fora cai sobre o colete e termina em ponta; por dentro fica em pé."""
    k = 21
    volta = lambda pts: trilha(np.vstack([pts, (np.array(pts) * (-1, 1, 1))[-2::-1]]), k)
    D, Q = volta(GOLA_DOBRA), volta(GOLA_BEIRA)
    pesc = np.array((0, -.010, 0))
    dentro = normaliza((pesc - D) * (1, 1, 0))
    ao_longo = normaliza(np.gradient(D, axis=0))
    fora = normaliza(np.cross(Q - D, ao_longo))
    fora *= np.sign((fora * (D - pesc)).sum(1))[:, None]
    # Quanto a aba precisa levantar para pousar no colete sem furar, alisado ao longo da gola.
    s_aba = np.array((.34, .68, 1.))
    P = D[:, None] + (Q - D)[:, None] * s_aba[None, :, None] + fora[:, None] * (.0052 * np.sin(np.pi * s_aba) ** .8)[None, :, None]
    falta = np.linalg.norm(empurra(P.reshape(-1, 3), apoio, .0058) - P.reshape(-1, 3), axis=1).reshape(k, 3)
    for _ in range(4):
        e = np.pad(falta, ((1, 1), (0, 0)), mode='edge')
        falta = np.maximum(falta, (e[:-2] + e[1:-1] + e[2:]) / 3) if _ < 2 else (e[:-2] + 2 * e[1:-1] + e[2:]) / 4
    P = P + fora[:, None] * falta[..., None]
    g = .0040
    pe = np.array((0, 0, 1.)) * (.0060 + .0180 * suave(0, .22, np.minimum(np.linspace(0, 1, k), np.linspace(1, 0, k))))[:, None]      # nas pontas a parte de dentro acaba junto da dobra
    A = np.stack([P[:, 2], P[:, 1], P[:, 0], D + fora * .0014, D + dentro * .0036 - (0, 0, .0010), D + dentro * .0052 - pe, D + dentro * .0008 - pe * .84, P[:, 0] - fora * g, P[:, 1] - fora * g, P[:, 2] - fora * g * .8], 1)
    m = np.zeros((k, 10, 2))
    m[..., 0] = np.linspace(0, 1, k)[:, None]
    m[..., 1] = np.array([1, .68, .34, 0, -.1, -.6, -.6, -.3, -.3, -.1])
    p = grade('gola', A, m, tampas=(True, True), corte=6, tinta=tinta_gola, dens=1.1, cor=M.COR['camisa'])
    p.costura |= {(i * 10 + 3, (i + 1) * 10 + 3) for i in range(k - 1)} | {(i * 10, (i + 1) * 10) for i in range(k - 1)}
    return p


def ilhos_e_cordao(vest):
    b = vest.bvh()

    def na_frente(x, z):
        h = b.ray_cast(Vector((x, -.3, z)), Vector((0, 1, 0)))
        return np.array(h[0]), np.array(h[1])
    r, P = [], {}
    a = np.linspace(0, 2 * np.pi, 9, endpoint=False)
    for s in (1, -1):
        for i, z in enumerate(ILHOS_Z):
            p = np.mean([na_frente(s * ILHOS_X + dx, z + dz)[0] for dx, dz in ((0, 0), (.006, 0), (-.006, 0), (0, .006), (0, -.006))], 0)
            nn = normaliza(np.mean([na_frente(s * ILHOS_X + dx, z + dz)[1] for dx, dz in ((0, 0), (.006, 0), (-.006, 0), (0, .006), (0, -.006))], 0))
            u = normaliza(np.array((1, 0, 0)) - nn * nn[0])
            v = np.cross(nn, u)
            roda = u * np.cos(a)[:, None] + v * np.sin(a)[:, None]
            A = [p + roda * q + nn * h for q, h in ((.0082, -.0025), (.0078, .0022), (.0052, .0026), (.0040, -.0006))]
            o = loft('ilho', A, (False, True), tinta=tinta_ilho, dens=1.3, cor=M.COR['ilho'])
            r.append(o if o.volume() > 0 else o.virar())
            P[s, i] = p, nn
    cordas = []
    for i, j in ((0, 1), (2, 3)):
        for s, alto in ((1, .0072), (-1, .0030)):
            (p, n0), (q, n1) = P[s, i], P[-s, j]
            c = na_frente(0.0, (ILHOS_Z[i] + ILHOS_Z[j]) / 2)[0] + (0, 0, 0)
            c[1] = min(c[1], (p[1] + q[1]) / 2)
            meio = (n0 + n1) / 2
            pts = [p - n0 * .003, p + n0 * .0030 + (q - p) * .07, c + (p - q) * .24 + meio * (alto * .75 + .001), c + meio * alto, c + (q - p) * .24 + meio * (alto * .75 + .001), q + n1 * .0030 + (p - q) * .07, q - n1 * .003]
            cordas.append(mecha('cordao', pts, .0048, .0036, (0, -1, 0), n=9, volta=6, forma=2.2, ponta=(False, False), tinta=tinta_cordao, dens=1.2, cor=M.COR['cordao']))
    return [junta('ilhos', r), junta('cordao', cordas)]


# ---------- pintura ----------
def faixa_macia(d, meia, px=0.):
    return suave(max(meia, 2.4 * px), 0, np.abs(d))


def pano(c):
    return pintura_base(c, M.COR['camisa'], M.COR['camisa_clara'], M.COR['camisa_escura'], luz=.45, sombra=.75)


def tinta_camisa(c):
    r = pano(c)
    lado = c.s * .078
    r = mistura(r, hexa(M.COR['camisa_escura']), .75 * faixa_macia(lado, .0016, c.px) + .25 * suave(.0100, .0092, lado) * suave(.0070, .0092, lado))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0010 * faixa_macia(lado, .0016, c.px))


def tinta_colo(c):
    r = pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], sombra=.5, mancha=.012)
    return dict(cor=mistura(r, hexa('#CE8D74'), .80 * suave(.510, .530, c.z)), rug=M.RUG['pele'])


def tinta_manga(c):
    r = pano(c)
    return dict(cor=r, rug=M.RUG['pano'])


def tinta_dobra(c):
    r = pintura_base(c, hexa(M.COR['camisa']) * 1.05, M.COR['camisa_clara'], M.COR['camisa_escura'], luz=.5, sombra=.7)
    r = mistura(r, hexa(M.COR['camisa_escura']), .45 * faixa_macia(c.t - .84, .05) + .85 * suave(1., 1.3, c.t))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0008 * faixa_macia(c.t - .84, .05))


def tinta_gola(c):
    r = pintura_base(c, hexa(M.COR['camisa']) * 1.04, M.COR['camisa_clara'], M.COR['camisa_escura'], luz=.5, sombra=.7)
    beira = np.minimum(1 - c.t, np.minimum(c.s, 1 - c.s) * 6)
    r = mistura(r, hexa(M.COR['camisa_escura']), .40 * faixa_macia(beira - .13, .045) * (c.t > 0) + .45 * suave(-.12, -.3, c.t))
    return dict(cor=r, rug=M.RUG['pano'])


def couro(c, sulco, claro, vies=0.):
    """Couro liso: base, realce onde o volume salta, fundo escuro nos sulcos e viés mais claro. Tudo de 0 a 1."""
    r = pintura_base(c, M.COR['couro'], M.COR['couro_claro'], M.COR['couro_escuro'], luz=.45, sombra=.75, mancha=.03, freq=22)
    r = mistura(r, hexa(M.COR['couro_claro']), .55 * np.clip(claro, 0, 1))
    r = mistura(r, hexa('#7C4E3A') * (.75 + .25 * c.ao)[:, None], .85 * np.clip(vies, 0, 1))
    r = mistura(r, hexa(M.COR['couro_escuro']) * .85, .85 * np.clip(sulco, 0, 1))
    return dict(cor=r, rug=M.RUG['couro'] - .06 * np.clip(claro, 0, 1) + .12 * np.clip(sulco, 0, 1), alt=-.0010 * np.clip(sulco, 0, 1))


def tinta_colete(c):
    lado, v = c.s * .098, c.t
    corpo_ = suave(.97, 1.03, v) * suave(2.03, 1.97, v)
    meio, no_meio = faixa_macia(lado, .0020, c.px), FRESTA['x'][2] * .98
    beiras = suave(1.09, 1., v) * suave(.95, 1., v) + suave(1.91, 2., v) * suave(2.05, 2., v)
    vies = np.maximum.reduce([suave(1., .93, v), suave(2., 2.07, v), corpo_ * suave(no_meio, no_meio - .0014, lado)])
    peito = np.exp(-((np.abs(c.x) - .052) / .026) ** 2 - ((c.z - .455) / .040) ** 2) * (c.y < 0)
    barriga = np.exp(-((np.abs(c.x) - .055) / .030) ** 2 - ((c.z - .360) / .025) ** 2) * (c.y < 0)
    costas = np.exp(-(c.x / .055) ** 2 - ((c.z - .440) / .050) ** 2) * (c.y > 0)
    return couro(c, np.maximum.reduce([meio, .7 * corpo_ * faixa_macia(lado - no_meio, .0016, c.px), .7 * beiras]), .5 * peito + .5 * barriga + .5 * costas, vies)


def tinta_debrum(c):
    return couro(c, 0 * c.x, 0 * c.x, 0 * c.x + .8)


def tinta_ilho(c):
    # A volta da peça vai de 0 na beira a 1 no fundo.
    fundo = suave(.62, .74, c.t)
    r = pintura_base(c, M.COR['ilho'], '#B08E70', '#5A3E2B', luz=.4, sombra=.5)
    return dict(cor=mistura(r, hexa('#2C1811'), .9 * fundo), rug=.45)


def tinta_cordao(c):
    r = pintura_base(c, M.COR['cordao'], '#C7AA84', M.COR['cordao_escuro'], luz=.4, sombra=.8)
    return dict(cor=mistura(r, hexa(M.COR['cordao_escuro']), .25 * suave(.2, 1, np.abs(np.sin(c.s * 2 * np.pi + c.t * 34)))), rug=.7)


def construir():
    v, mg, cm = colete(), manga(), camisa()
    db = dobra()
    apoio = junta('apoio', [v, cm[0]]).bvh()
    cv = cava(v, mg)
    r = [*cm, v, gola(apoio), *ilhos_e_cordao(v)]
    for p in (mg, db, cv):
        r += [p, p.espelho()]
    return r
