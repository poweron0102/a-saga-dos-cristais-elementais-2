"""Medidas da Íris, tiradas das imagens em prototipos/tripo/iris/imagens. É o contrato entre as peças.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dela (E) em +X. Cada tabela: z, meia largura em x, y da frente, y de trás.
"""
import numpy as np
from atelie import curva, hexa

# ---------- cores ----------
COR = dict(
    pele='#F0C6AE', pele_sombra='#D79A85', corado='#EE9E8C', labio='#B5594F',
    cabelo='#1E6371', cabelo_claro='#4A95A1', cabelo_escuro='#0E3C49', sobrancelha='#154752',
    olho='#172A35', pupila='#0B1014', branco='#F6F4F1', cilio='#241A1C',
    vestido='#13313F', vestido_claro='#1F4556', vestido_escuro='#081E29', faixa='#8DA7AF',
    couro='#5A3D30', couro_claro='#7A5644', couro_escuro='#38251C', metal='#B98A48',
    sapato='#2B2729', unha='#1F5B66', corda='#EFE6D2',
)
# Aspereza dos materiais, igual à dos protagonistas (Mine e Rudeus).
RUG = dict(pele=.45, cabelo=.43, pano=.80, couro=.48, sapato=.42, olho=.18, metal=.32)

PANO_METAL = .5          # no pano escuro o brilho do jogo vira giz bege; com meio metal ele pega a cor do pano
PANO_CLAREIA = 1.14      # devolve ao pano a luz que o metal tira

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz, orelha nem cabelo
    (.620, .026, -.088, -.030), (.628, .054, -.098, .000), (.640, .080, -.107, .030), (.660, .104, -.1165, .065), (.680, .118, -.1210, .090), (.700, .1265, -.1230, .110),
    (.720, .1315, -.1225, .125), (.740, .1345, -.1205, .135), (.780, .1370, -.1190, .148), (.820, .1355, -.1150, .150), (.860, .1270, -.1030, .140), (.900, .1070, -.0790, .115),
    (.930, .0760, -.0450, .080), (.950, .0200, .0000, .030)])
CABELO = np.array([  # contorno de fora do cabelo, medido nas três vistas (abaixo de 0,80 a frente é só lateral)
    (.580, .120, -.020, .131), (.600, .152, -.030, .166), (.620, .172, -.040, .182), (.640, .184, -.050, .190), (.660, .194, -.060, .193), (.700, .191, -.070, .192), (.740, .186, -.080, .191),
    (.780, .1835, -.135, .190), (.800, .1835, -.1414, .190), (.820, .1825, -.1465, .190), (.840, .1800, -.1485, .188), (.860, .1760, -.1475, .185), (.880, .1700, -.1425, .180),
    (.900, .1620, -.1350, .172), (.920, .1515, -.1250, .163), (.940, .1370, -.1100, .1485), (.960, .1160, -.0960, .128), (.980, .0820, -.0660, .098), (1.00, .0100, .0050, .025)])
OLHO = dict(x=.0715, z=.736, meia_larg=.036, meia_alt=.0345, iris=(.0245, .0300))   # centro do olho E; a íris fica no centro
NARIZ_Z, BOCA_Z, BOCA_MEIA = .6925, .6645, .027          # ponta do nariz; meio da linha da boca; canto da boca (sobe até z .669)

# ---------- corpo ----------
TRONCO = np.array([  # vestido por baixo do corpete
    (.385, .1010, -.082, .072), (.410, .0880, -.073, .062), (.430, .0800, -.068, .057), (.450, .0770, -.066, .055), (.470, .0800, -.068, .056), (.490, .0880, -.072, .060),
    (.510, .0920, -.073, .062), (.530, .0900, -.066, .060), (.550, .0780, -.056, .054), (.565, .0540, -.045, .045), (.572, .0430, -.040, .040)])
FOLGA_CORPETE = .009     # espessura do corpete por fora do TRONCO
CORPETE = dict(topo_lado=.528, topo_bico=.522, topo_seio=.549, base_lado=.405, base_bico=.377)    # alturas da borda
SAIA = np.array([  # superfície média, sem as pregas
    (.115, .2060, -.158, .165), (.140, .2030, -.1545, .162), (.160, .2000, -.1500, .160), (.180, .1950, -.1455, .157), (.200, .1900, -.1410, .151), (.220, .1840, -.1370, .1455),
    (.240, .1780, -.1325, .139), (.260, .1710, -.1280, .133), (.280, .1640, -.1230, .127), (.300, .1570, -.1180, .120), (.320, .1485, -.1130, .113), (.340, .1400, -.1070, .106),
    (.360, .1300, -.1000, .0965), (.380, .1180, -.0915, .0865), (.400, .1000, -.0800, .0730), (.415, .0860, -.0710, .0610)])

# Lado E; o D é espelho.
BRACO = dict(ombro=(.080, -.004, .542), cotovelo=(.150, -.002, .474), pulso=(.2145, -.010, .378), ponta=(.300, -.014, .306), polegar=(.228, -.055, .316))
MANGUITO = dict(comeca=.655, acaba=1.0, raio=(.0345, .0275), esp=.004)
PERNA = dict(quadril=(.052, .000, .365), joelho=(.056, -.003, .210), tornozelo=(.060, .004, .055), raios=(.054, .044, .032))
SAPATO = dict(x=.0605, meia_larg=.0385, y=(-.087, .038), alto_tras=.054, alto_frente=.036, sola=.008)
LIRA = dict(centro=(.108, -.081, .335), altura=.150, largura=.110)       # no quadril E, em frente à saia


def _anel(tab, z, n, exp):
    f = curva(tab[:, 0], tab[:, 1:])
    z = np.atleast_1d(np.asarray(z, float))
    m = f(z)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(a), np.sin(a)          # 0 é +X; -90° é a frente
    e = 2 / exp
    cx, cy = np.sign(c) * np.abs(c) ** e, np.sign(s) * np.abs(s) ** e
    y0 = (m[:, 1] + m[:, 2]) / 2
    # A maior largura fica no meio entre frente e costas.
    return np.stack([m[:, :1] * cx, y0[:, None] + ((m[:, 2] - m[:, 1]) / 2)[:, None] * cy, np.repeat(z[:, None], n, 1)], -1)


def anel_cranio(z, n=32):
    return _anel(CRANIO, z, n, 2.15)


def anel_cabelo(z, n=48):
    return _anel(CABELO, z, n, 2.15)


def anel_tronco(z, n=32):
    return _anel(TRONCO, z, n, 2.2)


def anel_saia(z, n=64):
    return _anel(SAIA, z, n, 2.0)


def pele(nome):
    return hexa(COR[nome])
