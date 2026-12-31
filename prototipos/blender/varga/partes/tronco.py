"""Peitoral, gola, pescoço, cintura, cinto e mangas."""
from atelie import *
import medidas as M
from partes.chapa import aco, pano, placa, sem_tampa_solta, tinta_placa

FRENTE = -np.pi / 2
BAIXO = curva([0, .030, .060, .0965], [.4030, .4110, .4230, .4370])          # borda de baixo do peitoral, por x, na frente
SOB_BUSTO = curva([0, .025, .055, .080, .0965], [.4830, .4720, .4640, .4690, .4770])
BUSTO = dict(x=.044, z=.512, largo=.034, alto=.027, salta=.0105)
CINTO_Z = curva([0, .05, .10], [.3850, .3880, .4000])          # meio do cinto, por x; atrás ele fica no alto


def colunas():
    x = np.array([0, .0045, .014, .028, .043, .058, .072, .084])
    a = np.r_[-np.arccos((x / .0975) ** 1.1), np.radians([-20, 0, 22, 45, 68, 90])]
    return np.r_[a, np.pi - a[-2:0:-1]]


def superficie_peito(a, z, sai=0.):
    P = M.contorno(M.PEITO, a, z)
    x, y = P[..., 0], P[..., 1]
    zs = SOB_BUSTO(np.abs(x))
    na_frente = suave(.15, -.35, np.sin(a))
    d2 = lambda s: ((x - s * BUSTO['x']) / BUSTO['largo']) ** 2 + ((z - BUSTO['z']) / BUSTO['alto']) ** 2
    seio = BUSTO['salta'] * (np.exp(-d2(1)) + np.exp(-d2(-1))) * na_frente * suave(zs - .001, zs + .010, z)
    quina = .0035 * np.exp(-(np.abs(x) / .007)) * na_frente * suave(zs, zs - .012, z)
    c = M.contorno(M.PEITO, a, z)
    N = normaliza((c - (0, -.022, 0)) * (1, 1, 0))
    P = P + N * np.broadcast_to(sai, x.shape)[..., None]
    P[..., 1] -= seio + quina
    P[..., 0] += np.sign(x) * .25 * seio * suave(0, .05, np.abs(x))
    return P


def peitoral():
    a = colunas()
    x = np.abs(M.contorno(M.PEITO, a, .505)[:, 0])
    frente = suave(.25, -.25, np.sin(a))
    zb = mistura(.4340, BAIXO(x), frente)
    zs = mistura(.4720, SOB_BUSTO(x), frente)
    zt = mistura(.5900, .5830 + .30 * np.maximum(x - .02, 0), frente)
    p, q = (lambda t: zb + .013 + (zs - zb - .013) * t), (lambda t: zs + (zt - zs) * t)
    linhas = [(zb + .014, -.013, -1), (zb + .0005, -.0030, -.3), (zb + .0008, .0040, .2), (zb + .0085, .0046, .8), (zb + .0120, .0002, 1), (p(.30), 0, 1.3), (p(.70), 0, 1.7), (zs - .0030, 0, 1.92), (zs, .0004, 2.),
              (zs + .0028, .0034, 2.1), (q(.09), .0034, 2.2), (q(.20), .003, 2.4), (q(.34), .002, 2.6), (q(.48), .001, 2.8), (q(.64), 0, 3.), (zt, 0, 3.4)]
    A = [superficie_peito(a, z, s) for z, s, _ in linhas]
    n = len(a)
    r = loft('peitoral', A, corte=int(np.argmax(np.sin(a))), tinta=tinta_peitoral, dens=1.15, cor=M.COR['aco'])
    meio = np.minimum(np.abs(a - a[0]), 2 * np.pi - np.abs(a - a[0]))
    r.st = np.stack([np.tile(meio, len(linhas)), np.repeat([l[2] for l in linhas], n)], 1)[r.L]
    r.costura |= {tuple(sorted((n + j, n + (j + 1) % n))) for j in range(n)}
    return r


def gorjal():
    """Chapa do colo, por cima do peitoral, com a ponta no meio."""
    def S(u, v):
        a = np.radians(-196 + 212 * u)
        x = np.abs(M.contorno(M.PEITO, a, .585)[..., 0])
        alto, baixo = .5870 + .30 * np.maximum(x - .02, 0), .5515 + .42 * np.sqrt(x ** 2 + .015 ** 2) - .42 * .015
        z = alto + (np.minimum(baixo, alto - .012) - alto) * v
        return superficie_peito(a, z, .0062)
    return placa('gorjal', S, 13, 1, (0, -.02, .57), esp=.008, raio=.006, tinta=tinta_placa, cor=M.COR['aco'])


def ombros():
    """Farda entre o peitoral e a gola: fecha o vão que se vê de cima."""
    a = np.linspace(0, 2 * np.pi, 20, endpoint=False) + np.pi / 2
    A = []
    for z, w, yf, yb, sobe in ((.565, .076, -.082, .048, 0), (.584, .070, -.077, .047, .004), (.594, .060, -.075, .044, .010), (.598, .050, -.066, .038, .014)):
        s = np.sin(a)
        A.append(np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * s, z + sobe * (s + 1) / 2 - .008 * np.maximum(-s, 0)], 1))
    return loft('farda_ombros', A, tinta=tinta_manga, dens=.5, cor=M.COR['farda'])


def pescoco():
    A = []
    for z, w, yf, yb in ((.585, .044, -.058, .034), (.605, .040, -.055, .032), (.622, .0375, -.053, .031), (.640, .0370, -.054, .033), (.668, .0390, -.050, .040)):
        a = np.linspace(0, 2 * np.pi, 18, endpoint=False) + np.pi / 2
        A.append(np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * np.sin(a), np.full(18, z)], 1))
    return loft('pescoco', A, tinta=tinta_pescoco, cor=M.COR['pele'])


def gola():
    """Gola alta, aberta em V na frente. Cada anel é a seção dela; os anéis dão a volta no pescoço."""
    n = 21
    t = np.linspace(-1, 1, n)
    t = np.sign(t) * np.abs(t) ** .85
    baixo, cima = np.pi / 2 + t * np.radians(177.5), np.pi / 2 + t * np.radians(136)
    # Embaixo e em cima as seções andam ângulos diferentes: é o que abre o V.
    def anel(a, w, yf, yb, zf, zb):
        s = np.sin(a)
        return np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * s, zf + (zb - zf) * (s + 1) / 2], 1)
    B, C = anel(baixo, .0560, -.0745, .0420, .5880, .6080), anel(cima, .0500, -.0740, .0400, .6290, .6560)
    perfil = [(0, .0030), (.45, .0036), (.90, .0036), (1.0, .0012), (1.0, -.0024), (.90, -.0040), (0, -.0040)]
    eixo = np.array((0, -.016, 0))
    A = []
    for i in range(n):
        N = normaliza(((B[i] + C[i]) / 2 - eixo) * (1, 1, 0))
        A.append([B[i] + (C[i] - B[i]) * k + N * s for k, s in perfil])
    p = loft('gola', A, (True, True), corte=6, tinta=tinta_gola, cor=M.COR['gola']).para_fora()
    alt = np.array([k for k, _ in perfil])
    d = np.linalg.norm(np.diff(C, axis=0), axis=1)
    s = np.r_[0, np.cumsum(d)]
    da_ponta = np.minimum(s, s[-1] - s) * 1000
    p.st = np.vstack([np.stack([np.repeat(da_ponta, 7), np.tile(alt, n) + np.tile([0, 0, 0, 0, 2, 2, 2], n)], 1), [(0, 0), (0, 0)]])[p.L]
    return sem_tampa_solta(p, 7)


def cinto():
    """Tira de couro com beira arredondada, na altura do quadril."""
    a = np.linspace(0, 2 * np.pi, 20, endpoint=False) + np.pi / 2
    tab = np.array([(.36, .0915, -.1010, .0560), (.385, .0890, -.1010, .0555), (.41, .0865, -.1000, .0550)])
    A = []
    for dz, s in ((-.0140, -.004), (-.0165, .0010), (-.0125, .0040), (0, .0046), (.0125, .0040), (.0165, .0010), (.0140, -.004)):
        x = np.abs(M.contorno(tab, a, .385)[:, 0])
        P = M.contorno(tab, a, CINTO_Z(x) + dz)
        A.append(P + normaliza((P - (0, -.022, 0)) * (1, 1, 0)) * s)
    p = loft('cinto', A, corte=0, tinta=tinta_couro, cor=M.COR['couro']).para_fora()
    p.st = np.stack([np.tile(np.linspace(0, 1, 20, endpoint=False), 7), np.repeat([-1.2, -1, -.76, 0, .76, 1, 1.2], 20)], 1)[p.L]
    y = -.1085
    # Ponta solta do cinto, à esquerda dela.
    ponta = mecha('cinto_ponta', [(.014, y - .0010, .3850), (.032, y + .0040, .3840), (.0455, y + .0085, .3815)], [(0, .0145), (.75, .0145), (.93, .0110), (1, .0050)], .0030, (0, -1, 0), n=8, volta=8, forma=3, ponta=(False, False), tinta=tinta_couro, cor=M.COR['couro'])
    ponta.st = np.stack([ponta.st[:, 1], np.zeros(len(ponta.st))], 1)
    return [p, sem_tampa_solta(ponta, 8)]


def fivela():
    """Aro quadrado de canto redondo e o pino."""
    n = 20
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 4
    q = lambda r: np.stack([np.sign(np.cos(a)) * np.abs(np.cos(a)) ** .5 * r[0], np.sign(np.sin(a)) * np.abs(np.sin(a)) ** .5 * r[1]], 1)
    fora_, dentro = q((.0205, .0205)), q((.0135, .0132))
    y = -.1105
    def anel(xz, f):
        return np.stack([xz[:, 0] + .001, y + f + 1.6 * xz[:, 0] ** 2 * 3, xz[:, 1] + .3850], 1)
    A = [anel(fora_, .004), anel(fora_, -.0010), anel(mistura(fora_, dentro, .25), -.0038), anel(mistura(fora_, dentro, .75), -.0038), anel(dentro, -.0010), anel(dentro, .004)]
    aro = loft('fivela', A, tinta=tinta_fivela, cor=M.COR['fivela'])
    N = normaliza(np.cross(A[2][1] - A[2][0], A[3][0] - A[2][0]))
    aro = aro if N[1] < 0 else aro.virar()
    pino = mecha('fivela_pino', [(-.0190, y - .0010, .3850), (-.0100, y - .0050, .3850), (.0010, y - .0045, .3850)], .0030, .0026, (0, -1, 0), n=5, volta=8, forma=2, ponta=(False, False), tinta=tinta_fivela, cor=M.COR['fivela'])
    return [aro, sem_tampa_solta(pino, 8)]


def eixo_antebraco():
    a, b = np.array(M.BRACO['cotovelo']), np.array(M.BRACO['pulso'])
    T = normaliza(b - a)
    fr = np.array((0, -1., 0))
    fr = normaliza(fr - T * fr.dot(T))
    return b, T, fr, np.cross(T, fr)


def manga():
    """Do ombro, dentro do peitoral, até o punho, dentro da braçadeira. O pano sobra e dobra no cotovelo."""
    b, T, _, _ = eixo_antebraco()
    pts = [(.070, .009, .566), M.BRACO['ombro'], (.137, .011, .512), M.BRACO['cotovelo'], b - T * .070, b - T * .020]
    n, m = 12, 16
    C = trilha(pts, n)
    t = np.linspace(0, 1, n)
    _, B, N = quadros(C, (0, -1, 0))
    r = curva([0, .18, .36, .50, .60, .68, .80, 1], [.036, .042, .0405, .0420, .0445, .0410, .0310, .0270])(t)
    a = np.linspace(0, 2 * np.pi, m, endpoint=False)
    A = []
    for i in range(n):
        dobra = suave(.30, .45, t[i]) * suave(.74, .62, t[i])
        onda = .0030 * dobra * np.sin(t[i] * 46 + 1.1 * np.sin(a) + 1.6 * np.cos(a))
        A.append(C[i] + ((r[i] + onda) * np.cos(a))[:, None] * B[i] + ((r[i] + onda) * np.sin(a))[:, None] * N[i])
    return sem_tampa_solta(loft('manga_E', A, (True, True), corte=4, tinta=tinta_manga, cor=M.COR['farda']), m, 11)


# ---------- pintura ----------
def tinta_peitoral(c):
    meio, v = c.s, c.t
    friso = suave(.02, .15, v) * suave(.98, .86, v)
    frente = suave(.02, -.02, c.y)
    sulco = np.maximum.reduce([np.exp(-((v - 1.02) / .07) ** 2), np.exp(-((v - 1.97) / .06) ** 2) * frente, .5 * np.exp(-(meio / .035) ** 2) * suave(1.95, 1.85, v) * suave(.9, 1.05, v) * frente])
    r = aco(c, friso + .25 * np.exp(-((v - 2.13) / .10) ** 2) * frente, sulco)
    r['cor'] = mistura(r['cor'], hexa(M.COR['aco_escuro']) * .5, .8 * suave(0, -.3, v))
    return r


def tinta_pescoco(c):
    r = pintura_base(c, M.COR['pele'], '#F9DCC8', M.COR['pele_sombra'], sombra=.55, mancha=.012)
    return dict(cor=mistura(r, hexa('#BF7F6A'), .75 * suave(.606, .626, c.z)), rug=M.RUG['pele'])


def tinta_gola(c):
    v = c.t % 2
    fora_ = c.t < 1.5
    linha = fora_ * np.exp(-((np.minimum((1 - v) * 40, c.s) - 6.) / 1.1) ** 2)
    r = pano(c, 'gola', .9 * linha, .5 * (c.t > 1.5))
    r['alt'] = .0006 * linha
    return r


def tinta_couro(c):
    beira = np.abs(c.t)
    r = pintura_base(c, M.COR['couro'], M.COR['couro_claro'], M.COR['couro_escuro'], luz=.45, sombra=.75, mancha=.04, freq=26)
    r = mistura(r, hexa(M.COR['couro_claro']), .45 * suave(.7, .95, beira) * suave(1.15, 1., beira))
    r = mistura(r, hexa(M.COR['couro_escuro']), .5 * np.exp(-((beira - .62) / .08) ** 2))
    return dict(cor=r, rug=M.RUG['couro'])


def tinta_fivela(c):
    return dict(cor=pintura_base(c, M.COR['fivela'], '#D8CDBD', '#5E5349'), rug=.36, metal=1.)


def tinta_manga(c):
    n = ruido(c.P, 22, 5)
    r = pano(c, 'farda', .16 * suave(0, .8, n), .14 * suave(0, -.8, n))
    return r


def construir():
    m = manga()
    return [peitoral(), gorjal(), ombros(), pescoco(), gola(), *cinto(), *fivela(), m, m.espelho()]
