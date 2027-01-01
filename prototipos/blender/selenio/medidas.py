"""Medidas do Arquimago Selênio, tiradas de imagens/ref_*.png. É o contrato entre as partes.

Altura 1, pé em z=0, frente em -Y, lado esquerdo dele (E) em +X. Tabelas: z, meia largura em x, y da frente, y de trás.
"""
import numpy as np
from atelie import curva, hexa

PARTES = ['rosto', 'pelos', 'barba', 'capuz', 'runa', 'tunica', 'mangas', 'maos', 'pernas']
ROSTO_VISTA = (.76, .56)

COR = dict(
    pele='#E3B08C', pele_clara='#F2CBA9', pele_sombra='#B87660', corado='#D9806A', labio='#B0655A', linha_pele='#A2604E', unha='#EDC2A8',
    pelo='#DCDDE5', pelo_claro='#EFF0F4', pelo_escuro='#9894AA',
    branco='#F3F1F1', cilio='#3A2A33', olho='#857A94',
    roxo='#47366C', roxo_claro='#604C8E', roxo_escuro='#251A41', avesso='#2A1D45', avesso_escuro='#120B22',
    ouro='#C99A3A', ouro_claro='#E6BE62', ouro_escuro='#7E5719',
    runa='#FF4FC8', runa_luz='#FF3CBC', bota='#302C35', bota_clara='#4C4752', bota_escura='#17141B', sola='#211D26',
)
RUG = dict(pele=.50, pelo=.86, pano=.92, ouro=.50, bota=.70, olho=.18)
PANO_METAL, OURO_METAL = .35, .45

# ---------- cabeça ----------
CRANIO = np.array([  # pele, sem nariz; as orelhas ficam sob a barba e o capuz e não existem
    (.640, .030, -.118, -.030), (.650, .056, -.131, .000), (.665, .084, -.142, .030), (.685, .104, -.150, .060), (.710, .118, -.156, .085), (.740, .126, -.160, .100),
    (.780, .1295, -.163, .110), (.820, .1295, -.1645, .112), (.860, .1220, -.1590, .108), (.890, .1080, -.1450, .098), (.915, .0850, -.1180, .080), (.935, .0520, -.0700, .050), (.945, .0150, -.0200, .020)])
OLHO = dict(x=.0610, z=.8010)
NARIZ_Z, BOCA_Z, BOCA_MEIA = .7580, .7010, .0240

# ---------- túnica ----------
TUNICA = np.array([
    (.088, .2010, -.1950, .1560), (.120, .1955, -.1880, .1475), (.160, .1870, -.1815, .1385), (.200, .1775, -.1750, .1295), (.240, .1680, -.1690, .1205), (.280, .1585, -.1635, .1120), (.320, .1500, -.1580, .1050),
    (.360, .1425, -.1530, .0990), (.400, .1360, -.1485, .0930), (.440, .1300, -.1440, .0880), (.480, .1245, -.1385, .0840), (.510, .1200, -.1310, .0820), (.540, .1130, -.1180, .0795), (.570, .1030, -.1040, .0745),
    (.600, .0860, -.0820, .0660), (.625, .0660, -.0600, .0530), (.645, .0500, -.0450, .0400)])

# Lado E; o D é espelho. O pulso sai na boca da manga.
BRACO = dict(ombro=(.110, .000, .555), cotovelo=(.205, -.003, .470), pulso=(.2850, -.0070, .4020), ponta=(.3610, -.0070, .2860))


def anel(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo: 0 é o lado E, -90 graus a frente."""
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def contorno(tab, a, z, exp=2.2):
    """Pontos da casca de uma tabela no ângulo a (0 é +X, -90 graus a frente) e na altura z."""
    a, z = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float))
    W, F, B = np.moveaxis(curva(tab[:, 0], tab[:, 1:])(z), -1, 0)
    return np.concatenate([anel(W, F, B, a, exp), z[..., None]], -1)
