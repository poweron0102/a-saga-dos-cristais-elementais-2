"""Exemplo de movimento próprio. Copie para a pasta de trabalho e troque.

Escrito nas medidas da Mine, com a mesma sintaxe de prototipos/tripo/mine/ferramentas/clipes.py.
Nome repetido substitui o movimento da Mine.
"""
from poses import Clipe
from clipes import GUARDA

CLIPES = [
    # Bate com a ferramenta: arma atrás da cabeça, desce, treme no impacto e volta.
    Clipe('martelar', .70, [
        (0, {}),
        (.22, dict(corpo=(0, .010, -.030), peito=(-12, 0, -22), coluna=(-6, 0, -8), maoD=(-.215, -.020, .690), cajado=(-.10, .55, .85), cotD=(-1, .1, -.5), maoE=(.150, -.200, .470), cabeca=(4, 0, 18))),
        (.34, dict(corpo=(0, -.014, -.070), peito=(16, 0, 18), coluna=(14, 0, 8), maoD=(-.090, -.275, .420), cajado=(.05, -1, -.05), cotD=(-1, .3, -.4), maoE=(.190, -.120, .430), cabeca=(-8, 0, -14))),
        (.42, dict(corpo=(0, -.012, -.064), peito=(13, 0, 16), coluna=(12, 0, 7), maoD=(-.092, -.270, .436), cajado=(.05, -1, .10), cotD=(-1, .3, -.4), maoE=(.190, -.120, .435), cabeca=(-7, 0, -12))),
        (.70, {})], laco=True, parte=GUARDA, impacto=.34, legenda='Martelar'),
]
