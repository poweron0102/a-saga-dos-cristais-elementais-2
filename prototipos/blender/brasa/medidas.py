"""Medidas da Mestra Brasa, tiradas das imagens em `imagens/`. É o contrato entre as partes.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dela (E) em +X. Cada tabela: z, meia largura em x, y da frente, y de trás.
"""
import numpy as np
from atelie import curva, hexa

PARTES = ['rosto', 'cabelo', 'bandana', 'tronco', 'avental', 'maos', 'pernas']
ROSTO_VISTA = (.80, .46)

# ---------- cores ----------
# As escuras estão um pouco abaixo da ficha: a luz do jogo as clareia até a cor de lá.
COR = dict(
    pele='#B5764C', pele_clara='#CB8E63', pele_sombra='#8E5236', corado='#B25F41', labio='#8F4636', linha_pele='#7C3F2B',
    cabelo='#1D1518', cabelo_claro='#372A2E', cabelo_escuro='#0B0708', sobrancelha='#1A1113',
    olho='#5A3018', pupila='#24120C', branco='#F5EFE8', cilio='#2B1614', fuligem='#2E2320',
    bandana='#EB7819', bandana_clara='#F5932F', bandana_escura='#A84812',
    regata='#1D1F38', regata_clara='#2C2F50', regata_escura='#0D0E1B',
    avental='#5A544D', avental_claro='#736C63', avental_escuro='#38332F', botao='#B08D4A',
    calca='#425763', calca_clara='#587080', calca_escura='#23303A',
    bota='#3B2D28', bota_clara='#594640', bota_escura='#1E1512', sola='#231A17',
    luva='#372A22', luva_clara='#54422F', luva_escura='#1B130E', punho='#D9C6A0', punho_escuro='#9C8660',
)
# Aspereza dos materiais, igual à dos protagonistas.
RUG = dict(pele=.45, cabelo=.58, pano=.80, couro=.56, bota=.54, olho=.18, metal=.34)
CABELO_METAL = .35         # cabelo preto: sem isto o brilho do jogo o deixa marrom
PANO_METAL, PANO_CLAREIA = .5, 1.10      # pano escuro: veja as medidas da Íris

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz, orelha nem cabelo
    (.6225, .030, -.0990, -.030), (.632, .060, -.1130, .000), (.640, .0765, -.1200, .020), (.650, .0905, -.1260, .045), (.660, .1010, -.1305, .062), (.670, .1090, -.1335, .078),
    (.685, .1180, -.1355, .095), (.700, .1245, -.1365, .106), (.720, .1305, -.1375, .120), (.740, .1350, -.1380, .130), (.760, .1380, -.1390, .138), (.800, .1400, -.1415, .146),
    (.840, .1390, -.1420, .148), (.870, .1345, -.1395, .145), (.900, .1250, -.1310, .137), (.920, .1130, -.1196, .125), (.940, .0920, -.0973, .105), (.957, .0600, -.0613, .075), (.968, .0180, .0000, .030)])
OLHO = dict(x=.0735, z=.745)             # centro do olho E
NARIZ_Z, BOCA_Z, BOCA_MEIA = .7020, .6705, .0385      # ponta do nariz; meio da linha da boca; canto da boca

# Massa do cabelo por baixo dos gomos, só atrás das orelhas. Embaixo ela encosta na gola.
CABELO = np.array([
    (.622, .070, .028, .120), (.632, .110, .030, .158), (.645, .154, .040, .184), (.665, .189, .056, .208), (.695, .208, .066, .229), (.730, .217, .070, .240), (.770, .213, .070, .236), (.800, .199, .066, .224), (.830, .172, .058, .204), (.856, .140, .050, .180)])

# ---------- corpo ----------
TRONCO = np.array([  # regata
    (.395, .0960, -.0790, .0560), (.420, .0915, -.0790, .0520), (.440, .0890, -.0790, .0490), (.455, .0885, -.0800, .0480), (.475, .0895, -.0850, .0500), (.500, .0930, -.0920, .0540), (.520, .0925, -.0920, .0560),
    (.540, .0890, -.0860, .0565), (.560, .0845, -.0770, .0555)])
AVENTAL_SAIA = np.array([  # superfície de fora do pano: z, meia largura, y da frente, y da beira
    (.418, .0880, -.1010, -.046), (.390, .0900, -.1060, -.047), (.350, .0945, -.1105, -.050), (.300, .0995, -.1150, -.053), (.260, .1030, -.1175, -.055), (.226, .1050, -.1190, -.056)])
CALCA = np.array([  # contorno do quadril inteiro, até o gancho
    (.425, .0860, -.0700, .0500), (.400, .1035, -.0730, .0620), (.380, .1130, -.0745, .0705), (.360, .1200, -.0755, .0775), (.340, .1255, -.0765, .0805), (.320, .1290, -.0770, .0795), (.300, .1310, -.0775, .0735), (.284, .1320, -.0780, .0670)])
GANCHO_Z = .284
CANELA = np.array([  # perna E da calça: z, x de dentro, x de fora, y da frente, y de trás
    (.262, .0022, .1320, -.0785, .0610), (.240, .0040, .1325, -.0800, .0595), (.222, .0062, .1375, -.0820, .0610), (.206, .0085, .1395, -.0825, .0645), (.187, .0065, .1310, -.0755, .0585), (.172, .0100, .1365, -.0700, .0630),
    (.160, .0085, .1395, -.0740, .0700), (.148, .0100, .1330, -.0725, .0660), (.137, .0180, .1200, -.0560, .0560)])

# Lado E; o D é espelho.
BRACO = dict(ombro=(.084, .005, .551), cotovelo=(.150, .006, .476), pulso=(.226, .003, .380), ponta=(.306, .001, .286), polegar=(.236, -.060, .311))


def _anel(tab, z, n, exp):
    f = curva(tab[:, 0], tab[:, 1:])
    z = np.atleast_1d(np.asarray(z, float))
    m = f(z)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(a), np.sin(a)          # 0 é +X; -90 graus é a frente
    e = 2 / exp
    cx, cy = np.sign(c) * np.abs(c) ** e, np.sign(s) * np.abs(s) ** e
    return np.stack([m[:, :1] * cx, ((m[:, 1] + m[:, 2]) / 2)[:, None] + ((m[:, 2] - m[:, 1]) / 2)[:, None] * cy, np.repeat(z[:, None], n, 1)], -1)


def anel_cranio(z, n=32):
    return _anel(CRANIO, z, n, 2.15)


def anel_cabelo(z, n=48):
    return _anel(CABELO, z, n, 2.5)


def anel_tronco(z, n=32):
    return _anel(TRONCO, z, n, 2.2)
