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

# ---------- o combo do martelo e o contra-ataque ----------
# A mão direita segura o martelo: em corpo.json, `mao_direita` é "ferramenta" nestes movimentos.
# Em 1 e 2 as pernas quase não mexem, porque ele bate correndo. No 3 o corpo inteiro desce.

# 1. Batida: curta, da direita para a esquerda, com o escudo encolhido junto ao peito.
JUNTO = dict(maoE=(.215, -.110, .470), dedoE=(-.15, -.80, .45), palmaE=(-.80, -.10, -.50), cotE=(1, .6, -.2), fechaE=.85)
golpe_1 = Clipe('golpe_1', .44, [
    (0, dict(JUNTO)),
    (.07, dict(JUNTO, corpo=(-.008, .012, -.038), peito=(-4, 0, -30), coluna=(0, 0, -12), maoD=(-.285, -.050, .575), cajado=(-.45, .15, .95), cotD=(-1, .5, -.3), cabeca=(-4, 0, 26))),
    (.14, dict(JUNTO, corpo=(.006, -.022, -.052), peito=(10, 0, 20), coluna=(8, 0, 10), maoD=(-.110, -.285, .500), cajado=(-.05, -1, .42), cotD=(-1, .1, -.5), cabeca=(-10, 0, -20))),
    (.21, dict(JUNTO, corpo=(.010, -.024, -.052), peito=(9, 0, 34), coluna=(8, 0, 14), maoD=(-.020, -.255, .480), cajado=(.70, -.72, .30), cotD=(-1, -.1, -.5), cabeca=(-9, 0, -32))),
    (.44, dict(JUNTO))], parte=GUARDA, impacto=.14, legenda='Golpe 1: batida')

# 2. Varrida: volta pelo outro lado, com o braço aberto, e passa por toda a frente dele.
ABERTO = dict(maoE=(.245, -.020, .480), dedoE=(.25, -.70, .20), palmaE=(-.70, .20, -.60), cotE=(1, .8, -.2), fechaE=.85)
golpe_2 = Clipe('golpe_2', .54, [
    (0, dict(JUNTO, peito=(6, 0, 26), coluna=(6, 0, 10), maoD=(-.030, -.245, .490), cajado=(.70, -.70, .20), cotD=(-1, -.1, -.5), cabeca=(-8, 0, -24))),
    (.09, dict(JUNTO, corpo=(.012, .004, -.052), quadril=(4, 0, -4), peito=(4, 0, 40), coluna=(6, 0, 18), maoD=(.010, -.215, .500), cajado=(.95, -.20, .30), cotD=(-1, -.1, -.4), cabeca=(-8, 0, -42))),
    (.19, dict(ABERTO, corpo=(0, -.026, -.062), peito=(12, 0, -2), coluna=(10, 0, 0), maoD=(-.150, -.300, .465), cajado=(-.02, -1, .36), cotD=(-1, .1, -.4), cabeca=(-14, 0, 2))),
    (.27, dict(ABERTO, corpo=(-.012, -.012, -.060), quadril=(4, 0, -24), peito=(8, 0, -40), coluna=(6, 0, -18), maoD=(-.300, -.130, .470), cajado=(-.95, -.30, .10), cotD=(-1, .5, -.3), cabeca=(-8, 0, 40))),
    (.35, dict(ABERTO, corpo=(-.012, -.008, -.056), quadril=(4, 0, -24), peito=(7, 0, -42), coluna=(6, 0, -18), maoD=(-.300, -.105, .480), cajado=(-.95, .05, .22), cotD=(-1, .5, -.3), cabeca=(-7, 0, 40))),
    (.54, dict(JUNTO))], parte=GUARDA, impacto=.19, legenda='Golpe 2: varrida')

# 3. Marretada: estica por cima da cabeça e desaba com o corpo todo.
BAIXO = dict(corpo=(0, -.020, -.120), quadril=(14, 0, -8), coluna=(20, 0, 4), peito=(18, 0, 6), cabeca=(-30, 0, -2), peE=(.090, -.185, .060), peD=(-.095, .085, .085), pisaD=(24, -24), maoE=(.265, .010, .500), dedoE=(.45, -.40, .55), palmaE=(-.60, -.40, -.50), cotE=(1, .8, 0), fechaE=.85)
golpe_3 = Clipe('golpe_3', .84, [
    (0, dict(JUNTO)),
    (.18, dict(JUNTO, corpo=(0, .020, .010), peito=(-16, 0, -12), coluna=(-10, 0, -4), maoD=(-.185, -.040, .765), cajado=(.05, .55, .85), cotD=(-1, -.3, .1), maoE=(.190, -.200, .560), cabeca=(6, 0, 12), peE=(.086, -.140, .085), pisaE=(-14, 8))),
    (.25, dict(JUNTO, corpo=(0, .016, .014), peito=(-15, 0, -10), coluna=(-9, 0, -3), maoD=(-.175, -.070, .770), cajado=(.05, .35, 1), cotD=(-1, -.3, .1), maoE=(.200, -.180, .560), cabeca=(4, 0, 10), peE=(.086, -.165, .090), pisaE=(-14, 8))),
    (.35, dict(BAIXO, maoD=(-.110, -.290, .420), cajado=(.02, -.93, .36), cotD=(-1, .1, -.3))),
    (.41, dict(BAIXO, corpo=(0, -.020, -.112), maoD=(-.110, -.286, .432), cajado=(.02, -.90, .44), cotD=(-1, .1, -.3))),
    (.54, dict(BAIXO, corpo=(0, -.020, -.116), maoD=(-.110, -.288, .424), cajado=(.02, -.92, .39), cotD=(-1, .1, -.3))),
    (.84, dict(JUNTO))], parte=GUARDA, impacto=.35, legenda='Golpe 3: marretada')

# Contra-ataque: o escudo sai do peito e empurra para a frente, com o ombro atrás dele.
ATRAS_D = dict(maoD=(-.265, .030, .480), cajado=(-.35, .30, .90), cotD=(-1, .8, -.2))
contra = Clipe('contra', .56, [
    (0, dict(JUNTO)),
    (.05, dict(ATRAS_D, corpo=(0, .020, -.060), peito=(4, 0, 22), coluna=(4, 0, 8), maoE=(.090, -.170, .530), dedoE=(-.95, -.20, .15), palmaE=(-.15, .95, -.10), cotE=(1, -.2, -.2), fechaE=.85, cabeca=(-6, 0, -22))),
    (.13, dict(ATRAS_D, corpo=(-.006, -.050, -.080), quadril=(12, 0, -20), peito=(8, 0, -16), coluna=(10, 0, -8), maoE=(.045, -.270, .530), dedoE=(-.95, -.20, .15), palmaE=(-.15, .95, -.10), cotE=(1, -.3, -.4), fechaE=.85, cabeca=(-20, 0, 38), peE=(.080, -.215, .060), peD=(-.090, .110, .090), pisaD=(30, -24))),
    (.28, dict(ATRAS_D, corpo=(-.006, -.046, -.078), quadril=(12, 0, -20), peito=(8, 0, -15), coluna=(10, 0, -8), maoE=(.047, -.267, .530), dedoE=(-.95, -.20, .15), palmaE=(-.15, .95, -.10), cotE=(1, -.3, -.4), fechaE=.85, cabeca=(-20, 0, 36), peE=(.080, -.215, .060), peD=(-.090, .110, .090), pisaD=(30, -24))),
    (.56, dict(JUNTO))], parte=GUARDA, impacto=.13, legenda='Contra-ataque com o escudo')

CLIPES = [esquiva, golpe_1, golpe_2, golpe_3, contra]
