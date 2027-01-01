"""Cabelo da Varga. Franja e mechas dos lados: peças fechadas, deitadas no contorno da cabeça, entre duas linhas que nascem na risca.
Da orelha para trás é uma massa só, com sulcos rasos e a barra recortada em pontas largas.

As vizinhas dividem a mesma linha, um pouco afundada: o sulco entre elas é de verdade. Por baixo há uma calota lisa, para nunca se ver o crânio.
"""
from atelie import *
import medidas as M
from partes.chapa import sem_tampa_solta

TOPO, FUNDO, EXPO = 1.0004, .548, 2.15
CENTRO = np.array((0, .0, .80))
W = np.array((0, .10, .28, .5, .72, .90, 1))
BEIRA = .0045                             # quanto o sulco afunda
RISCA = curva((0, .5, 1), ((0, .030, .9965), (0, -.035, .9950), (0, -.094, .9735)))      # da coroa à testa


def grau(z):
    return np.arcsin(np.clip(2 * (np.asarray(z, float) - FUNDO) / (TOPO - FUNDO) - 1, -1, 1))


_dentro = .0035 * suave(.70, .78, M.CABELO[:, 0]) * suave(1.001, .985, M.CABELO[:, 0])          # o lombo das mechas passa da medida; a tabela desconta
TAB = curva(grau(M.CABELO[:, 0]), M.CABELO[:, 1:] + _dentro[:, None] * (-1, 1, -1))


def medida(z):
    a, f, t = np.moveaxis(TAB(grau(z)), -1, 0)
    k = np.minimum(1, np.cos(grau(z)) / .06)
    return np.maximum(a * k, 1e-5), (f + t) / 2, np.maximum((t - f) / 2 * k, 1e-5)


def fora(P):
    a, y0, b = medida(P[..., 2])
    return ((np.abs(P[..., 0]) / a) ** EXPO + (np.abs(P[..., 1] - y0) / b) ** EXPO) ** (1 / EXPO) - 1


def projeta(P, peso=1.):
    P = np.asarray(P, float)
    D = P - CENTRO
    lo, hi = np.full(P.shape[:-1], .3), np.full(P.shape[:-1], 3.)
    for _ in range(34):
        m = (lo + hi) / 2
        f = fora(CENTRO + D * m[..., None]) > 0
        lo, hi = np.where(f, lo, m), np.where(f, m, hi)
    return P + (CENTRO + D * lo[..., None] - P) * np.asarray(peso)[..., None]


def normal(P):
    e = 1e-3
    return normaliza(np.stack([fora(P + d) - fora(P - d) for d in np.eye(3) * e], -1))


def frente(x, z):
    a, y0, b = medida(z)
    return np.array((x, y0 - b * max(1 - (abs(x) / a) ** EXPO, 0) ** (1 / EXPO), z))


def lado(y, z):
    a, y0, b = medida(z)
    return np.array((a * max(1 - (abs(y - y0) / b) ** EXPO, 0) ** (1 / EXPO), y, z))


def tras(z, graus):
    a, y0, b = medida(z)
    r = np.radians(graus)
    c, s = np.cos(r), np.sin(r)
    e = 2 / EXPO
    return np.array((a * np.sign(c) * abs(c) ** e, y0 + b * np.sign(s) * abs(s) ** e, z))


def mecha_solta(nome, L, R, n=13, tom=0., gordo=1., esp=.013, solta=(.80, .86), ponta=.3, sobe=0., sulco=1., junta_ate=(.30, .80, .05), passo=(.08, .50)):
    """Mecha entre as linhas L e R. solta: abaixo de qual altura ela deixa de seguir o contorno. ponta: espessura que sobra no fim.
    sobe: quanto ela passa por cima das vizinhas. junta_ate: de onde a onde, no comprimento, o sulco se abre, e quanto dele há antes."""
    # Mais linhas na curva do alto da cabeça que no trecho reto.
    t = np.interp(np.linspace(0, 1, n), (0, .10, .66, 1), (0, *passo, 1))
    q = np.linspace(0, 1, 200)
    L, R = (np.stack([np.interp(t, q, x) for x in trilha(k, 200).T], 1) for k in (L, R))
    P = L[:, None] + (R - L)[:, None] * W[None, :, None]
    peso = suave(*solta, P[..., 2]) if solta else np.ones(P.shape[:2])
    P[1:] = projeta(P[1:], peso[1:])
    Ne = normal(P)
    dw, dt = np.gradient(P, axis=1), np.gradient(P, axis=0)
    Ng = normaliza(np.cross(dt, dw))
    Ng = Ng * np.sign((Ng * Ne).sum(-1, keepdims=True))
    N = normaliza(Ne * (.15 + peso[..., None]) + Ng * (1 - peso[..., None]))
    N[0] = (0, 0, 1)
    larg = np.linalg.norm(R - L, axis=1)
    nasce = suave(0, .16, t)
    afina = mistura(1, ponta, suave(.70, 1, t))
    alto = np.minimum(.135 * larg, .0070) * gordo * nasce * afina
    dome = (1 - np.abs(2 * W - 1) ** 2.6) ** .75
    forte = junta_ate[2] + (1 - junta_ate[2]) * suave(*junta_ate[:2], t)          # no alto as mechas quase se fundem
    alto = alto * forte
    h = -BEIRA * sulco * (nasce * forte * afina)[:, None] + alto[:, None] * dome + sobe * (nasce * forte)[:, None]
    O = P + N * h[..., None]
    fundo = np.minimum(esp, .5 * larg + .004) * mistura(1, ponta, suave(.55, 1, t)) * mistura(.4, 1, nasce)
    Q = P[:, [6, 0]] + N[:, [6, 0]] * (h[:, [6, 0]] - fundo[:, None])[..., None]
    A = np.concatenate([O, Q], 1)
    # A ponta fecha arredondada: um anel menor um pouco adiante.
    fim = A[-1].mean(0)
    desce = normaliza(A[-1].mean(0) - A[-2].mean(0))
    A = np.concatenate([A, (fim + (A[-1] - fim) * .72 + desce * .0022)[None]])
    p = loft(nome, A, (True, True), corte=7, tinta=lambda c: tinta(c, tom), cor=M.COR['cabelo'], dens=.95)
    marca = np.stack([np.tile(np.r_[W, 2, 2], n + 1), np.repeat(np.r_[t, 1], 9)], 1)
    p.st = np.vstack([marca, [(.5, 0), (.5, 1)]])[p.L]
    if nome.startswith('mecha_lado'):          # curva demais para abrir inteira: o avesso vira outra ilha
        p.costura |= {(9 * i + 8, 9 * i + 17) for i in range(n)}
    return sem_tampa_solta(p, 9)


def calota():
    """Miolo liso por baixo das mechas. Na frente acaba acima da testa; atrás desce até a nuca."""
    n = 16
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    baixo = .690 + .135 * suave(.72, .45, np.sin(a)) + .050 * suave(0, -.75, np.sin(a))
    A = []
    for t in np.linspace(0, 1, 6):
        z = baixo + (.972 - baixo) * t ** .8
        w, y0, b = medida(z)
        e = 2 / EXPO
        c, s = np.cos(a), np.sin(a)
        q = np.stack([w * np.sign(c) * np.abs(c) ** e, y0 + b * np.sign(s) * np.abs(s) ** e, z], 1)
        A.append(q - normal(q) * .0135)
    return loft('cabelo_calota', A, (False, True), corte=n // 4, tinta=lambda c: tinta(c, -.6), dens=.3, cor=M.COR['cabelo_escuro'])


# ---------- costas ----------
# Beira da massa, da coroa à barra: altura e y. Passa por baixo da mecha do lado, contorna a orelha e desce.
BEIRA_Y = curva([.570, .600, .620, .640, .665, .690, .720, .765, .795, .815, .840, .890, .950, .990], [.078, .064, .053, .043, .036, .034, .039, .053, .034, .010, -.006, -.014, -.022, -.024])
# Sulcos: ângulo na barra (0 é o lado E, 90 as costas) e no alto, profundidade em milésimos, onde nasce e onde some.
SULCOS = [(37, 40, 2.6, .90, .66), (63, 61, 1.8, .84, .70), (79, 81, 2.8, .92, .65), (113, 111, 2.2, .87, .68), (146, 143, 2.6, .91, .66)]
# Onde a barra se parte, com quanto uma ponta passa por cima da outra: positivo levanta o lado de ângulo maior.
PARTES_BARRA = [(37, .0042), (63, -.0040), (79, .0040), (104, -.0042), (124, .0038), (146, -.0042)]
BARRA_Z = curva([14, 30, 50, 70, 90, 110, 130, 150, 166], [.6000, .5870, .5790, .5735, .5640, .5735, .5790, .5870, .6000])
Q0, Q1 = 14., 166.


def beira_graus(z):
    _, y0, b = medida(z)
    return np.degrees(np.arcsin(np.clip((BEIRA_Y(z) - y0) / b, -.9, .9)))


def massa():
    """Da beira de uma orelha à da outra. Linhas: por fora da coroa à barra, a volta por baixo e o avesso liso, que sobe até sumir na cabeça.

    st: ângulo da coluna na barra e altura; mais 1000 no ângulo, no avesso."""
    q = [Q0, 15.2, 18, 22]
    for c, _ in PARTES_BARRA:
        q += [c - 6, c - 2.4, c - .22, c + .22, c + 2.4, c + 6]
    q = np.array(sorted(q + [30, 50, 56, 71, 90, 97, 114, 135, 158, 162, 164.8, Q1]))
    q = q[np.r_[True, np.diff(q) > .4 - 1e-9]]
    n = len(q)
    muda = np.interp(q, [Q0, *[s[0] for s in SULCOS], Q1], [0, *[s[1] - s[0] for s in SULCOS], 0])
    # A barra: quase reta, com entalhe curto onde se parte.
    cortes = np.array([Q0 - 6, *[c for c, _ in PARTES_BARRA], Q1 + 6])
    k = np.clip(np.searchsorted(cortes, q) - 1, 0, len(cortes) - 2)
    w = (q - cortes[k]) / (cortes[k + 1] - cortes[k])
    barra = BARRA_Z(q) + .0195 * np.abs(2 * w - 1) ** 3.4
    t = np.array([0, .04, .09, .16, .24, .32, .41, .50, .59, .68, .76, .83, .89, .94, .975, 1])
    O = np.zeros((len(t), n, 3))
    for j in range(n):
        u = (q[j] - Q0) / (Q1 - Q0)
        pts = [RISCA(.34 * abs(2 * u - 1))]
        for z in (.955, .900, .840, .780, .720, .670, .630):
            g0 = beira_graus(z)
            pts.append(tras(z, g0 + (180 - 2 * g0) * u + muda[j] * suave(.60, .95, z)))
        g0 = beira_graus(barra[j])
        pts.append(tras(barra[j], g0 + (180 - 2 * g0) * u))
        c = trilha(pts, 200)
        O[:, j] = np.stack([np.interp(t, np.linspace(0, 1, 200), x) for x in c.T], 1)
    O[1:] = projeta(O[1:])
    N = normal(O)
    N[0] = (0, 0, 1)
    z = O[..., 2]
    h = .0030 * suave(0, .16, t)[:, None] * np.ones(n)
    for c, _, f, nasce, some in SULCOS:
        h -= f / 1000 * np.exp(-(np.abs(q - c) / 4.2) ** 1.5) * suave(nasce, nasce - .07, z) * suave(some - .035, some + .02, z)
    # Na barra uma ponta passa por cima da vizinha: degrau seco no corte, que se desfaz ao longo da mecha.
    for c, d in PARTES_BARRA:
        lado_ = np.sign(q - c) * np.exp(-np.abs(q - c) / 7)
        h += d * lado_ * suave(.655, .595, z)
    h += .0090 * suave(.625, .570, z)          # a barra cai reta em vez de enrolar para dentro
    beira = np.minimum(q - Q0, Q1 - q)
    h -= .0110 * suave(9, 3, beira) * suave(.76, .84, z) + .0025 * suave(5, 0, beira) * suave(.84, .76, z)
    P = O + N * h[..., None]
    # Avesso liso: mesma malha, sem sulco nem recorte, afinando até a beira.
    junto = np.minimum(beira / 6, 1) ** .7          # a frente da massa é uma parede cheia, da beira até perto do pescoço
    dentro = [P[-1] - N[-1] * (.0050 * junto)[:, None] - np.array((0, 0, .0016)) * junto[:, None]]
    for i, e in ((13, .046), (11, .064), (9, .074), (8, .080), (6, .086)):
        dentro.append(mistura(P[i], O[i] - N[i] * e, junto[:, None] * np.ones(3)))
    A = np.concatenate([P, dentro])
    p = loft('cabelo_massa', A, fecha=False, tinta=tinta_massa, cor=M.COR['cabelo'], dens=.95)
    m = len(t)
    p.st = np.stack([np.tile(q, len(A)) + np.repeat(np.r_[np.zeros(m + 1), np.full(5, 1000.)], n), A[..., 2].ravel()], 1)[p.L]
    p.costura = {(m * n + j, m * n + j + 1) for j in range(n - 1)}
    meio = p.F[8 * (n - 1) + n // 2]
    a, b, c = p.V[list(meio[:3])]
    return p if np.cross(b - a, c - a)[1] > 0 else p.virar()


def tinta_massa(c):
    """Uma cor só, com variação larga e macia entre as mechas; o sulco escurece pouco."""
    k = M.COR
    escuro, claro = hexa(k['cabelo_escuro']), hexa(k['cabelo_claro'])
    avesso, q = c.s > 500, c.s % 1000
    z = c.z
    r = pintura_base(c, k['cabelo'], claro, escuro, luz=.25, sombra=.45, mancha=.02)
    tom = np.interp(q, [14, 30, 50, 70, 78, 92, 108, 130, 150, 166], [.22, .30, .10, .26, .06, .20, .08, .28, .12, .24])
    r = mistura(r, claro, tom + .10)
    fundo = np.zeros(c.n)
    for a, _, f, nasce, some in SULCOS:
        fundo = np.maximum(fundo, f / 2.8 * np.exp(-(np.abs(q - a) / 2.8) ** 1.5) * suave(nasce, nasce - .08, z) * suave(some - .035, some + .02, z))
    for a, d in PARTES_BARRA:
        fundo = np.maximum(fundo, np.exp(-np.abs(q - a) / 1.3) * suave(.640, .600, z) * np.where((q - a) * d < 0, 1, .15))
    r = mistura(r, escuro, .50 * fundo)
    fio = ruido(np.stack([q * .16, z * 5, np.zeros(c.n)], 1), 1., 3)
    r = mistura(r, claro, .12 * suave(0, .8, fio))
    r = mistura(r, escuro, .28 * suave(.66, .57, z))
    r = mistura(r, escuro, .45 * avesso * suave(19, 30, np.minimum(q, 180 - q)))
    return dict(cor=r, rug=M.RUG['cabelo'] + .10 * suave(.80, .95, z), metal=.25)


def construir():
    f, l, b, r = frente, lado, tras, RISCA
    esp = lambda q: [np.array(p) * (-1, 1, 1) for p in q]
    e1 = [r(1.), f(.018, .940), f(.029, .875)]
    e2 = [r(.92), f(.040, .940), f(.0515, .864)]
    e3 = [r(.80), f(.064, .938), f(.085, .880), f(.0885, .842)]
    e4 = [r(.62), f(.092, .938), f(.124, .885), f(.137, .835)]
    e5 = [r(.48), l(-.046, .950), l(-.054, .890), l(-.046, .830)]
    e6 = [r(.34), l(.004, .950), l(.014, .890), l(.016, .830)]
    ps = []
    centro = [r(1.) + (.0035, 0, 0), *e1[1:], f(.0270, .828), f(.0225, .7990)]
    ps.append(mecha_solta('mecha_franja_0', esp(centro), centro, n=12, tom=.25, solta=None, ponta=.55))
    E = [
        ('franja_1', [*e1, f(.0282, .828), f(.0262, .7985)], [*e2, f(.0455, .826), f(.0375, .7990)], dict(n=11, tom=-.15, solta=None, ponta=.5)),
        ('franja_2', [*e2, f(.0580, .832), (.0625, -.1600, .8105)], [*e3, (.0850, -.1400, .8105)], dict(n=11, tom=.45, ponta=.5)),
        ('franja_3', [*e3, (.1010, -.1230, .8080), (.1175, -.0920, .7830)], [*e4, (.1330, -.0980, .8050), (.1270, -.0780, .7750)], dict(n=11, tom=0., ponta=.4)),
        ('lado_1', [*e4, (.1255, -.0850, .7850), (.1220, -.0780, .7400), (.1215, -.0760, .7000), (.1190, -.0770, .6600), (.1110, -.0820, .6200), (.0990, -.0880, .5950), (.0850, -.0900, .5740)],
         [*e5, (.1590, -.0370, .7750), (.1520, -.0380, .7100), (.1470, -.0440, .6600), (.1390, -.0590, .6250), (.1200, -.0780, .5980), (.0868, -.0902, .5748)], dict(n=20, passo=(.07, .47), tom=.6, sobe=.002, gordo=1.15, ponta=.12)),
        ('lado_2', [*e5, (.1590, -.0370, .7750), (.1520, -.0380, .7100), (.1470, -.0440, .6600), (.1420, -.0590, .6250), (.1330, -.0690, .6020), (.1210, -.0750, .5870)],
         [*e6, (.1670, .0140, .7850), (.1590, .0120, .7400), (.1530, .0040, .6900), (.1510, -.0140, .6500), (.1470, -.0420, .6180), (.1228, -.0745, .5877)], dict(n=20, passo=(.07, .47), tom=-.1, gordo=1.1, ponta=.12))]
    for nome, L, R, k in E:
        p = mecha_solta('mecha_' + nome + '_E', L, R, **k)
        ps += [p, p.espelho()]
    return [calota(), massa()] + [p.para_fora() for p in ps]


def tinta(c, tom):
    """Preto com volume: cada mecha tem o seu tom, o lombo é mais claro e o sulco quase preto."""
    k = M.COR
    escuro, claro = hexa(k['cabelo_escuro']), hexa(k['cabelo_claro'])
    r = pintura_base(c, k['cabelo'], claro, escuro, luz=.25, sombra=.45, mancha=.02)
    r = mistura(r, claro if tom > 0 else escuro, .55 * abs(tom))
    lombo = np.where(c.s < 1.01, np.clip(1 - np.abs(2 * c.s - 1) ** 2, 0, 1), 0)
    r = mistura(r, claro, .32 * lombo * suave(.02, .3, c.t))
    r = mistura(r, escuro, np.where(c.s < 1.01, mistura(.30, .75, suave(.35, .80, c.t)) * (1 - lombo) ** 1.6, .75))
    fio = ruido(np.stack([c.s * 6.5, c.t * 1.2, np.full(c.n, tom * 9)], 1), 1., 3)
    r = mistura(r, claro, .16 * suave(.1, .8, fio) * (c.s < 1.01))
    r = mistura(r, escuro, .30 * suave(.70, 1., c.t) + .35 * suave(.05, 0, c.t))
    return dict(cor=r, rug=M.RUG['cabelo'] + .10 * suave(.80, .95, c.z), metal=.25, alt=.0005 * fio * (c.s < 1.01))
