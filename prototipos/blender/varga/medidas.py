"""Medidas da Capitã Varga, tiradas de imagens/ref_*.png. É o contrato entre as peças.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dela (E) em +X. A vista de lado foi recentrada no cano da bota: veja a ficha.
"""
import numpy as np
from atelie import curva, hexa

PARTES = ['rosto', 'cabelo', 'tronco', 'chapas', 'capa', 'pernas', 'maos']
ROSTO_VISTA = (.78, .50)

COR = dict(
    pele='#EFC3A6', pele_sombra='#D3937C', corado='#E99583', labio='#A9574C', cicatriz='#A85A50',
    cabelo='#20212C', cabelo_claro='#383A4C', cabelo_escuro='#0E0F16', sobrancelha='#1D1C24',
    branco='#F4F1EF', cilio='#17121A', olho='#2A2D3A',
    aco='#858C97', aco_claro='#BFC6CF', aco_escuro='#474D59',
    farda='#474754', farda_clara='#5B5B6B', farda_escura='#272731', gola='#232D4B', gola_clara='#35426A', gola_escura='#131A30',
    capa='#273D5B', capa_clara='#375072', capa_escura='#15253F', couro='#6B4029', couro_claro='#8F5B3C', couro_escuro='#3A2116',
    bota='#27262E', bota_clara='#47444D', bota_escura='#141317', fivela='#A79A8A', unha='#E9B3A0',
)
RUG = dict(pele=.45, cabelo=.52, pano=.80, couro=.48, bota=.56, olho=.18, metal=.38)
PANO_METAL, PANO_CLAREIA = .5, 1.14

# z, meia largura, y da frente, y de trás. Pele, sem nariz nem orelha.
CRANIO = np.array([
    (.632, .020, -.114, -.040), (.640, .043, -.124, .000), (.650, .064, -.132, .030), (.660, .080, -.138, .055), (.670, .092, -.142, .072), (.680, .102, -.145, .088), (.690, .1095, -.1475, .100),
    (.700, .1150, -.149, .110), (.720, .1220, -.1510, .125), (.740, .1262, -.1510, .137), (.780, .1290, -.1500, .150), (.820, .1290, -.1480, .152), (.860, .1240, -.1380, .143), (.900, .1080, -.1120, .118),
    (.930, .0800, -.0740, .085), (.950, .0250, -.0200, .040)])
CABELO = np.array([
    (.560, .135, -.120, .148), (.580, .158, -.130, .160), (.600, .176, -.140, .172), (.620, .1895, -.145, .186), (.640, .1955, -.150, .192), (.660, .1965, -.155, .194), (.680, .194, -.158, .193),
    (.700, .1900, -.160, .189), (.720, .1870, -.164, .185), (.740, .1840, -.168, .182), (.780, .1810, -.174, .181), (.800, .1805, -.177, .181), (.820, .1800, -.181, .182), (.840, .1780, -.183, .182),
    (.860, .1740, -.183, .180), (.880, .1690, -.180, .176), (.900, .1620, -.173, .168), (.920, .1520, -.163, .158), (.940, .1395, -.148, .144), (.960, .1200, -.125, .124), (.980, .0935, -.090, .094),
    (1.00, .0100, -.010, .010)])
OLHO = dict(x=.0705, z=.758)
NARIZ_Z, BOCA_Z, BOCA_MEIA = .7200, .6785, .0225

PEITO = np.array([
    (.395, .0850, -.0995, .052), (.420, .0845, -.1010, .053), (.440, .0845, -.1025, .054), (.465, .0880, -.1050, .058), (.490, .0950, -.1110, .062), (.510, .0960, -.1140, .064), (.530, .0920, -.1085, .062),
    (.555, .0850, -.0960, .057), (.580, .0750, -.0840, .051), (.600, .0620, -.0760, .047), (.615, .0560, -.0720, .045)])
BRACO = dict(ombro=(.108, .009, .560), cotovelo=(.156, .012, .474), pulso=(.2255, .009, .3805), ponta=(.2965, .004, .2880), polegar=(.2355, -.040, .3080))


def contorno(tab, a, z, exp=2.2):
    """Pontos da casca de uma tabela no ângulo a (0 é +X, -90 graus a frente) e na altura z."""
    a, z = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float))
    W, F, B = np.moveaxis(curva(tab[:, 0], tab[:, 1:])(z), -1, 0)
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e, z], -1)
