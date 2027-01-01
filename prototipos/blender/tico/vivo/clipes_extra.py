"""O jeito do Tico: menino aprendiz, curioso, que não para quieto e admira a dupla.

Aqui tudo é escrito nas medidas DELE, com o corpo parado: pulso E, tornozelos e quanto o quadril anda. `Dele.pose` converte
para as da Mine, que o resto do código espera. A mão direita sai do clipe `direita`, escrito como se fosse a esquerda.
"""
import json
import os
from mathutils import Matrix, Quaternion, Vector
import boneco
import marionete
import poses
from clipes import cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe, base3

giro = boneco.giro
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    _c = json.load(f)
J = {k: Vector(v) for k, v in _c['juntas'].items()}
PALMA = Vector(_c['palma'])
IND = [Vector(p) for p in next(s for s in _c['soltas'] if s['nome'] == 'indicador')['pontos']]
MINE = boneco.Boneco()
A = MINE.ini
KB = ((J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length) / ((A['antebraco_E'] - A['braco_E']).length + (A['mao_E'] - A['antebraco_E']).length)
KP = (J['coxa'].z - J['tornozelo'].z) / (A['coxa_E'].z - A['pe_E'].z)
KX = J['tornozelo'].x / A['pe_E'].x


def _mao(p):
    """Pulso dele, visto do peito, para o da Mine: conta a partir do ombro de cada um, já girado."""
    g = giro(*p['ombroE'])
    meu, dela = J['ombro'] + g @ (J['braco'] - J['ombro']), A['ombro_E'] + g @ (A['braco_E'] - A['ombro_E'])
    return dela + (Vector(p['maoE']) - meu) / KB


def _pe(v):
    return Vector((v.x / KX, (v.y - J['coxa'].y) / KP + A['coxa_E'].y, (v.z - J['tornozelo'].z) / KP + A['pe_E'].z))


# ---------- o indicador, e a mão livre da saia da Mine ----------
def _posa(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        poses.fora_da_roupa = (lambda *a: Vector()) if isinstance(clipe, Dele) else roupa
        r = antes(self, clipe, t, modo)
        self.b.aponta = clipe.aponta(t) if getattr(clipe, 'aponta', None) else 0.
        return r
    return pose


def _passo(antes=marionete.Molas.passo):
    def passo(self, *a, **k):
        antes(self, *a, **k)
        b = self.b
        for i, d in (('indicador1', 'dedos_E'), ('indicador2', 'dedos2_E')):
            b.rot[i] = b.rot[d].slerp(Quaternion(), getattr(b, 'aponta', 0.))
        b.calcular(['indicador1', 'indicador2'])
    return passo


# ---------- um movimento dele ----------
TRONCO = ('corpo', 'quadril', 'coluna', 'peito', 'pescoco', 'cabeca', 'ombroE', 'ombroD', 'peE', 'peD', 'pisaE', 'pisaD', 'joelhoE', 'joelhoD')
PES = dict(peE=(.063, .001, .065), peD=(-.063, .001, .065), pisaE=(0, 9), pisaD=(0, -9), segueE=1.)
SOLTA = dict(maoE=(.153, -.014, .317), dedoE=(.08, -.22, -.97), palmaE=(-.96, .20, -.10), cotE=(.7, 1, -.05), fechaE=.42)


class Dele(Clipe):
    """O tronco e as mãos têm cada um o seu ritmo: as chaves não precisam cair nos mesmos tempos."""

    def __init__(self, nome, dura, tronco, maos, laco=False, extra=None, passo=False, **k):
        super().__init__(nome, dura, maos, laco, {**PES, **SOLTA}, None, **k)
        self.tronco = Clipe(nome, dura, tronco, laco, PES)
        self.junto, self.passo = extra, passo             # passo: os pés e o quadril já vêm nas medidas da Mine, de `marcha`

    def pose(self, t):
        p, q = super().pose(t), self.tronco.pose(t)
        for n in TRONCO:
            p[n] = q[n]
        p['corpo'] = p['corpo'] / KP
        p['peE'], p['peD'] = _pe(p['peE']), _pe(p['peD'])
        antes = p['dedoE'].copy(), p['palmaE'].copy()
        if self.junto:
            self.junto(p, t, t / self.dura)
        p['maoE'] = _mao(p)
        if (p['dedoE'], p['palmaE']) != antes:
            p['giroE'] = base3(p['dedoE'], p['palmaE']).to_quaternion()
        return p


def outro_lado(m):
    """O tronco visto no espelho, para a mão direita que é escrita como esquerda."""
    r = {}
    for n, v in m.items():
        if n.startswith('segue'):
            continue
        k = n[:-1] + {'E': 'D', 'D': 'E'}[n[-1]] if n[-1] in 'ED' else n
        r[k] = (v[0], -v[1]) if n.startswith('pisa') else (-v[0], v[1], v[2]) if n.startswith(('pe', 'corpo', 'joelho')) and not n.startswith(('peito', 'pescoco')) else (v[0], -v[1], -v[2])
    return r


def dele(nome, dura, tronco, E, D, laco=False, extra=None, extra_d=None, aponta=None, **k):
    c = Dele(nome, dura, tronco, E, laco, extra, **k)
    c.direita = Dele(nome + '_direita', dura, [(t, outro_lado(m)) for t, m in tronco], D, laco, extra_d or extra)
    c.aponta = aponta
    return c


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


def na_cabeca(ponta, dedo, palma, pose, indicador=False, longe=(0, 0, 0)):
    """Mão que toca um ponto da cabeça: ponta do dedo, dedo e palma vistos da cabeça parada; `pose` diz como a cabeça está."""
    Rp, Rc = giro(*pose.get('pescoco', (0, 0, 0))), giro(*pose.get('cabeca', (0, 0, 0)))
    Q = base3(dedo, palma) @ base3(J['ponta'] - J['pulso'], PALMA).transposed()
    leva = (IND[2] if indicador else J['ponta']) - J['pulso']
    w = Vector(ponta) + Vector(longe) - Q @ leva
    R = Rp @ Rc
    return dict(maoE=tuple(J['pescoco'] + Rp @ (J['cabeca'] - J['pescoco'] + Rc @ (w - J['cabeca']))), dedoE=tuple(R @ Vector(dedo)), palmaE=tuple(R @ Vector(palma)))


if not getattr(marionete, '_tico', False):
    marionete._tico = True
    marionete.Transfere.pose, marionete.Molas.passo = _posa(), _passo()

# ---------- parada: na ponta dos pés, olhando em volta ----------
PONTA = dict(corpo=(0, -.006, .020), pisaE=(24, 9), pisaD=(24, -9), coluna=(-2, 0, 0), peito=(-2, 0, 0), cabeca=(2, 0, 0))
CALCANHAR = dict(corpo=(0, .010, -.003), pisaE=(-9, 9), pisaD=(-9, -9), quadril=(-2, 0, 0), coluna=(2, 0, 0), peito=(2, 0, 0), cabeca=(-2, 0, 0))
ESPIA_E = dict(corpo=(.010, 0, -.003), quadril=(0, 3, 4), coluna=(1, -3, 4), peito=(1, -2, 6), pescoco=(3, 0, 6), cabeca=(-5, 6, 20))
ESPIA_D = dict(corpo=(-.011, 0, -.004), quadril=(0, -3, -4), coluna=(0, 3, -4), peito=(-2, 2, -6), pescoco=(-3, 0, -6), cabeca=(-9, -7, -20))
ATRAS = e(SOLTA, maoE=(.158, .008, .324), dedoE=(.14, -.05, -.99), fechaE=.20)
FRENTE = e(SOLTA, maoE=(.154, -.032, .320), dedoE=(.04, -.40, -.91), fechaE=.55)
parada = dele('parada', 5.6, [
    (0, {}), (.40, CALCANHAR), (.75, PONTA), (1.05, CALCANHAR), (1.40, e(PONTA, corpo=(0, -.006, .023), pisaE=(27, 9), pisaD=(27, -9))), (1.85, dict(corpo=(0, 0, -.005))),
    (2.30, ESPIA_E), (3.05, e(ESPIA_E, corpo=(.012, 0, -.001), cabeca=(-8, 9, 23))), (3.60, ESPIA_D), (4.45, e(ESPIA_D, corpo=(-.013, 0, -.002), cabeca=(-12, -4, -25))), (5.0, dict(cabeca=(3, 0, 0), corpo=(0, 0, -.003)))],
    [(0, {}), (.40, FRENTE), (.75, ATRAS), (1.05, FRENTE), (1.40, ATRAS), (1.85, {}), (2.40, e(SOLTA, maoE=(.160, .000, .322), fechaE=.60)), (3.70, e(FRENTE, fechaE=.25)), (4.60, {})],
    [(0, e(SOLTA, fechaE=.55)), (.45, FRENTE), (.80, ATRAS), (1.10, FRENTE), (1.45, ATRAS), (1.95, e(FRENTE, fechaE=.65)), (2.30, e(FRENTE, fechaE=.20)), (2.60, e(FRENTE, fechaE=.65)), (2.95, e(FRENTE, fechaE=.20)), (3.60, e(SOLTA, maoE=(.160, .000, .322))), (4.80, {})],
    True, respira(1., 3), legenda='Parada, sem parar quieto')


# ---------- andar e correr ----------
def saltita():
    base = marcha(.54, .150, .062, .024, 2, corre=False)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        soma(p, 'coluna', 0, 2.5 * sen(f), 0)
        soma(p, 'cabeca', -1 + 2.2 * cos(2 * f - .62), -3.5 * sen(f - .06), 0)
        for s in 'ED':
            soma(p, 'ombro' + s, 0, (-3 if s == 'E' else 3) * (.5 + .5 * cos(2 * f - .5)), 0)
        p['maoE'] = Vector((.158 + .004 * abs(g), -.010 + .082 * g, .323 + .034 * g * g))
        p['dedoE'], p['palmaE'], p['cotE'] = Vector((.10, -.32 + .52 * g, -.88)), Vector((-1, .05, -.05)), Vector((.6, 1, -.05))
        p['fechaE'] = .42 - .12 * g
    return extra


def corre(rumo=0., vira=0., amplo=.165, chao=.40, alto=.090):
    """Corrida de criança: passo curto e rápido, braços soltos que balançam abertos."""
    base = marcha(chao, amplo, alto, .017, 11, rumo=rumo, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        soma(p, 'coluna', 0, 4 * sen(f - .03), 0)
        soma(p, 'cabeca', 0, -4.5 * sen(f - .08), 0)
        p['maoE'] = Vector((.176 + .010 * sen(f), -.040 + .088 * g, .366 + .020 * g * g - .016 * g))
        p['dedoE'], p['palmaE'], p['cotE'] = Vector((.30, -.62 + .55 * g, -.40 - .15 * g)), Vector((-.92, .10, -.38)), Vector((.9, 1, -.1))
        p['fechaE'] = .30 + .10 * g
    return extra


def marcha_dele(nome, dura, extra, amplo, chao, **k):
    c = Dele(nome, dura, None, None, True, extra, velocidade=2 * amplo / (chao * dura), **k)
    return c


CLIPES = [
    parada,
    marcha_dele('andar', .68, saltita(), .150, .54, legenda='Anda saltitando'),
    marcha_dele('correr', .38, corre(), .165, .40, vento=(0, .9, .05), legenda='Corre de braços soltos'),
    marcha_dele('correr_tras', .44, corre(180, 0, .120, .44, .055), .120, .44, vento=(0, -.5, 0), legenda='Recua, olhando à frente'),
    marcha_dele('correr_E', .42, corre(90, 42, .130, .42, .062), .130, .42, vento=(-.6, 0, 0), legenda='Corre para a esquerda dele'),
    marcha_dele('correr_D', .42, corre(-90, -42, .130, .42, .062), .130, .42, vento=(.6, 0, 0), legenda='Corre para a direita dele'),
]

# ---------- conversa: conta tudo com as duas mãos ----------
ABERTA = dict(palmaE=(-.55, -.45, .70), dedoE=(.45, -.70, .55), cotE=(1, .4, -.6), fechaE=.10)
RISTE = dict(maoE=(.176, -.122, .470), dedoE=(.14, -.42, .90), palmaE=(-.80, -.50, -.10), cotE=(1, .3, -.8), fechaE=1.)
PERTO = dict(maoE=(.098, -.135, .428), dedoE=(-.45, -.80, .20), palmaE=(-.55, .30, .78), cotE=(1, .4, -.5), fechaE=.22)
CLIPES += [
    dele('conversa', 4.0, [
        (0, dict(cabeca=(-3, 3, 0))),
        (.40, dict(corpo=(0, -.004, .006), peito=(-5, 0, 0), cabeca=(-7, 0, 2), pisaE=(9, 9), pisaD=(9, -9))),
        (.75, dict(corpo=(0, -.002, -.008), coluna=(3, 0, 0), peito=(3, 0, 3), cabeca=(2, 5, 4))),
        (1.15, dict(corpo=(-.006, 0, -.004), peito=(1, 0, 7), cabeca=(-3, -5, -8))),
        (1.75, dict(corpo=(.004, 0, .004), peito=(-4, 0, -5), cabeca=(-8, 4, 5), pisaE=(7, 9), pisaD=(7, -9))),
        (2.30, dict(corpo=(.006, 0, -.005), peito=(0, 0, -5), cabeca=(-1, 7, 7))),
        (2.85, dict(corpo=(0, -.006, -.007), quadril=(3, 0, 0), coluna=(4, 0, 0), peito=(4, 0, 2), cabeca=(-7, -3, -3))),
        (3.45, dict(corpo=(0, -.002, -.003), peito=(1, 0, 0), cabeca=(3, 2, 0)))],
        [(0, PERTO), (.40, e(ABERTA, maoE=(.182, -.108, .482))), (.75, e(ABERTA, maoE=(.186, -.104, .452), dedoE=(.55, -.72, .30))), (1.20, e(PERTO, maoE=(.112, -.128, .440))),
         (1.70, RISTE), (1.95, e(RISTE, maoE=(.172, -.134, .456), dedoE=(.10, -.62, .77))), (2.20, RISTE),
         (2.85, e(ABERTA, maoE=(.128, -.150, .446), dedoE=(.05, -.95, .28), palmaE=(-.35, .15, .92))), (3.45, e(PERTO, maoE=(.118, -.118, .420)))],
        [(0, e(PERTO, maoE=(.104, -.122, .408), fechaE=.35)), (.43, e(ABERTA, maoE=(.178, -.112, .470))), (.80, e(ABERTA, maoE=(.183, -.106, .444), dedoE=(.50, -.75, .22))),
         (1.15, e(ABERTA, maoE=(.146, -.138, .470), dedoE=(.10, -.80, .55), palmaE=(-.70, .05, .70))), (1.40, e(ABERTA, maoE=(.150, -.140, .446), dedoE=(.12, -.92, .30), palmaE=(-.62, .05, .78))),
         (1.95, e(SOLTA, maoE=(.146, -.072, .366), dedoE=(-.15, -.80, -.55), fechaE=.45)), (2.40, e(SOLTA, maoE=(.146, -.066, .360), dedoE=(-.15, -.80, -.55), fechaE=.45)),
         (2.92, e(ABERTA, maoE=(.136, -.146, .438), dedoE=(.12, -.95, .20), palmaE=(-.35, .10, .93))), (3.50, e(PERTO, maoE=(.110, -.118, .404), fechaE=.30))],
        True, respira(.6, 3), aponta=lambda t: janela(t, 1.35, 2.62, .28), legenda='Conversa com as duas mãos'),
]

# ---------- pular de alegria, em laço ----------
AGACHA = dict(corpo=(0, .004, -.046), quadril=(9, 0, 0), coluna=(8, 0, 0), peito=(4, 0, 0), cabeca=(-9, 0, 0))
CIMA = dict(maoE=(.206, -.066, .556), dedoE=(.35, -.25, .90), palmaE=(-.55, -.82, 0), cotE=(1, .2, -.6), fechaE=.95)
BAIXO = dict(maoE=(.158, .006, .345), dedoE=(.10, -.15, -.98), palmaE=(-.95, .1, 0), cotE=(.8, 1, 0), fechaE=.90)
CLIPES += [
    dele('pular', .96, [
        (0, AGACHA),
        (.13, dict(corpo=(0, -.004, .020), quadril=(-2, 0, 0), coluna=(-3, 0, 0), peito=(-6, 0, 0), cabeca=(-5, 0, 0), pisaE=(34, 6), pisaD=(34, -6))),
        (.24, dict(corpo=(0, -.003, .088), peE=(.066, .018, .124), peD=(-.064, .006, .132), pisaE=(44, 8), pisaD=(38, -8), quadril=(-3, 0, 0), coluna=(-5, 0, 0), peito=(-7, 0, 0), cabeca=(-8, 3, 0))),
        (.36, dict(corpo=(0, -.002, .116), peE=(.072, .034, .168), peD=(-.068, .010, .182), pisaE=(40, 10), pisaD=(24, -10), quadril=(-1, 0, 0), coluna=(-5, 0, 0), peito=(-7, 0, 0), cabeca=(-9, 5, 2))),
        (.48, dict(corpo=(0, -.001, .080), peE=(.068, .014, .128), peD=(-.066, .004, .134), pisaE=(26, 9), pisaD=(20, -9), quadril=(1, 0, 0), coluna=(-3, 0, 0), peito=(-5, 0, 0), cabeca=(-7, 3, 1))),
        (.59, dict(corpo=(0, 0, .010), pisaE=(18, 9), pisaD=(18, -9), quadril=(3, 0, 0), coluna=(0, 0, 0), peito=(-2, 0, 0), cabeca=(-3, 0, 0))),
        (.70, dict(corpo=(0, .003, -.034), quadril=(7, 0, 0), coluna=(6, 0, 0), peito=(3, 0, 0), cabeca=(2, 0, 0)))],
        [(0, BAIXO), (.16, e(BAIXO, maoE=(.190, -.060, .420), dedoE=(.35, -.65, .10), palmaE=(-.85, -.1, -.3))), (.30, CIMA), (.48, e(CIMA, maoE=(.212, -.058, .552))), (.68, e(CIMA, maoE=(.206, -.076, .500), dedoE=(.40, -.60, .60), palmaE=(-.65, -.60, -.1), fechaE=.7))],
        [(0, e(BAIXO, fechaE=.75)), (.18, e(BAIXO, maoE=(.190, -.064, .414), dedoE=(.35, -.65, .10), palmaE=(-.85, -.1, -.3))), (.33, e(CIMA, maoE=(.202, -.080, .546))), (.50, e(CIMA, maoE=(.208, -.072, .544))), (.71, e(CIMA, maoE=(.200, -.084, .488), dedoE=(.40, -.65, .50), palmaE=(-.65, -.60, -.1), fechaE=.7))],
        True, legenda='Pula de alegria'),
]

# ---------- ajeitar os óculos: baixa a cabeça, e o indicador empurra a ponte ----------
MEXE = [(0, {}), (.34, dict(pescoco=(4, 0, 3), cabeca=(10, 1, 7), ombroE=(0, -6, -14))),
        (.56, dict(pescoco=(8, 0, 6), cabeca=(19, 3, 16), peito=(1, 0, 0), ombroE=(0, -11, -26))),
        (.74, dict(pescoco=(8, 0, 6), cabeca=(19, 3, 16), peito=(1, 0, 0), ombroE=(0, -11, -26))),
        (.96, dict(pescoco=(7, 0, 7), cabeca=(12, 3, 17), peito=(0, 0, 0), ombroE=(0, -13, -30))),
        (1.12, dict(pescoco=(7, 0, 7), cabeca=(12, 3, 17), peito=(0, 0, 0), ombroE=(0, -13, -30))),
        (1.40, dict(pescoco=(5, 0, 5), cabeca=(8, 3, 11), ombroE=(0, -8, -16))), (1.85, dict(cabeca=(-7, 5, 3), peito=(-3, 0, 0), corpo=(0, 0, .003))), (2.4, {})]
_m = Clipe('mexe', 2.4, MEXE, False, PES)


def _oculos(t, longe):
    q = _m.pose(t)
    p = {n: tuple(q[n]) for n in ('pescoco', 'cabeca')}
    n = Vector((.25, -.45, -.86))                     # por onde o dedo chega e sai: por baixo e pela frente
    return e(na_cabeca((.003, -.1955, .6950), (-.20, -.13, .97), (-.97, -.13, -.22), p, True, tuple(n * longe)), cotE=(.6, .2, -1), fechaE=1.)


CLIPES += [
    dele('ajeitar_oculos', 2.4, MEXE,
         [(0, {}), (.24, dict(maoE=(.158, -.095, .392), dedoE=(-.05, -.80, .25), palmaE=(-.98, .05, .05), cotE=(1, .6, -.4), fechaE=.75)), (.46, _oculos(.46, .040))]
         + [(t, _oculos(t, l)) for t, l in ((.57, .012), (.66, .0), (.74, .0), (.82, .0), (.90, .0), (.98, .0), (1.06, .0), (1.12, .0), (1.20, .014), (1.30, .045))]
         + [(1.56, dict(maoE=(.160, -.105, .400), dedoE=(-.05, -.80, .10), palmaE=(-.98, .05, .05), cotE=(1, .6, -.4), fechaE=.60)), (2.0, {}), (2.4, {})],
         [(0, {}), (.6, e(SOLTA, maoE=(.155, -.004, .318), fechaE=.60)), (1.8, FRENTE), (2.4, {})],
         False, respira(.5, 1), aponta=lambda t: janela(t, .14, 1.62, .24), impacto=.70, legenda='Ajeita os óculos'),
]

# ---------- coçar a cabeça, sem jeito ----------
JEITO = dict(corpo=(-.008, 0, -.004), quadril=(0, -3, -2), coluna=(2, 3, 0), peito=(2, 2, -3), pescoco=(3, -4, 0), cabeca=(7, -11, 9), ombroD=(0, 16, 6), pisaE=(0, -4), pisaD=(0, 6))
COCA = [(0, {}), (.45, JEITO), (1.0, e(JEITO, cabeca=(9, -9, 11))), (1.55, e(JEITO, cabeca=(6, -12, 7), corpo=(-.010, 0, -.002))), (1.95, JEITO), (2.45, dict(cabeca=(2, 3, 0))), (2.8, {})]
_k = Clipe('coca', 2.8, COCA, False, PES)


def _nuca(t, longe, raspa=0.):
    q = _k.pose(t)
    p = {n: (q[n].x, -q[n].y, -q[n].z) for n in ('pescoco', 'cabeca')}       # visto no espelho
    return e(na_cabeca((.176, .118 + raspa * .5, .700 + raspa), (-.16, .52, .84), (-.86, -.50, .10), p, False, (longe, longe * .3, 0)), cotE=(1, .1, -.1), fechaE=.22 - raspa * 6)


CLIPES += [
    dele('cocar_cabeca', 2.8, COCA,
         [(0, {}), (.45, e(SOLTA, maoE=(.166, -.018, .322), dedoE=(.16, -.30, -.94), fechaE=.60)), (1.4, e(SOLTA, maoE=(.168, -.034, .326), dedoE=(.16, -.40, -.90), fechaE=.35)), (2.0, e(SOLTA, maoE=(.164, -.018, .322), dedoE=(.14, -.30, -.94))), (2.5, {}), (2.8, {})],
         [(0, {}), (.22, dict(maoE=(.214, -.050, .420), dedoE=(.30, -.60, .10), palmaE=(-.80, .10, .20), cotE=(1, .4, -.3), fechaE=.40)), (.42, _nuca(.42, .045))]
         + [(.52 + i * .10, _nuca(.52 + i * .10, .004, .014 * (-1) ** i)) for i in range(15)]
         + [(2.04, _nuca(2.04, .045)), (2.26, dict(maoE=(.212, -.045, .415), dedoE=(.30, -.60, -.10), palmaE=(-.90, .10, .10), cotE=(1, .4, -.3), fechaE=.40)), (2.60, {}), (2.8, {})],
         False, respira(.5, 1), legenda='Coça a cabeça, sem jeito'),
]

# ---------- os gestos da Mine que ele não alcança, de braço curto e cabeça grande, refeitos no jeito dele ----------
BARRIGA = dict(maoE=(.112, -.128, .400), dedoE=(-.97, -.12, .02), palmaE=(-.10, .98, -.05), cotE=(1, .5, -.3), fechaE=.12)
PALMAS = dict(maoE=(.172, -.132, .468), dedoE=(.28, -.30, .91), palmaE=(-.25, -.93, -.20), cotE=(1, .3, -.7), fechaE=.04)
MURCHA = dict(maoE=(.146, -.052, .314), dedoE=(.02, -.30, -.95), palmaE=(-.93, .32, -.10), cotE=(.8, 1, 0), fechaE=.32)


def gargalha(p, t, f):
    k = abs(sen(f * 2))
    soma(p, 'peito', 3 * k, 0, 0)
    soma(p, 'cabeca', -3.5 * abs(sen(f * 2 + .06)), 0, 0)
    soma(p, 'corpo', 0, 0, -.007 * k)
    soma(p, 'ombroE', 0, -5 * k, 0)
    soma(p, 'ombroD', 0, 5 * k, 0)


AI = dict(corpo=(0, .014, .012), quadril=(-5, 0, 0), coluna=(-7, 0, 0), peito=(-7, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -14, 0), ombroD=(0, 14, 0), peE=(.066, .026, .075), pisaE=(18, 9), peD=(-.068, .020, .072), pisaD=(16, -9))
AI2 = dict(corpo=(0, .016, -.012), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-2, 0, 0), ombroE=(0, -12, 0), ombroD=(0, 12, 0), peE=(.070, .026, .065), peD=(-.070, .020, .065))
VIVA = dict(corpo=(0, 0, .002), peito=(-5, 0, 0), cabeca=(-8, 7, 0))
BATE = dict(PES, corpo=(-.012, .004, -.006), quadril=(0, -4, -5), coluna=(5, 4, 2), peito=(5, 1, 2), pescoco=(3, 0, 0), cabeca=(2, 8, 8), ombroE=(0, 4, -4), ombroD=(0, -4, 4), peE=(.074, -.030, .065), pisaE=(0, 18), pisaD=(0, -6))
CABISBAIXO = dict(PES, corpo=(0, .004, -.004), coluna=(8, 0, 0), peito=(8, 0, 0), pescoco=(5, 0, 0), cabeca=(12, 4, 0), ombroE=(0, 7, -8), ombroD=(0, -7, 8), peE=(.052, .001, .065), peD=(-.052, .001, .065), pisaE=(0, -9), pisaD=(0, 9))
PENSA = [(0, dict(pescoco=(3, 0, 3), cabeca=(6, 6, 9))), (1.5, dict(pescoco=(3, 0, 2), cabeca=(3, 8, 4), corpo=(-.005, 0, .002))), (2.5, dict(pescoco=(3, 0, 3), cabeca=(4, 9, 14), corpo=(.004, 0, -.002)))]
_q = Clipe('pensa', 3.4, PENSA, True, dict(PES, ombroE=(0, -2, -12), peito=(2, 0, 0)))


def _queixo(t):
    q = _q.pose(t)
    batuca = .004 * max(0., sen(t / 3.4 * 6)) * (1 if t < 1.5 else 0)
    return e(na_cabeca((.040, -.171 - batuca, .574), (-.20, -.20, .95), (-.82, .10, -.52), {n: tuple(q[n]) for n in ('pescoco', 'cabeca')}, True), cotE=(.8, .2, -1), fechaE=1.)


CLIPES += [
    dele('rir', 1.0, [(0, dict(coluna=(3, 0, 0), peito=(2, 0, 0), cabeca=(-6, 4, 0), quadril=(2, 0, 0))), (.5, dict(coluna=(5, 0, 0), peito=(4, 0, 0), cabeca=(-8, -4, 2), quadril=(3, 0, 0)))],
         [(0, BARRIGA)], [(0, e(BARRIGA, maoE=(.120, -.120, .372), dedoE=(-.98, -.10, -.06)))], True, gargalha, legenda='Ri com as mãos na barriga'),
    dele('susto', .90, [(0, {}), (.08, dict(corpo=(0, .004, -.018), coluna=(7, 0, 0), cabeca=(4, 0, 0))), (.18, AI), (.30, AI2), (.90, e(AI2, corpo=(0, .013, -.008), coluna=(-2, 0, 0), peito=(-3, 0, 0), ombroE=(0, -6, 0), ombroD=(0, 6, 0)))],
         [(0, {}), (.18, PALMAS), (.30, e(PALMAS, maoE=(.168, -.134, .460))), (.90, e(PALMAS, maoE=(.164, -.128, .436), dedoE=(.22, -.45, .86), fechaE=.18))],
         [(0, {}), (.20, e(PALMAS, maoE=(.166, -.138, .474))), (.32, e(PALMAS, maoE=(.164, -.138, .462))), (.90, e(PALMAS, maoE=(.160, -.130, .424), dedoE=(.22, -.52, .82), fechaE=.22))], legenda='Leva um susto'),
    dele('pensar', 3.4, [(t, e(dict(ombroE=(0, -2, -12), peito=(2, 0, 0)), m)) for t, m in PENSA],
         [(i * .17, _queixo(i * .17)) for i in range(20)], [(0, e(BARRIGA, maoE=(.112, -.126, .378), fechaE=.25))], True, respira(.6, 2), aponta=lambda t: 1., legenda='Pensa, dedo no queixo'),
    dele('comemorar', 1.30, [(0, {}), (.16, AGACHA),
         (.34, dict(corpo=(0, -.002, .098), peE=(.070, .036, .160), pisaE=(46, 8), peD=(-.066, .004, .136), pisaD=(34, -8), quadril=(-3, 0, 0), coluna=(-6, 0, 0), peito=(-7, 0, 0), cabeca=(-9, 0, 0))),
         (.52, dict(corpo=(0, .002, -.036), quadril=(6, 0, 0), coluna=(4, 0, 0), peito=(-1, 0, 0), cabeca=(-6, 0, 0))), (.72, VIVA), (.98, e(VIVA, cabeca=(-8, -4, 2))), (1.30, {})],
         [(0, {}), (.15, BAIXO), (.33, CIMA), (.52, e(CIMA, maoE=(.210, -.070, .540))), (.72, CIMA), (.98, e(CIMA, maoE=(.210, -.064, .550))), (1.30, {})],
         [(0, {}), (.17, BAIXO), (.36, e(CIMA, maoE=(.202, -.078, .548))), (.55, e(CIMA, maoE=(.206, -.084, .528))), (.74, e(CIMA, maoE=(.204, -.074, .550))), (1.0, e(CIMA, maoE=(.200, -.080, .540))), (1.30, {})], legenda='Comemora'),
    dele('acenar', .80, [(0, dict(corpo=(.005, 0, .012), pisaE=(15, 9), pisaD=(15, -9), quadril=(0, 2, 0), peito=(-3, -3, 0), cabeca=(-4, 5, 2), ombroE=(0, -8, 0))), (.4, dict(corpo=(-.005, 0, .016), pisaE=(18, 9), pisaD=(18, -9), quadril=(0, -2, 0), peito=(-3, 2, 0), cabeca=(-4, -4, 2), ombroE=(0, -8, 0)))],
         [(0, dict(maoE=(.236, -.056, .560), dedoE=(.72, -.18, .67), palmaE=(-.10, -.98, -.15), cotE=(1, .2, -.8), fechaE=.03)), (.4, dict(maoE=(.222, -.066, .574), dedoE=(-.02, -.22, .97), palmaE=(-.05, -.98, -.22), cotE=(1, .2, -.8), fechaE=.03))],
         [(0, e(SOLTA, fechaE=.55))], True, legenda='Acena na ponta dos pés'),
    dele('tedio', 3.4, [(0, BATE), (.35, e(BATE, pisaE=(-16, 18))), (.55, BATE), (.90, e(BATE, pisaE=(-16, 18))), (1.10, BATE), (1.45, e(BATE, pisaE=(-14, 18))), (1.65, BATE), (2.2, e(BATE, cabeca=(-7, 9, -8), peito=(1, 0, -2), corpo=(-.013, .004, -.003))), (2.8, e(BATE, cabeca=(8, 5, 4), corpo=(-.012, .004, -.010)))],
         [(0, e(MURCHA, maoE=(.160, -.050, .318))), (1.7, e(MURCHA, maoE=(.163, -.036, .320))), (2.6, e(MURCHA, maoE=(.158, -.062, .321)))], [(0, e(MURCHA, maoE=(.158, -.040, .318), fechaE=.45)), (2.0, e(MURCHA, maoE=(.156, -.052, .320), fechaE=.30))], True, respira(.9, 2), legenda='Entediado, bate o pé'),
    dele('triste', 3.8, [(0, CABISBAIXO), (1.9, e(CABISBAIXO, cabeca=(15, -3, -4), corpo=(.004, .004, -.007)))],
         [(0, e(MURCHA, maoE=(.146, -.070, .317)))], [(0, e(MURCHA, maoE=(.151, -.060, .316), fechaE=.45))], True, respira(1.1, 2), legenda='Cabisbaixo'),
    dele('apontar', 1.20, [(0, {}), (.16, dict(peito=(-2, 0, 10), cabeca=(-2, 0, -5))), (.30, dict(corpo=(0, -.008, .010), pisaE=(14, 9), pisaD=(14, -9), coluna=(3, 0, -5), peito=(3, 0, -10), cabeca=(-5, 0, 12), ombroE=(0, -4, -10))),
         (.85, dict(corpo=(0, -.007, .006), pisaE=(9, 9), pisaD=(9, -9), coluna=(3, 0, -5), peito=(3, 0, -9), cabeca=(-5, 3, 11), ombroE=(0, -4, -10))), (1.20, {})],
         [(0, {}), (.15, dict(maoE=(.156, -.108, .424), dedoE=(-.05, -.75, .60), palmaE=(-.95, -.10, -.2), cotE=(1, .5, -.5), fechaE=.9)), (.30, dict(maoE=(.078, -.188, .504), dedoE=(-.04, -1, .10), palmaE=(-.95, 0, -.3), cotE=(1, .1, -.6), fechaE=1.)),
          (.85, dict(maoE=(.080, -.184, .500), dedoE=(-.04, -1, .08), palmaE=(-.95, 0, -.3), cotE=(1, .1, -.6), fechaE=1.)), (1.02, dict(maoE=(.150, -.110, .400), dedoE=(0, -.85, -.10), palmaE=(-.97, 0, -.1), cotE=(1, .6, -.4), fechaE=.7)), (1.20, {})],
         [(0, {}), (.35, e(ATRAS, fechaE=.6)), (.85, e(ATRAS, fechaE=.5)), (1.20, {})], aponta=lambda t: janela(t, .05, 1.14, .16), legenda='Aponta, animado'),
]

# ---------- abatido: os braços dele não chegam ao chão como os da Mine. Um cai solto e o outro segura a barriga ----------
JOELHOS = dict(corpo=(0, .018, -.114), quadril=(9, 0, 0), peE=(.068, .138, .064), peD=(-.068, .138, .064), pisaE=(78, 0), pisaD=(78, 0), joelhoE=(.2, -1, -.4), joelhoD=(-.2, -1, -.4))
CAIDO = e(JOELHOS, coluna=(14, 3, 0), peito=(13, 3, 0), pescoco=(6, 0, 0), cabeca=(10, 7, 5), ombroE=(0, 8, -4), ombroD=(0, -6, 8))
LARGADA = dict(maoE=(.148, -.078, .352), dedoE=(.10, -.52, -.85), palmaE=(-.96, .10, -.10), cotE=(.8, 1, .2), fechaE=.35)
DOI = e(BARRIGA, maoE=(.112, -.142, .392), fechaE=.30)
CLIPES += [
    dele('abatida', .90, [
        (0, {}), (.18, dict(corpo=(0, .018, -.036), coluna=(-9, 4, -4), peito=(-9, 4, -6), cabeca=(12, 8, -4), pisaE=(-6, 9))),
        (.46, e(JOELHOS, coluna=(2, 2, 0), peito=(1, 2, 0), cabeca=(-6, 5, 0))), (.66, e(CAIDO, coluna=(19, 3, 0), peito=(17, 3, 0), cabeca=(19, 8, 5))), (.90, CAIDO)],
        [(0, {}), (.18, dict(maoE=(.205, -.060, .480), dedoE=(.55, -.35, .60), palmaE=(-.55, -.75, .10), cotE=(1, .5, -.4), fechaE=.10)), (.46, dict(maoE=(.182, -.050, .400), dedoE=(.45, -.40, -.55), palmaE=(-.80, .05, -.40), cotE=(1, .8, -.2), fechaE=.20)), (.70, e(LARGADA, maoE=(.156, -.092, .358))), (.90, LARGADA)],
        [(0, {}), (.20, dict(maoE=(.195, -.075, .465), dedoE=(.45, -.45, .55), palmaE=(-.60, -.70, .05), cotE=(1, .5, -.4), fechaE=.15)), (.50, e(BARRIGA, maoE=(.130, -.150, .410), dedoE=(-.80, -.45, -.10), fechaE=.30)), (.70, DOI), (.90, DOI)], legenda='Cai de joelhos'),
    dele('abatida_fica', 2.6, [(0, CAIDO), (1.3, e(CAIDO, coluna=(11, 3, 0), peito=(10, 3, 0), cabeca=(5, 5, 2)))], [(0, LARGADA)], [(0, DOI)], True, respira(1.3, 1), legenda='Abatido, esperando ajuda'),
    dele('levantar', .95, [
        (0, CAIDO), (.28, e(JOELHOS, coluna=(8, 0, 0), peito=(5, 0, 0), cabeca=(-6, 0, 0))),
        (.56, dict(corpo=(0, .006, -.070), quadril=(14, 0, 0), coluna=(11, 0, 0), peito=(5, 0, 0), cabeca=(-15, 0, 0), peE=(.068, -.040, .065), peD=(-.068, .084, .082), pisaD=(38, -6))), (.95, {})],
        [(0, LARGADA), (.28, e(LARGADA, maoE=(.158, -.066, .340), dedoE=(.08, -.40, -.91))), (.56, e(SOLTA, maoE=(.180, -.052, .340), dedoE=(.22, -.30, -.92), fechaE=.60)), (.95, {})],
        [(0, DOI), (.30, e(BARRIGA, maoE=(.138, -.125, .392), dedoE=(-.55, -.60, -.45), fechaE=.4)), (.56, e(SOLTA, maoE=(.168, -.020, .336), dedoE=(.12, -.10, -.98), fechaE=.60)), (.95, {})], legenda='Levanta'),
]
