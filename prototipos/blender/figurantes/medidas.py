"""Medidas comuns dos figurantes. É o contrato entre as peças: qualquer uma encaixa em qualquer outra porque todas saem daqui.

Altura 1, pé em z=0, frente em -Y, lado esquerdo do boneco (E) em +X. Tabelas: z, meia largura em x, y da frente, y de trás.
De dentro para fora, no corpo: pernas < tronco < extras. Da cintura para baixo, pernas < MOLDE < roupa que balança.
Na cabeça: crânio < cabelo (até CABELO_ESP acima da linha do chapéu) < chapéu (CHAPEU_ESP).
"""
import numpy as np
from atelie import curva

# Crânio: de z .74 para cima é igual em todos, senão cabelo e chapéu não encaixam. Abaixo disso cada rosto tem o seu queixo.
CRANIO_ALTO = [(.740, .1350, -.1380, .130), (.760, .1380, -.1390, .138), (.800, .1400, -.1415, .146), (.840, .1390, -.1420, .148), (.870, .1345, -.1395, .145), (.900, .1250, -.1310, .137),
               (.920, .1130, -.1196, .125), (.940, .0920, -.0973, .105), (.957, .0600, -.0613, .075), (.968, .0180, .0000, .030)]
QUEIXO_Z = (.6225, .632, .640, .650, .660, .670, .685, .700, .720)
QUEIXO_Y = ((-.0990, -.030), (-.1130, .000), (-.1200, .020), (-.1260, .045), (-.1305, .062), (-.1335, .078), (-.1355, .095), (-.1365, .106), (-.1375, .120))
CENTRO = np.array((0, .004, .800))          # de onde saem os raios que assentam cabelo e chapéu no crânio
CABELO_ESP, CHAPEU_ESP = .020, .027

# ---------- corpo ----------
TRONCO = np.array([  # camisa justa: a superfície que todas as roupas de cima cobrem
    (.335, .1120, -.0860, .0760), (.360, .1080, -.0850, .0710), (.385, .1020, -.0830, .0640), (.410, .0965, -.0810, .0590), (.440, .0935, -.0815, .0560), (.470, .0950, -.0845, .0570), (.500, .0975, -.0860, .0590),
    (.525, .0960, -.0835, .0585), (.550, .0865, -.0750, .0530), (.572, .0670, -.0630, .0440), (.588, .0530, -.0560, .0350), (.600, .0470, -.0530, .0310)])
# Molde da simulação: a forma que as pernas empurram. Toda roupa comprida fica por fora dele, toda perna por dentro. Não vai para o jogo.
MOLDE = np.array([
    (.0500, .1660, -.1340, .1210), (.1000, .1620, -.1310, .1190), (.1500, .1570, -.1270, .1150), (.2000, .1500, -.1210, .1100), (.2500, .1420, -.1130, .1020), (.3000, .1320, -.1010, .0930),
    (.3350, .1210, -.0920, .0840), (.3600, .1130, -.0870, .0750), (.3850, .1040, -.0840, .0660)])
CALCA = np.array([  # quadril, até o gancho
    (.400, .0900, -.0720, .0520), (.380, .0960, -.0740, .0560), (.360, .1020, -.0760, .0620), (.340, .1080, -.0780, .0680), (.320, .1140, -.0790, .0720), (.300, .1180, -.0800, .0710), (.284, .1200, -.0800, .0660)])
GANCHO_Z = .284
CANELA = np.array([  # perna E: z, x de dentro, x de fora, y da frente, y de trás
    (.262, .0022, .1210, -.0800, .0600), (.240, .0045, .1215, -.0800, .0580), (.215, .0075, .1235, -.0800, .0580), (.190, .0095, .1235, -.0770, .0580), (.165, .0095, .1260, -.0730, .0620), (.145, .0120, .1230, -.0680, .0620), (.137, .0180, .1150, -.0560, .0540)])

# Lado E; o D é espelho.
BRACO = dict(ombro=(.092, .006, .548), cotovelo=(.157, .012, .4700), pulso=(.2255, .006, .3805), ponta=(.3000, .003, .2870), polegar=(.2345, -.0560, .3090))
OLHO_X, OLHO_Z = .0720, .7450
# Quem é largo abre o braço no ombro: graus (E, D) com `largo` 1, só no braço que pende. Vai para clipes.json como `abre`, e o jogo aplica.
ABRE = {**{m: (14., 14.) for m in ('parada', 'andar', 'correr', 'susto', 'tedio', 'apontar', 'dar_de_ombros')},
        **{m: (0., 14.) for m in ('conversa', 'conversa_brava', 'acenar', 'rir')}}          # o braço E está erguido: girar levaria a mão ao rosto
ABRE_EXTRA = {'bolsa': (1.5, 0.)}        # a mão E passa por fora da bolsa: soma a `largo` no lado E


def abre(p):
    """Quanto cada braço (E, D) de uma pessoa do combos.json abre, em partes de ABRE."""
    x = [ABRE_EXTRA.get(o.split('__')[1], (0., 0.)) for o in p['pecas'] if o.startswith('extra__')]
    return [p.get('largo', 0.) + sum(q[i] for q in x) for i in (0, 1)]


RUG = dict(pele=.48, cabelo=1., pano1=.88, pano2=.88, couro=.72, metal=.38, fixo=.35)
# No shader do jogo (skin.wesl) o brilho do sol é branco e a parte de metal o tinge com a cor do material. Com .7 o alto do cabelo não fica com mancha cinza.
METAL = dict(metal=1., cabelo=.7)
REGIOES = ('pele', 'cabelo', 'pano1', 'pano2', 'couro', 'metal', 'fixo')
COR = dict(pele='#F3EFEC', pele_clara='#FFFFFF', pele_sombra='#C2A096', corado='#F0A497', unha='#FFF4EE')       # para maos.py


def anel(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo: 0 é o lado E, -90 graus a frente."""
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def casca(tab, a, z, folga=0., exp=2.2):
    """Pontos do contorno de uma tabela, nos ângulos a e alturas z (que se combinam), afastados `folga` para fora."""
    a, z, folga = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float), np.asarray(folga, float))
    W, F, B = np.moveaxis(curva(tab[:, 0], tab[:, 1:])(z), -1, 0)
    return np.concatenate([anel(W + folga, F - folga, B + folga, a, exp), z[..., None]], -1)
