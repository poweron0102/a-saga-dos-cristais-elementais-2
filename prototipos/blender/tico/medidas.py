"""Medidas do Tico, tiradas de imagens/ref_frente, ref_lado e ref_costas. É o contrato entre as partes.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dele (E) em +X.
"""
import numpy as np
from atelie import curva

PARTES = ['rosto', 'cabelo', 'oculos', 'tronco', 'maos', 'pernas']
ROSTO_VISTA = .745, .56

# ---------- cores ----------
COR = dict(
    pele='#F2C2A4', pele_clara='#FAD8C2', pele_sombra='#D69478', corado='#EC9478', sarda='#C27A5E',
    cabelo='#67402A', cabelo_claro='#85553A', cabelo_escuro='#3A2016', sobrancelha='#43241A',
    branco='#F6F4F1', cilio='#2C1A16', aro='#2E2A30', aro_claro='#58525E', aro_escuro='#17141A',
    camisa='#4F8F68', camisa_clara='#74AD87', camisa_escura='#2E5C44',
    couro='#6B4030', couro_claro='#8A5842', couro_escuro='#3C2018', cordao='#A98A66', cordao_escuro='#5E452E', ilho='#8C6A4E',
    bermuda='#B08A4C', bermuda_clara='#CBA766', bermuda_escura='#77562A',
    meia='#CDB088', meia_clara='#E0CAA6', meia_escura='#94754E',
    bota='#523A2E', bota_clara='#745443', bota_escura='#2A1A14', sola='#33211A',
    dente='#FBF9F4', boca='#4A2420', boca_linha='#A3604F', labio='#C46E5C',
)
# Aspereza dos materiais, perto da dos protagonistas; cabelo e couro um pouco mais foscos, porque em tom escuro o brilho vira giz.
RUG = dict(pele=.45, cabelo=.76, pano=.80, couro=.54, bota=.42, olho=.18, aro=.34, dente=.30)
CABELO_METAL = .25        # em cor escura o brilho do sol vira giz claro; com um pouco de metal ele pega o castanho

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz, orelha nem cabelo: z, meia largura, y da frente, y de trás
    (.5430, .034, -.128, -.066), (.5490, .054, -.1405, -.056), (.5580, .073, -.1500, -.044), (.5700, .0905, -.1580, -.030), (.5850, .1085, -.1640, -.010), (.6050, .1240, -.1680, .014),
    (.6250, .1330, -.1685, .040), (.6450, .1370, -.1665, .066), (.6650, .1390, -.1640, .086), (.6900, .1400, -.1620, .103), (.7300, .1405, -.1635, .117), (.7700, .1395, -.1650, .124),
    (.8100, .1345, -.1610, .123), (.8500, .1230, -.1470, .114), (.8850, .1020, -.1210, .094), (.9100, .0740, -.0870, .068), (.9300, .0200, -.0200, .020)])
OLHO = dict(x=.0742, z=.6842)
NARIZ_Z = .6500
BOCA_Z, BOCA_MEIA = .5890, .0668                 # meio da boca pintada e canto
ORELHA = dict(raiz=(.1290, .0020, .6560), dorso=(.1790, .0600, .6600), meia_alt=.0470)
OCULOS = dict(x=.0783, z=.6888, raio=.0600, esp=.0062, y=-.1622, giro=11.)       # centro do aro E, vira 11 graus para fora

# ---------- corpo ----------
PESCOCO = dict(c=(0, -.0080), raio=(.0320, .0350))
COLETE = np.array([  # parede de fora: z do lado, z da frente, z de trás, meia largura, y da frente, y de trás
    (.3280, .3280, .3340, .1100, -.1030, .0830), (.3450, .3450, .3450, .1083, -.1035, .0815), (.3700, .3700, .3700, .1040, -.1020, .0765), (.4000, .4000, .4000, .0990, -.0975, .0735),
    (.4300, .4300, .4300, .0945, -.0915, .0720), (.4600, .4600, .4600, .0895, -.0815, .0700), (.4850, .4800, .4850, .0860, -.0725, .0665), (.5050, .4960, .5040, .0838, -.0640, .0600),
    (.5170, .5070, .5180, .0790, -.0560, .0530), (.5240, .5150, .5270, .0690, -.0500, .0470), (.5290, .5210, .5330, .0560, -.0450, .0420)])

# Lado E; o D é espelho.
BRACO = dict(ombro=(.0820, .0140, .4760), cotovelo=(.1590, .0165, .4040), pulso=(.2165, .0170, .3520), ponta=(.3010, .0190, .2660), polegar=(.2255, -.0330, .2790))
MANGA = dict(barra=(.1500, .0165, .4170), boca=(.1735, .0170, .3890))          # onde a dobra da manga começa e acaba, no eixo do braço
PERNA = dict(quadril=(.0560, .0020, .2900), joelho=(.0610, -.0020, .1750), tornozelo=(.0625, .0000, .0650))


def anel(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo: 0 é o lado E, -90 graus a frente."""
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)
