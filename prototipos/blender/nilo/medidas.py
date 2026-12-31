"""Medidas do Nilo, tiradas de imagens/ref_frente, ref_lado e ref_costas. É o contrato entre as partes.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dele (E) em +X.
"""
import numpy as np
from atelie import curva

PARTES = ['rosto', 'bigode', 'cabelo', 'chapeu', 'tronco', 'jardineira', 'maos', 'pernas']        # a vara sai à parte: --partes vara --nome nilo_vara
ROSTO_VISTA = .745, .56

# ---------- cores ----------
COR = dict(
    pele='#D9A079', pele_clara='#E9B892', pele_sombra='#A9654C', corado='#CF7657', nariz='#CC6553', linha_pele='#9A5442', labio='#A95A47', boca='#7E3A2E',
    cabelo='#D2C7BE', cabelo_claro='#E6DED6', cabelo_escuro='#9D8B86',
    olho='#2E1A20', olho_claro='#5F3F42', olho_escuro='#1C0F14',
    palha='#DDA54C', palha_clara='#EDBE6C', palha_escura='#A26E2F', palha_baixo='#B27D3A',
    faixa='#74402E', faixa_clara='#8E553F', faixa_escura='#472216',
    camisa='#E7D6B4', camisa_clara='#F3E7CC', camisa_escura='#B79C7E',
    punho='#37707F', punho_claro='#4F8B98', punho_escuro='#1F4553',
    azul='#286788', azul_claro='#397B9A', azul_escuro='#143A51',
    cinto='#5E3A2D', cinto_claro='#7C513F', cinto_escuro='#331C16', ouro='#D3A145', ouro_claro='#F0CC78', ouro_escuro='#8A5E22',
    bota='#56382F', bota_clara='#704C40', bota_escura='#2E1B17', sola='#3B2520',
)
# Aspereza dos materiais. Cabelo e palha bem foscos: com menos, o sol da vitrine os deixa com cara de plástico.
RUG = dict(pele=.50, cabelo=.82, palha=.88, faixa=.80, pano=.82, couro=.56, bota=.52, olho=.16, metal=.36)

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz, orelha nem cabelo: z, meia largura, y da frente, y de trás. Acima de 0,83 fica dentro do chapéu
    (.5215, .0350, -.1000, -.0350), (.5265, .0700, -.1190, -.0100), (.5330, .0940, -.1360, .0120), (.5400, .1105, -.1475, .0300), (.5500, .1275, -.1595, .0550), (.5600, .1395, -.1680, .0770),
    (.5700, .1493, -.1738, .0970), (.5800, .1570, -.1780, .1130), (.6000, .1680, -.1840, .1390), (.6200, .1760, -.1865, .1570), (.6400, .1815, -.1870, .1695), (.6600, .1852, -.1870, .1780),
    (.6800, .1876, -.1865, .1835), (.7000, .1888, -.1865, .1870), (.7400, .1895, -.1868, .1895), (.7800, .1880, -.1868, .1890), (.8000, .1855, -.1850, .1865), (.8200, .1810, -.1805, .1815),
    (.8400, .1740, -.1710, .1745), (.8600, .1640, -.1580, .1655), (.8800, .1510, -.1420, .1535), (.9000, .1350, -.1230, .1380), (.9200, .1130, -.0990, .1170), (.9400, .0800, -.0660, .0860), (.9500, .0400, -.0280, .0480)])
OLHO = dict(x=.0750, z=.7105, rx=.0186, rz=.0278)
NARIZ_Z = .6790
BOCA_Z, BOCA_MEIA = .6012, .0360

# ---------- chapéu ----------
# A imagem de lado pede 13 graus; com 16,5 os olhos aparecem sob a aba na câmera do jogo, que olha de 42 graus.
CHAPEU = dict(c=(0, .0220, .8160), graus=16.5)          # centro da aba, a meia espessura; quanto a frente sobe


def eixos_do_chapeu():
    """Centro, para a frente e para cima do chapéu."""
    t = np.radians(CHAPEU['graus'])
    return np.array(CHAPEU['c']), np.array((0, -np.cos(t), np.sin(t))), np.array((0, np.sin(t), np.cos(t)))


# ---------- corpo ----------
PESCOCO = dict(c=(0, -.0080), raio=(.0490, .0520))
CORPO = np.array([  # pano da camisa: z do lado, z da frente, z de trás, meia largura, y da frente, y de trás
    (.3400, .3400, .3400, .1200, -.1030, .0880), (.3800, .3800, .3800, .1180, -.1010, .0860), (.4100, .4080, .4100, .1140, -.0985, .0845), (.4350, .4320, .4350, .1100, -.0945, .0830),
    (.4580, .4520, .4580, .1060, -.0890, .0795), (.4780, .4680, .4780, .1010, -.0825, .0745), (.4940, .4800, .4960, .0930, -.0755, .0685), (.5060, .4890, .5110, .0810, -.0695, .0620),
    (.5145, .4960, .5220, .0680, -.0640, .0560), (.5200, .5020, .5310, .0560, -.0590, .0500), (.5230, .5075, .5350, .0480, -.0550, .0460)])
CALCA = np.array([  # quadril: z, meia largura, y da frente, y de trás
    (.3700, .1240, -.1060, .0900), (.3400, .1262, -.1080, .0912), (.3290, .1280, -.1094, .0924), (.3150, .1328, -.1142, .0962), (.3000, .1342, -.1122, .0980), (.2800, .1347, -.1065, .0948), (.2600, .1341, -.0965, .0872), (.2450, .1332, -.0835, .0775), (.2305, .1328, -.0750, .0700)])
GANCHO_Z = .2305
PERNA = np.array([  # z, x de dentro, x de fora, y da frente, y de trás
    (.2200, .0088, .1330, -.0732, .0680), (.2080, .0075, .1352, -.0718, .0692), (.2000, .0068, .1360, -.0728, .0700), (.1930, .0080, .1345, -.0715, .0690), (.1860, .0110, .1290, -.0670, .0650), (.1780, .0155, .1230, -.0610, .0600)])

# Lado E; o D é espelho.
BRACO = dict(ombro=(.0950, .0110, .4600), cotovelo=(.1758, .0110, .4047), pulso=(.2350, .0110, .3560), ponta=(.3225, .0125, .2700), polegar=(.2500, -.0470, .2880))
CINTO = dict(z=(.3552, .3500, .3482), meia_alt=.0212, W=.1335, F=-.1135, B=.0982)           # altura do lado, da frente e de trás


def anel(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo: 0 é o lado E, -90 graus a frente."""
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)
