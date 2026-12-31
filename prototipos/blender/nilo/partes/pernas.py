"""Pernas da jardineira, por dentro das botas, e as botas de borracha de cano alto. A partir das da Brasa."""
from atelie import *
import medidas as M

# ---------- calça ----------
QUADRIL_Z = (.3680, .3400, .3280, .3150, .2970, .2770, .2570, .2430, M.GANCHO_Z)            # anéis do quadril, da cintura ao gancho
PERNA_Z = (.2230, .2165, .2100, .2040, .1985, .1930, .1880, .1830, .1780)      # e da perna
FORA, DENTRO = 14, 5           # colunas do lado de fora (da frente às costas) e de dentro da perna
ABRE = 118.                    # graus: onde acaba o lado de fora de cada perna (0 é o lado, -90 a frente)
EXPO_QUADRIL, EXPO_PERNA = 2.3, 2.3
# Dobras: altura em que nascem no lado de fora, quanto caem até o meio da frente e das costas, profundidade e meia altura.
DOBRAS = [(.2160, .0060, .0030, .0095)]
BAINHA = (.1700, .0030), (.1560, .0070)           # a beira de baixo entra e some no cano da bota: altura e quanto entra
BOLSO = np.array([(.0930, .3360), (.0985, .3180), (.1090, .3020), (.1230, .2930), (.1340, .2915)])          # boca do bolso da frente (x, z)

# ---------- bota ----------
# Anéis de baixo para cima: z da frente, z de trás, y da frente, y de trás, x de dentro, x de fora.
SOLA = [(0., 0., -.1000, .0545, .0300, .1330), (.0040, .0040, -.1072, .0592, .0245, .1392), (.0165, .0170, -.1102, .0606, .0205, .1416), (.0212, .0236, -.1092, .0600, .0200, .1408)]
PE = [(.0190, .0216, -.1085, .0594, .0200, .1402), (.0300, .0320, -.1118, .0606, .0160, .1420), (.0430, .0430, -.1118, .0612, .0146, .1420), (.0550, .0540, -.1078, .0612, .0141, .1394), (.0660, .0640, -.0982, .0610, .0138, .1346),
      (.0745, .0730, -.0846, .0610, .0136, .1292), (.0815, .0805, -.0706, .0611, .0134, .1250), (.0890, .0885, -.0610, .0614, .0132, .1236)]
CANO = [(.1060, .1060, -.0602, .0626, .0121, .1250), (.1300, .1300, -.0636, .0653, .0098, .1280), (.1540, .1540, -.0672, .0679, .0079, .1310), (.1720, .1720, -.0692, .0694, .0066, .1326),
        (.1765, .1765, -.0706, .0708, .0052, .1340), (.1812, .1812, -.0706, .0708, .0052, .1340), (.1838, .1838, -.0686, .0688, .0072, .1320), (.1832, .1832, -.0648, .0650, .0108, .1284), (.1600, .1600, -.0600, .0610, .0150, .1230)]
BOTA_LADOS = 22


def _oval(a, x0, x1, y0, y1, exp):
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([(x0 + x1) / 2 + (x1 - x0) / 2 * np.sign(c) * np.abs(c) ** e, (y0 + y1) / 2 + (y1 - y0) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def fundo_da_dobra(a, z):
    """Quanto o pano entra em cada dobra. a: ângulo em volta da perna."""
    f = 0.
    for z0, cai, prof, meia in DOBRAS:
        linha = z0 - cai * np.abs(np.sin(a)) ** 1.4 + .003 * np.sin(2 * a)
        d = (z - linha) / meia
        f = f + prof * (np.exp(-d ** 2) - .45 * np.exp(-((np.abs(d) - 1.7) / .7) ** 2)) * (.45 + .55 * np.sin(1.5 * a + .6) ** 2)
    return f


def calca():
    n = FORA + DENTRO
    a_quadril = np.radians(np.linspace(-90, 90, FORA))
    a_perna = np.radians(np.r_[np.linspace(-ABRE, ABRE, FORA), np.linspace(ABRE, 360 - ABRE, DENTRO + 2)[1:-1]])
    q, k = curva(M.CALCA[:, 0], M.CALCA[:, 1:]), curva(M.PERNA[:, 0], M.PERNA[:, 1:])
    V, st, linhas = [], [], []

    def linha(P, z, a):
        linhas.append(list(range(sum(map(len, V)), sum(map(len, V)) + len(P))))
        V.append(P)
        st.append(np.stack([a, np.full(len(P), z)], 1))
    for z in QUADRIL_Z:
        w, f, b = q(np.array(z))
        xy = _oval(a_quadril, -w, w, f, b, EXPO_QUADRIL)
        xy[[0, -1], 0] = 0
        xy[-1, 1] -= .0030 * suave(.33, .25, z)                 # o meio do assento afunda um pouco
        # O fundo da jardineira cai entre as pernas: o meio desce menos que os lados.
        linha(np.column_stack([xy, np.full(FORA, z)]), z, a_quadril)
    # Gancho: a linha entre as pernas, no plano do meio.
    f, b = V[-1][0, 1], V[-1][-1, 1]
    y = np.linspace(b, f, DENTRO + 2)[1:-1]
    meio = np.stack([0 * y, y, M.GANCHO_Z - .004 * np.sin(np.linspace(0, np.pi, DENTRO + 2)[1:-1])], 1)
    linhas[-1] += list(range(sum(map(len, V)), sum(map(len, V)) + DENTRO))
    V.append(meio)
    st.append(np.stack([np.linspace(np.pi / 2, 3 * np.pi / 2, DENTRO + 2)[1:-1], np.full(DENTRO, M.GANCHO_Z)], 1))
    for z in PERNA_Z:
        x0, x1, y0, y1 = k(np.array(z))
        xy = _oval(a_perna, x0, x1, y0, y1, EXPO_PERNA)
        c = np.array([(x0 + x1) / 2, (y0 + y1) / 2])
        xy = xy - normaliza(xy - c) * (fundo_da_dobra(a_perna, z) * suave(.186, .194, z))[:, None]
        linha(np.column_stack([np.maximum(xy[:, 0], .0050), xy[:, 1], np.full(n, z)]), z, a_perna)
    base = V[-1] * (1, 1, 0)
    c = base.mean(0)
    for z, entra in BAINHA:
        linha(base - normaliza(base - c) * entra + (0, 0, z), z, a_perna)
    V, st, F = np.vstack(V), np.vstack(st), []
    na = len(QUADRIL_Z)
    for i, (p, r) in enumerate(zip(linhas, linhas[1:])):
        m = FORA - 1 if i < na - 1 else n
        F += [(p[j], r[j], r[(j + 1) % n], p[(j + 1) % n]) for j in range(m)]
    cost = [(p[7], r[7]) for p, r in zip(linhas, linhas[1:])] + [(p[FORA + 2], r[FORA + 2]) for p, r in zip(linhas[na - 1:], linhas[na:])]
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
    p = Peca('calca', V2[usa], [tuple(acha(i) for i in f) for f in F2], np.vstack(s), [(acha(a + d), acha(b + d)) for a, b in cost for d in (0, N)], tinta=tinta_calca, dens=.9, cor=M.COR['azul'])
    v = p.V[list(p.F[6])]
    return p.virar() if np.cross(v[1] - v[0], v[2] - v[0])[0] < 0 else p


# ---------- bota ----------
def _anel_bota(m, a, exp):
    zf, zt, yf, yt, xd, xf = m
    xy = _oval(a, xd, xf, yf, yt, exp)
    # O pé abre para fora: o bico vai até a largura toda e o salto fica rente ao cano.
    pe = suave(.088, .060, (zf + zt) / 2)
    bico = suave(.020, -.060, xy[:, 1])
    meio = (xd + xf) / 2
    xy[:, 0] -= pe * (1 - bico) * .0150 * suave(meio, xf, xy[:, 0])
    xy[:, 0] += pe * bico * .0085 * suave(meio, xd, xy[:, 0]) * suave(-.030, -.100, xy[:, 1])
    s = np.clip((xy[:, 1] - yf) / (yt - yf), 0, 1)
    return np.column_stack([xy, zf + (zt - zf) * s])


def bota():
    a = np.radians(np.linspace(0, 360, BOTA_LADOS, endpoint=False) + 90)
    aneis = [_anel_bota(m, a, 2.5) for m in SOLA]
    vao = suave(-.030, -.006, aneis[0][:, 1]) * suave(.030, .010, aneis[0][:, 1])
    aneis[0][:, 2] += .0085 * vao                             # o vão antes do salto
    aneis[1][:, 2] += .0055 * vao
    sola = loft('sola', aneis, (True, True), corte=0)
    sola.st[:, 0] = 10
    cano = loft('cano', [_anel_bota(m, a, 2.45 if i < 4 else 2.3) for i, m in enumerate(PE + CANO)], (True, True), corte=0)
    n = BOTA_LADOS
    for i in (4, len(PE) + 7):          # a UV abre no peito do pé e na boca do cano
        cano.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for j in range(n)}
    return junta('bota_E', [sola, cano], tinta=tinta_bota, dens=.85, cor=M.COR['bota'])


# ---------- pintura ----------
def distancia_a_linha(x, z, pts):
    d = np.full(len(x), 1.)
    P = np.stack([x, z], 1)
    for a, b in zip(pts, pts[1:]):
        e = b - a
        h = np.clip(((P - a) @ e) / e.dot(e), 0, 1)
        d = np.minimum(d, np.linalg.norm(P - a - h[:, None] * e, axis=1))
    return d


def tinta_calca(c):
    cor, m = M.COR, np.abs(c.x)
    r = pintura_base(c, cor['azul'], cor['azul_claro'], cor['azul_escuro'], luz=.45, sombra=.72, mancha=.025, freq=16)
    f = fundo_da_dobra(c.s, c.t) * suave(.232, .222, c.t)
    r = mistura(r, hexa(cor['azul_escuro']), .55 * np.clip(f / .0030, 0, 1))
    r = mistura(r, hexa(cor['azul_claro']), .30 * np.clip(-f / .0014, 0, 1))
    r = mistura(r, hexa(cor['azul_escuro']), .50 * suave(.194, .182, c.z))
    tras, frente = suave(.0, .3, c.N[:, 1]), suave(.3, 0, c.N[:, 1])
    linha = lambda d, w=.0017: suave(w, w * .35, d)
    # Bolso da frente: a boca em curva e o pano de dentro mais escuro.
    boca = distancia_a_linha(m, c.z, BOLSO) + .02 * (c.y > -.004)
    canto = suave(0, .004, m - np.interp(c.z, BOLSO[::-1, 1], BOLSO[::-1, 0])) * (c.z > .2915) * (c.z < .3400) * (c.y < -.006)
    r = mistura(r, hexa(cor['azul_escuro']), .32 * canto)
    lado = np.abs(c.y + .006) + .02 * (m < .10)
    prega = np.exp(-((c.z - .2440 + 1.6 * c.x ** 2) / .0042) ** 2) * suave(.062, .020, m)          # o assento marca acima do gancho
    sulco = np.maximum.reduce([linha(boca), .6 * linha(lado, .0014), .75 * linha(m) * (c.z > .2305)])
    r = mistura(r, hexa(cor['azul_escuro']), .45 * prega * (tras + .7 * frente))
    r = mistura(r, hexa(cor['azul_escuro']), .85 * sulco)
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0012 * sulco - .0010 * prega)


def tinta_bota(c):
    cor = M.COR
    sola = c.s > 5
    r = pintura_base(c, cor['bota'], cor['bota_clara'], cor['bota_escura'], luz=.40, sombra=.70, mancha=.03, freq=20)
    m = np.abs(c.x)
    bico = np.exp(-((m - .084) / .032) ** 2 - ((c.y + .080) / .026) ** 2) * suave(.040, .060, c.z) * (c.z < .095)
    r = mistura(r, hexa(cor['bota_clara']), .60 * bico)
    rolo = suave(.1725, .1765, c.z) * suave(.1840, .1815, c.z + 0 * m)
    r = mistura(r, hexa(cor['bota_clara']), .55 * rolo)
    vinco = np.exp(-((c.z - .1720) / .0016) ** 2) + .55 * np.exp(-((c.z - .0880 - .004 * np.sin(c.y * 50)) / .0030) ** 2) * suave(-.045, -.030, c.y)
    r = mistura(r, hexa(cor['bota_escura']), .55 * np.clip(vinco, 0, 1) + .5 * suave(.027, .0215, c.z))
    dentro = suave(.0660, .0620, np.abs(c.y)) * suave(.30, -.2, c.N[:, 2]) * (c.z > .158) * (np.abs(c.N[:, 2]) < .5) * 0
    s = pintura_base(c, cor['sola'], cor['bota'], '#231310', luz=.3, sombra=.6)
    return dict(cor=np.where(sola[:, None], s, mistura(r, hexa(cor['bota_escura']), dentro)), rug=np.where(sola, .7, M.RUG['bota']), alt=-.0009 * np.clip(vinco, 0, 1))


def construir():
    b = bota()
    return [calca(), b, b.espelho()]
