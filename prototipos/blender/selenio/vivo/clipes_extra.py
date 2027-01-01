"""O jeito do Arquimago Selênio: velho, grande, lento, curioso e meio distraído.

`n(x, y, z)` é o lugar do pulso E nas medidas DELE, com o corpo parado; vira a medida da Mine que o ateliê espera.
A mão direita sai do clipe `direita`, escrito como se fosse a esquerda: o espelho é do marionete.py.
"""
import copy
import json
import os
from mathutils import Vector
import boneco
import clipes
import marionete
import pano_solto
import poses
from clipes import GUARDA, cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length


def n(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        f = t / clipe.dura
        self.dele = getattr(clipe, 'dele', False)
        self.b.aponta = clipe.aponta(f) if hasattr(clipe, 'aponta') else 0.
        self.b.alisa = getattr(clipe, 'alisa', 0.)
        poses.fora_da_roupa = (lambda *a: Vector()) if self.dele else roupa
        return antes(self, clipe, t, modo)
    return pose


if not getattr(marionete, '_selenio', False):
    marionete.Transfere.pose = _pose()
pano_solto.ligar(BRACO)


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


CAMPOS = ('corpo', 'quadril', 'coluna', 'peito', 'pescoco', 'cabeca', 'ombroE', 'ombroD', 'peE', 'peD', 'pisaE', 'pisaD', 'joelhoE', 'joelhoD')


def dele(nome, dura, corpo, esquerda, direita, laco=False, parte=None, extra=None, aponta=None, **k):
    """Um movimento próprio. `corpo`, `esquerda` e `direita` são chaves com tempos independentes."""
    tronco = Clipe('tronco', dura, corpo, laco, parte)

    def junta(p, t, x):
        q = tronco.pose(t)
        for c in CAMPOS:
            p[c] = q[c].copy()
        if extra:
            extra(p, t, x)
    c = Clipe(nome, dura, esquerda, laco, parte, junta, **k)
    c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, junta)
    c.dele = c.direita.dele = True
    if aponta:
        c.aponta = aponta
    return c


# ---------- as poses que voltam sempre ----------
PES = dict(peE=(.068, -.060, .060), peD=(-.068, -.044, .060), pisaE=(0, 14), pisaD=(0, -12))
VELHO = dict(PES, corpo=(0, .004, -.008), quadril=(2, 0, 0), coluna=(5, 0, 0), peito=(5, 0, 0), pescoco=(2, 0, 0), cabeca=(-6, 0, 0))
SOLTA = dict(maoE=n(.204, -.022, .352), dedoE=(.14, -.22, -.97), palmaE=(-.97, .16, -.16), cotE=(.55, 1, -.1), fechaE=.30)
# A mão esquerda pousada sobre a direita, na frente do corpo.
POUSA_E = dict(maoE=n(.090, -.212, .446), dedoE=(-.94, -.06, -.26), palmaE=(-.10, 1, -.02), cotE=(1, .35, -.45), fechaE=.42)
POUSA_D = dict(maoE=n(.086, -.172, .430), dedoE=(-.99, .04, .06), palmaE=(-.05, .50, -.86), cotE=(1, .35, -.60), fechaE=.40)
JUNTAS = dict(VELHO, ombroE=(0, 3, -15), ombroD=(0, -3, 15))

CLIPES = [
    dele('parada', 5.2, [(0, {}), (1.7, dict(corpo=(.008, .003, -.010), quadril=(2, 1.4, 1), coluna=(5, -1.4, 0), cabeca=(-5, 3, 6))), (3.6, dict(corpo=(-.006, .005, -.009), quadril=(2, -1.2, -1), cabeca=(-1, -3, -5)))],
         [(0, POUSA_E)], [(0, POUSA_D)], True, JUNTAS, respira(1.2, 2), legenda='Parado, uma mão sobre a outra'),
]


# ---------- andar e correr: a sola quase não sai do chão ----------
def anda(chao, amplo, alto, balanco, inclina, maos, corre=False, rumo=0., vira=0., arrasta=.55):
    base = marcha(chao, amplo, alto, balanco, inclina, rumo=rumo, corre=corre, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        s = sen(f - chao / 2 + .25)
        p['corpo'] = p['corpo'] + Vector((-.012 * s, 0, 0))
        soma(p, 'quadril', 0, -3 * s, 0)
        soma(p, 'coluna', 2, 1.8 * s, 0)
        soma(p, 'cabeca', -3, 2 * s, 0)
        for l, k in (('E', 1), ('D', -1)):
            p['pisa' + l] = Vector((p['pisa' + l].x * arrasta, p['pisa' + l].y + 5 * k))
            q = p['pe' + l]
            q.z = .060 + (q.z - .060) * arrasta
            q.x += .014 * k
        maos(p, cos(f))
    return extra


def solto(p, g):
    p.update({c: Vector(v) if isinstance(v, tuple) else v for c, v in SOLTA.items()})
    p['maoE'] = Vector(n(.204, -.030 + .044 * g, .354 + .006 * abs(g)))
    p['dedoE'] = Vector((.14, -.26 + .22 * g, -.95))


def segura(p, g):
    """Correndo, as duas mãos seguram a túnica dos lados."""
    p['maoE'] = Vector(n(.196, -.098 + .014 * g, .408 + .006 * abs(g)))
    p['dedoE'], p['palmaE'], p['cotE'], p['fechaE'] = Vector((-.05, -.55, -.80)), Vector((-1, .15, -.05)), Vector((1, .9, .1)), .85


def marca(nome, dura, chao, amplo, extra, legenda, **k):
    c = Clipe(nome, dura, None, True, PES, extra, velocidade=2 * amplo / (chao * dura), legenda=legenda, **k)
    c.dele = True
    return c


CLIPES += [
    marca('andar', 1.06, .64, .082, anda(.64, .082, .030, .006, 9, solto), 'Anda arrastado'),
    marca('correr', .54, .48, .118, anda(.48, .118, .046, .012, 17, segura, True, arrasta=.75), 'Corre segurando a túnica', vento=(0, .55, .03)),
    marca('correr_tras', .58, .52, .080, anda(.52, .080, .034, .009, 7, segura, True, 180), 'Recua', vento=(0, -.3, 0)),
    marca('correr_E', .54, .50, .090, anda(.50, .090, .036, .010, 9, segura, True, 90, 38), 'Corre para a esquerda dele', vento=(-.35, 0, 0)),
    marca('correr_D', .54, .50, .090, anda(.50, .090, .036, .010, 9, segura, True, -90, -38), 'Corre para a direita dele', vento=(.35, 0, 0)),
]

# ---------- conversa: palma aberta, depois o dedo de professor ----------
PALMA = dict(maoE=n(.172, -.172, .478), dedoE=(.30, -.90, .22), palmaE=(-.30, .10, .95), cotE=(1, .5, -.5), fechaE=.10)
DEDO = dict(maoE=n(.178, -.140, .560), dedoE=(.05, -.22, .97), palmaE=(-.45, -.88, -.05), cotE=(1, .3, -.7), fechaE=1.)
NO_PEITO = dict(POUSA_D, palmaE=(-.05, .50, -.86), maoE=n(.086, -.178, .438), dedoE=(-.99, .04, .06), fechaE=.40)
CLIPES += [
    dele('conversa', 5.6, [(0, {}), (.9, dict(cabeca=(-8, 3, 5), peito=(4, 0, 4))), (1.9, dict(cabeca=(-3, -3, -3), peito=(6, 0, -3))), (2.8, dict(cabeca=(-9, 2, -4), coluna=(3, 0, 0), peito=(2, 0, 2))), (4.0, dict(cabeca=(-5, 3, 5), peito=(5, 0, -4))), (4.8, dict(cabeca=(-4, -2, 2)))],
         [(0, PALMA), (.9, e(PALMA, maoE=n(.194, -.165, .492), dedoE=(.48, -.82, .20))), (1.7, e(PALMA, maoE=n(.160, -.180, .470), dedoE=(.12, -.95, .20))),
          (2.4, DEDO), (3.0, e(DEDO, maoE=n(.170, -.158, .556), dedoE=(-.04, -.40, .90))), (3.4, e(DEDO, maoE=n(.180, -.138, .566))), (3.9, e(DEDO, maoE=n(.170, -.156, .554), dedoE=(-.04, -.40, .90))), (4.6, e(PALMA, maoE=n(.182, -.170, .480)))],
         [(0, NO_PEITO), (2.8, e(NO_PEITO, maoE=n(.090, -.170, .434)))], True, VELHO, respira(.9, 2), aponta=lambda f: janela(f, .36, .80, .08), legenda='Conversa: palma aberta e dedo de professor'),
]


# ---------- cofiar: a mão desce com a barba e volta por fora ----------
def _cofia():
    fio = dict(palmaE=(-.10, 1, -.02), cotE=(1, .1, -.35), fechaE=.32)
    alto, meio, baixo = (.082, -.205, .592), (.078, -.205, .530), (.084, -.200, .468)
    volta = (.126, -.205, .520)
    k = lambda p, d, **m: e(fio, maoE=n(*p), dedoE=d, **m)
    return [(0, k(alto, (-.92, -.10, .36))), (.5, k(alto, (-.92, -.10, .34))), (1.3, k(meio, (-.98, -.06, .05))), (2.1, k(baixo, (-.93, -.02, -.32), fechaE=.42)),
            (2.6, k(volta, (-.80, -.50, .10), fechaE=.20)), (3.1, k((.100, -.212, .584), (-.86, -.36, .34), fechaE=.20))]


CLIPES += [
    dele('cofiar', 3.6, [(0, dict(cabeca=(-4, 3, 4))), (1.3, dict(cabeca=(-8, 4, 6))), (2.2, dict(cabeca=(-9, 2, 2), corpo=(.004, .004, -.010))), (3.0, dict(cabeca=(-5, 3, 3)))],
         _cofia(), [(0, NO_PEITO)], True, dict(VELHO, ombroE=(0, 0, -14)), respira(1, 1), legenda='Alisa a barba, pensando'),
]

# ---------- conjurar: as duas mãos sobem abertas, sustentam e abaixam ----------
CHAMA = dict(maoE=n(.168, -.178, .430), dedoE=(.05, -.95, -.10), palmaE=(-.20, -.05, 1), cotE=(1, .5, -.3), fechaE=.12)
ERGUE = dict(maoE=n(.196, -.160, .606), dedoE=(.18, -.52, .84), palmaE=(-.52, -.72, .40), cotE=(1, .2, -.6), fechaE=.04)


def treme(p, t, f):
    k = janela(f, .36, .72, .06)
    soma(p, 'maoE', .003 * k * sen(t * 5), 0, .005 * k * sen(t * 3.3))


CLIPES[-1].alisa = 1.
CLIPES += [
    dele('conjurar', 2.6, [(0, {}), (.45, dict(corpo=(0, .004, -.030), quadril=(5, 0, 0), coluna=(10, 0, 0), peito=(9, 0, 0), cabeca=(-4, 0, 0))), (.95, dict(corpo=(0, .010, .004), coluna=(-3, 0, 0), peito=(-6, 0, 0), cabeca=(-5, 0, 0))),
                            (1.7, dict(corpo=(0, .010, .002), coluna=(-3, 0, 0), peito=(-7, 0, 0), cabeca=(-7, 0, 0))), (2.2, dict(corpo=(0, .004, -.014)))],
         [(0, POUSA_E), (.45, CHAMA), (.95, ERGUE), (1.7, e(ERGUE, maoE=n(.202, -.156, .618))), (2.2, e(CHAMA, maoE=n(.160, -.170, .470)))] + [(2.6, POUSA_E)],
         [(0, POUSA_D), (.50, CHAMA), (1.0, e(ERGUE, maoE=n(.200, -.156, .598))), (1.7, e(ERGUE, maoE=n(.194, -.160, .612))), (2.2, e(CHAMA, maoE=n(.164, -.166, .464)))] + [(2.6, POUSA_D)],
         parte=JUNTAS, extra=treme, impacto=.95, legenda='Conjura com as duas mãos'),
]

# ---------- estudar: curvado sobre alguma coisa ----------
QUEIXO = dict(maoE=n(.090, -.196, .580), dedoE=(-.62, -.12, .78), palmaE=(-.30, .95, -.05), cotE=(1, .1, -.7), fechaE=.62)
CURVADO = dict(PES, corpo=(0, .030, -.030), quadril=(11, 0, 0), coluna=(10, 0, 0), peito=(6, 0, 0), pescoco=(0, 0, 0), cabeca=(-15, 0, 0), ombroE=(0, 0, -12), peE=(.072, -.086, .060), peD=(-.072, -.020, .060))
CLIPES += [
    dele('estudar', 5.0, [(0, {}), (1.2, dict(cabeca=(-13, 9, 4), coluna=(11, 2, 2))), (2.4, dict(corpo=(.006, .026, -.034), quadril=(12, 0, 2), coluna=(12, -2, 0), cabeca=(-17, -8, -5))), (3.7, dict(cabeca=(-11, 4, -3), coluna=(9, 0, -2)))],
         [(0, QUEIXO), (2.4, e(QUEIXO, maoE=n(.088, -.198, .586), fechaE=.50))], [(0, NO_PEITO)], True, CURVADO, respira(.8, 2), legenda='Olha de perto, mão no queixo'),
]

CLIPES[-1].alisa = 1.

# ---------- perto do rosto a mão é dele: a da Mine entrava na barba ----------
BARRIGA_E = dict(maoE=n(.112, -.206, .420), dedoE=(-.93, -.12, -.16), palmaE=(-.10, 1, -.10), cotE=(1, .55, -.30), fechaE=.22)
BARRIGA_D = dict(BARRIGA_E, maoE=n(.116, -.200, .392), dedoE=(-.92, -.12, -.10))


def gargalhada(p, t, f):
    k = abs(sen(f * 2))
    soma(p, 'peito', 2.6 * k, 0, 0)
    soma(p, 'corpo', 0, 0, -.006 * k)
    soma(p, 'cabeca', -2.6 * abs(sen(f * 2 + .06)), 0, 0)
    soma(p, 'ombroE', 0, -6 * k, 0)
    soma(p, 'ombroD', 0, 6 * k, 0)
    soma(p, 'maoE', 0, -.004 * k, .006 * k)


PENSA = dict(maoE=n(.088, -.205, .556), dedoE=(-.70, -.14, .70), palmaE=(-.25, .96, -.05), cotE=(1, .1, -.7), fechaE=.58)
ALTO = dict(maoE=n(.232, -.176, .560), dedoE=(.34, -.30, .90), palmaE=(-.30, -.95, 0), cotE=(1, .3, -.6), fechaE=0.)
PONTA = dict(maoE=n(.182, -.262, .560), dedoE=(.10, -1, .06), palmaE=(-.95, 0, -.3), cotE=(1, .1, -.6), fechaE=1.)
PULO = [(0, {}), (.10, dict(corpo=(0, .008, -.030), coluna=(9, 0, 0))), (.24, dict(corpo=(0, .036, .010), quadril=(-4, 0, 0), coluna=(-5, 0, 0), peito=(-6, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -14, 0), ombroD=(0, 14, 0), peE=(.074, .006, .076), pisaE=(16, 10), peD=(-.076, .000, .070), pisaD=(12, -10))),
        (.40, dict(corpo=(0, .034, -.018), coluna=(-2, 0, 0), peito=(-4, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -12, 0), ombroD=(0, 12, 0), peE=(.080, .010, .060), peD=(-.080, .004, .060))), (1.1, dict(corpo=(0, .028, -.014), coluna=(0, 0, 0), peito=(-1, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -6, 0), ombroD=(0, 6, 0), peE=(.080, .010, .060), peD=(-.080, .004, .060)))]
MIRA = dict(peito=(6, 0, -8), coluna=(6, 0, -4), cabeca=(-6, 0, 10))
CLIPES += [
    dele('rir', 1.2, [(0, {}), (.6, dict(cabeca=(-9, 4, 3)))], [(0, BARRIGA_E)], [(0, BARRIGA_D)], True, dict(VELHO, coluna=(1, 0, 0), peito=(1, 0, 0), cabeca=(-7, 0, 0)), gargalhada, legenda='Ri segurando a barriga'),
    dele('pensar', 3.6, [(0, {}), (1.6, dict(cabeca=(-9, 4, 7), corpo=(-.006, .004, -.008))), (2.6, dict(cabeca=(-3, 3, -2)))], [(0, PENSA), (1.7, e(PENSA, maoE=n(.090, -.205, .562), fechaE=.48))], [(0, NO_PEITO)], True, VELHO, respira(.8, 2), legenda='Pensa, mão na barba'),
    dele('susto', 1.1, PULO, [(0, SOLTA), (.10, SOLTA), (.26, ALTO), (.42, e(ALTO, maoE=n(.230, -.176, .548))), (1.1, e(ALTO, maoE=n(.224, -.176, .505), dedoE=(.30, -.72, .62), palmaE=(-.30, -.62, -.72), fechaE=.18))],
         [(0, SOLTA), (.10, SOLTA), (.28, ALTO), (.44, e(ALTO, maoE=n(.230, -.170, .540))), (1.1, e(ALTO, maoE=n(.224, -.172, .493), dedoE=(.30, -.74, .60), palmaE=(-.30, -.60, -.74), fechaE=.18))], parte=VELHO, legenda='Leva um susto'),
    dele('apontar', 1.4, [(0, {}), (.20, dict(peito=(3, 0, 5))), (.42, MIRA), (1.0, MIRA), (1.4, {})],
         [(0, SOLTA), (.20, e(DEDO, maoE=n(.190, -.140, .500), fechaE=.7)), (.42, PONTA), (1.0, e(PONTA, maoE=n(.182, -.258, .556))), (1.4, SOLTA)], [(0, SOLTA)], parte=VELHO, aponta=lambda f: janela(f, .10, .92, .10), legenda='Aponta'),
]
next(c for c in CLIPES if c.nome == 'pensar').alisa = 1.


# ---------- os da Mine, com a mão solta por fora da túnica e o corpo de velho ----------
def da_mine(nome, direita=None, passo=.6, **k):
    c = copy.copy(next(x for x in clipes.CLIPES if x.nome == nome))

    def chave(m):
        m = {**m, **SOLTA} if m['maoE'] == poses.BASE['maoE'] else dict(m)
        for p, l in (('peE', 1), ('peD', -1)):
            x, y, z = m[p]
            m[p] = (x, -.052 + (y + .052) * passo, z)
        return m
    c.chaves = [(t, chave(m)) for t, m in c.chaves]
    if direita:
        c.direita = Clipe(nome + '_direita', c.dura, [(0, direita)], c.laco, PES)
        c.direita.dele = True
    if nome in ('dano', 'abatida'):                 # o tranco da Mine esticava a barba
        c.chaves = [(t, {**m, **{k: (.6 * m[k][0], .25 * m[k][1], .25 * m[k][2]) for k in ('peito', 'coluna', 'cabeca')}} if 0 < t < .3 else m) for t, m in c.chaves]
    if nome == 'abatida':
        c.chaves = [(t, {**m, 'coluna': (20, 3, 0), 'peito': (14, 4, 0), 'cabeca': (4, 9, 6)} if .6 < t < .8 else m) for t, m in c.chaves]
    c.dele = nome not in ('abatida', 'abatida_fica', 'levantar', 'reviver')
    for a, v in k.items():
        setattr(c, a, v)
    return c


FEITOS = {c.nome for c in CLIPES}
OUTRA = dict(conversa_brava=NO_PEITO, tedio=NO_PEITO, usar=SOLTA, acenar=NO_PEITO)
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    for nome in json.load(f)['movimentos']:
        if nome not in FEITOS:
            CLIPES.append(da_mine(nome, OUTRA.get(nome)))
