"""Medidas da Dona Odete, tiradas de imagens/ref_*.png. É o contrato entre as partes.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dela (E) em +X. Tabelas: z, meia largura em x, y da frente, y de trás.
"""
import numpy as np
from atelie import curva, hexa

PARTES = ['rosto', 'cabelo', 'tronco', 'saia', 'avental', 'maos', 'pernas']
ROSTO_VISTA = (.76, .56)

COR = dict(
    pele='#DFA98A', pele_clara='#F0C6A8', pele_sombra='#B9765C', corado='#E0765F', labio='#B8604E', linha_pele='#9A5444', unha='#EDBBA2',
    cabelo='#B6A8AC', cabelo_claro='#CFC2C5', cabelo_escuro='#705F6A', sobrancelha='#8F8490', fita='#9D3B39', fita_clara='#B5504A', fita_escura='#5E1F24',
    olho='#4E2239', branco='#F7F0EA', cilio='#3A1A2C',
    vestido='#853A36', vestido_claro='#9A4C39', vestido_escuro='#59232A', faixa='#E08F4E', faixa_escura='#A9592F',
    creme='#EBDCBF', creme_claro='#F7EDD8', creme_escuro='#B39A7C',
    avental='#E5AB38', avental_claro='#F3C455', avental_escuro='#A86C1E',
    sapato='#352527', sapato_claro='#543F42',
    madeira='#AF5831', madeira_clara='#C9764A', madeira_escura='#6E301D', ouro='#D9A441',
)
RUG = dict(pele=.45, cabelo=.50, pano=.80, sapato=.42, olho=.18, metal=.34, madeira=.6)

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz, orelha nem cabelo
    (.5490, .026, -.118, -.062), (.5560, .050, -.1290, -.045), (.5650, .0720, -.1360, -.020), (.5760, .0890, -.1420, .010), (.5900, .1035, -.1465, .045), (.6100, .1175, -.1500, .078),
    (.6350, .1275, -.1510, .105), (.6600, .1325, -.1510, .122), (.6900, .1350, -.1520, .134), (.7300, .1355, -.1545, .140), (.7700, .1320, -.1500, .138), (.8100, .1210, -.1330, .124),
    (.8400, .1030, -.1080, .102), (.8650, .0720, -.0700, .070), (.8800, .0200, .0000, .030)])
OLHO = dict(x=.0650, z=.6770)
NARIZ_Z, BOCA_Z, BOCA_MEIA = .6450, .6080, .0440

# ---------- coque: a faixa o aperta neste plano ----------
EIXO = np.array((0, .7071, .7071))
FAIXA_C, FAIXA_R = np.array((0, .1190, .8530)), .0815
COQUE_C, COQUE_R = np.array((0, .1690, .9035)), (.1000, .0945, .0965)

# ---------- corpo: meia largura, y da frente, y de trás, z do lado, z da frente, z de trás ----------
TRONCO = np.array([
    (.0870, -.0930, .0480, .365, .365, .365), (.0900, -.0970, .0510, .385, .385, .385), (.0945, -.1060, .0550, .402, .402, .402), (.0970, -.1095, .0590, .420, .420, .420), (.0990, -.1070, .0630, .440, .440, .440),
    (.1000, -.0985, .0650, .463, .463, .463), (.0985, -.0890, .0640, .488, .486, .488), (.0930, -.0790, .0590, .512, .504, .512), (.0800, -.0715, .0500, .533, .517, .532),
    (.0620, -.0650, .0380, .547, .527, .548), (.0460, -.0610, .0270, .552, .533, .558)])
SAIA = np.array([
    (.098, .2385, -.2040, .1880), (.135, .2345, -.1985, .1850), (.165, .2280, -.1900, .1800), (.205, .2150, -.1755, .1690), (.245, .1975, -.1605, .1510), (.285, .1750, -.1455, .1320),
    (.325, .1490, -.1270, .1040), (.345, .1310, -.1150, .0880), (.365, .1090, -.1040, .0700), (.385, .0900, -.0960, .0510)])
CINTO = (.0975, -.1110, .0570)               # meia largura, frente e costas da faixa do avental
CINTO_Z = .3850, .3795, .3750                # altura do meio dela: do lado, na frente e atrás

# Lado E; o D é espelho.
BRACO = dict(ombro=(.088, .006, .515), cotovelo=(.160, .006, .4365), pulso=(.219, .006, .365), ponta=(.2985, .006, .2860), polegar=(.2300, -.0520, .2985))
PUNHO = dict(c=(.1530, .006, .4450), raio=(.0395, .0435))
SAPATO = dict(x=.0605, meia_larg=.0450, y=(-.0930, .0440), sola=.009)


def anel(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo: 0 é o lado E, -90 graus a frente."""
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def anel_cranio(z, n=32):
    m = curva(CRANIO[:, 0], CRANIO[:, 1:])(np.atleast_1d(np.asarray(z, float)))
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.stack([np.c_[anel(*q, a, 2.15), np.full(n, h)] for q, h in zip(m, np.atleast_1d(z))])


def anel_inclinado(m, a, exp=2.2):
    W, F, B, lado, frente, tras = m
    s = np.sin(a)
    return np.c_[anel(W, F, B, a, exp), lado + (np.where(s < 0, frente, tras) - lado) * s * s]
