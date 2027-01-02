"""Movimentos dos figurantes: gente comum com frio, na taverna, na rua e na praça.

`o(x, y, z)` é o lugar do pulso E nas medidas DELES, com o corpo parado. `pe` e `desce` fazem o mesmo com o tornozelo e o quadril.
A mão direita sai de outro clipe, escrito como se fosse a esquerda (`direita`). As mãos que pendem ficam perto de quem é magro: quem é largo abre o braço no ombro (`ABRE` em medidas.py).
"""
import json
import math
import os
from mathutils import Vector
import boneco
import marionete
import poses
from clipes import cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length
KP = (J['coxa'].z - J['tornozelo'].z) / (MINE.ini['coxa_E'].z - MINE.ini['pe_E'].z)
KX = J['tornozelo'].x / MINE.ini['pe_E'].x
ASSENTO = .165


def o(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


def pe(x, y, z):
    return (x / KX, (y - J['coxa'].y) / KP + MINE.ini['coxa_E'].y, (z - J['tornozelo'].z) / KP + MINE.ini['pe_E'].z)


def desce(x, y, z):
    return (x / KP, y / KP, z / KP)


# A mão livre da Mine desvia da saia e do livro dela: aqui não.
def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        poses.fora_da_roupa = (lambda *a: Vector()) if getattr(clipe, 'dele', False) else roupa
        return antes(self, clipe, t, modo)
    return pose


if not getattr(marionete, '_figurantes', False):
    marionete._figurantes = True
    marionete.Transfere.pose = _pose()


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


CLIPES = []


def faz(nome, dura, chaves, laco=False, parte=None, extra=None, direita=None, extra_direita=None, **k):
    c = Clipe(nome, dura, chaves, laco, parte, extra, **k)
    c.dele = True
    if direita:
        c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, extra_direita or extra)
        c.direita.dele = True
    CLIPES.append(c)
    return c


PE = dict(peE=pe(.072, -.006, .072), peD=pe(-.072, -.006, .072), pisaE=(0, 9), pisaD=(0, -9), segueD=1.)
SOLTA = dict(maoE=o(.178, -.026, .382), dedoE=(.16, -.22, -.96), palmaE=(-.97, .05, -.20), fechaE=.30, cotE=(1, .8, -.1))


def peso(p, t, f):
    """Respira e troca o peso de perna."""
    respira(.9, 2)(p, t, f)


# ---------- parada, andar, correr ----------
faz('parada', 4.0, [(0, {}), (1.3, dict(corpo=(.010, 0, -.003), quadril=(0, 2.2, 1), coluna=(0, -2.2, 0), cabeca=(1, -2, 7))), (2.7, dict(corpo=(-.008, 0, -.002), quadril=(0, -1.8, -1), coluna=(0, 1.8, 0), cabeca=(-1, 2, -6)))],
    True, e(PE, SOLTA), peso, direita=[(0, dict(maoE=o(.174, -.034, .384))), (2.0, dict(maoE=o(.179, -.020, .380)))], legenda='Parada')


def anda(solto, chao, amplo, alto, balanco, inclina, corre):
    base = marcha(chao, amplo, alto, balanco, inclina, corre=corre)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        if corre:
            p['maoE'] = Vector(o(.180, -.070 + .070 * g, .440 + .018 * abs(g)))
            p['dedoE'], p['palmaE'] = Vector((-.05, -.90 + .2 * g, .10 + .25 * g)), Vector((-1, 0, -.15))
            p['fechaE'] = .80
        else:
            p['maoE'] = Vector(o(.183, -.030 + .062 * g, .386 + .012 * abs(g)))
            p['dedoE'], p['palmaE'] = Vector((.14, -.28 + .30 * g, -.92)), Vector((-.97, .05, -.18))
            p['fechaE'] = .35
    return extra


vel = lambda amplo, chao, dura: 2 * amplo / (chao * dura)
faz('andar', .84, None, True, PE, anda(1, .60, .125, .036, .009, 4, False), velocidade=vel(.125, .60, .84), legenda='Anda')
faz('correr', .48, None, True, PE, anda(1, .40, .170, .080, .016, 13, True), vento=(0, .8, .05), velocidade=vel(.170, .40, .48), legenda='Corre')

# ---------- conversa ----------
OFERECE = dict(dedoE=(.15, -.93, .18), palmaE=(-.35, .10, .93), fechaE=.14, cotE=(1, .4, -.6))
BAIXA = e(SOLTA, maoE=o(.170, -.070, .398), dedoE=(.10, -.55, -.80))
FALA_E = [(0, e(OFERECE, maoE=o(.160, -.140, .440), fechaE=.28)), (.7, e(OFERECE, maoE=o(.150, -.168, .478), cabeca=(-2, 3, 5), peito=(2, 0, -4))), (1.4, e(OFERECE, maoE=o(.186, -.150, .458), dedoE=(.45, -.85, .12), cabeca=(4, -2, -3), peito=(0, 0, 3))),
          (2.2, e(OFERECE, maoE=o(.138, -.172, .492), dedoE=(-.15, -.86, .45), palmaE=(-.60, .15, .75), cabeca=(-3, 4, 3), peito=(2, 0, -3))), (2.9, e(OFERECE, maoE=o(.166, -.146, .444), cabeca=(3, 0, -2)))]
FALA_D = [(0, BAIXA), (1.4, e(BAIXA, maoE=o(.168, -.085, .408))), (2.1, e(OFERECE, maoE=o(.168, -.150, .452), fechaE=.22)), (2.9, BAIXA)]
faz('conversa', 3.6, FALA_E, True, PE, peso, direita=FALA_D, legenda='Conversa')

BRAVA = dict(dedoE=(-.08, -.60, .78), palmaE=(-.90, -.25, -.10), fechaE=.80, cotE=(1, .2, -.6))
faz('conversa_brava', 1.5, [(0, e(BRAVA, maoE=o(.128, -.172, .522))), (.18, e(BRAVA, maoE=o(.122, -.192, .490), dedoE=(-.08, -.96, .25), peito=(9, 0, -6), cabeca=(-2, 0, 4))), (.38, e(BRAVA, maoE=o(.128, -.172, .525))),
                            (.56, e(BRAVA, maoE=o(.120, -.194, .490), dedoE=(-.08, -.96, .25), peito=(10, 0, -7), cabeca=(0, 0, 4))), (1.0, e(BRAVA, maoE=o(.138, -.164, .528), cabeca=(-5, -4, -4)))],
    True, e(PE, corpo=(0, -.006, -.010), quadril=(3, 0, 0), coluna=(5, 0, 0), peito=(5, 0, -4), cabeca=(-4, 0, 2)), respira(.6, 1), direita=[(0, e(SOLTA, maoE=o(.176, -.050, .388), fechaE=1.)), (.75, e(SOLTA, maoE=o(.177, -.062, .396), fechaE=1.))], legenda='Reclama')


def gargalha(p, t, f):
    s, atraso = abs(sen(f * 2)), abs(sen(f * 2 - .5))
    p['corpo'] = p['corpo'] + Vector((0, 0, -.006 * s))
    soma(p, 'peito', 3.5 * s, 0, 0)
    soma(p, 'cabeca', -3.5 * atraso, 0, 0)
    soma(p, 'ombroE', 0, -6 * s, 0)
    soma(p, 'ombroD', 0, 6 * s, 0)


BARRIGA = dict(maoE=o(.094, -.182, .430), dedoE=(-.95, -.10, .05), palmaE=(-.05, 1, -.10), fechaE=.15, cotE=(1, .35, -.45))
faz('rir', 1.5, [(0, {}), (.75, dict(corpo=(.006, .010, -.004), coluna=(-7, 0, 2), cabeca=(-12, 4, 6)))], True, e(PE, BARRIGA, corpo=(-.004, .006, -.004), coluna=(-4, 0, -1), peito=(-2, 0, 0), cabeca=(-8, -3, -4)), gargalha,
    direita=[(0, e(SOLTA, maoE=o(.170, -.076, .404))), (.75, e(SOLTA, maoE=o(.174, -.066, .396)))], legenda='Ri com a mão na barriga')

SUSTO = dict(maoE=o(.158, -.158, .545), dedoE=(.10, -.25, .96), palmaE=(-.20, -.95, 0), fechaE=.05, cotE=(1, .2, -.6))
faz('susto', .90, [
    (0, SOLTA), (.08, e(SOLTA, corpo=(0, .010, -.028), coluna=(7, 0, 0), cabeca=(4, 0, 0))),
    (.18, e(SUSTO, corpo=(0, .034, .018), quadril=(-5, 0, 0), coluna=(-7, 0, 0), peito=(-7, 0, 0), cabeca=(-5, 0, 0), ombroE=(0, -14, 0), ombroD=(0, 14, 0), peE=pe(.072, .050, .090), pisaE=(22, 6), peD=pe(-.076, .040, .086), pisaD=(18, -6))),
    (.30, e(SUSTO, corpo=(0, .030, -.018), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -12, 0), ombroD=(0, 12, 0), peE=pe(.078, .046, .072), peD=pe(-.078, .038, .072))),
    (.90, e(SUSTO, maoE=o(.152, -.152, .520), corpo=(0, .026, -.012), coluna=(-2, 0, 0), peito=(-3, 0, 0), cabeca=(-3, 0, 0), ombroE=(0, -7, 0), ombroD=(0, 7, 0), peE=pe(.078, .046, .072), peD=pe(-.078, .038, .072)))], parte=PE, direita=[(0, SOLTA), (.08, SOLTA), (.18, e(SUSTO, maoE=o(.168, -.146, .530))), (.30, e(SUSTO, maoE=o(.168, -.146, .524))), (.90, e(SUSTO, maoE=o(.164, -.140, .504)))], legenda='Leva um susto')

COTOVELO = dict(maoE=o(.060, -.186, .440), dedoE=(-.98, .05, .10), palmaE=(-.05, 1, -.10), fechaE=.20, cotE=(1, .2, -.6))
faz('pensar', 3.4, [(0, {}), (1.6, dict(cabeca=(-6, 6, 8), corpo=(-.006, 0, 0))), (2.5, dict(cabeca=(3, 4, -3)))], True,
    e(PE, maoE=o(.066, -.196, .552), dedoE=(-.40, .05, .90), palmaE=(-.30, .95, .05), fechaE=.60, cotE=(1, 0, -.9), cabeca=(-2, 6, 4), peito=(2, 0, 0)), respira(.8, 2), direita=[(0, COTOVELO)], legenda='Pensa, mão no queixo')

LONGE = e(SOLTA, maoE=o(.212, -.026, .398), dedoE=(.34, -.22, -.91), palmaE=(-.92, .05, -.36), cotE=(1, .6, -.1))      # comemorar não abre o braço de quem é largo
ALTO = dict(maoE=o(.246, -.060, .676), dedoE=(.20, -.12, .97), palmaE=(-.75, -.60, 0), fechaE=.85, cotE=(1, .1, -.7), peito=(-6, 0, 0), cabeca=(-9, 0, 0))
AGACHA = dict(corpo=desce(0, 0, -.058), quadril=(8, 0, 0), coluna=(9, 0, 0), peito=(5, 0, 0), cabeca=(-8, 0, 0), maoE=o(.190, -.085, .400), dedoE=(.1, -.5, -.8), palmaE=(-1, 0, -.2), fechaE=.9)
faz('comemorar', 1.50, [
    (0, LONGE), (.18, AGACHA),
    (.38, e(ALTO, corpo=desce(0, 0, .075), peE=pe(.074, .040, .165), pisaE=(40, 6), peD=pe(-.070, .010, .140), pisaD=(32, -6))),
    (.58, e(ALTO, corpo=desce(0, 0, -.040), quadril=(5, 0, 0), coluna=(3, 0, 0), maoE=o(.248, -.066, .660))),
    (.80, e(ALTO, corpo=desce(.006, 0, .002), cabeca=(-9, 8, 3))), (1.05, e(ALTO, corpo=desce(-.006, 0, -.008), cabeca=(-9, -6, -3), maoE=o(.250, -.064, .662))), (1.50, LONGE)], parte=PE,
    direita=[(0, LONGE), (.18, AGACHA), (.38, e(ALTO, maoE=o(.248, -.064, .668))), (.58, e(ALTO, maoE=o(.244, -.060, .674))), (.80, e(ALTO, maoE=o(.250, -.066, .658))), (1.05, e(ALTO, maoE=o(.244, -.058, .674))), (1.50, LONGE)], legenda='Comemora')

faz('acenar', 1.0, [(0, dict(dedoE=(.55, -.18, .82))), (.5, dict(dedoE=(-.18, -.18, .97), maoE=o(.212, -.086, .622), cabeca=(0, 7, 2)))], True,
    e(PE, maoE=o(.224, -.080, .616), palmaE=(0, -1, -.1), fechaE=.04, cotE=(1, .1, -.8), cabeca=(-2, 5, 2), peito=(0, -2, 0)), respira(.6, 1), direita=[(0, SOLTA)], legenda='Acena')

JUNTAS = dict(maoE=o(.064, -.190, .408), dedoE=(-.80, -.25, -.55), palmaE=(-.15, .95, -.30), fechaE=.30, cotE=(1, .4, -.3))
faz('triste', 4.0, [(0, {}), (2.0, dict(cabeca=(13, 4, -3), corpo=(0, 0, -.006)))], True,
    e(PE, JUNTAS, corpo=(0, .004, -.006), coluna=(5, 0, 0), peito=(7, 0, 0), pescoco=(4, 0, 0), cabeca=(10, 5, 0), ombroE=(0, 7, -8), ombroD=(0, -7, 8), peE=pe(.060, -.006, .072), peD=pe(-.060, -.006, .072)), respira(1, 2), direita=[(0, e(JUNTAS, maoE=o(.064, -.172, .392)))], legenda='Cabisbaixa')

CINTURA = dict(maoE=o(.164, -.066, .418), dedoE=(-.45, -.86, -.25), palmaE=(-.86, .46, -.15), fechaE=.35, cotE=(1, .30, .05))
faz('tedio', 3.6, [(0, {}), (1.5, dict(cabeca=(3, -9, -10), corpo=(.018, 0, -.008))), (2.3, dict(cabeca=(-5, -8, -12), corpo=(.018, 0, -.006), peito=(-4, -2, 0)))], True,
    e(PE, CINTURA, corpo=(.018, 0, -.006), quadril=(0, -6, -3), coluna=(0, 5, 2), peito=(0, 2, 1), cabeca=(2, -6, -4), peE=pe(.096, -.040, .072), pisaE=(0, 24)), respira(.9, 2), direita=[(0, SOLTA)], legenda='Espera, sem paciência')

APONTA = dict(maoE=o(.118, -.200, .560), dedoE=(-.02, -1, .06), palmaE=(-.95, 0, -.3), fechaE=.45, cotE=(1, .1, -.6), peito=(4, 0, -16), coluna=(3, 0, -7), cabeca=(-5, 0, 17))
faz('apontar', 1.30, [(0, SOLTA), (.16, dict(maoE=o(.160, -.130, .500), dedoE=(-.05, -.60, .75), palmaE=(-.95, 0, -.2), fechaE=.7, peito=(-3, 0, 10), cabeca=(-2, 0, -6))), (.32, APONTA), (.92, APONTA), (1.30, SOLTA)], parte=PE, direita=[(0, SOLTA)], legenda='Aponta')

OMBROS = dict(ombroE=(0, -17, 0), ombroD=(0, 17, 0), maoE=o(.226, -.118, .470), dedoE=(.72, -.58, .18), palmaE=(-.1, -.2, 1), fechaE=.06, cotE=(1, .5, -.5), cabeca=(0, 11, 0), peito=(-3, 0, 0))
faz('dar_de_ombros', 1.20, [(0, SOLTA), (.26, OMBROS), (.74, e(OMBROS, cabeca=(1, 10, 3), maoE=o(.226, -.116, .466))), (1.20, SOLTA)], parte=PE, direita=[(0, SOLTA), (.26, e(OMBROS, maoE=o(.222, -.112, .458))), (.74, e(OMBROS, maoE=o(.222, -.112, .456))), (1.20, SOLTA)], legenda='Dá de ombros')

# ---------- sentada: as nádegas ficam na altura ASSENTO ----------
SENTA = dict(PE, corpo=desce(0, .020, -.118), quadril=(-3, 0, 0), coluna=(4, 0, 0), peito=(2, 0, 0), cabeca=(-2, 0, 0), peE=pe(.078, -.142, .072), peD=pe(-.078, -.136, .072), pisaE=(0, 8), pisaD=(0, -8), joelhoE=(.12, -.5, 1), joelhoD=(-.12, -.5, 1))
COLO = dict(maoE=o(.100, -.182, .424), dedoE=(-.45, -.80, -.38), palmaE=(-.15, .30, -.94), fechaE=.22, cotE=(1, .45, -.2))
faz('sentada', 4.4, [(0, {}), (1.5, dict(cabeca=(5, 3, 6), coluna=(6, 0, 0))), (3.0, dict(cabeca=(1, -3, -8), corpo=desce(.005, .020, -.118)))], True, e(SENTA, COLO), respira(1, 2), direita=[(0, COLO), (2.2, e(COLO, maoE=o(.104, -.178, .422)))], assento=ASSENTO, legenda='Sentada, mãos no colo')

TIGELA = dict(maoE=o(.088, -.184, .452), dedoE=(-.72, -.68, .02), palmaE=(.02, .02, 1), fechaE=.18, cotE=(1, .4, -.5))
COLHER = dict(dedoE=(-.10, -1, .0), palmaE=(0, .05, -1), fechaE=.95, cotE=(1, .2, -.5))
DEBRUCA = dict(quadril=(2, 0, 0), coluna=(8, 0, 0), peito=(6, 0, 0))
faz('sentada_comer', 3.2, [
    (0, dict(cabeca=(8, 2, 3))), (.55, dict(cabeca=(9, 2, 3))), (1.15, dict(cabeca=(9, 0, -3), coluna=(8, 0, 0), peito=(6, 0, 0))), (1.50, dict(cabeca=(6, 0, -3), coluna=(8, 0, 0), peito=(6, 0, 0))), (2.10, dict(cabeca=(2, 0, -5), coluna=(6, 0, 0)))], True, e(SENTA, TIGELA, DEBRUCA), respira(.6, 1),
    direita=[(0, e(COLHER, maoE=o(.064, -.196, .512), dedoE=(-.20, -.95, -.35), palmaE=(-.55, .35, -.80))), (.35, e(COLHER, maoE=o(.056, -.192, .500), dedoE=(-.20, -.95, -.40), palmaE=(-.55, .35, -.80))), (.70, e(COLHER, maoE=o(.064, -.198, .522))), (1.15, e(COLHER, maoE=o(.084, -.160, .684))), (1.50, e(COLHER, maoE=o(.084, -.158, .686))), (2.10, e(COLHER, maoE=o(.080, -.196, .540)))], assento=ASSENTO, legenda='Toma sopa')

faz('sentada_conversa', 3.6, [(t, {**m, 'coluna': (6, 0, 0)}) for t, m in FALA_E], True, e(SENTA, peito=(3, 0, 0)), respira(.8, 2), direita=[(0, COLO), (1.9, e(COLO, maoE=o(.108, -.178, .428)))], assento=ASSENTO, legenda='Conversa sentada')


# ---------- frio ----------
def treme(forca):
    def extra(p, t, f):
        k = forca * (.55 + .45 * sen(f * 2))
        x = sen(t * 9) * k
        soma(p, 'peito', 0, .9 * x, .7 * x)
        soma(p, 'cabeca', .5 * x, -1.1 * x, 0)
        soma(p, 'ombroE', 0, -1.4 * x, 0)
        soma(p, 'ombroD', 0, -1.4 * x, 0)
    return extra


def bate_pe(p, t, f):
    """Dois pisões com cada pé por volta, e o peso vai para o outro."""
    treme(1.)(p, t, f)
    for s, ini, lado in (('E', .06, 1), ('D', .56, -1)):
        for k in (0, .17):
            u = (f - ini - k) / .15
            if 0 < u < 1:
                h = math.sin(math.pi * u ** .8)
                p['pe' + s] = p['pe' + s] + Vector((0, -.006 * h, .050 * h))
                p['pisa' + s] = p['pisa' + s] + Vector((10 * h, 0))
        w = janela(f, ini - .05, ini + .38, .07)
        p['corpo'] = p['corpo'] + Vector((-.012 * lado * w, 0, 0))
        soma(p, 'quadril', 0, -2.5 * lado * w, 0)
        soma(p, 'coluna', 0, 2.5 * lado * w, 0)


ENCOLHE = dict(corpo=(0, .004, -.012), coluna=(6, 0, 0), peito=(7, 0, 0), pescoco=(2, 0, 0), cabeca=(2, 0, 0), ombroE=(0, -9, -12), ombroD=(0, 9, 12), peE=pe(.062, -.008, .072), peD=pe(-.062, -.008, .072))
faz('frio', 2.8, [(0, {}), (1.4, dict(cabeca=(5, 0, 8), coluna=(7, 0, 0)))], True, e(PE, ENCOLHE, maoE=o(-.030, -.196, .506), dedoE=(-.94, .22, .22), palmaE=(-.10, 1, -.05), fechaE=.20, cotE=(1, .1, -.8)), bate_pe,
    direita=[(0, dict(maoE=o(-.026, -.172, .466), dedoE=(-.96, .22, .10), palmaE=(-.10, 1, -.05), fechaE=.22, cotE=(1, .1, -.8)))], legenda='Com frio, se abraça e bate o pé')

CONCHA = dict(dedoE=(-.26, -.30, .92), palmaE=(-.96, .10, -.22), fechaE=.25, cotE=(1, .1, -.8))


def assopra(fase):
    def extra(p, t, f):
        # Metade do tempo assopra com as mãos em concha; na outra, esfrega uma na outra.
        treme(.6)(p, t, f)
        w = janela(f, .46, .96, .07)
        p['maoE'] = p['maoE'] + Vector((-.006 * w, -.012 * w, -.050 * w + .022 * w * sen(t * 2.5 + fase)))
        p['dedoE'] = p['dedoE'] + Vector((0, -.55 * w, 0))
        soma(p, 'cabeca', 7 * (1 - w) * (.75 + .25 * sen(f * 4)) - 1, 0, 0)
        soma(p, 'peito', -2.5 * janela(f, .0, .10, .05), 0, 0)
    return extra


faz('frio_maos', 3.2, [(0, {}), (1.6, dict(corpo=(.006, .004, -.012)))], True, e(PE, ENCOLHE, CONCHA, maoE=o(.030, -.208, .556)), assopra(0), direita=[(0, {})], extra_direita=assopra(.5), legenda='Com frio, assopra e esfrega as mãos')


# ---------- o pano no colo ----------
# O de comum/vivo_pano.py continua na direção da coxa depois do joelho, e a túnica comprida ficava em pé. Aqui ela passa o joelho e pende na frente da canela.
import numpy as np
import vivo_pano as VP


def no_colo(self, x):
    b, soma_, peso_ = self.b, np.zeros_like(x), np.zeros(len(x))
    Q = b.G['quadril'].to_quaternion().inverted()
    for s, lado in (('_E', 1), ('_D', -1)):
        c = next(q for q in self.empurra if q.nome == 'coxa' + s)
        v = Q @ (b.ponto('canela' + s) - b.ponto('coxa' + s))
        ang = math.degrees(math.atan2(-v.y, -v.z))
        k = min(1., max(0., (ang - 18) / 50))
        if k <= 0:
            continue
        k = k * k * (3 - 2 * k)
        frente = np.clip(-self.fora0[:, 1] * 1.3 + .25, 0, 1)
        w = np.clip((self.P0[:, 0] - self.f['eixo'][0]) * lado / .05 + .5, 0, 1) * frente * k * np.minimum(1, self.t * 2.5)
        q0, l0 = (x[self.topo] - c.c) @ c.R.T, (self.P0 - c.ini) @ c.B.T
        lat = q0[:, 2] + (l0[:, 2] - l0[self.topo, 2]) * .7
        h = q0[:, 0] + np.linalg.norm(self.P0 - self.P0[self.topo], axis=1) * .98
        c1, a1, c2, a2 = (np.interp(h, c.t[:, 0], c.t[:, i]) for i in (1, 2, 3, 4))
        alto = a1 * np.sqrt(np.maximum(.60, 1 - ((lat - c2) / (a2 + .012)) ** 2)) + .012
        fim = c.L + .050
        passa = np.maximum(0, h - fim)
        q = np.stack((np.minimum(h, fim), c1 - alto * (1 - .35 * np.clip((h - c.L) / .05, 0, 1)), lat), 1)
        alvo = q @ c.R + c.c
        alvo[:, 2] -= passa
        soma_ += alvo * w[:, None]
        peso_ += w
    f = np.maximum(peso_, 1)
    return x * (1 - peso_ / f)[:, None] + soma_ / f[:, None]


VP.Grade.no_colo = no_colo
BEIRA = -.095, -.130            # onde o banco acaba, na frente: dali em diante o pano pode cair


def _bater(antes=VP.Grade.bater):
    def bater(self, x, fora):
        alto, self.assento = self.assento, None
        x = antes(self, x, fora)
        self.assento = alto
        if alto is not None:
            k = np.clip((x[:, 1] - BEIRA[1]) / (BEIRA[0] - BEIRA[1]), 0, 1)
            piso = (alto + .004) * k * k * (3 - 2 * k)
            x[:, 2] = np.where(self.solto > 0, np.maximum(x[:, 2], piso), x[:, 2])
        return x
    return bater


def _nasce(antes=VP.Grade.__init__):
    def nasce(self, f, medidas, b, rajada, assento=None):
        """Sentada, a roupa dos lados e de trás fica recolhida até o banco, como quem ajeita a saia ao sentar; a da frente passa o joelho inteira."""
        antes(self, f, medidas, b, rajada, assento)
        if self.assento is None:
            return
        q = np.clip((np.clip(-self.fora0[:, 1] * 1.3 + .25, 0, 1) - .35) / .60, 0, 1)
        k = RECOLHE + (1 - RECOLHE) * q * q * (3 - 2 * q)
        alto = self.P0[:, 2] - self.P0[self.topo, 2]
        P = self.P0.copy()
        P[:, 2] = self.P0[self.topo, 2] + alto * k
        # As distâncias dos fios são as da roupa já recolhida; o alvo também.
        self.fio = [(a, c, np.linalg.norm(P[a] - P[c], axis=1), duro, wa, wc) for a, c, _, duro, wa, wc in self.fio]
        self.recolhida = P
    return nasce


def _alvo(antes=VP.Grade.alvo):
    def alvo(self):
        if not hasattr(self, 'recolhida'):
            return antes(self)
        guarda, self.P0 = self.P0, self.recolhida
        r = antes(self)
        self.P0 = guarda
        return r
    return alvo


RECOLHE = .30
if not getattr(VP, '_figurantes', False):
    VP.Grade.__init__, VP.Grade.alvo = _nasce(), _alvo()
    VP._figurantes = True
    VP.Grade.bater = _bater()
