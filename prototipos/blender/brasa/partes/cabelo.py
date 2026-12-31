"""Cabelo cacheado: uma massa fofa só, de orelha a orelha por trás, coberta de gomos redondos fundidos nela; a linha do cabelo na testa e três cachos soltos.

Para outro cabelo cacheado: troque CABELO, em medidas.py (o contorno da massa), e as constantes dos gomos.
"""
from atelie import *
import medidas as M
from partes import rosto as R
from partes import bandana as B

EXPO = 2.2
# Gomos, por lado: quantos, raio do maior ao menor, quanto o centro fica para dentro da massa (em raios) e onde podem nascer (graus: 0 é o lado, 90 as costas; altura).
GOMOS, GOMO_RAIO, GOMO_FUNDO = 36, (.0350, .0195), .20
GOMO_ANGULO, GOMO_ALTURA, SEMENTE = (-62, 90), (.634, .822), 7
# Pontinhas viradas, lado E: por onde passa cada uma (x, y, z) e o raio na raiz e na ponta.
PONTINHAS = [
    [(.200, .125, .800), (.219, .125, .806), (.223, .126, .818), (.215, .127, .827)],
    [(.205, .130, .712), (.228, .131, .699), (.241, .132, .703), (.245, .133, .716)],
    [(.155, .120, .655), (.174, .121, .640), (.186, .122, .640), (.191, .123, .650)],
    [(.095, .215, .795), (.099, .238, .797), (.100, .250, .805), (.100, .249, .816)],
    [(.120, .215, .705), (.126, .238, .693), (.129, .251, .696), (.130, .256, .708)],
    [(.095, .175, .650), (.099, .192, .636), (.102, .205, .636), (.103, .211, .646)]]
PONTINHA_RAIO = (.0160, .0055)
PONTINHA_DEITA = .018          # quanto a ponta se deita de lado, para não parecer espinho vista de topo
SOB_ORELHA = [((.121, .052, .684), .0185), ((.113, .046, .662), .0170), ((.140, .064, .664), .0190)]          # tampam o vão atrás da mandíbula
SOB_NUCA = [((.026, .096, .636), .0200), ((.068, .088, .638), .0205), ((.050, .138, .641), .0225), ((.100, .125, .645), .0215), ((.012, .160, .645), .0210)]          # e o fundo da massa, junto da gola
ORELHA_VAO = (.152, .036, .7290), (.036, .046, .056)         # espaço que o cabelo deixa para a orelha
EMENDA, PASSO, TRIS = .0065, .0042, 4900          # maciez dos sulcos, malha do volume e triângulos no fim
SOB_PANO = .0085               # quanto ele fica por dentro da bandana

# ---------- linha do cabelo e cachos da testa ----------
# Beira do cabelo na pele e onde ele some sob a bandana, por ângulo a partir da frente (graus) e altura.
LINHA = [(0, .8970), (8, .9000), (17, .8990), (25, .9000), (33, .8930), (42, .8850), (52, .8700), (61, .8520), (68, .8330), (73, .8160), (77, .7980), (81.5, .7780), (86, .7560), (89, .7390)]
SOB_BANDANA = [(0, .934), (9, .934), (18, .932), (27, .927), (37, .918), (48, .905), (59, .888), (69, .868), (78, .848), (85, .828), (91, .808), (96, .790), (98, .770), (91.5, .7400)]
GROSSO = .0068
# De frente: x, z, quanto o centro fica acima da pele, meia largura.
CACHOS_TESTA = [
    [(.013, .891, .003, .0030), (.007, .899, .008, .0075), (-.002, .9075, .016, .0118), (-.017, .9145, .0225, .0150), (-.034, .908, .026, .0170), (-.0455, .886, .026, .0170), (-.039, .862, .021, .0145), (-.0235, .846, .019, .0125), (-.0225, .829, .017, .0098), (-.0355, .8215, .014, .0068), (-.0480, .8285, .011, .0016)],
    [(-.080, .890, .002, .0024), (-.090, .8895, .007, .0068), (-.103, .8815, .011, .0108), (-.1115, .864, .013, .0112), (-.1075, .8465, .011, .0084), (-.0945, .8370, .008, .0014)],
    [(.077, .892, .002, .0024), (.088, .8915, .007, .0068), (.102, .8840, .011, .0108), (.1100, .8660, .013, .0108), (.1040, .8470, .011, .0088), (.0985, .8335, .010, .0072), (.1075, .8245, .009, .0052), (.1190, .8300, .007, .0012)]]

_tab = curva(M.CABELO[:, 0], M.CABELO[:, 1:])


def massa(a, z, sai=0.):
    """Ponto e normal da massa. a em graus: 0 é o lado E, 90 as costas."""
    a, z = np.broadcast_arrays(np.radians(np.asarray(a, float)), np.asarray(z, float))

    def p(a, z):
        w, y0, y1 = np.moveaxis(_tab(z), -1, 0)
        e = 2 / EXPO
        c, s = np.cos(a), np.sin(a)
        return np.stack([w * np.sign(c) * np.abs(c) ** e, (y0 + y1) / 2 + (y1 - y0) / 2 * np.sign(s) * np.abs(s) ** e, z], -1)
    n = normaliza(np.cross(p(a + .03, z) - p(a - .03, z), p(a, z + .004) - p(a, z - .004)))
    return p(a, z) + n * np.asarray(sai, float)[..., None], n


def tubo(nome, C, raio, cima, chato=1., lados=8):
    """Cacho ao longo de C, com um raio por ponto, e as pontas fechadas. cima: uma direção, ou uma por ponto."""
    T, B, N = quadros(C, cima)
    a = np.linspace(0, 2 * np.pi, lados, endpoint=False) - np.pi / 2
    A = C[:, None] + B[:, None] * (np.cos(a)[None] * raio[:, None])[..., None] + N[:, None] * (np.sin(a)[None] * raio[:, None] * chato)[..., None]
    return loft(nome, A, (True, True), corte=0)


def _gomos():
    """Centro, raio e normal de cada gomo, dos dois lados. Os grandes escolhem lugar primeiro; cada um fica o mais longe possível dos outros."""
    r = []
    raios = np.linspace(1, 0, GOMOS) ** 1.25 * (GOMO_RAIO[0] - GOMO_RAIO[1]) + GOMO_RAIO[1]
    for lado in (1, -1):
        sorte = np.random.default_rng(SEMENTE + (lado < 0))
        postos = SOB_ORELHA + SOB_NUCA
        C, Q = [np.array(c) for c, _ in postos], [q for _, q in postos]
        N = [normaliza(np.array((1., -.3, -.3)))] * len(SOB_ORELHA) + [np.array((0, .3, -.954))] * len(SOB_NUCA)
        for raio in raios:
            a, z = sorte.uniform(*GOMO_ANGULO, 500), sorte.uniform(*GOMO_ALTURA, 500)
            P, n = massa(a, z, -raio * GOMO_FUNDO)
            P[:, 1] -= _reentra(P[:, 0])
            livre = (np.linalg.norm(P[:, None] - np.array(C), axis=2) - np.array(Q) * .80).min(1)
            # O espelho conta também, para os dois lados se encontrarem bem no meio.
            livre = np.minimum(livre, np.abs(P[:, 0]) + raio * .25)
            k = int(np.argmax(livre))
            C.append(P[k]), Q.append(raio), N.append(n[k])
        r += [(c * (lado, 1, 1), q, n * (lado, 1, 1)) for c, q, n in zip(C, Q, N)]
    return [np.array(x) for x in zip(*r)]


def _reentra(x):
    """No meio das costas a massa afunda um pouco: é o lugar do nó, e separa os dois volumes."""
    return .016 * np.exp(-(x / .055) ** 2)


def _miolo(P):
    w, y0, y1 = np.moveaxis(_tab(P[:, 2]), -1, 0)
    y1 = y1 - _reentra(P[:, 0])
    r = ((np.abs(P[:, 0]) / w) ** EXPO + (np.abs(P[:, 1] - (y0 + y1) / 2) / ((y1 - y0) / 2)) ** EXPO) ** (1 / EXPO)
    return smax((r - 1) * np.minimum(w, (y1 - y0) / 2) * .9, np.maximum(M.CABELO[0, 0] - P[:, 2], P[:, 2] - M.CABELO[-1, 0]), .010)


def _sob_o_pano():
    """Função que diz quanto um ponto passa do lado de dentro da bandana. Abaixo da barra não há limite."""
    p = B.pano()
    n, m = 2 * len(B.ANGULOS) - 2, len(B.LINHAS)
    V = p.V[:n * m]
    F = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(m - 1) for j in range(n)]
    f = np.array(F)
    c = V[f].mean(1)
    nor = np.cross(V[f[:, 1]] - V[f[:, 0]], V[f[:, 2]] - V[f[:, 0]])
    if (nor * (c - (0, .04, .78))).sum() < 0:
        F = [q[::-1] for q in F]
    arvore, barra = BVHTree.FromPolygons([tuple(v) for v in V], F), V[-n:]
    g = np.arctan2(barra[:, 0], barra[:, 1] - .04)
    o = np.argsort(g)

    def passa(P):
        z = np.interp(np.arctan2(P[:, 0], P[:, 1] - .04), g[o], barra[o, 2], period=2 * np.pi)
        r = np.full(len(P), -1.)
        for i in np.flatnonzero((P[:, 2] > z - .014) & (P[:, 1] > .0)):
            co, no, _, d = arvore.find_nearest(Vector(P[i]))
            r[i] = d if (Vector(P[i]) - co).dot(no) > 0 else -d
        return r + SOB_PANO - .06 * suave(z + .002, z - .014, P[:, 2]), P[:, 2] - z
    return passa


def massa_de_gomos():
    C, Q, _ = GOMOS_FEITOS
    passa = _sob_o_pano()

    def forma(P):
        d = _miolo(P)
        for c, q in zip(C, Q):
            k = np.flatnonzero((np.abs(P - c) < q + .030).all(1))
            d[k] = smin(d[k], np.linalg.norm(P[k] - c, axis=1) - q, EMENDA)
        for lado in (1, -1):
            for i, pts in enumerate(PONTINHAS):
                q = trilha(np.array(pts) + (0, 0, .004 * np.cos(i * 2.) * (lado < 0)), 8)
                q = q + np.array([(0, 1., 0), (-1., 0, 0)][i > 2]) * (np.linspace(0, 1, 8) ** 1.5 * PONTINHA_DEITA * (1 if i % 2 else -1))[:, None]
                q = q * (lado, 1, 1)
                raio = np.linspace(*PONTINHA_RAIO, 8)
                k = np.flatnonzero(((P > q.min(0) - .045) & (P < q.max(0) + .045)).all(1))
                e = np.min([capsula(P[k], u, v, ra, rb) for u, v, ra, rb in zip(q, q[1:], raio, raio[1:])], 0)
                d[k] = smin(d[k], e, .006)
            d = smax(d, -elipsoide(P, np.array(ORELHA_VAO[0]) * (lado, 1, 1), ORELHA_VAO[1]), .006)
        k = np.flatnonzero(d < .012)
        d[k] = smax(d[k], passa(P[k])[0], .003)
        return d
    p = volume('cabelo_massa', forma, (-.275, .0, .590), (.275, .290, .862), PASSO, alisa=2, tinta=tinta_massa, dens=.95, cor=M.COR['cabelo'])
    # O que fica fundo sob o pano ou dentro da cabeça sai antes da redução.
    acima = passa(p.V)[1]
    w, y0, y1 = np.moveaxis(curva(M.CRANIO[:, 0], M.CRANIO[:, 1:])(p.V[:, 2]), -1, 0)
    na_cabeca = (np.abs(p.V[:, 0]) / w) ** 2.15 + (np.abs(p.V[:, 1] - (y0 + y1) / 2) / ((y1 - y0) / 2)) ** 2.15 < .80
    some = (acima > .030) | (na_cabeca & (p.V[:, 2] > .665))
    p = Peca(p.nome, p.V, [f for f in p.F if not some[list(f)].all()], None, (), p.tinta, p.dens, p.objeto, p.cor).sem_soltos()
    p = reduzir(p, TRIS)
    # A UV corta nos sulcos: cada face é do gomo mais perto.
    c = np.array([p.V[list(f)].mean(0) for f in p.F])
    dono = (np.linalg.norm(c[:, None] - C, axis=2) - Q).argmin(1)
    viz = {}
    for i, f in enumerate(p.F):
        for a, b in zip(f, f[1:] + f[:1]):
            viz.setdefault((min(a, b), max(a, b)), []).append(i)
    p.costura = {e for e, fs in viz.items() if len(fs) == 2 and dono[fs[0]] != dono[fs[1]]}
    return p


def linha():
    """O cabelo puxado para trás que aparece entre a pele e a bandana, com a costeleta na frente da orelha."""
    f = trilha(np.array(LINHA) * (.01, 1), 20) / (.01, 1)
    b = trilha(np.array(SOB_BANDANA) * (.01, 1), 20) / (.01, 1)
    f, b = (np.vstack([q[:0:-1] * (-1, 1), q]) for q in (f, b))
    u = np.array([0, 0, .10, .32, .65, 1.])
    alto = np.array([-.004, .0010, .0052, .0068, .0066, .0050]) / .0068 * GROSSO
    A, st = [], []
    # Leves ondas na beira, para não parecer capacete.
    onda = .0024 * np.sin(np.arange(len(f)) * 1.05) * suave(0, 3, np.minimum(np.arange(len(f)), np.arange(len(f))[::-1]))
    for (fa, fz), (ba, bz), o in zip(f, b, onda):
        a, z = np.radians(fa + (ba - fa) * u), fz + o * (1 - u) + (bz - fz) * u
        P = R.pele(a, z)
        A.append(P + R._normal(R.pele, a, z) * alto[:, None])
        st.append(np.stack([u, np.full(len(u), fa / 90)], 1))
    p = loft('cabelo_linha', np.array(A), fecha=False, tinta=tinta_linha, cor=M.COR['cabelo'])
    p.st = np.vstack(st)[p.L]
    c = p.V[list(p.F[len(p.F) // 2 + 2])]
    return p.virar() if np.cross(c[1] - c[0], c[2] - c[0])[1] > 0 else p


def testa():
    ps = []
    for i, pts in enumerate(CACHOS_TESTA):
        pts = np.array(pts)
        n = 24 if i == 0 else 15
        q = trilha(pts, n)
        P, N = R.na_pele(q[:, 0], q[:, 1])
        N = normaliza(N * (.6, 1, .6))
        C = P + N * q[:, 2:3]
        ps.append(tubo(f'testa{i}', C, q[:, 3], N, .86))
    return junta('cabelo_testa', ps, tinta=tinta_cacho, dens=1.1, cor=M.COR['cabelo'])


# ---------- pintura ----------
def base(c, luz=.30, sombra=.70):
    return pintura_base(c, M.COR['cabelo'], M.COR['cabelo_claro'], M.COR['cabelo_escuro'], luz=luz, sombra=sombra, mancha=.015)


def tinta_cacho(c):
    # s é a volta do tubo: 0,5 é o lado de fora, 0 o de dentro.
    crista = np.exp(-((c.s - .5) / .15) ** 2)
    r = base(c, .35, .80)
    r = mistura(r, hexa(M.COR['cabelo_claro']), .45 * crista * suave(.02, .25, c.t))
    risco = sum(np.exp(-((c.s - x) / .018) ** 2) for x in (.36, .60)) * suave(.05, .25, c.t) * suave(.95, .7, c.t)
    r = mistura(r, hexa(M.COR['cabelo_escuro']), .35 * risco)
    return dict(cor=r, rug=M.RUG['cabelo'], metal=M.CABELO_METAL, alt=-.0007 * risco)


def tinta_massa(c):
    """Claro no alto de cada gomo, escuro nos sulcos, e uma vírgula macia que faz o gomo ler como cacho."""
    C, Q, N = GOMOS_FEITOS
    d = np.stack([np.linalg.norm(c.P - o, axis=1) - q for o, q in zip(C, Q)], 1)
    k = d.argmin(1)
    perto = np.partition(d, 1, 1)
    sulco = suave(.0075, .0, perto[:, 1] - perto[:, 0]) * suave(.012, .003, perto[:, 1])          # some onde não há gomo
    o, q, n = C[k], Q[k], N[k]
    v = (c.P - o) / q[:, None]
    alto = (v * n).sum(1)
    h = normaliza(np.cross((0, 0, 1.), n))
    x, y = (v * h).sum(1), (v * np.cross(n, h)).sum(1)
    gira = np.where(k % 2, 1, -1)
    f = (np.arctan2(y, x * gira) + k * 1.7) % (2 * np.pi) / (2 * np.pi)
    virgula = np.exp(-((np.hypot(x, y) - .34 - .50 * f) / .11) ** 2) * suave(.02, .35, f) * suave(1., .70, f) * (1 - sulco) * suave(.0, .3, alto)
    r = base(c, .22, .80)
    r = mistura(r, hexa(M.COR['cabelo_claro']), .62 * suave(.35, 1., alto) * (1 - sulco))
    r = mistura(r, hexa(M.COR['cabelo_escuro']), np.clip(.80 * sulco + .30 * virgula, 0, 1))
    return dict(cor=r, rug=M.RUG['cabelo'] + .12 * sulco, metal=M.CABELO_METAL, alt=-.0007 * virgula)


def tinta_linha(c):
    r = base(c, .25, .5)
    fio = np.sin(c.t * 90 + 3 * c.s) ** 8 * suave(.1, .4, c.s)
    return dict(cor=mistura(r, hexa(M.COR['cabelo_claro']), .30 * fio), rug=M.RUG['cabelo'], metal=M.CABELO_METAL, alt=.0004 * fio)


GOMOS_FEITOS = _gomos()


def construir():
    return [massa_de_gomos(), linha(), testa()]
