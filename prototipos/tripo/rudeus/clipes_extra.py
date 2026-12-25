"""Movimentos próprios do Rudeus, nas medidas da Mine. Nome repetido substitui o dela."""
from poses import Clipe
from clipes import GUARDA

# Mergulho de corredor: o braço direito vai à frente com a perna esquerda, o esquerdo dobra junto ao quadril.
ATRAS = dict(maoE=(.205, -.045, .405), dedoE=(-.10, -.75, -.55), palmaE=(-1, .10, .05), cotE=(.55, 1, .1), fechaE=.85)
esquiva = Clipe('esquiva', .46, [
    (0, {}),
    (.10, dict(ATRAS, corpo=(0, -.050, -.120), quadril=(26, 0, -8), coluna=(16, 0, 2), peito=(8, 0, 8), cabeca=(-34, 0, -4), peE=(.060, -.215, .095), pisaE=(-14, 0), peD=(-.055, .190, .130), pisaD=(52, 0))),
    (.26, dict(ATRAS, corpo=(0, -.050, -.110), quadril=(24, 0, -4), coluna=(14, 0, 2), peito=(8, 0, 6), cabeca=(-32, 0, -4), maoE=(.205, -.052, .412), peE=(.060, -.200, .075), pisaE=(-8, 0), peD=(-.055, .200, .140), pisaD=(56, 0))),
    (.46, {})], parte=GUARDA, vento=(0, 1.6, .1), legenda='Esquiva')
# A mão direita, escrita como se fosse a esquerda: sai em espelho. Só a mão deste clipe é usada.
FRENTE = dict(maoE=(.115, -.225, .560), dedoE=(-.35, -.75, .55), palmaE=(-.45, -.20, -.87), cotE=(1, .35, -.6), fechaE=.85)
esquiva.direita = Clipe('esquiva_direita', .46, [
    (0, {}), (.10, FRENTE), (.26, dict(FRENTE, maoE=(.118, -.220, .552))), (.46, {})], parte=GUARDA)

CLIPES = [esquiva]
