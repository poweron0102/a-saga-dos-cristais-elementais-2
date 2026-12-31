"""O jeito da Dona Odete: avó da taverna, baixinha, calma, mandona e carinhosa.

`o(x, y, z)` é o lugar do pulso E nas medidas DELA, com o corpo parado; vira a medida da Mine que o ateliê espera.
A mão direita de cada movimento sai de outro clipe, escrito como se fosse a esquerda (`direita`).
"""
import copy
import json
import math
import os
from mathutils import Quaternion, Vector
import boneco
import clipes
import marionete
import poses
from clipes import GUARDA, PLANTADO, cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length


def o(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


# ---------- o indicador, e a mão livre da saia da Mine ----------
def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        self.b.aponta = clipe.aponta(t / clipe.dura) if hasattr(clipe, 'aponta') else 0.
        poses.fora_da_roupa = (lambda *a: Vector()) if getattr(clipe, 'dela', False) else roupa
        return antes(self, clipe, t, modo)
    return pose


def _passo(antes=marionete.Molas.passo):
    def passo(self, *a, **k):
        antes(self, *a, **k)
        b = self.b
        for i, d in (('indicador1', 'dedos_E'), ('indicador2', 'dedos2_E')):
            b.rot[i] = b.rot[d].slerp(Quaternion(), getattr(b, 'aponta', 0.))
        b.calcular(['indicador1', 'indicador2'])
    return passo


if not getattr(marionete, '_odete', False):
    marionete._odete = True
    marionete.Transfere.pose, marionete.Molas.passo = _pose(), _passo()


def dela(nome, dura, chaves, laco=False, parte=None, extra=None, direita=None, aponta=None, **k):
    """Um movimento próprio. direita: chaves da mão direita, escritas como se fosse a esquerda."""
    c = Clipe(nome, dura, chaves, laco, parte, extra, **k)
    c.dela = True
    if direita:
        c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, extra)
    if aponta:
        c.aponta = aponta
    return c


# ---------- mãos juntas na frente do avental: a pose dela ----------
PE = dict(peE=(.066, -.052, .060), peD=(-.066, -.052, .060), pisaE=(0, 12), pisaD=(0, -12), segueD=1.)
JUNTAS = dict(PE, ombroE=(0, 3, -16), ombroD=(0, -3, 16), cotE=(1, .35, -.45))
EM_CIMA = dict(maoE=o(.064, -.168, .442), dedoE=(-1, -.02, -.10), palmaE=(-.05, 1, -.15), fechaE=.16)
EMBAIXO = dict(maoE=o(.064, -.146, .428), dedoE=(-1, 0, -.05), palmaE=(-.05, 1, -.10), fechaE=.10)


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


def gingado(p, t, f):
    """O peso passa de um lado para o outro, junto com o passo miúdo."""
    s = sen(f - .30 + .25)
    p['corpo'] = p['corpo'] + Vector((-.016 * s, 0, 0))
    soma(p, 'quadril', 0, -5.5 * s, 0)
    soma(p, 'coluna', 0, 3.0 * s, 0)
    soma(p, 'cabeca', 0, 3.0 * s, 0)


def anda(**m):
    base = marcha(**m)

    def extra(p, t, f):
        base(p, t, f)
        gingado(p, t, f)
        g = cos(f)
        # Braços curtos, abertos por cima da saia rodada, com um balanço pequeno.
        p['maoE'] = Vector(o(.205, -.020 + .035 * g, .400 + .006 * abs(g)))
        p['dedoE'], p['palmaE'] = Vector((.42, -.38 + .15 * g, -.78)), Vector((-.85, .10, -.45))
        p['fechaE'] = .28
        soma(p, 'cabeca', -1, 0, 0)
    return extra


def corre(rumo=0., vira=0., amplo=.115, chao=.46):
    base = marcha(chao, amplo, .040, .011, 7, rumo=rumo, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        s = sen(f - .23 + .25)
        soma(p, 'quadril', 0, -3.5 * s, 0)
        soma(p, 'cabeca', 0, 2 * s, 0)
        p['maoE'] = Vector(o(.178, -.075 + .035 * g, .440))
        p['dedoE'], p['palmaE'] = Vector((.05, -.90, .05 + .2 * g)), Vector((-1, 0, -.15))
        p['fechaE'] = .55
    return extra


vel = lambda amplo, chao, dura: 2 * amplo / (chao * dura)
CLIPES = [
    dela('parada', 4.2, [(0, e(EM_CIMA)), (1.5, e(EM_CIMA, corpo=(.009, 0, -.003), quadril=(0, 2, 1), coluna=(0, -2, 0), cabeca=(1, 3, 4))), (2.8, e(EM_CIMA, corpo=(-.007, 0, -.002), quadril=(0, -1.6, -1), coluna=(0, 1.6, 0), cabeca=(-1, -2, -4)))],
         True, JUNTAS, respira(1.1, 2), direita=[(0, EMBAIXO)], legenda='Parada, mãos juntas no avental'),
    dela('andar', .78, None, True, PE, anda(chao=.62, amplo=.074, alto=.024, balanco=.006, inclina=3, corre=False), velocidade=vel(.074, .62, .78), legenda='Anda miudinho, gingando'),
    dela('correr', .44, None, True, PE, corre(), vento=(0, .6, .03), velocidade=vel(.115, .46, .44), legenda='Corre com passo curto'),
    dela('correr_tras', .50, None, True, PE, corre(180, 0, .085), vento=(0, -.35, 0), velocidade=vel(.085, .46, .50), legenda='Recua, olhando à frente'),
    dela('correr_E', .48, None, True, PE, corre(90, 42, .095), vento=(-.4, 0, 0), velocidade=vel(.095, .46, .48), legenda='Corre para a esquerda dela'),
    dela('correr_D', .48, None, True, PE, corre(-90, -42, .095), vento=(.4, 0, 0), velocidade=vel(.095, .46, .48), legenda='Corre para a direita dela'),
]

# ---------- conversa ----------
PEITO = dict(maoE=o(.054, -.146, .452), dedoE=(-.97, .02, .14), palmaE=(-.05, 1, -.05), fechaE=.12, ombroE=(0, 2, -12), cotE=(1, .2, -.7))
OFERECE = dict(maoE=o(.128, -.158, .452), dedoE=(.22, -.95, .12), palmaE=(-.25, .12, 1), fechaE=.10, cotE=(1, .4, -.6))
CLIPES += [
    dela('conversa', 3.6, [
        (0, e(PEITO, cabeca=(0, 4, 3))),
        (.8, e(PEITO, cabeca=(4, 2, -5), peito=(3, 0, -4), corpo=(-.004, -.004, 0))),
        (1.7, e(PEITO, cabeca=(-3, 6, 2), peito=(-1, 0, 3))),
        (2.5, e(PEITO, maoE=o(.112, -.160, .452), dedoE=(.10, -.96, .20), palmaE=(-.35, .10, .95), cabeca=(3, -3, -3), peito=(3, 0, 3)))],
        True, PE, respira(.8, 2), direita=[
            (0, e(OFERECE, maoE=o(.118, -.140, .430), fechaE=.25)),
            (.8, e(OFERECE, maoE=o(.138, -.170, .456))),
            (1.7, e(OFERECE, maoE=o(.112, -.148, .444), dedoE=(-.10, -.95, .22), palmaE=(-.5, .1, .85), fechaE=.22)),
            (2.5, e(OFERECE, maoE=o(.142, -.166, .462), dedoE=(.40, -.88, .16)))], legenda='Conversa, mão no peito e a outra oferecendo'),
]

# ---------- servir ----------
ASA = dict(palmaE=(-1, .02, 0), dedoE=(-.02, -1, .02), fechaE=1., cotE=(1, .25, -.7))
AMPARA = dict(palmaE=(-1, .05, .10), dedoE=(-.10, -1, .06), fechaE=.30, cotE=(1, .25, -.7), ombroE=(0, 0, -10), ombroD=(0, 0, 10))
CLIPES += [
    dela('servir', 2.8, [
        (0, e(AMPARA, maoE=o(.070, -.128, .462), cabeca=(3, 3, 0))),
        (.65, e(AMPARA, maoE=o(.072, -.166, .476), corpo=(0, -.008, -.006), quadril=(4, 0, 0), coluna=(5, 0, 0), peito=(3, 0, 0), cabeca=(-7, 5, 3))),
        (1.55, e(AMPARA, maoE=o(.072, -.164, .474), corpo=(0, -.008, -.006), quadril=(4, 0, 0), coluna=(5, 0, 0), peito=(3, 0, 0), cabeca=(-2, 7, -3))),
        (2.2, e(AMPARA, maoE=o(.070, -.130, .464), cabeca=(1, 4, 0)))],
        True, PE, respira(.5, 1), direita=[(0, e(ASA, maoE=o(.090, -.118, .462))), (.65, e(ASA, maoE=o(.090, -.156, .476))), (1.55, e(ASA, maoE=o(.090, -.154, .474))), (2.2, e(ASA, maoE=o(.090, -.120, .464)))],
        legenda='Serve a caneca'),
]


# ---------- limpar as mãos no avental ----------
def esfrega(fase):
    def extra(p, t, f):
        s = sen(f * 3 + fase)
        p['maoE'] = p['maoE'] + Vector((.012 * sen(f * 3 + fase + .25), 0, .020 * s))
        soma(p, 'coluna', .8 * abs(sen(f * 3)), 0, 0)
        soma(p, 'cabeca', 0, 1.2 * sen(f * 3), 0)
    return extra


ENXUGA = dict(PE, quadril=(3, 0, 0), coluna=(6, 0, 0), peito=(5, 0, 0), cabeca=(6, 0, 0), ombroE=(0, 5, -14), ombroD=(0, -5, 14), maoE=o(.070, -.158, .418), dedoE=(-.30, -.30, -.90), palmaE=(-.10, 1, -.25), fechaE=.14, cotE=(1, .5, -.2))
enxuga = dela('limpar_maos', 2.4, [(0, {}), (1.2, dict(cabeca=(3, 4, 5)))], True, ENXUGA, esfrega(0), direita=[(0, {})], legenda='Enxuga as mãos no avental')
enxuga.direita.extra = esfrega(.5)
CLIPES.append(enxuga)

# ---------- ralhar ----------
CINTURA = dict(maoE=o(.166, -.050, .420), dedoE=(-.40, -.88, -.25), palmaE=(-.86, .46, -.15), fechaE=.30, cotE=(1, .30, .05))
RISTE = dict(PE, corpo=(0, -.006, -.004), quadril=(3, 0, 0), coluna=(4, 0, 0), peito=(4, 0, -5), cabeca=(-3, 0, 5), maoE=o(.158, -.136, .512), dedoE=(-.05, -.25, .97), palmaE=(-.62, -.78, -.15), fechaE=1., cotE=(1, .15, -.8))
CLIPES += [
    dela('ralhar', 1.8, [
        (0, e(dedoE=(.30, -.22, .93))),
        (.20, e(dedoE=(-.28, -.28, .92), cabeca=(-1, -2, 4))),
        (.40, e(dedoE=(.30, -.22, .93))),
        (.60, e(dedoE=(-.28, -.28, .92), cabeca=(-1, -2, 4))),
        (.80, e(dedoE=(.24, -.22, .93))),
        (1.15, e(maoE=o(.134, -.168, .496), dedoE=(-.08, -.72, .69), peito=(7, 0, -9), cabeca=(2, 0, 9))),
        (1.45, e(maoE=o(.156, -.138, .518), dedoE=(.05, -.25, .97), cabeca=(-5, 3, 5)))],
        True, RISTE, respira(.5, 1), direita=[(0, CINTURA)], aponta=lambda f: 1., legenda='Ralha com o dedo em riste'),
]

# ---------- alegria de quem não pula mais ----------
ALTO = dict(maoE=o(.206, -.060, .610), dedoE=(.35, -.20, .92), palmaE=(-.55, -.80, 0), fechaE=.08, cotE=(1, .1, -.7), cabeca=(-7, 3, 0), peito=(-4, 0, 0))
CLIPES += [
    dela('comemorar', 1.60, [
        (0, e(EM_CIMA, ombroE=(0, 0, -8), ombroD=(0, 0, 8))),
        (.22, dict(corpo=(0, 0, -.034), quadril=(5, 0, 0), coluna=(6, 0, 0), maoE=o(.100, -.150, .440), dedoE=(-.3, -.8, .3), palmaE=(-.7, .4, .2), fechaE=.5)),
        (.42, e(ALTO, corpo=(0, 0, .012), peE=(.066, -.052, .070), pisaE=(16, 12), peD=(-.066, -.052, .070), pisaD=(16, -12))),
        (.64, e(ALTO, corpo=(.006, 0, -.016), maoE=o(.212, -.064, .592), cabeca=(-7, 7, 4))),
        (.86, e(ALTO, corpo=(-.006, 0, .004), maoE=o(.202, -.060, .612), cabeca=(-7, -5, -4))),
        (1.10, e(ALTO, corpo=(0, 0, -.012), maoE=o(.210, -.064, .596))),
        (1.34, dict(maoE=o(.180, -.150, .470), dedoE=(.10, -.85, .40), palmaE=(-.80, -.30, .1), fechaE=.2)),
        (1.60, e(EM_CIMA, ombroE=(0, 0, -8), ombroD=(0, 0, 8)))], parte=PE, legenda='Comemora, braços para cima', direita=[(0, EMBAIXO), (.22, dict(maoE=o(.100, -.150, .440), dedoE=(-.3, -.8, .3), palmaE=(-.7, .4, .2), fechaE=.5)), (.44, ALTO), (.68, e(ALTO, maoE=o(.200, -.060, .616))), (.90, e(ALTO, maoE=o(.212, -.064, .590))), (1.12, ALTO), (1.34, dict(maoE=o(.180, -.135, .455), dedoE=(.10, -.85, .40), palmaE=(-.80, -.30, .1), fechaE=.2)), (1.60, EMBAIXO)]),
]

# ---------- ajoelhar: sentada nos calcanhares, com os pés debaixo da saia e as mãos no colo ----------
COLO = dict(maoE=o(.086, -.150, .398), dedoE=(-.55, -.72, -.42), palmaE=(-.15, .45, -.88), fechaE=.18, cotE=(1, .45, -.2))
JOELHOS = e(PE, COLO, corpo=(0, .040, -.185), quadril=(6, 0, 0), peE=(.058, .046, .040), peD=(-.058, .046, .040), pisaE=(120, 0), pisaD=(120, 0), joelhoE=(.25, -1, -.3), joelhoD=(-.25, -1, -.3))
CAIDA = dict(JOELHOS, coluna=(11, 3, 0), peito=(9, 4, 0), pescoco=(2, 0, 0), cabeca=(8, 8, 5), ombroE=(0, 6, -8), ombroD=(0, -6, 8))
DE_PE = e(EM_CIMA, JUNTAS)
MAOS_COLO = e(COLO, maoE=o(.080, -.158, .402))
CLIPES += [
    dela('abatida', 1.0, [
        (0, dict(GUARDA, segueD=1.)),
        (.18, dict(GUARDA, corpo=(0, .030, -.055), coluna=(-8, 5, -5), peito=(-9, 5, -8), cabeca=(14, 10, -5), maoE=o(.135, -.125, .505), dedoE=(.2, -.5, .8), palmaE=(-.4, -.9, 0), peE=(.070, -.085, .060), peD=(-.070, .020, .060))),
        (.50, dict(JOELHOS, corpo=(0, .036, -.165), coluna=(4, 2, 0), peito=(2, 2, 0), cabeca=(-3, 5, 0), maoE=o(.150, -.130, .420), dedoE=(.2, -.7, -.5))),
        (.74, dict(CAIDA, coluna=(15, 3, 0), peito=(12, 4, 0), cabeca=(13, 8, 5))),
        (1.0, CAIDA)], parte=PE, direita=[(0, GUARDA), (.18, dict(maoE=o(.150, -.100, .490), dedoE=(.3, -.5, .7), palmaE=(-.4, -.9, 0))), (.50, dict(maoE=o(.158, -.115, .415), dedoE=(.2, -.7, -.5))), (.74, MAOS_COLO), (1.0, MAOS_COLO)], legenda='Cai de joelhos'),
    dela('abatida_fica', 2.8, [(0, {}), (1.4, dict(coluna=(9, 3, 0), peito=(6, 4, 0), cabeca=(4, 6, 2)))], True, CAIDA, respira(1.2, 1), direita=[(0, MAOS_COLO)], legenda='Abatida, esperando ajuda'),
    dela('levantar', 1.15, [
        (0, CAIDA),
        (.38, dict(JOELHOS, corpo=(0, .020, -.165), coluna=(12, 0, 0), peito=(6, 0, 0), cabeca=(-8, 0, 0), peE=(.066, -.060, .060), pisaE=(0, 6), maoE=o(.080, -.170, .405))),
        (.70, dict(PE, corpo=(0, .004, -.080), quadril=(12, 0, 0), coluna=(12, 0, 0), peito=(4, 0, 0), cabeca=(-15, 0, 0), peE=(.066, -.075, .060), peD=(-.066, .020, .072), pisaD=(24, -8), maoE=o(.082, -.170, .408), dedoE=(-.45, -.8, -.4), palmaE=(-.15, .45, -.88), fechaE=.18)),
        (1.15, DE_PE)], parte=PE, direita=[(0, MAOS_COLO), (.38, e(COLO, maoE=o(.090, -.155, .398))), (.70, e(COLO, maoE=o(.092, -.150, .400))), (1.15, EMBAIXO)], legenda='Levanta, com a mão no joelho'),
    dela('reviver', 1.6, [(0, {}), (.80, dict(maoE=o(.082, -.176, .428), peito=(8, 0, -4), cabeca=(4, 4, 2)))], True,
         dict(PE, corpo=(0, .016, -.165), quadril=(8, 0, 0), coluna=(9, 0, 0), peito=(6, 0, -4), cabeca=(2, 3, 2), peE=(.070, -.075, .060), peD=(-.060, .046, .040), pisaD=(118, 0), joelhoD=(-.25, -1, -.4),
              maoE=o(.084, -.172, .444), dedoE=(-.12, -.95, .05), palmaE=(-.25, .10, 1), fechaE=.08, cotE=(1, .3, -.5)), respira(1, 2), direita=[(0, e(COLO, maoE=o(.095, -.140, .410)))], legenda='Ajuda alguém a levantar'),
]

# ---------- gestos da Mine que a cabeça larga e o braço curto dela pedem de outro jeito ----------
SUSTO = dict(maoE=o(.100, -.146, .492), dedoE=(-.10, -.35, .93), palmaE=(-.45, -.88, 0), fechaE=.05, cotE=(1, .2, -.6))
CLIPES += [
    dela('susto', .90, [
        (0, DE_PE),
        (.08, e(DE_PE, corpo=(0, .010, -.026), coluna=(6, 0, 0), cabeca=(4, 0, 0))),
        (.18, e(SUSTO, corpo=(0, .030, .014), quadril=(-5, 0, 0), coluna=(-6, 0, 0), peito=(-6, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -14, 0), ombroD=(0, 14, 0), peE=(.066, -.010, .076), pisaE=(18, 8), peD=(-.068, -.016, .070), pisaD=(14, -8))),
        (.30, e(SUSTO, corpo=(0, .028, -.016), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-3, 0, 0), ombroE=(0, -12, 0), ombroD=(0, 12, 0), peE=(.070, .000, .060), peD=(-.070, -.006, .060))),
        (.90, e(SUSTO, maoE=o(.094, -.142, .478), corpo=(0, .024, -.010), peito=(-3, 0, 0), cabeca=(-2, 0, 0), ombroE=(0, -6, 0), ombroD=(0, 6, 0), peE=(.070, .000, .060), peD=(-.070, -.006, .060)))], parte=PE, legenda='Leva um susto, mãos no peito'),
    dela('acenar', 1.0, [(0, dict(dedoE=(.55, -.20, .80))), (.5, dict(dedoE=(-.15, -.20, .97), maoE=o(.196, -.090, .572), cabeca=(0, 7, 2)))], True,
         dict(PE, maoE=o(.206, -.084, .566), palmaE=(0, -1, -.1), fechaE=.04, cotE=(1, .1, -.8), cabeca=(-2, 5, 2), peito=(0, -2, 0)), respira(.6, 1), direita=[(0, EMBAIXO)], legenda='Acena'),
    dela('triste', 4.0, [(0, {}), (2.0, dict(cabeca=(10, 5, -3), corpo=(0, 0, -.008)))], True,
         e(DE_PE, corpo=(0, .004, -.006), coluna=(5, 0, 0), peito=(6, 0, 0), pescoco=(3, 0, 0), cabeca=(7, 6, 0), ombroE=(0, 9, -16), ombroD=(0, -9, 16), maoE=o(.062, -.176, .424), peE=(.056, -.052, .060), peD=(-.056, -.052, .060)), respira(1, 2),
         direita=[(0, e(EMBAIXO, maoE=o(.062, -.156, .410)))], legenda='Cabisbaixa, mãos juntas'),
]


def curto(nome, passo=.55, **k):
    """Movimento da Mine com a passada menor: a perna dela é curta, e a saia, comprida."""
    c = copy.copy(next(x for x in clipes.CLIPES if x.nome == nome))
    c.chaves = [(t, {**m, **{p: (m[p][0], -.052 + (m[p][1] + .052) * passo, m[p][2]) for p in ('peE', 'peD')}}) for t, m in c.chaves]
    for n, v in k.items():
        setattr(c, n, v)
    return c


CLIPES += [curto('esquiva'), curto('empurrada', .45, vento=(0, 1.1, .1)), curto('escorregar', .8)]
# Aponta com o indicador, e os outros dedos fechados.
APONTA = copy.copy(next(x for x in clipes.CLIPES if x.nome == 'apontar'))
APONTA.chaves = [(t, {**m, 'fechaE': 1. if m['fechaE'] == .42 else m['fechaE']}) for t, m in APONTA.chaves]
APONTA.aponta = lambda f: janela(f, .10, .92, .10)
CLIPES.append(APONTA)

# ---------- a mão solta ----------
# O repouso da Mine cairia dentro da saia rodada: o braço dela desce por fora, seguindo a roda do pano.
SOLTA = dict(maoE=o(.200, -.018, .402), dedoE=(.60, -.26, -.76), palmaE=(-.76, .10, -.64), fechaE=.24, cotE=(1, .5, -.1))
POUSADA = e(EMBAIXO, maoE=o(.066, -.146, .420))


def da_mine(nome, direita=None):
    """Movimento da Mine com a mão E solta por fora da saia. direita: onde a outra fica."""
    c = copy.copy(APONTA if nome == 'apontar' else next(x for x in clipes.CLIPES if x.nome == nome))
    c.chaves = [(t, {**m, **SOLTA} if m['maoE'] == poses.BASE['maoE'] else m) for t, m in c.chaves]
    if direita:
        c.direita = Clipe(nome + '_direita', c.dura, [(0, direita)], c.laco, PE)
        c.direita.dela = True
    c.dela = True
    return c


CLIPES.remove(APONTA)
CLIPES += [da_mine('usar', SOLTA), da_mine('apontar', SOLTA), da_mine('dar_de_ombros'), da_mine('pousar'), da_mine('conversa_brava', CINTURA)]
brava = next(c for c in CLIPES if c.nome == 'conversa_brava')
brava.chaves = [(t, {**m, 'maoE': (m['maoE'][0], m['maoE'][1] - .012, m['maoE'][2] - .010)}) for t, m in brava.chaves]
cansada = da_mine('tedio', CINTURA)
cansada.chaves = [(t, {**m, **CINTURA}) for t, m in cansada.chaves]
CLIPES.append(cansada)


# ---------- rir: de barriga, com as mãos nela e a cabeça para trás ----------
def gargalha(p, t, f):
    """Quatro sacudidas por volta: ombros sobem, a barriga pula e a cabeça vai um pouco depois."""
    s, atraso = abs(sen(f * 2)), abs(sen(f * 2 - .5))
    p['corpo'] = p['corpo'] + Vector((0, 0, -.007 * s))
    soma(p, 'peito', 3.5 * s, 0, 0)
    soma(p, 'cabeca', -3.5 * atraso, 0, 0)
    soma(p, 'ombroE', 0, -7 * s, 0)
    soma(p, 'ombroD', 0, 7 * s, 0)
    p['maoE'] = p['maoE'] + Vector((0, -.003 * s, .008 * s))


BARRIGA = e(EM_CIMA, maoE=o(.074, -.166, .436))
CLIPES.append(dela('rir', 1.5, [
    (0, {}),
    (.75, dict(corpo=(.006, .012, -.004), coluna=(-8, 0, 2), peito=(-4, 0, 0), cabeca=(-14, 4, 6)))],
    True, e(JUNTAS, BARRIGA, corpo=(-.004, .008, -.004), quadril=(-2, 0, 0), coluna=(-5, 0, -1), peito=(-3, 0, 0), cabeca=(-9, -3, -4)), gargalha,
    direita=[(0, e(EMBAIXO, maoE=o(.066, -.146, .418)))], legenda='Ri sacudindo, mãos na barriga'))

# ---------- pensar: os dedos dobrados param na frente do queixo, sem encostar ----------
QUEIXO = dict(maoE=o(.074, -.182, .464), dedoE=(-.45, -.10, .88), palmaE=(-.35, .90, .10), fechaE=.45, cotE=(1, 0, -.9))
CLIPES.append(dela('pensar', 3.4, [(0, {}), (1.6, dict(cabeca=(-7, 6, 7), corpo=(-.006, 0, 0))), (2.5, dict(cabeca=(-2, 4, -3)))], True,
                   e(PE, QUEIXO, cabeca=(-4, 6, 4), peito=(2, 0, 0)), respira(.8, 2), direita=[(0, POUSADA)], legenda='Pensa, mão perto do queixo'))


# ---------- da Mine, com as mãos longe da cabeça larga dela ----------
def afasta(nome, **mudas):
    """mudas: k<centésimos da chave> = o que troca nela. Os que já estão em CLIPES mudam ali mesmo."""
    c = next((x for x in CLIPES if x.nome == nome), None)
    if c is None:
        c = copy.copy(next(x for x in clipes.CLIPES if x.nome == nome))
        CLIPES.append(c)
    c.chaves = [(t, {**m, **mudas.get(f'k{round(t * 100)}', {})}) for t, m in c.chaves]


afasta('cair', k0=dict(maoE=(.290, -.110, .610), maoD=(-.290, -.110, .590), dedoE=(.75, -.2, .62)), k30=dict(maoE=(.286, -.130, .635), maoD=(-.292, -.095, .600), dedoE=(.75, -.2, .62)))
afasta('dano', k18=dict(maoE=(.150, -.215, .425), maoD=(-.200, -.205, .425)))
afasta('apontar', k16=dict(maoE=(.170, -.185, .470), dedoE=(.10, -.85, .45)))
afasta('usar', k40=dict(maoE=(.120, -.245, .440)))
