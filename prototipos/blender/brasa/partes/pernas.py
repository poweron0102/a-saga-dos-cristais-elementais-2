"""Calça larga de dobras grandes, por dentro das botas, e as botas.

Para outro personagem: M.CALCA dá o quadril, M.CANELA a perna, CANO e PE a bota. Calça por fora da bota: desça M.CANELA e tire os dois últimos anéis.
"""
from atelie import *
import medidas as M
from partes.placa import placa

# ---------- calça ----------
QUADRIL_Z = (.425, .400, .372, .344, .316, .300, M.GANCHO_Z)            # anéis do quadril, da cintura ao gancho
PERNA_Z = (.268, .252, .240, .230, .2210, .2130, .2055, .1985, .1915, .1845, .1775, .1705, .1635, .1565, .1495, .1425, .1360)      # e da perna: mais juntos nas dobras
FORA, DENTRO = 13, 5           # colunas do lado de fora (da frente às costas) e de dentro da perna
ABRE = 118.                    # graus: onde acaba o lado de fora de cada perna (0 é o lado, -90 a frente)
EXPO_QUADRIL, EXPO_PERNA = 2.3, 2.35
# Dobras: altura em que nascem no lado de fora, quanto caem até o meio da frente e das costas, profundidade e meia altura.
DOBRAS = [(.1980, .0230, .0085, .0095), (.1720, -.0100, .0050, .0080), (.2400, .0260, .0045, .0095)]
BAINHA = (.1335, .0065), (.1450, .0110)           # a beira de baixo entra e some no cano da bota: altura e quanto entra
# Bolso de trás, lado E: contorno visto de costas (x, z).
BOLSO = np.array([(.0310, .3800), (.0915, .3800), (.0975, .3300), (.0665, .3050), (.0290, .3240)])

# ---------- bota ----------
# Anéis de baixo para cima: z da frente, z de trás, y da frente, y de trás, x de dentro, x de fora.
SOLA = [(0., 0., -.0980, .0440, .0290, .1180), (.0030, .0030, -.1020, .0480, .0245, .1215), (.0150, .0170, -.1025, .0490, .0240, .1220), (.0180, .0200, -.1005, .0475, .0255, .1205)]
PE = [(.0165, .0185, -.0980, .0460, .0270, .1190), (.0270, .0290, -.1010, .0490, .0250, .1195), (.0380, .0430, -.0975, .0495, .0255, .1180), (.0470, .0550, -.0870, .0480, .0265, .1145), (.0560, .0640, -.0705, .0465, .0270, .1120),
      (.0680, .0690, -.0560, .0475, .0258, .1118), (.0790, .0740, -.0490, .0462, .0262, .1098)]
CANO = [(.0920, .0880, -.0488, .0480, .0245, .1120), (.1120, .1120, -.0503, .0508, .0215, .1155), (.1400, .1400, -.0525, .0535, .0195, .1190)]
BOTA_LADOS = 18
FIVELA = dict(centro=(.0690, -.0180, .0420), olha=(0, -.62, .78), graus=(-12, 192), meia_larg=.0100, meia_esp=.0030)          # correia no peito do pé


def _oval(a, x0, x1, y0, y1, exp):
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([(x0 + x1) / 2 + (x1 - x0) / 2 * np.sign(c) * np.abs(c) ** e, (y0 + y1) / 2 + (y1 - y0) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def fundo_da_dobra(a, z):
    """Quanto o pano entra em cada dobra. a: ângulo em volta da perna."""
    f = 0.
    for z0, cai, prof, meia in DOBRAS:
        linha = z0 - cai * np.abs(np.sin(a)) ** 1.4 + .004 * np.sin(2 * a)
        d = (z - linha) / meia
        f = f + prof * (np.exp(-d ** 2) - .45 * np.exp(-((np.abs(d) - 1.7) / .7) ** 2)) * suave(-.60, .20, np.cos(a))
    return f


def calca():
    n = FORA + DENTRO
    a_quadril = np.radians(np.linspace(-90, 90, FORA))
    a_perna = np.radians(np.r_[np.linspace(-ABRE, ABRE, FORA), np.linspace(ABRE, 360 - ABRE, DENTRO + 2)[1:-1]])
    q, k = curva(M.CALCA[:, 0], M.CALCA[:, 1:]), curva(M.CANELA[:, 0], M.CANELA[:, 1:])
    V, st, linhas = [], [], []

    def linha(P, z, a):
        linhas.append(list(range(sum(map(len, V)), sum(map(len, V)) + len(P))))
        V.append(P)
        st.append(np.stack([a, np.full(len(P), z)], 1))
    for z in QUADRIL_Z:
        w, f, b = q(np.array(z))
        xy = _oval(a_quadril, -w, w, f, b, EXPO_QUADRIL)
        xy[[0, -1], 0] = 0
        fenda = .0035 * suave(.42, .30, z)                 # o meio do assento afunda um pouco
        xy[-1, 1] -= fenda
        linha(np.column_stack([xy, np.full(FORA, z)]), z, a_quadril)
    # Gancho: a linha entre as pernas, no plano do meio.
    f, b = V[-1][0, 1], V[-1][-1, 1]
    y = np.linspace(b, f, DENTRO + 2)[1:-1]
    meio = np.stack([0 * y, y, M.GANCHO_Z - .006 * np.sin(np.linspace(0, np.pi, DENTRO + 2)[1:-1])], 1)
    linhas[-1] += list(range(sum(map(len, V)), sum(map(len, V)) + DENTRO))
    V.append(meio)
    st.append(np.stack([np.linspace(np.pi / 2, 3 * np.pi / 2, DENTRO + 2)[1:-1], np.full(DENTRO, M.GANCHO_Z)], 1))
    for z in PERNA_Z:
        x0, x1, y0, y1 = k(np.array(z))
        xy = _oval(a_perna, x0, x1, y0, y1, EXPO_PERNA)
        c = np.array([(x0 + x1) / 2, (y0 + y1) / 2])
        xy = xy - normaliza(xy - c) * (fundo_da_dobra(a_perna, z) * suave(.262, .245, z) * suave(.140, .150, z))[:, None]
        linha(np.column_stack([np.maximum(xy[:, 0], .0018), xy[:, 1], np.full(n, z)]), z, a_perna)
    c = V[-1].mean(0) * (1, 1, 0)
    for z, entra in BAINHA:
        P = V[-1 if z < .14 else -2] * (1, 1, 0)
        base = V[len(QUADRIL_Z) + len(PERNA_Z)] * (1, 1, 0)
        linha(base - normaliza(base - c) * entra + (0, 0, z), .1355, a_perna)
    V, st, F = np.vstack(V), np.vstack(st), []
    na = len(QUADRIL_Z)
    for i, (p, r) in enumerate(zip(linhas, linhas[1:])):
        m = FORA - 1 if i < na - 1 else n
        F += [(p[j], r[j], r[(j + 1) % n], p[(j + 1) % n]) for j in range(m)]
    cost = [(p[6], r[6]) for p, r in zip(linhas, linhas[1:])] + [(p[FORA + 2], r[FORA + 2]) for p, r in zip(linhas[na - 1:], linhas[na:])]
    cost += [(p[j], r[j]) for p, r in zip(linhas[:na - 1], linhas[1:na]) for j in (0, FORA - 1)] + [(linhas[na - 1][j], linhas[na - 1][(j + 1) % n]) for j in range(FORA - 1, n)]
    # O outro lado é espelho, e a coluna do meio é uma só.
    N = len(V)
    meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo = np.arange(2 * N)
    novo[meio + N] = meio
    usa = np.unique(novo)
    acha = lambda i: int(np.searchsorted(usa, novo[i]))
    V2, st2 = np.vstack([V, V * (-1, 1, 1)]), np.vstack([st, st])
    F2 = F + [tuple(i + N for i in f[::-1]) for f in F]
    # Na coluna em que o ângulo dá a volta, a face continua contando para cima.
    s = [st2[list(f)].copy() for f in F2]
    for q in s:
        if np.ptp(q[:, 0]) > np.pi:
            q[q[:, 0] < 0, 0] += 2 * np.pi
    s = np.vstack(s)
    p = Peca('calca', V2[usa], [tuple(acha(i) for i in f) for f in F2], s, [(acha(a + d), acha(b + d)) for a, b in cost for d in (0, N)], tinta=tinta_calca, dens=.8, cor=M.COR['calca'])
    f = p.F[6]
    v = p.V[list(f)]
    return p.virar() if np.cross(v[1] - v[0], v[2] - v[0])[0] < 0 else p


# ---------- bota ----------
def _anel_bota(m, a, exp):
    zf, zt, yf, yt, xd, xf = m
    xy = _oval(a, xd, xf, yf, yt, exp)
    # O bico fecha para o lado de dentro e o salto é mais estreito.
    k = suave(-.02, -.10, xy[:, 1])
    xy[:, 0] -= .0050 * k * suave(.060, .120, xy[:, 0])
    s = np.clip((xy[:, 1] - yf) / (yt - yf), 0, 1)
    return np.column_stack([xy, zf + (zt - zf) * s])


def bota():
    a = np.radians(np.linspace(0, 360, BOTA_LADOS, endpoint=False) + 90)
    aneis = [_anel_bota(m, a, 2.5) for m in SOLA]
    vao = suave(-.020, -.004, aneis[0][:, 1]) * suave(.022, .012, aneis[0][:, 1])
    aneis[0][:, 2] += .0055 * vao                             # o vão antes do salto
    aneis[1][:, 2] += .0040 * vao
    sola = loft('sola', aneis, (True, True), corte=0)
    sola.st[:, 0] = 10
    cano = loft('cano', [_anel_bota(m, a, 2.5 if i < 4 else 2.25) for i, m in enumerate(PE + CANO)], (True, True), corte=0)
    p = junta('bota_E', [sola, cano], tinta=tinta_bota, dens=.85, cor=M.COR['bota'])
    # Correia: raios que saem de dentro do pé, num leque.
    v = cano.bvh()
    f = FIVELA
    M_, X = normaliza(f['olha']), np.array((1., 0, 0))
    W = np.cross(X, M_)
    ang = np.radians(np.linspace(*f['graus'], 13))
    G = np.zeros((13, 3, 3))
    for i, q in enumerate(ang):
        for j, u in enumerate((-1, 0, 1)):
            o = np.array(f['centro']) + W * f['meia_larg'] * u * (.92 if i in (0, 12) else 1)
            d = X * np.cos(q) + M_ * np.sin(q)
            G[i, j] = np.array(v.ray_cast(Vector(o), Vector(d))[0]) + d * f['meia_esp'] * .55
    corr = placa('bota_correia_E', G, f['meia_esp'], para=(0, -1, 1), tinta=tinta_correia, cor=M.COR['bota'])
    return [p, corr]


# ---------- pintura ----------
def distancia_a_linha(x, z, pts, fecha=True):
    q = np.vstack([pts, pts[:1]]) if fecha else pts
    d = np.full(len(x), 1.)
    P = np.stack([x, z], 1)
    for a, b in zip(q, q[1:]):
        e = b - a
        h = np.clip(((P - a) @ e) / e.dot(e), 0, 1)
        d = np.minimum(d, np.linalg.norm(P - a - h[:, None] * e, axis=1))
    return d


def tinta_calca(c):
    cor, m = M.COR, np.abs(c.x)
    r = pintura_base(c, cor['calca'], cor['calca_clara'], cor['calca_escura'], luz=.40, sombra=.75, mancha=.03, freq=16)
    na_perna = suave(.262, .245, c.t)
    f = fundo_da_dobra(c.s, c.t) * na_perna
    r = mistura(r, hexa(cor['calca_escura']), .80 * np.clip(f / .0055, 0, 1))
    r = mistura(r, hexa(cor['calca_clara']), .55 * np.clip(-f / .0022, 0, 1))
    r = mistura(r, hexa(cor['calca_escura']), .45 * suave(.150, .136, c.z))
    tras, frente = suave(.0, .3, c.N[:, 1]), suave(0, -.3, c.N[:, 1])
    linha = lambda d, w=.0016: suave(w, w * .35, d)
    bolso = distancia_a_linha(m, c.z, BOLSO)
    aba = distancia_a_linha(m, c.z, np.array([(.034, .3685), (.092, .3685)]), False)
    dentro = np.minimum.reduce([(m - .0300) / .01, (.0950 - m) / .01, (.380 - c.z) / .01, (c.z - .315) / .01])
    lado = np.abs(c.y - (.004 + .003 * np.sin(c.z * 70))) + .02 * (m < .10)
    boca = distancia_a_linha(m, c.z, np.array([(.092, .384), (.112, .366), (.130, .352)]), False)
    sulco = np.maximum.reduce([linha(bolso) * tras, .7 * linha(aba, .0012) * tras, .8 * linha(lado) * suave(.41, .40, c.z), linha(boca) * suave(.2, -.1, c.N[:, 1]), .9 * linha(m) * (c.z > .27) * tras])
    r = mistura(r, hexa(cor['calca_clara']), .22 * suave(0, .3, dentro) * tras)
    r = mistura(r, hexa(cor['calca_escura']), .85 * sulco)
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0012 * sulco + .0010 * suave(0, .15, dentro) * tras)


def tinta_bota(c):
    cor = M.COR
    sola = c.s > 5
    r = pintura_base(c, cor['bota'], cor['bota_clara'], cor['bota_escura'], luz=.40, sombra=.75, mancha=.04, freq=24)
    m = np.abs(c.x)
    bico = np.exp(-((m - .072) / .026) ** 2 - ((c.y + .078) / .020) ** 2 - ((c.z - .043) / .014) ** 2)
    r = mistura(r, hexa(cor['bota_clara']), .55 * bico)
    vinco = np.exp(-((c.z - .0725 - .004 * np.sin(c.y * 60)) / .0026) ** 2) * suave(-.030, .01, c.y)              # dobra do tornozelo
    r = mistura(r, hexa(cor['bota_escura']), .65 * vinco + .5 * suave(.024, .019, c.z) + .4 * suave(.118, .136, c.z))
    s = pintura_base(c, cor['sola'], cor['bota'], '#17100E', luz=.3, sombra=.6)
    return dict(cor=np.where(sola[:, None], s, r), rug=np.where(sola, .7, M.RUG['bota'] - .06 * bico), alt=-.0010 * vinco)


def tinta_correia(c):
    r = pintura_base(c, M.COR['bota'], M.COR['bota_clara'], M.COR['bota_escura'], luz=.55, sombra=.75, mancha=.03)
    beira = 1 - np.abs(2 * c.s - 1)
    risco = np.exp(-((beira - .28) / .09) ** 2) * (c.t < 5)
    return dict(cor=mistura(r, hexa(M.COR['bota_escura']), .5 * risco), rug=M.RUG['bota'], alt=-.0007 * risco)


def construir():
    b = bota()
    return [calca()] + b + [p.espelho() for p in b]
