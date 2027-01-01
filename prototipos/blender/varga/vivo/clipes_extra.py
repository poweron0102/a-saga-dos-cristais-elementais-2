"""Movimentos próprios da Capitã Varga, nas medidas da Mine. Nome repetido substitui o dela.

Ela é rígida e econômica: coluna reta, pés plantados, gesto curto que começa e acaba seco.
A mão direita vem do clipe `direita`, escrito como se fosse a esquerda: sai em espelho.
"""
import duras
from poses import Clipe
import clipes
from clipes import GUARDA, JOELHOS, PLANTADO, marcha, respira, janela, cos, V

duras.ligar()

CAIDO = dict(maoE=(.200, -.058, .352), dedoE=(.06, -.16, -1.), palmaE=(-1, .05, 0), cotE=(.5, 1, .1), fechaE=.60)
CINTO = dict(maoE=(.114, -.189, .420), dedoE=(-.90, -.34, -.26), palmaE=(-.36, .93, -.08), cotE=(1, .55, 0), fechaE=.34)      # palma pousada: dedo fechado entraria na chapa
PES = dict(peE=(.080, -.052, .060), peD=(-.080, -.052, .060), pisaE=(0, 14), pisaD=(0, -14))
SENTINELA = dict(PES, peito=(-3, 0, 0), cabeca=(2, 0, 0), **CINTO)


def com(clipe, chaves=None, parte=CAIDO, extra=None):
    """Põe a mão direita: por padrão, caída ao lado do corpo."""
    clipe.direita = Clipe(clipe.nome + '_direita', clipe.dura, chaves or [(0, {})], clipe.laco, dict(SENTINELA, **parte), extra)
    return clipe


# ---------- o que mais se vê ----------
parada = com(Clipe('parada', 4.8, [
    (0, {}), (1.1, dict(cabeca=(2, 0, 11))), (2.3, dict(cabeca=(2, 0, 10))), (3.0, dict(cabeca=(2, 0, -11))), (4.1, dict(cabeca=(2, 0, -10)))],
    True, SENTINELA, respira(.8, 2), legenda='Sentinela'), extra=respira(.8, 2))

_passo = marcha(.62, .150, .046, .008, 3, corre=False)


def _marcha(p, t, f):
    """Passo de marcha: o tronco quase não torce e os braços vão retos, de punho fechado."""
    _passo(p, t, f)
    for n in ('quadril', 'coluna', 'peito'):
        p[n].z *= .45
    p['cabeca'].z *= .3
    g = cos(f)
    p['maoE'] = V((.206, -.066 + (.066 if g > 0 else .098) * g, .356 + .026 * g * g))
    p['dedoE'], p['palmaE'], p['cotE'] = V((.04, -.10 + .50 * g, -1)), V((-1, 0, 0)), V((.4, 1, .1))
    p['fechaE'] = .85


andar = Clipe('andar', .88, laco=True, parte=dict(peito=(-3, 0, 0)), extra=_marcha, velocidade=2 * .150 / (.62 * .88), legenda='Marcha')

conversa = com(Clipe('conversa', 3.4, [
    (0, {}),
    (.40, dict(maoE=(.150, -.205, .468), dedoE=(-.05, -.92, .22), palmaE=(-.70, -.10, .65), cotE=(1, .5, -.4), fechaE=.18, cabeca=(-1, 0, 3))),
    (.58, dict(maoE=(.146, -.214, .440), dedoE=(-.05, -.98, .02), palmaE=(-.70, -.10, .65), cotE=(1, .5, -.4), fechaE=.18, cabeca=(6, 0, 3), peito=(0, 0, -2))),
    (1.05, dict(maoE=(.150, -.208, .456), dedoE=(-.02, -.94, .14), palmaE=(-.70, -.10, .65), cotE=(1, .5, -.4), fechaE=.20, cabeca=(1, 0, 2))),
    (1.55, dict(cabeca=(2, 0, 0))), (2.3, dict(cabeca=(1, 3, -4))), (2.75, dict(cabeca=(6, 0, 0)))],
    True, SENTINELA, respira(.7, 2), legenda='Conversa, gesto curto'), extra=respira(.7, 2))

# ---------- da guarda ----------
BATE = dict(maoE=(.016, -.207, .505), dedoE=(-.94, -.24, .22), palmaE=(-.22, .97, -.05), cotE=(1, .1, -.15), fechaE=1.)
continencia = com(Clipe('continencia', 2.0, [
    (0, {}), (.18, dict(peito=(-2, 0, -4))), (.30, dict(peito=(-6, 0, 3), cabeca=(5, 0, -2))), (.46, dict(peito=(-5, 0, 2), cabeca=(9, 0, -1))), (.95, dict(peito=(-5, 0, 2), cabeca=(3, 0, -1))), (1.45, dict(peito=(-5, 0, 2), cabeca=(2, 0, 0))), (2.0, {})],
    parte=dict(SENTINELA, **CAIDO), impacto=.30, legenda='Continência: punho no peito'),
    [(0, {}), (.18, dict(maoE=(.110, -.235, .480), dedoE=(-.70, -.55, .30), palmaE=(-.30, .90, 0), cotE=(1, .3, -.2), fechaE=1.)), (.30, BATE), (.36, dict(BATE, maoE=(.017, -.208, .505))), (1.45, BATE), (1.60, dict(maoE=(.050, -.235, .485), dedoE=(-.80, -.45, .10), palmaE=(-.40, .90, 0), fechaE=1.)), (1.76, dict(maoE=(.150, -.190, .430), dedoE=(-.30, -.60, -.60), palmaE=(-.8, .5, 0), fechaE=.8)), (2.0, {})])

ALTO = dict(corpo=(0, -.055, -.030), quadril=(3, 0, -12), coluna=(2, 0, -4), peito=(0, 0, -8), cabeca=(0, 0, 22), peE=(.074, -.185, .060), pisaE=(0, 6), peD=(-.084, .040, .064), pisaD=(8, -26),
            maoE=(.108, -.298, .560), dedoE=(-.02, -.22, 1.), palmaE=(-.05, -1, -.10), cotE=(1, .25, -.6), fechaE=0.)
barrar = com(Clipe('barrar', 2.0, [
    (0, {}),
    (.16, dict(corpo=(0, -.018, -.024), peito=(-3, 0, 8), cabeca=(2, 0, -6), peE=(.078, -.130, .092), pisaE=(-8, 10), maoE=(.140, -.165, .500), dedoE=(-.1, -.35, .9), palmaE=(-.3, -.9, 0), cotE=(1, .4, -.5), fechaE=.2)),
    (.32, ALTO), (.42, dict(ALTO, corpo=(0, -.050, -.026), maoE=(.110, -.288, .556))), (1.40, dict(ALTO, corpo=(0, -.050, -.026), maoE=(.110, -.290, .558))),
    (1.68, dict(corpo=(0, -.018, -.022), peE=(.078, -.110, .086), pisaE=(6, 10), maoE=(.150, -.170, .440), dedoE=(-.4, -.7, -.2), palmaE=(-.6, .5, -.4), fechaE=.4)), (2.0, {})],
    parte=SENTINELA, impacto=.32, legenda='Barrar: alto lá'),
    [(0, {}), (.32, dict(maoE=(.205, -.030, .372), fechaE=1.)), (1.40, dict(maoE=(.205, -.030, .372), fechaE=1.)), (2.0, {})])

MANDA = dict(maoE=(.262, -.205, .548), dedoE=(.62, -.78, .06), palmaE=(-.55, -.40, -.70), cotE=(.6, .6, -.6), fechaE=.85, quadril=(0, 0, 4), coluna=(0, 0, 5), peito=(-2, 0, 12), cabeca=(0, 0, 20))
ordenar = com(Clipe('ordenar', 1.9, [
    (0, {}), (.07, dict(maoE=(.120, -.222, .452), peito=(-3, 0, -2))),      # a mão descola da chapa antes de o tronco girar
    (.20, dict(maoE=(.120, -.180, .540), dedoE=(-.15, -.40, .90), palmaE=(-.8, -.3, 0), cotE=(1, .5, -.5), fechaE=.7, peito=(-3, 0, -8), cabeca=(1, 0, 2))),
    (.34, MANDA), (.42, dict(MANDA, maoE=(.255, -.200, .540))), (.95, dict(MANDA, maoE=(.258, -.202, .544))),
    (1.20, dict(MANDA, maoE=(.258, -.202, .544), cabeca=(6, 0, -10))), (1.38, dict(MANDA, maoE=(.250, -.196, .530), cabeca=(1, 0, -10))), (1.9, {})],
    parte=SENTINELA, impacto=.34, legenda='Ordenar: aponta e manda'))

ordenar.aponta = lambda t: janela(t, .10, 1.62, .16)

# Sem arma: punhos altos, o esquerdo à frente.
PUNHOS = dict(GUARDA, maoE=(.098, -.232, .560), dedoE=(-.18, -.42, .88), palmaE=(-.85, .45, 0), cotE=(1, .45, -.9), fechaE=1.)
guarda = Clipe('guarda', 1.4, [(0, {}), (.70, dict(corpo=(.003, .004, -.047), maoE=(.101, -.226, .568)))], True, PUNHOS, respira(.7, 1), legenda='Guarda de punhos')
guarda.direita = Clipe('guarda_direita', 1.4, [(0, {}), (.70, dict(corpo=(.003, .004, -.047), maoE=(.088, -.176, .553)))], True, dict(PUNHOS, maoE=(.085, -.180, .545), dedoE=(-.25, -.25, .93)), respira(.7, 1))

# ---------- caída ----------
# O braço dela não chega ao chão como o da Mine: de joelhos, apoia as mãos nas coxas e não se larga.
NA_COXA = dict(maoE=(.112, -.092, .196), segueE=0., dedoE=(-.12, -.42, -.90), palmaE=(-.10, .90, -.42), cotE=(1, .55, .1), fechaE=.12)
CAIDA = dict(JOELHOS, coluna=(13, 2, 0), peito=(9, 2, 0), pescoco=(2, 0, 0), cabeca=(10, 5, 4), **NA_COXA)
SOLTA = dict(maoE=(.190, -.130, .330), dedoE=(.2, -.6, -.7), palmaE=(-.7, .2, -.5), cotE=(.8, .8, 0), fechaE=.3)


def dois(nome, dura, chaves, laco=False, parte=None, **k):
    """As duas mãos fazem o mesmo, em espelho."""
    c = Clipe(nome, dura, chaves, laco, parte, **k)
    c.direita = Clipe(nome + '_direita', dura, chaves, laco, parte)
    return c


abatida = dois('abatida', .90, [
    (0, GUARDA),
    (.18, dict(GUARDA, corpo=(0, .030, -.060), coluna=(-8, 4, -4), peito=(-9, 4, -6), cabeca=(14, 8, -4), maoE=(.200, -.150, .500), dedoE=(.4, -.5, .5), peE=(.080, -.090, .060), peD=(-.080, .030, .060))),
    (.46, dict(JOELHOS, coluna=(4, 2, 0), peito=(2, 2, 0), cabeca=(-2, 4, 0), **SOLTA)),
    (.68, dict(CAIDA, coluna=(17, 2, 0), peito=(12, 2, 0), cabeca=(16, 5, 4))),
    (.90, CAIDA)], legenda='Cai de joelhos')
abatida_fica = dois('abatida_fica', 2.6, [(0, {}), (1.3, dict(coluna=(11, 2, 0), peito=(6, 2, 0), cabeca=(5, 4, 2)))], True, CAIDA, legenda='Abatida, mãos nas coxas')
levantar = dois('levantar', .95, [
    (0, CAIDA),
    (.30, dict(CAIDA, coluna=(8, 0, 0), peito=(4, 0, 0), cabeca=(-6, 0, 0))),
    (.58, dict(SOLTA, corpo=(0, .010, -.110), quadril=(16, 0, 0), coluna=(12, 0, 0), peito=(4, 0, 0), cabeca=(-16, 0, 0), peE=(.074, -.120, .060), peD=(-.074, .070, .085), pisaD=(38, -6))),
    (.95, PLANTADO)], legenda='Levanta')

# ---------- os da Mine, com o corpo da Varga ----------
def _braco_baixo(extra):
    """Na corrida o cotovelo da Mine sobe até o ombro, e aqui a manga passaria por cima da ombreira."""
    def f(p, t, x):
        extra(p, t, x)
        p['maoE'].z -= .040
        y = p['maoE'].y - .012
        p['maoE'].y = y if y < -.09 else -.09 + (y + .09) * .5       # atrás, o cotovelo cruzaria a capa
        p['maoE'].x += .012
        p['cotE'] = V((.80, .70, -.45))
    return f


# Mãos que pousam nela: a chapa não cede, e o queixo também não.
POUSA = dict(
    triste=dict(maoE=(.092, -.202, .436), dedoE=(-.90, -.34, -.20), palmaE=(-.36, .93, -.10), fechaE=.34),
    rir=dict(maoE=(.056, -.239, .570)))


def _com_folego(extra):
    """Quando o peito enche, a mão pousada na barriga sai junto."""
    def f(p, t, x):
        extra(p, t, x)
        p['maoE'].y -= .0080 * (1 - cos(x * 2))
    return f


for c in clipes.CLIPES:
    if c.nome == 'triste' and not hasattr(c, 'folego'):
        c.extra, c.folego = _com_folego(c.extra), True
    for _, k in c.chaves:
        k.update(POUSA.get(c.nome, {}))
    if c.nome.startswith('correr') and not hasattr(c, 'baixo'):
        c.extra, c.baixo = _braco_baixo(c.extra), True
    if c.nome == 'apontar':
        for _, k in c.chaves[1:-1]:
            k['fechaE'] = max(k['fechaE'], .85)
        c.aponta = lambda t: janela(t, .06, 1.10, .14)

CLIPES = [parada, andar, conversa, continencia, barrar, ordenar, guarda, abatida, abatida_fica, levantar]
