"""Roupas de cima. Todo tronco traz as mangas e as mãos, e cobre a cintura das pernas até z .34."""
from atelie import *
import medidas as M
from partes.roupa import *

JUSTO = (.338, .362, .390, .425, .465, .510, .545, .572, .590, .600)
prega = lambda c: .30 * suave(.47, .40, c.z) * (np.sin(np.arctan2(c.x, -c.y) * 7 + 1) * .5 + .5) ** 4          # dobras leves na cintura
MANGA_SOLTA = [(.0, .030), (.10, .040), (.22, .0440), (.38, .0420), (.52, .0385), (.66, .0385), (.80, .0400), (.90, .0385), (.945, .0300), (.955, .0270)]


def gola(mat, z=.5925, W=.0530, F=-.0600, B=.0390, r=.0115, **k):
    return por(mat, [rolo('gola', volta_toda(16), W, F, B, z, r, inclina=.10, tinta=tinta(mat, .5), **k)])


def camisa():
    """Camisa de manga comprida e colete amarrado."""
    abre = curva([.33, .47, .50, .54, .575, .60], [3, 4, 9, 20, 32, 38])
    zs = (.336, .352, .385, .420, .455, .490, .520, .548, .570, .586)
    A = []
    for z in zs:
        a = -np.pi / 2 + np.radians(np.linspace(float(abre(z)), 360 - float(abre(z)), 21))
        A.append(M.casca(ROUPA, a, z, .0095 - .0035 * suave(.53, .58, z)))
    A = [A[0] * (.93, .93, 1) + (0, 0, .020)] + A + [A[-1] * (.90, .90, 1)]
    A = np.array(A)
    # A beira da frente vira para dentro, para o colete ter espessura.
    b0, b1 = A[:, 0] * (.90, .93, 1) + (0, .0, 0), A[:, -1] * (.90, .93, 1)
    colete = loft('colete', np.concatenate([b0[:, None], A, b1[:, None]], 1), fecha=False, tinta=tinta('pano1', .7, prega))
    colete = colete if colete.volume() > 0 else colete.virar()
    camisa = corpo('corpo', (.430, .470, .500, .530, .555, .576, .592, .600), .0010, M.TRONCO, tinta=tinta('pano2', .7))
    fio = []
    for z in (.385, .415, .445):
        for s in (1, -1):
            p0, p1 = (M.casca(ROUPA, np.radians(-90 + s * q), zz, .0120) for q, zz in ((-7, z - .010), (7, z + .010)))
            fio.append(mecha('cordao', [p0, p1], .0028, .0028, (0, -1, 0), n=2, volta=5, ponta=(False, False)))
    return [*por('pano1', [colete]), *por('pano2', [camisa, *pares([manga(MANGA_SOLTA, tinta=tinta('pano2', .7))])]), *gola('pano2', W=.0560, F=-.0640, B=.0420, r=.0125), *por('couro', [junta('cordao', fio)], .4), *mao()]


def casaco():
    """Casaco grosso de inverno, com pelo na gola, nos punhos e na barra."""
    gomo = lambda a, z: .0125 + .0035 * np.abs(np.sin((z - .265) * np.pi / .052)) - .003 * suave(.56, .59, z)
    zs = (.262, .290, .317, .343, .369, .395, .421, .447, .473, .499, .525, .551, .575, .592)
    risca = lambda c: np.maximum(.55 * suave(.0045, .0, np.abs(c.x)) * (c.y < 0), .40 * (1 - np.abs(np.sin((c.z - .265) * np.pi / .052))) ** 3)
    c = corpo('corpo', zs, gomo, tinta=tinta('pano1', .7, risca))
    m = manga([(.0, .036), (.10, .048), (.20, .0520), (.30, .0480), (.38, .0510), (.48, .0480), (.58, .0500), (.68, .0450), (.78, .0480), (.88, .0430), (.95, .0330)], tinta=tinta('pano1', .7))
    pelo = lambda reg: tinta(reg, .6, lambda c: .25 * (ruido(c.P, 95., 2) > .15))
    punho = tubo_braco('punho', [(.845, .034), (.850, .052), (.885, .0585), (.925, .0570), (.955, .048), (.960, .030)], tinta=pelo('pano2'))
    W, F, B = curva(ROUPA[:, 0], ROUPA[:, 1:])(np.array(.262))
    barra = rolo('barra', volta_toda(), W + .0125, F - .0125, B + .0125, .262, .0200, seis=6, lombo=.16, tinta=pelo('pano2'))
    golinha = rolo('gola', volta_toda(18), .0820, -.0720, .0560, .5740, .0300, seis=6, lombo=.22, inclina=.16, tinta=pelo('pano2'))
    return [*por('pano1', [c, *pares([m])]), *por('pano2', [barra, golinha, *pares([punho])]), *por('couro', [botoes('botao', (.330, .395, .460, .520), .0175, .0085)], .4), *mao()]


def avental():
    """Camisa de manga arregaçada e avental de couro da Ordem."""
    c = corpo('corpo', JUSTO, lambda a, z: .004 * suave(.40, .33, z), tinta=tinta('pano1', .7, prega))
    meia = curva([.200, .250, .350, .395, .425, .455, .500, .548], [64, 76, 80, 74, 58, 42, 36, 30])
    av = chapa('avental', meia, (.200, .235, .270, .305, .340, .380, .425, .455, .500, .548), lambda a, z: .0070 + .011 * suave(.35, .27, z), .0060, avesso=.30, cols=9, tinta=tinta('couro', .7, lambda c: .30 * (np.sin(np.arctan2(c.x, -c.y) * 6) * .5 + .5) ** 6 * suave(.40, .30, c.z)))
    bolso = chapa('avental_bolso', lambda z: 19., (.262, .285, .312, .322), lambda a, z: .0130 + .011 * suave(.35, .27, z), .0050, cols=5, tinta=tinta('couro', .7))
    faixa = cinto('cinto', .404, .0125, .0110, .55, tinta=tinta('couro', .6))
    alcas = []
    P = [M.casca(ROUPA, np.radians(-90 + 25), .540, .010), (.050, -.058, .586), (.055, -.010, .604), (.046, .040, .588), (.022, .066, .530), (-.012, .070, .455), (-.030, .068, .408)]
    cima = normaliza(np.array(trilha(P, 8)) - (0, -.005, .50))
    alca = mecha('alca_E', P, .0105, .0042, cima, n=8, volta=6, forma=3., ponta=(False, False), tinta=tinta('couro', .5))
    bot = bola('botao_E', np.array(P[0]) + (0, -.005, .002), (.0085, .0055, .0085), 8, 3)
    m = manga([(.0, .030), (.10, .040), (.22, .0450), (.36, .0430), (.48, .0405), (.56, .0400), (.58, .0300)], tinta=tinta('pano1', .7))
    dobra = tubo_braco('punho', [(.525, .030), (.530, .0430), (.570, .0470), (.620, .0425), (.628, .0280)], tinta=tinta('pano1', .5))
    return [*por('pano1', [c, *pares([m, dobra])]), *por('couro', [av, bolso, faixa, *pares([alca])]), *por('metal', pares([bot]), .4), *gola('pano1', W=.0560, F=-.0640, B=.0420), *mao(False)]


def tunica():
    """Parte de cima da túnica do Conclave, de manga larga. Com pernas__tunica fecha a túnica inteira."""
    c = corpo('corpo', JUSTO, lambda a, z: .0050 + .005 * suave(.40, .34, z), tinta=tinta('pano1', .7, prega))
    sino = [(.0, .032), (.12, .0420), (.28, .0450), (.45, .0450), (.62, .0500), (.78, .0580), (.90, .0650), (.955, .0680), (.96, .0600), (.86, .0520), (.70, .0400)]
    m = tubo_braco('manga', sino, cols=12, tinta=tinta('pano1', .8))
    barra = tubo_braco('punho', [(.875, .0625), (.885, .0680), (.920, .0705), (.965, .0725), (.972, .0690), (.955, .0620)], cols=12, tinta=tinta('pano2', .5))
    tira = chapa('tira', lambda z: 9. + 5 * float(suave(.45, .58, z)), (.336, .365, .395, .430, .470, .510, .550, .585), lambda a, z: .0045 + .005 * suave(.40, .34, z), .0045, cols=4, tinta=tinta('pano2', .4))
    faixa = cinto('faixa', .376, .0100, .0140, .55, tinta=tinta('pano2', .5))
    return [*por('pano1', [c, *pares([m])]), *por('pano2', [tira, faixa, *pares([barra])]), *gola('pano2', W=.0560, F=-.0640, B=.0420, r=.0110), *mao()]


def couraca():
    """Couraça de guarda sobre gibão acolchoado, parente da armadura da Varga."""
    losango = lambda c: .55 * np.maximum(np.abs(np.sin(np.arctan2(c.x, -c.y) * 7 + c.z * 62)), np.abs(np.sin(np.arctan2(c.x, -c.y) * 7 - c.z * 62))) ** 14
    c = corpo('corpo', (.282, .300, .325, .350, .385, .415), lambda a, z: .0060 + .004 * suave(.34, .29, z), tinta=tinta('pano1', .7, losango))
    alto = corpo('corpo_alto', (.545, .572, .590, .602), .0015, M.TRONCO, tinta=tinta('pano1', .7))
    bojo = lambda a, z: .0090 + .0100 * np.clip(-np.sin(a), 0, 1) ** 2 * np.exp(-((z - .495) / .045) ** 2) - .0020 * suave(.55, .57, z)
    quina = lambda c: .35 * suave(.004, 0, np.abs(c.x)) * (c.y < 0)
    peito = corpo('peitoral', (.402, .415, .445, .475, .505, .535, .562), bojo, tinta=tinta('metal', .6, quina))
    aba = cinto('peitoral_aba', .407, .0125, .0085, .7, tinta=tinta('metal', .4))
    borda = rolo('peitoral_gola', volta_toda(), .0830, -.0800, .0600, .5630, .0085, inclina=.10, tinta=tinta('metal', .4))
    couro = cinto('cinto', .380, .0110, .0120, .5, tinta=tinta('couro', .5))
    fiv = bola('fivela', M.casca(ROUPA, -np.pi / 2, .380, .017), (.0150, .0045, .0125), 4, 2)
    fiv.V[:-2] = (fiv.V[:-2] - fiv.V[:-2].mean(0)) @ np.array([[.7071, 0, .7071], [0, 1, 0], [-.7071, 0, .7071]]) + fiv.V[:-2].mean(0)
    o = np.array(M.BRACO['ombro'])
    ombreira = []
    for d, r in ((0., (.046, .050, .032)), (.028, (.042, .048, .027))):
        b = bola('ombreira_E', o + np.array((.014, -.002, .004)) + np.array((.66, .03, -.75)) * d, r, 9, 3, tinta=tinta('metal', .6))
        ombreira.append(b)
    m = manga([(.0, .030), (.10, .040), (.25, .0425), (.42, .0410), (.58, .0395), (.72, .0385), (.80, .0300)], tinta=tinta('pano1', .7))
    brac = tubo_braco('punho', [(.690, .030), (.695, .0430), (.730, .0450), (.820, .0420), (.920, .0385), (.965, .0410), (.970, .0290)], tinta=tinta('couro', .6))
    return [*por('pano1', [c, alto, *pares([m])]), *por('metal', [peito, aba, borda, fiv, *pares([junta('ombreira_E', ombreira)])]), *por('couro', [couro, *pares([brac])]), *gola('pano1', W=.0530, F=-.0610, B=.0390), *mao()]


def sueter():
    """Suéter de lã com gola alta e uma listra larga."""
    malha = lambda c: .28 * (np.sin(np.arctan2(c.x, -(c.y + .01)) * 26) * .5 + .5) ** 2
    zs = (.322, .330, .352, .385, .415, .442, .472, .500, .530, .553, .574, .590, .600)
    c = corpo('corpo', zs, lambda a, z: .0105 - .003 * suave(.50, .58, z) + .003 * np.exp(-((z - .345) / .02) ** 2), tinta=tinta('pano1', .7, malha))
    c.mat = lambda q, st: 'pano2' if .4421 < q[2] < .4999 else 'pano1'
    c.dens = .6
    m = manga([(.0, .031), (.10, .042), (.22, .0465), (.40, .0445), (.58, .0425), (.74, .0430), (.86, .0425), (.90, .030)], tinta=tinta('pano1', .7, lambda c: .0 * c.x))
    punho = tubo_braco('punho', [(.845, .030), (.850, .0390), (.890, .0405), (.955, .0365), (.960, .027)], tinta=tinta('pano1', .6))
    alta = [rolo('gola', volta_toda(16), .0540, -.0610, .0400, .5960, .0170, inclina=.10, tinta=tinta('pano1', .5, lambda c: .4 * (np.sin(np.arctan2(c.x, -c.y) * 22) * .5 + .5) ** 2))]
    return [c, *por('pano1', [*pares([m, punho]), *alta]), *mao()]


def construir():
    r = {}
    for f in (camisa, casaco, avental, tunica, couraca, sueter):
        r['tronco__' + f.__name__] = f()
    return r
