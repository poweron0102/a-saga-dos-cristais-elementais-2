"""Medidas da Aurélia, a Arconte Prismática, tiradas de imagens/ref_*.png. É o contrato entre as peças.

Altura 1 contando os cristais, pé em z=0, frente em -Y, lado esquerdo dela (E, o da armadura) em +X. O manto fica no lado D, em -X.
"""
import numpy as np
from atelie import curva, hexa

PARTES = ['rosto', 'cabelo', 'coroa', 'tronco', 'chapas', 'manto', 'saia', 'pernas', 'maos']
ROSTO_VISTA = (.72, .52)

COR = dict(
    pele='#F7DACF', pele_sombra='#D9A698', corado='#EC9F97', labio='#B9675F',
    cabelo='#C5BFB3', cabelo_claro='#DFDAD0', cabelo_escuro='#7F746A', sobrancelha='#9A8F82',
    branco='#F4F1F0', cilio='#2B1D22', olho='#8A8C93',
    ouro='#C99A3A', ouro_claro='#F0CB6E', ouro_escuro='#7A4E1A',
    manto='#57378A', manto_claro='#7450A8', manto_escuro='#2F1C52',
    vestido='#DEDDE8', vestido_claro='#F1F0F6', vestido_escuro='#9C96B8',
    gola='#A9A2C2', gola_clara='#C5BFDA', gola_escura='#7A7299',
    malha='#4A434C', malha_clara='#625A66', malha_escura='#2A252C', unha='#F0BBB0',
)
RUG = dict(pele=.45, cabelo=.50, pano=.80, olho=.18, metal=.38)
PANO_METAL, PANO_CLAREIA = .5, 1.0        # só no manto e na malha escura: veja `pano`, em chapa.py

# z, meia largura, y da frente, y de trás. Pele, sem nariz nem orelha.
CRANIO = np.array([
    (.598, .020, -.118, -.040), (.604, .046, -.130, .000), (.611, .066, -.139, .030), (.620, .084, -.146, .055), (.630, .098, -.150, .072), (.640, .1075, -.153, .088), (.650, .1135, -.155, .098),
    (.660, .1180, -.1565, .108), (.680, .1235, -.158, .118), (.700, .1260, -.159, .124), (.730, .1280, -.159, .128), (.760, .1285, -.158, .130), (.800, .1260, -.153, .128), (.840, .1160, -.136, .116),
    (.870, .0960, -.106, .096), (.895, .0620, -.063, .068), (.910, .0200, -.020, .030)])
OLHO = dict(x=.0710, z=.7050)
NARIZ_Z, BOCA_Z, BOCA_MEIA = .6725, .6365, .0165

PEITO = np.array([
    (.330, .0880, -.1175, .052), (.360, .0850, -.1160, .052), (.400, .0790, -.1150, .052), (.430, .0770, -.1150, .053), (.455, .0830, -.1170, .056), (.480, .0880, -.1180, .058), (.505, .0860, -.1120, .058),
    (.530, .0780, -.1010, .054), (.550, .0680, -.0890, .049), (.570, .0560, -.0770, .045), (.585, .0500, -.0710, .042)])
# z, meia largura, y da frente, y de trás do vestido
SAIA = np.array([
    (.050, .1900, -.1660, .1080), (.100, .1790, -.1620, .1020), (.150, .1650, -.1540, .0960), (.200, .1500, -.1440, .0920), (.250, .1350, -.1340, .0800), (.300, .1210, -.1260, .0680), (.350, .1040, -.1200, .0590),
    (.385, .0885, -.1150, .0530), (.420, .0740, -.1080, .0480)])
BRACO = dict(ombro=(.100, .008, .532), cotovelo=(.146, .008, .455), pulso=(.2080, .005, .3720), ponta=(.2880, .002, .2925), polegar=(.2165, -.043, .3055))
AROMEIO, ARO = (.8465, .8040), dict(w=.168, f=-.1690, b=.1580)       # altura do meio da coroa na frente e atrás; meia largura e y


def aro_z(y):
    """Altura do meio da coroa no y dado: ela é inclinada, mais alta na frente."""
    return AROMEIO[0] + (AROMEIO[1] - AROMEIO[0]) * (np.asarray(y, float) - ARO['f']) / (ARO['b'] - ARO['f'])


def contorno(tab, a, z, exp=2.2):
    """Pontos da casca de uma tabela no ângulo a (0 é +X, -90 graus a frente) e na altura z."""
    a, z = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float))
    W, F, B = np.moveaxis(curva(tab[:, 0], tab[:, 1:])(z), -1, 0)
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e, z], -1)
