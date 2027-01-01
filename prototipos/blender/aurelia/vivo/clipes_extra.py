"""O jeito da Aurélia: rainha triste e solene, artífice e tecelã. Tudo lento e controlado; só o golpe é seco.

`o(x, y, z)` é o lugar do pulso E nas medidas DELA, com o corpo parado; vira a medida da Mine que o ateliê espera.
A mão direita (a da manga larga) sai de outro clipe, escrito como se fosse a esquerda (`direita`).
"""
import copy
import json
import math
import os
import numpy as np
from mathutils import Vector
import boneco
import clipes
import marionete
import poses
import vivo_pano
from clipes import cos, marcha, respira, sen, soma, suaviza
from poses import Clipe
import duras

duras.ligar()
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length


def o(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    """Nos movimentos dela, a mão não é afastada da saia da Mine: quem afasta é o `tronco` do corpo.json."""
    def pose(self, clipe, t, modo):
        poses.fora_da_roupa = (lambda *a: Vector()) if getattr(clipe, 'dela', False) else roupa
        return antes(self, clipe, t, modo)
    return pose


def _alvo(antes=vivo_pano.Grade.alvo):
    """De joelhos sobra pano. Empilhado, ele dobrava em quina no chão e o vestido furava o manto.
    Aqui o pano se abre em rampa reta da cintura ao chão, com o mesmo comprimento: a roda do vestido se espalha em volta dela."""
    def alvo(self):
        x, fora = antes(self)
        L, C = self.f['linhas'], self.f['colunas']
        P = self.P0.reshape(L, C, 3)
        s = np.concatenate([np.zeros((1, C)), np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=2), 0)])
        X = x.reshape(L, C, 3)
        falta = np.maximum(0, .010 - X[-1, :, 2])
        k = np.clip(falta / .035, 0, 1)
        k = (k * k * (3 - 2 * k))[None, :, None]
        alto = X[0, :, 2] - .010
        largo = np.sqrt(np.maximum(s[-1] ** 2 - alto ** 2, 1e-8))
        plano = fora.reshape(L, C, 3)[-1] * (1, 1, 0)
        plano = plano / np.maximum(np.linalg.norm(plano, axis=1, keepdims=True), 1e-6)
        u = (s / s[-1])[..., None]
        rampa = X[:1] + plano[None] * u * largo[None, :, None] - np.array((0, 0, 1.)) * u * alto[None, :, None]
        return (X + (rampa - X) * k).reshape(L * C, 3), fora
    return alvo


if not getattr(marionete, '_aurelia', False):
    marionete._aurelia = True
    marionete.Transfere.pose = _pose()
    vivo_pano.Grade.alvo = _alvo()


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


def dela(nome, dura, chaves, laco=False, parte=None, extra=None, direita=None, extra_d=None, **k):
    """Um movimento próprio. direita: chaves da outra mão, escritas como se fosse a esquerda."""
    c = Clipe(nome, dura, chaves, laco, parte, extra, **k)
    c.dela = True
    if direita:
        c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, extra_d or extra)
        c.direita.dela = True
    return c


# ---------- posições de mão ----------
PE = dict(peE=(.064, -.052, .060), peD=(-.064, -.052, .060), pisaE=(0, 8), pisaD=(0, -8), segueD=1.)
ALTIVA = dict(PE, coluna=(-2, 0, 0), peito=(-2, 0, 0), cabeca=(-1, 0, 0))
VENTRE = dict(maoE=o(.088, -.142, .426), dedoE=(-.97, -.10, .10), palmaE=(-.08, 1, -.10), fechaE=.14, cotE=(1, .35, -.35))         # a mão de ouro pousada na frente do peitoral
SOLTA = dict(maoE=o(.200, -.022, .368), dedoE=(.42, -.24, -.87), palmaE=(-.84, .06, -.50), fechaE=.22, cotE=(1, .6, -.1))
MANGA = dict(maoE=o(.202, -.030, .372), dedoE=(.46, -.30, -.83), palmaE=(-.82, .06, -.52), fechaE=.20, cotE=(1, .6, -.1))
JUNTA_E = dict(maoE=o(.082, -.146, .420), dedoE=(-.96, -.18, -.12), palmaE=(-.10, .96, -.10), fechaE=.18, cotE=(1, .3, -.35))
JUNTA_D = dict(maoE=o(.086, -.128, .408), dedoE=(-.92, -.36, -.12), palmaE=(-.20, .92, -.05), fechaE=.14, cotE=(1, .3, -.35))


def lento(p, t, f):
    """Respira fundo e devagar: o peito cresce, os ombros quase não sobem."""
    respira(1.0, 2)(p, t, f)


# ---------- o que mais se vê ----------
def procissao(p, t, f, base=marcha(.64, .078, .020, .005, 0, corre=False)):
    base(p, t, f)
    g = cos(f)
    soma(p, 'coluna', -2, 0, -3 * g)                  # o tronco quase não torce
    soma(p, 'peito', -2, 0, -5 * g)
    soma(p, 'cabeca', -2, 0, 3 * g)
    for k, v in VENTRE.items():
        p[k] = Vector(v) if isinstance(v, tuple) else v
    soma(p, 'maoE', .004 * g, 0, .003 * abs(g))


def procissao_d(p, t, f):
    procissao(p, t, f)
    g = cos(f)
    p['maoE'] = Vector(o(.202, -.024 + .022 * g, .374))
    p['dedoE'], p['palmaE'], p['fechaE'], p['cotE'] = Vector((.42, -.28 + .10 * g, -.84)), Vector(MANGA['palmaE']), .22, Vector(MANGA['cotE'])


def corre(rumo=0., vira=0., amplo=.112, chao=.46):
    base = marcha(chao, amplo, .034, .008, 9, rumo=rumo, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        soma(p, 'peito', 0, 0, -3 * g)
        # Não balança os braços como quem corre: leva as mãos abertas para trás e para baixo, abrindo o manto.
        p['maoE'] = Vector(o(.224, -.012 + .020 * g, .404))
        p['dedoE'], p['palmaE'] = Vector((.62, .12 + .15 * g, -.74)), Vector((-.70, -.10, -.66))
        p['fechaE'], p['cotE'] = .16, Vector((1, .6, -.1))
    return extra


vel = lambda amplo, chao, dura: 2 * amplo / (chao * dura)
CLIPES = [
    dela('parada', 5.0, [(0, VENTRE), (1.8, e(VENTRE, corpo=(.005, 0, -.002), quadril=(0, 1.0, .6), coluna=(-2, -1.0, 0), cabeca=(-2, 1.5, 4))), (3.4, e(VENTRE, corpo=(-.004, 0, -.001), quadril=(0, -.8, -.6), coluna=(-2, .8, 0), cabeca=(1, -1.5, -3)))],
         True, ALTIVA, lento, direita=[(0, MANGA), (2.4, e(MANGA, maoE=o(.205, -.036, .375)))], vento=(.05, .22, .02), legenda='Parada, a mão de ouro no ventre'),
    dela('andar', 1.24, None, True, PE, procissao, direita=[(0, MANGA)], extra_d=procissao_d, vento=(0, .18, 0), velocidade=vel(.078, .64, 1.24), legenda='Anda em procissão'),
    dela('correr', .54, None, True, PE, corre(), vento=(0, .75, .03), velocidade=vel(.112, .46, .54), legenda='Avança depressa, mãos para trás'),
    dela('correr_tras', .58, None, True, PE, corre(180, 0, .085), vento=(0, -.35, 0), velocidade=vel(.085, .46, .58), legenda='Recua, olhando à frente'),
    dela('correr_E', .56, None, True, PE, corre(90, 38, .092), vento=(-.45, 0, 0), velocidade=vel(.092, .46, .56), legenda='Corre para a esquerda dela'),
    dela('correr_D', .56, None, True, PE, corre(-90, -38, .092), vento=(.45, 0, 0), velocidade=vel(.092, .46, .56), legenda='Corre para a direita dela'),
]

# ---------- guarda: mãos abertas dos lados ----------
ABERTA = dict(maoE=o(.206, -.092, .430), dedoE=(.52, -.80, .28), palmaE=(-.10, -.35, .93), fechaE=.10, cotE=(1, .5, -.6))
GUARDA = dict(PE, corpo=(0, .006, -.016), quadril=(2, 0, -8), coluna=(1, 0, 2), peito=(-2, 0, 3), cabeca=(-1, 0, 3), peE=(.074, -.088, .060), peD=(-.074, .004, .060), pisaE=(0, 8), pisaD=(0, -22), **ABERTA)
guarda = lambda **k: {**GUARDA, **k}
CLIPES += [
    dela('guarda', 2.6, [(0, {}), (1.3, dict(corpo=(.004, .003, -.020), maoE=o(.210, -.098, .442), cabeca=(-2, 0, 5)))], True, GUARDA, respira(.8, 1),
         direita=[(0, ABERTA), (1.1, e(ABERTA, maoE=o(.204, -.086, .424)))], vento=(0, .3, .05), legenda='Em guarda, mãos abertas dos lados'),
]

# ---------- conversa contida ----------
OFERECE = dict(maoE=o(.160, -.124, .432), dedoE=(.30, -.92, .10), palmaE=(-.72, .05, .66), fechaE=.16, cotE=(1, .5, -.5))
CLIPES += [
    dela('conversa', 4.6, [
        (0, e(VENTRE, cabeca=(0, 2, 2))),
        (1.2, e(VENTRE, cabeca=(3, -1, -3), peito=(-1, 0, -2))),
        (2.4, e(VENTRE, maoE=o(.092, -.142, .432), cabeca=(-3, 2, 3), peito=(-3, 0, 2))),
        (3.6, e(VENTRE, cabeca=(2, 3, 0)))], True, ALTIVA, respira(.8, 2), vento=(.05, .15, .02),
        direita=[(0, e(MANGA)), (1.2, e(OFERECE)), (2.4, e(OFERECE, maoE=o(.166, -.128, .442), dedoE=(.42, -.88, .16))), (3.6, e(MANGA, maoE=o(.190, -.060, .386)))], legenda='Conversa, contida'),
]

# ---------- tecer: o gesto de assinatura ----------
def fio(fase, lado):
    """Uma mão puxa o fio para fora e para baixo, sobe solta e volta ao centro para pegar o próximo."""
    def extra(p, t, f):
        u = (f * 2 + fase) % 1
        puxa = suaviza(u / .55) if u < .55 else 1 - suaviza((u - .55) / .45)
        volta = math.sin(math.pi * max(0, (u - .55) / .45))
        p['maoE'] = Vector(o(.076 + .072 * puxa, -.168 + .022 * puxa, .468 - .030 * puxa + .034 * volta))
        p['dedoE'] = Vector((-.55 + .60 * puxa, -.80, .30 - .25 * puxa + .25 * volta))
        p['palmaE'] = Vector((-.60, .15, -.55))
        p['fechaE'] = .30 + .42 * (1 - suaviza((u - .55) / .12)) * suaviza(u / .08) if u < .7 else .30
        p['cotE'] = Vector((1, .35, -.5))
        w = sen(f * 2 + .12)
        soma(p, 'peito', 1, 0, 3.0 * w)
        soma(p, 'coluna', 0, 1.0 * w, 1.0 * w)
        soma(p, 'cabeca', 5 + 1.0 * sen(f * 4), 0, -3.0 * w)
    return extra


CLIPES += [dela('tecer', 3.2, [(0, {})], True, PE, fio(0, 1), direita=[(0, {})], extra_d=fio(.5, -1), vento=(0, .2, .1), legenda='Tece fios no ar')]

# ---------- golpes: preparo lento, batida seca ----------
RECUA = dict(maoE=o(.212, -.082, .404), dedoE=(.55, .05, -.80), palmaE=(-.75, -.10, -.62), fechaE=.20, cotE=(1, .7, 0))
CLIPES += [
    dela('lancar', .96, [
        (0, {}),
        (.30, guarda(peito=(-5, 0, 26), coluna=(-2, 0, 10), cabeca=(-1, 0, -26), corpo=(0, .012, -.018), maoE=o(.205, -.020, .625), dedoE=(.20, .05, .98), palmaE=(-.75, -.65, .05), fechaE=.05, cotE=(1, .5, -.3))),
        (.40, guarda(peito=(8, 0, -24), coluna=(5, 0, -10), cabeca=(-8, 0, 26), corpo=(0, -.022, -.026), maoE=o(.112, -.176, .535), dedoE=(-.10, -.90, .42), palmaE=(-.95, .05, -.30), fechaE=.0, cotE=(1, .2, -.5))),
        (.54, guarda(peito=(8, 0, -26), coluna=(5, 0, -10), cabeca=(-8, 0, 28), corpo=(0, -.021, -.026), maoE=o(.104, -.176, .520), dedoE=(-.16, -.92, .34), palmaE=(-.95, .08, -.30), fechaE=.04, cotE=(1, .2, -.5))),
        (.96, {})], parte=GUARDA, direita=[(0, ABERTA), (.30, e(ABERTA, maoE=o(.180, -.125, .455))), (.42, RECUA), (.56, RECUA), (.96, ABERTA)], impacto=.40, vento=(0, .3, .05), legenda='Lança: a mão corta o ar'),
    dela('erguer', 1.70, [
        (0, {}),
        (.50, guarda(corpo=(0, .010, -.048), quadril=(6, 0, -4), coluna=(8, 0, 0), peito=(8, 0, 0), cabeca=(-8, 0, 2), maoE=o(.185, -.112, .398), dedoE=(-.05, -.95, -.25), palmaE=(-.10, -.20, .97), fechaE=.45)),
        (.74, guarda(corpo=(0, .004, .000), quadril=(-2, 0, -4), coluna=(-5, 0, 0), peito=(-8, 0, 0), cabeca=(4, 0, 2), maoE=o(.218, -.100, .610), dedoE=(.28, -.45, .85), palmaE=(-.25, .55, .80), fechaE=.06)),
        (1.12, guarda(corpo=(0, .004, -.004), quadril=(-2, 0, -4), coluna=(-5, 0, 0), peito=(-7, 0, 0), cabeca=(2, 0, 2), maoE=o(.220, -.098, .622), dedoE=(.32, -.40, .86), palmaE=(-.25, .55, .80), fechaE=.02)),
        (1.70, {})], parte=GUARDA, impacto=.74, vento=(0, .2, .5), legenda='Ergue: algo nasce do chão'),
    dela('chamar', 1.90, [
        (0, {}),
        (.45, guarda(coluna=(4, 0, -4), peito=(5, 0, -8), cabeca=(6, 0, 4), maoE=o(.130, -.140, .430), dedoE=(-.50, -.70, .20), palmaE=(-.30, .60, .70), fechaE=.55)),
        (.80, guarda(corpo=(.004, 0, -.004), coluna=(-5, 0, 4), peito=(-8, 0, 8), cabeca=(-8, -4, 4), maoE=o(.206, -.034, .672), dedoE=(.18, -.10, .98), palmaE=(-.45, -.85, .10), fechaE=.0, cotE=(1, .3, -.2))),
        (1.35, guarda(corpo=(.004, 0, -.006), coluna=(-5, 0, 4), peito=(-7, 0, 8), cabeca=(-8, -5, 5), maoE=o(.208, -.038, .676), dedoE=(.22, -.12, .97), palmaE=(-.45, -.85, .10), fechaE=.0, cotE=(1, .3, -.2))),
        (1.90, {})], parte=GUARDA, direita=[(0, ABERTA), (.45, e(MANGA)), (.80, e(MANGA, maoE=o(.212, -.010, .385))), (1.35, e(MANGA, maoE=o(.212, -.010, .385))), (1.90, ABERTA)], impacto=.80, vento=(0, .2, .4), legenda='Chama, braço ao alto'),
    dela('prender', 1.20, [
        (0, {}),
        (.36, guarda(peito=(6, 0, 0), coluna=(4, 0, 0), cabeca=(-7, 0, 2), corpo=(0, -.012, -.020), maoE=o(.158, -.158, .505), dedoE=(.18, -.95, .25), palmaE=(-.85, -.25, -.40), fechaE=.0, cotE=(1, .2, -.5))),
        (.48, guarda(peito=(-3, 0, 0), coluna=(-3, 0, 0), cabeca=(3, 0, 2), corpo=(0, .020, -.022), maoE=o(.128, -.128, .428), dedoE=(-.15, -.95, .20), palmaE=(-.90, .10, -.35), fechaE=1., cotE=(1, .7, -.3))),
        (.74, guarda(peito=(-2, 0, 0), coluna=(-3, 0, 0), cabeca=(5, 0, 2), corpo=(0, .020, -.024), maoE=o(.122, -.124, .420), dedoE=(-.18, -.95, .18), palmaE=(-.90, .10, -.35), fechaE=1., cotE=(1, .7, -.3))),
        (1.20, {})], parte=GUARDA, impacto=.48, vento=(0, .2, .05), legenda='Prende: fecha as mãos e puxa'),
]

# ---------- ferida e rendida ----------
LADO = dict(maoE=o(.128, -.108, .412), dedoE=(-.86, -.46, -.08), palmaE=(-.42, .90, 0), fechaE=.22, cotE=(1, .10, -.2))
FERIDA = dict(PE, corpo=(.010, .004, -.030), quadril=(5, 4, -6), coluna=(9, 5, 0), peito=(8, 4, 4), pescoco=(2, 0, 0), cabeca=(4, 3, 4), ombroD=(0, -5, 4), peE=(.078, -.080, .060), peD=(-.070, .010, .060), pisaE=(0, 12), pisaD=(0, -20), joelhoE=(.3, -1, 0), joelhoD=(-.3, -1, 0), **LADO)


def cambaleia(p, t, f):
    s, c = sen(f), sen(f * 2 + .2)
    p['corpo'] = p['corpo'] + Vector((.012 * s, .004 * c, -.006 * abs(c)))
    soma(p, 'quadril', 1.0 * c, 2.5 * s, 0)
    soma(p, 'coluna', 1.5 * c, -3.0 * s, 0)
    soma(p, 'cabeca', 2.0 * sen(f * 2 - .1), -2.0 * s, 2 * s)
    respira(1.8, 2)(p, t, f)


CLIPES += [dela('ferida', 3.0, [(0, {})], True, FERIDA, cambaleia, direita=[(0, e(MANGA, maoE=o(.196, -.060, .372), fechaE=.32))], vento=(0, .15, 0), legenda='Ferida, a mão no lado')]
COLO_E = dict(maoE=o(.088, -.158, .424), dedoE=(-.88, -.40, -.22), palmaE=(-.15, .30, -.94), fechaE=.18, cotE=(1, .5, -.2))
COLO_D = dict(maoE=o(.098, -.150, .398), dedoE=(-.80, -.56, -.18), palmaE=(-.30, .10, -.95), fechaE=.20, cotE=(1, .5, -.2))
JOELHOS = e(PE, COLO_E, corpo=(0, .034, -.165), quadril=(3, 0, 0), peE=(.054, .046, .046), peD=(-.054, .046, .046), pisaE=(116, 0), pisaD=(116, 0), joelhoE=(.18, -1, -.3), joelhoD=(-.18, -1, -.3))
RENDIDA = dict(JOELHOS, quadril=(12, 0, 0), coluna=(2, 0, 0), peito=(2, 0, 0), pescoco=(6, 0, 0), cabeca=(16, 0, 0), ombroE=(0, 5, -8), ombroD=(0, -5, 8))
CAIDA = dict(JOELHOS, quadril=(12, 2, 0), coluna=(3, 2, 0), peito=(4, 2, 0), pescoco=(2, 0, 0), cabeca=(9, 6, 5), ombroE=(0, 6, -8), ombroD=(0, -6, 8))
DE_PE = e(ALTIVA, VENTRE)
CLIPES += [
    dela('rendida', 5.0, [(0, {}), (2.5, dict(cabeca=(19, 1, -2), quadril=(13, 0, 0)))], True, RENDIDA, respira(1.2, 2), direita=[(0, COLO_D)], legenda='Rendida, de joelhos'),
    dela('abatida', 1.30, [
        (0, GUARDA),
        (.22, guarda(corpo=(0, .026, -.040), coluna=(-7, 4, -4), peito=(-8, 4, -6), cabeca=(12, 8, -4), maoE=o(.170, -.110, .520), dedoE=(.3, -.5, .8), palmaE=(-.4, -.9, 0))),
        (.62, dict(JOELHOS, corpo=(0, .036, -.160), coluna=(3, 2, 0), peito=(2, 2, 0), cabeca=(-2, 4, 0), maoE=o(.170, -.110, .400), dedoE=(.2, -.7, -.5))),
        (.92, dict(CAIDA, quadril=(15, 2, 0), peito=(6, 2, 0), cabeca=(13, 7, 5))),
        (1.30, CAIDA)], parte=PE, direita=[(0, ABERTA), (.22, e(ABERTA, maoE=o(.195, -.080, .490))), (.62, e(MANGA, maoE=o(.190, -.090, .392))), (.92, COLO_D), (1.30, COLO_D)], legenda='Cai de joelhos'),
    dela('abatida_fica', 3.2, [(0, {}), (1.6, dict(quadril=(11, 2, 0), peito=(3, 2, 0), cabeca=(5, 5, 2)))], True, CAIDA, respira(1.3, 1), direita=[(0, COLO_D)], legenda='Abatida'),
    dela('levantar', 1.70, [
        (0, CAIDA),
        (.55, dict(JOELHOS, corpo=(0, .020, -.160), coluna=(9, 0, 0), peito=(5, 0, 0), cabeca=(-6, 0, 0), peE=(.064, -.058, .060), pisaE=(0, 6))),
        (1.05, dict(PE, corpo=(0, .004, -.075), quadril=(10, 0, 0), coluna=(8, 0, 0), peito=(3, 0, 0), cabeca=(-10, 0, 0), peE=(.064, -.072, .060), peD=(-.064, .018, .072), pisaD=(24, -8), **COLO_E)),
        (1.70, DE_PE)], parte=PE, direita=[(0, COLO_D), (.55, e(COLO_D)), (1.05, e(MANGA, maoE=o(.190, -.080, .382))), (1.70, MANGA)], legenda='Levanta devagar'),
]

# ---------- gestos ----------
CLIPES += [
    dela('triste', 5.0, [(0, {}), (2.5, dict(cabeca=(12, 4, -3), corpo=(0, 0, -.006)))], True,
         dict(PE, coluna=(3, 0, 0), peito=(4, 0, 0), pescoco=(4, 0, 0), cabeca=(9, 3, 2), ombroE=(0, 6, -10), ombroD=(0, -6, 10), **JUNTA_E), respira(1, 2), direita=[(0, JUNTA_D)], legenda='Triste, mãos juntas'),
    dela('pensar', 5.0, [(0, {}), (2.2, dict(cabeca=(3, 5, -6))), (3.6, dict(cabeca=(-3, 2, 4)))], True,
         dict(ALTIVA, maoE=o(.094, -.174, .496), dedoE=(-.62, .02, .78), palmaE=(-.40, .88, .18), fechaE=.50, cotE=(1, -.1, -.8), cabeca=(4, 4, -2)), respira(.8, 2), direita=[(0, e(MANGA))], legenda='Pensa'),
    dela('susto', 1.10, [
        (0, DE_PE),
        (.12, e(DE_PE, corpo=(0, .016, -.010), coluna=(-5, 0, 0), peito=(-6, 0, 0), cabeca=(-3, 0, 0), maoE=o(.110, -.148, .470), dedoE=(-.45, -.45, .75), palmaE=(-.35, -.90, .10), fechaE=.05, ombroE=(0, -8, 0), ombroD=(0, 8, 0), peD=(-.066, -.030, .064), pisaD=(8, -8))),
        (.34, e(DE_PE, corpo=(0, .018, -.012), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-2, 0, 0), maoE=o(.108, -.148, .466), dedoE=(-.50, -.42, .75), palmaE=(-.35, -.90, .10), fechaE=.08, ombroE=(0, -5, 0), ombroD=(0, 5, 0), peD=(-.066, -.020, .060))),
        (1.10, DE_PE)], parte=PE, direita=[(0, MANGA), (.12, e(MANGA, maoE=o(.215, -.050, .400), fechaE=.02)), (.34, e(MANGA, maoE=o(.212, -.050, .396), fechaE=.06)), (1.10, MANGA)], legenda='Leva um susto e se contém'),
    dela('conversa_brava', 3.0, [
        (0, e(ABERTA, cabeca=(2, 0, 0))),
        (.45, e(ABERTA, maoE=o(.128, -.168, .480), dedoE=(-.05, -.95, .30), palmaE=(-.80, -.20, -.55), fechaE=.10, peito=(5, 0, -6), cabeca=(5, 0, 6))),
        (1.2, e(ABERTA, maoE=o(.134, -.162, .470), dedoE=(.00, -.96, .25), palmaE=(-.80, -.20, -.55), fechaE=.12, peito=(4, 0, -5), cabeca=(-2, -3, 5))),
        (1.9, e(ABERTA, maoE=o(.180, -.120, .420), palmaE=(-.40, 0, -.90), dedoE=(.40, -.85, -.05), peito=(1, 0, 2), cabeca=(3, 2, -2)))], True, ALTIVA, respira(.8, 1),
        direita=[(0, MANGA), (.45, e(MANGA, fechaE=.85)), (1.9, e(MANGA, fechaE=.8, maoE=o(.200, -.040, .380)))], legenda='Repreende, sem levantar a voz'),
    dela('apontar', 1.60, [
        (0, VENTRE),
        (.42, e(VENTRE, maoE=o(.132, -.168, .535), dedoE=(.05, -.99, .08), palmaE=(-.85, .0, -.50), fechaE=.10, cotE=(1, .2, -.5), peito=(1, 0, -10), cabeca=(-1, 0, 8))),
        (1.10, e(VENTRE, maoE=o(.134, -.166, .538), dedoE=(.05, -.99, .10), palmaE=(-.85, .0, -.50), fechaE=.10, cotE=(1, .2, -.5), peito=(1, 0, -10), cabeca=(-2, 0, 8))),
        (1.60, VENTRE)], parte=ALTIVA, extra=respira(.5, 1), direita=[(0, MANGA)], legenda='Indica com a mão aberta'),
    dela('usar', 1.10, [
        (0, VENTRE),
        (.34, e(VENTRE, maoE=o(.120, -.172, .455), dedoE=(-.05, -.95, .05), palmaE=(-.35, .10, -.92), fechaE=.05, coluna=(5, 0, 0), peito=(5, 0, -4), cabeca=(4, 0, 2))),
        (.60, e(VENTRE, maoE=o(.118, -.170, .445), dedoE=(-.05, -.95, .00), palmaE=(-.35, .10, -.92), fechaE=.60, coluna=(5, 0, 0), peito=(5, 0, -4), cabeca=(5, 0, 2))),
        (1.10, VENTRE)], parte=ALTIVA, direita=[(0, MANGA)], impacto=.55, legenda='Usa'),
]


def curto(nome, passo=.55, **k):
    """Movimento da Mine com a passada menor: o vestido vai até o chão."""
    c = copy.copy(next(x for x in clipes.CLIPES if x.nome == nome))
    c.chaves = [(t, {**m, **{p: (m[p][0], -.052 + (m[p][1] + .052) * passo, m[p][2]) for p in ('peE', 'peD')}}) for t, m in c.chaves]
    for n, v in k.items():
        setattr(c, n, v)
    return c


def rasa(c, fundo=.45):
    """Mergulho mais raso: no da Mine o joelho atravessava o vestido e a barra amassava."""
    def menos(m):
        m = dict(m)
        if 'corpo' in m:
            m['corpo'] = (m['corpo'][0], m['corpo'][1], m['corpo'][2] * fundo)
        if 'quadril' in m:
            m['quadril'] = tuple(v * .65 for v in m['quadril'])
        if 'cabeca' in m:
            m['cabeca'] = tuple(v * .75 for v in m['cabeca'])
        for q in ('peE', 'peD'):
            if q in m:
                m[q] = (m[q][0], m[q][1], .060 + (m[q][2] - .060) * fundo)
        for q in ('pisaE', 'pisaD'):
            if q in m:
                m[q] = tuple(v * fundo for v in m[q])
        return m
    c.chaves = [(t, menos(m)) for t, m in c.chaves]
    return c


CLIPES += [rasa(curto('esquiva', .35)), curto('dano', .6), curto('empurrada', .45, vento=(0, 1.1, .1)), curto('escorregar', .7), curto('cair', .7), curto('pousar', .8)]
