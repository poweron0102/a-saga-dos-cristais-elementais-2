"""O que vai por cima de tudo. Cada um diz na primeira linha com que tronco serve; a tabela de verdade está em combos.json."""
from atelie import *
import medidas as M
from partes.roupa import *
from partes.chapeu import MANTO

OMBROS = np.array([  # por fora de tronco e manga de camisa: z, meia largura, frente, costas
    (.330, .1900, -.1150, .1180), (.400, .1880, -.1120, .1100), (.460, .1840, -.1120, .1020), (.505, .1740, -.1110, .0980), (.530, .1640, -.1080, .0950), (.552, .1460, -.0990, .0880), (.572, .1180, -.0870, .0760), (.592, .0900, -.0740, .0610), (.606, .0700, -.0640, .0500)])


def cachecol():
    """Todos os troncos. Uma volta grossa e uma ponta na frente."""
    tric = lambda c: .35 * (np.sin(c.z * 560 + np.arctan2(c.x, -c.y) * 9) * .5 + .5) ** 2
    a = volta_toda(18)
    v = rolo('cachecol', a, .0690, -.0740, .0530, .5930, .0195, lombo=.05, inclina=.16, tinta=tinta('pano2', .6, tric))
    P = [(.030, -.084, .586), (.040, -.1000, .560), (.046, -.1065, .515), (.046, -.1080, .465), (.045, -.1065, .425)]
    ponta = mecha('cachecol_ponta', P, [(0, .018), (.3, .024), (1, .026)], [(0, .009), (1, .0070)], (.25, -1, .1), n=7, volta=8, forma=3., ponta=(False, False), tinta=tinta('pano2', .6, tric))
    return por('pano2', [v, ponta])


def xale():
    """Camisa, suéter e túnica. Triângulo de lã sobre os ombros, com nó na frente."""
    a = volta_toda(22)
    frente = np.clip(-np.sin(a), 0, 1)
    atras = np.clip(np.sin(a), 0, 1)
    baixo = .500 + .026 * np.abs(np.cos(a)) ** 2 + .008 * frente ** 6 - .070 * atras ** 3
    A = []
    for t in (0, .22, .45, .66, .84, 1.):
        z = baixo + (.604 - baixo) * t
        A.append(M.casca(OMBROS, a, z, .0075 + .0120 * np.abs(np.cos(a)) * suave(.606, .565, z)))
    A = [A[0] * (.95, .95, 1) + (0, 0, .012), A[0] * (.975, .975, 1)] + A
    p = loft('xale', np.array(A), tinta=tinta('pano2', .7, lambda c: .30 * (np.sin(np.arctan2(c.x, -c.y) * 11) * .5 + .5) ** 4))
    p = p if p.volume() > 0 else p.virar()
    no = bola('xale_no', (0, -.116, .512), (.018, .013, .015), 8, 4)
    pt = mecha('xale_ponta_E', [(.006, -.117, .510), (.022, -.123, .490), (.030, -.120, .455)], [(0, .007), (.5, .016), (1, .004)], [(0, .006), (.5, .006), (1, .002)], (0, -1, .1), n=5, volta=6)
    return por('pano2', [p, no, *pares([pt])])


def capa():
    """Capa curta de guarda, presa por dois botões. Serve na couraça, na camisa e no suéter."""
    u = np.linspace(-118, 118, 13)
    a = np.pi / 2 + np.radians(u)
    A = []
    for z in (.345, .395, .455, .505, .540, .570, .598):
        b = np.pi / 2 + np.radians(u * (.76 + .46 * float(suave(.44, .59, z))))         # embaixo só as costas; em cima chega ao peito
        q = M.casca(OMBROS, b, z, .0150 + .012 * np.abs(np.cos(b)) * suave(.48, .53, z) * suave(.60, .57, z))
        q = q + normaliza(q * (1, 1, 0)) * (.006 * np.cos(np.radians(u * 6)) * suave(.52, .38, z))[:, None]
        A.append(q)
    fora = np.array(A)
    dentro = fora - normaliza(fora * (1, 1, 0) + 1e-9) * .0055
    n = len(u)
    B = np.concatenate([fora, dentro[:, ::-1]], 1)
    p = loft('capa', B, tinta=tinta('pano2', .7, lambda c: .35 * (np.sin(np.arctan2(c.x, c.y) * 9) * .5 + .5) ** 3 * suave(.55, .42, c.z)))
    m = 2 * n
    fim = len(A) - 1
    F = list(p.F) + [(j, m - 1 - j, m - 2 - j, j + 1) for j in range(n - 1)] + [(fim * m + j, fim * m + j + 1, fim * m + m - 2 - j, fim * m + m - 1 - j) for j in range(n - 1)]
    cost = set(p.costura) | {tuple(sorted((i * m + j, (i + 1) * m + j))) for i in range(fim) for j in (n - 1, n, m - 1)} | {tuple(sorted((l * m + j, l * m + (j + 1) % m))) for l in (0, fim) for j in range(m)}
    st = np.vstack([p.st, np.zeros((8 * (n - 1), 2))])
    p = Peca('capa', p.V, F, st, cost, tinta=p.tinta).para_fora()
    g = rolo('capa_gola', volta_toda(16), .0700, -.0690, .0500, .5960, .0150, inclina=.12, tinta=tinta('pano2', .5))
    bot = bola('capa_botao_E', (.052, -.0850, .5800), (.0125, .0070, .0125), 9, 3)
    return por('pano2', [p, g]) + por('metal', pares([bot]), .4)


def luvas():
    """Avental, camisa, suéter e couraça."""
    p = luva()
    punho = tubo_braco('luva_punho', [(.745, .028), (.750, .0440), (.775, .0480), (.850, .0465), (.925, .0440), (.965, .0320)], tinta=tinta('couro', .6))
    return por('couro', pares([p, punho]))


def bolsa():
    """Camisa, avental, suéter e túnica. Alça atravessada do ombro D ao quadril E."""
    P = [(.124, -.056, .372), (.078, -.096, .430), (.030, -.1080, .490), (-.018, -.0980, .545), (-.046, -.0700, .586), (-.056, -.014, .6075), (-.046, .036, .590), (-.010, .0680, .530), (.040, .0680, .455), (.088, .0560, .395), (.124, .028, .366)]
    C = trilha(P, 20)
    fora = normaliza(C - np.column_stack([C[:, 0] * .2, np.full(20, -.010), np.minimum(C[:, 2], .53)]))
    alca = mecha('bolsa_alca', P, .0110, .0040, fora, n=20, volta=6, forma=3., ponta=(False, False), tinta=tinta('couro', .5))
    c, r = np.array((.158, -.014, .318)), np.array((.0300, .0620, .0540))
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)

    def sec(k, s):
        e = 2 / 4.5
        return np.stack([np.full(12, k), np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e * s, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e * s], 1)
    corpo_ = loft('bolsa', c + np.array([sec(-1, .82), sec(-.55, 1), sec(.45, 1), sec(1, .86)]) * r, (True, True), tinta=tinta('couro', .7))
    aba = loft('bolsa_aba', c + np.array([sec(.30, 1.05), sec(1.0, 1.02), sec(1.28, .86)]) * r * (1, 1, .62) + (0, 0, .020), (True, True), tinta=tinta('couro', .5))
    # A bolsa encosta no quadril, um pouco caída para fora.
    R_ = np.array([[np.cos(.20), 0, np.sin(.20)], [0, 1, 0], [-np.sin(.20), 0, np.cos(.20)]])
    for p in (corpo_, aba):
        p.V = (p.V - c) @ R_ + c
    fecho = bola('bolsa_fecho', c + np.array((.0325, 0, -.002)), (.0055, .0085, .0085), 7, 3)
    return por('couro', [alca, corpo_, aba]) + por('metal', [fecho], .4)


def avental_pano():
    """Só com a saia: avental de cintura, de pano."""
    from partes.pernas import M as _
    g = lambda a, z: .0165 + .0300 * suave(.34, .09, z)
    meia = curva([.14, .18, .34, .39, .41], [42, 50, 52, 50, 48])
    av = chapa('saia_avental', meia, (.142, .170, .205, .240, .275, .310, .340, .372, .398), lambda a, z: np.where(z > .35, .0125, g(a, z)), .0045, cols=9, tinta=tinta('pano2', .7))
    faixa = cinto('cinto', .398, .0125, .0100, .55, tinta=tinta('pano2', .5))
    laco = [mecha('cinto_laco_E', [(.004, .074, .400), (.030, .094, .412), (.050, .098, .396)], [(0, .006), (.6, .014), (1, .008)], .006, (0, 1, 0), n=4, volta=6, ponta=(False, False)),
            mecha('cinto_ponta_E', [(.004, .076, .396), (.018, .096, .360), (.026, .104, .315)], [(0, .006), (1, .012)], .004, (0, 1, 0), n=4, volta=6, ponta=(False, False))]
    return por('pano2', [av, faixa, *pares(laco)])


def sopa():
    """Tigela na mão E e colher na D. Mostre só em `sentada_comer`. Modelada na pose parada: a boca da tigela olha para onde a palma olha."""
    from partes import maos
    u, v, n = maos.BASE
    centro = maos.PULSO + u * .046 - n * .030
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    roda = lambda r, h: centro - n * h + (u * np.cos(a)[:, None] + v * np.sin(a)[:, None]) * r
    tig = loft('tigela_E', np.array([roda(.024, -.004), roda(.028, .004), roda(.050, .022), roda(.060, .048), roda(.0550, .049), roda(.051, .040)]), (True, False), tinta=tinta('couro', .6))
    tig = tig if tig.volume() > 0 else tig.virar()
    caldo = loft('caldo_E', np.array([roda(.0515, .041), roda(.024, .0425)]), (False, True), tinta=lambda c: dict(cor=mistura(c.cheia('#C98A3C'), hexa('#E8BE72'), .6 * (ruido(c.P, 120., 1) > .25))))
    f = caldo.V[caldo.F[0][0]], caldo.V[caldo.F[0][1]], caldo.V[caldo.F[0][2]]
    caldo = caldo if np.cross(f[1] - f[0], f[2] - f[0]) @ -n > 0 else caldo.virar()
    # Colher: cabo atravessado na palma, concha do lado do polegar.
    c = maos.PULSO + u * .060 - n * .016
    P = [c - v * .035, c + v * .040, c + v * .075 - n * .004]
    cabo = mecha('colher_E', P, [(0, .0042), (.8, .0036), (1, .006)], .0032, -n, n=5, volta=6, ponta=(False, False), tinta=tinta('couro', .4))
    concha = bola('colher_concha_E', c + v * .088 - n * .005, (.015, .015, .015), 8, 3, tinta=tinta('couro', .4))
    q = concha.V - concha.V.mean(0)
    concha.V = c + v * .090 - n * .005 + (q @ np.array((1, 0, 0)))[:, None] * v * 1.15 + (q @ np.array((0, 1, 0)))[:, None] * u * .85 + (q @ np.array((0, 0, 1)))[:, None] * n * .45
    concha = concha.para_fora()
    return por('couro', [tig, cabo.espelho(), concha.espelho()]) + por('fixo', [caldo])


def construir():
    return {'extra__' + f.__name__: f() for f in (cachecol, xale, capa, luvas, bolsa, avental_pano, sopa)}
