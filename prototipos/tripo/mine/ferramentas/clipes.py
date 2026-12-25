"""Todos os movimentos da Mine. Um clipe por ação que o plano do redesenho pede.

Nos lançamentos, o tronco faz o gesto e as pernas quase não mexem: assim o jogo
pode tocar o gesto da cintura para cima enquanto ela corre.
"""
import math
from mathutils import Vector
from poses import Clipe

sen = lambda x: math.sin(2 * math.pi * x)
cos = lambda x: math.cos(2 * math.pi * x)
V = Vector


def suaviza(t):
    t = max(0, min(1, t))
    return t * t * (3 - 2 * t)


def janela(t, a, b, s=.06):
    return suaviza((t - a) / s) * suaviza((b - t) / s)


def soma(p, campo, *v):
    p[campo] = p[campo] + V(v)


# ---------- andar e correr ----------
def passo_do_pe(f, chao, amplo, alto, vira=0., calca=1.):
    """Caminho de um pé. f=0 é o toque na frente. Devolve (adiante, altura, ponta)."""
    if f < chao:
        u = f / chao
        ponta = -16 * calca * max(0, 1 - u * 4) + 38 * calca * max(0, u - .62) / .38
        sobe = .030 * calca * max(0, (u - .68) / .32) ** 1.5
        return amplo * (1 - 2 * u), sobe, ponta
    u = (f - chao) / (1 - chao)
    e = u * u * (3 - 2 * u)
    adiante = -amplo + 2 * amplo * e
    sobe = .030 * calca * (1 - u) ** 3 + alto * math.sin(math.pi * min(1, u ** .75)) ** 1.1
    ponta = 38 * calca * (1 - u) ** 1.2 + 24 * calca * math.sin(math.pi * u) - 16 * calca * u ** 3
    return adiante, sobe, ponta


def marcha(chao, amplo, alto, balanco, inclina, rumo=0., corre=True, quadril_vira=0.):
    """rumo em graus: 0 para a frente, 90 para o lado E, 180 para trás."""
    r = math.radians(rumo)
    frente = V((math.sin(r), -math.cos(r), 0))
    calca = 1. if abs(rumo) < 60 else .35

    def extra(p, t, f):
        for s, d in (('E', 0.), ('D', .5)):
            a, z, ponta = passo_do_pe((f + d) % 1, chao, amplo, alto, calca=calca)
            lado = 1 if s == 'E' else -1
            meio = V((lado * (.046 if corre else .058), -.050, .060))
            if quadril_vira:
                c, sn = math.cos(math.radians(quadril_vira)), math.sin(math.radians(quadril_vira))
                meio = V((meio.x * c, -.050 + meio.x * sn, .060))
            p['pe' + s] = meio + frente * a + V((0, 0, z))
            p['pisa' + s] = V((ponta, quadril_vira * .8 + lado * 4))
        # Corrida: o corpo sobe no voo e afunda no apoio. Caminhada: o contrário.
        fase = chao / 2
        onda = cos(2 * (f - fase))
        p['corpo'] = V((-.010 * sen(f - fase + .25) * (0 if corre else 1), -.010 if corre else 0, (-.030 - balanco * onda) if corre else (-.014 + balanco * onda)))
        gira = cos(f)
        soma(p, 'quadril', inclina * .35 * math.cos(r), 2.5 * sen(f - fase) + inclina * .5 * math.sin(r), -9 * gira * calca + quadril_vira)
        soma(p, 'coluna', inclina * .4 * math.cos(r), inclina * .3 * math.sin(r), 6 * gira * calca - quadril_vira * .5)
        soma(p, 'peito', inclina * .25 * math.cos(r), 0, 9 * gira * calca - quadril_vira * .5)
        soma(p, 'cabeca', -inclina * .75 * math.cos(r) + (1.6 if corre else .8) * cos(2 * (f - fase) + .12), 0, -5 * gira * calca)
        k = 1. if corre else .62
        # Braço livre balança contra a perna do mesmo lado.
        p['maoE'] = V((.186, -.080 + .115 * k * gira, .415 + .040 * k * abs(gira) + (.030 if gira < 0 else 0) * -gira * k))
        p['dedoE'] = V((-.05, -.75 + .5 * gira * k, -.45))
        p['palmaE'] = V((-1, 0, -.1))
        p['fechaE'] = .75 if corre else .45
        soma(p, 'maoD', 0, -.040 * k * gira, .010 * onda)
    return extra


correr = dict(maoD=(-.198, -.120, .440), cajado=(-.30, -.62, .75), cotD=(-1, .9, -.1))
CLIPES = [
    Clipe('andar', .84, laco=True, parte=dict(maoD=(-.205, -.110, .425), cajado=(-.16, -.25, 1.)), extra=marcha(.60, .150, .040, .010, 5, corre=False), velocidade=2 * .150 / (.60 * .84), legenda='Andar'),
    Clipe('correr', .46, laco=True, parte=correr, extra=marcha(.36, .205, .105, .020, 17), vento=(0, .9, .05), velocidade=2 * .205 / (.36 * .46), legenda='Correr'),
    Clipe('correr_tras', .50, laco=True, parte=correr, extra=marcha(.44, .150, .060, .014, 10, rumo=180), vento=(0, -.5, 0), velocidade=2 * .150 / (.44 * .50), legenda='Correr de costas, mirando à frente'),
    Clipe('correr_E', .48, laco=True, parte=correr, extra=marcha(.42, .160, .070, .015, 12, rumo=90, quadril_vira=42), vento=(-.6, 0, 0), velocidade=2 * .160 / (.42 * .48), legenda='Correr para a esquerda dela'),
    Clipe('correr_D', .48, laco=True, parte=correr, extra=marcha(.42, .160, .070, .015, 12, rumo=-90, quadril_vira=-42), vento=(.6, 0, 0), velocidade=2 * .160 / (.42 * .48), legenda='Correr para a direita dela'),
]


# ---------- parada ----------
def respira(forca=1., ritmo=1.):
    def extra(p, t, f):
        r = sen(f * ritmo - .25)
        soma(p, 'peito', -1.3 * forca * r, 0, 0)
        soma(p, 'cabeca', 1.0 * forca * sen(f * ritmo - .33), 0, 0)
        soma(p, 'corpo', 0, 0, .0025 * forca * r)
        soma(p, 'ombroE', 0, -1.6 * forca * r, 0)
        soma(p, 'ombroD', 0, 1.6 * forca * r, 0)
        if p['segueE'] > .5:
            soma(p, 'maoE', 0, 0, .003 * forca * r)
    return extra


# Cajado apoiado no chão: a mão direita não segue o peito.
PLANTADO = dict(maoD=(-.205, -.150, .398), cajado=(-.08, -.06, 1.), segueD=0., peE=(.076, -.044, .060), peD=(-.070, -.066, .060), pisaE=(0, 14), pisaD=(0, -10))
GUARDA = dict(corpo=(0, .010, -.040), quadril=(4, 0, -16), coluna=(5, 0, 4), peito=(2, 0, 6), cabeca=(-7, 0, 6), maoD=(-.195, -.180, .452), cajado=(.20, -.50, .85), cotD=(-1, .5, -.5),
              maoE=(.150, -.175, .470), dedoE=(.05, -.55, .80), palmaE=(-.15, -.9, -.45), cotE=(1, .4, -.7), fechaE=.18,
              peE=(.086, -.128, .060), peD=(-.090, .040, .060), pisaE=(0, 8), pisaD=(0, -34), joelhoE=(.25, -1, 0), joelhoD=(-.5, -1, 0))


def g(**k):
    return {**GUARDA, **k}


def pl(**k):
    return {**PLANTADO, **k}


CLIPES += [
    Clipe('parada', 3.2, [(0, {}), (1.6, dict(corpo=(.007, 0, -.002), quadril=(0, 1.4, 1), coluna=(0, -1.4, 0), cabeca=(0, -1.5, 3)))], True, PLANTADO, respira(1, 2), legenda='Parada, cajado no chão'),
    Clipe('guarda', 1.5, [(0, {}), (.75, dict(corpo=(.004, .004, -.048), maoE=(.154, -.170, .478), maoD=(-.167, -.182, .446)))], True, GUARDA, respira(.8, 1), legenda='Parada em combate'),
]

# ---------- as sete formas de magia ----------
CLIPES += [
    Clipe('dardo', .56, [
        (0, {}),
        (.09, dict(peito=(-4, 0, -26), coluna=(0, 0, -10), maoD=(-.190, -.060, .490), cajado=(.05, -.75, .60), maoE=(.120, -.225, .500), dedoE=(-.1, -.9, .35), cabeca=(-4, 0, 22))),
        (.17, dict(peito=(9, 0, 30), coluna=(8, 0, 14), corpo=(.004, -.030, -.048), maoD=(-.225, -.205, .500), cajado=(-.36, -.90, .30), cotD=(-1, .1, -.6), maoE=(.205, -.040, .440), dedoE=(.5, .3, -.6), cabeca=(-12, 0, -26))),
        (.27, dict(peito=(8, 0, 27), coluna=(7, 0, 12), corpo=(.004, -.027, -.048), maoD=(-.224, -.200, .500), cajado=(-.36, -.90, .36), cotD=(-1, .1, -.6), maoE=(.205, -.045, .440), dedoE=(.5, .3, -.6), cabeca=(-11, 0, -24))),
        (.56, {})], parte=GUARDA, impacto=.17, legenda='Dardo: estocada com o cajado'),
    Clipe('sopro', .80, [
        (0, {}),
        (.16, dict(peito=(-8, 0, 30), coluna=(-4, 0, 12), maoD=(-.020, -.215, .520), cajado=(.75, -.35, .55), cotD=(-1, -.2, -.5), maoE=(.085, -.205, .560), dedoE=(-.35, -.5, .75), palmaE=(-.2, -.9, -.4), cabeca=(-12, 0, -26))),
        (.30, dict(peito=(10, 0, -8), coluna=(8, 0, -4), maoD=(-.140, -.262, .490), cajado=(.10, -1, .25), maoE=(.075, -.262, .535), dedoE=(-.1, -.75, .65), palmaE=(0, -1, -.4), fechaE=.0, cabeca=(-6, 0, 10))),
        (.52, dict(peito=(12, 0, -34), coluna=(8, 0, -14), maoD=(-.245, -.150, .480), cajado=(-.85, -.55, .25), maoE=(.040, -.275, .525), dedoE=(-.1, -.75, .65), palmaE=(0, -1, -.4), fechaE=.0, cabeca=(-7, 0, 34))),
        (.80, {})], parte=GUARDA, impacto=.30, legenda='Sopro: varre de um lado ao outro'),
    Clipe('onda', .86, [
        (0, {}),
        (.24, dict(corpo=(0, .004, .012), peito=(-14, 0, 0), coluna=(-8, 0, 0), maoD=(-.215, -.200, .640), cajado=(.02, -.14, 1), cotD=(-1, .1, -.4), maoE=(.225, -.170, .600), dedoE=(.2, -.3, .95), palmaE=(-.8, -.5, 0), cabeca=(-16, 0, 0), peE=(.080, -.070, .070), pisaE=(14, 8), peD=(-.080, .010, .070), pisaD=(14, -20))),
        (.36, dict(corpo=(0, -.006, -.085), peito=(16, 0, 0), coluna=(14, 0, 0), quadril=(8, 0, -8), maoD=(-.205, -.235, .378), cajado=(-.10, -.10, 1), segueD=0., cotD=(-1, .3, -.2), maoE=(.215, -.130, .470), dedoE=(.75, -.4, .2), palmaE=(0, -.3, -1), fechaE=0., cabeca=(-14, 0, 4))),
        (.52, dict(corpo=(0, -.006, -.078), peito=(14, 0, 0), coluna=(12, 0, 0), quadril=(8, 0, -8), maoD=(-.205, -.235, .378), cajado=(-.10, -.10, 1), segueD=0., cotD=(-1, .3, -.2), maoE=(.220, -.120, .480), dedoE=(.75, -.4, .25), palmaE=(0, -.3, -1), fechaE=0., cabeca=(-12, 0, 4))),
        (.86, {})], parte=GUARDA, impacto=.36, legenda='Onda: bate o cajado no chão'),
    Clipe('muro', .84, [
        (0, {}),
        (.20, dict(corpo=(0, 0, -.085), peito=(18, 0, 14), coluna=(14, 0, 6), maoD=(-.145, -.215, .345), cajado=(.15, -.85, -.10), maoE=(.120, -.220, .350), dedoE=(-.1, -.8, -.2), palmaE=(0, -.2, 1), fechaE=.1, cabeca=(-18, 0, -8))),
        (.38, dict(corpo=(0, .006, .004), peito=(-10, 0, -6), coluna=(-8, 0, -2), maoD=(-.190, -.225, .610), cajado=(.05, -.45, 1), cotD=(-1, 0, -.4), maoE=(.190, -.225, .610), dedoE=(0, -.45, .9), palmaE=(0, .5, .85), fechaE=.1, cabeca=(-4, 0, 4))),
        (.56, dict(corpo=(0, .004, -.004), peito=(-8, 0, -5), coluna=(-7, 0, -2), maoD=(-.192, -.223, .604), cajado=(.05, -.45, 1), cotD=(-1, 0, -.4), maoE=(.192, -.223, .604), dedoE=(0, -.45, .9), palmaE=(0, .5, .85), fechaE=.1, cabeca=(-4, 0, 4))),
        (.84, {})], parte=GUARDA, impacto=.38, legenda='Muro: ergue do chão'),
    Clipe('selo', .90, [
        (0, {}),
        (.18, dict(peito=(4, 0, -14), coluna=(6, 0, -6), maoD=(-.215, -.205, .480), cajado=(.38, -.85, -.35), cabeca=(4, 0, 6))),
        (.32, dict(corpo=(0, -.006, -.066), peito=(10, 0, -10), coluna=(8, 0, -4), maoD=(-.235, -.215, .465), cajado=(.12, -.80, -.55), cabeca=(0, 0, 8))),
        (.44, dict(corpo=(0, -.010, -.066), peito=(10, 0, 14), coluna=(8, 0, 8), maoD=(-.160, -.255, .465), cajado=(.70, -.70, -.55), cabeca=(4, 0, -8))),
        (.58, dict(corpo=(0, -.006, -.070), peito=(11, 0, 2), coluna=(9, 0, 2), maoD=(-.190, -.245, .455), cajado=(.42, -.72, -.66), maoE=(.180, -.150, .520), dedoE=(.3, -.5, .8), cabeca=(6, 0, 0))),
        (.90, {})], parte=GUARDA, impacto=.58, legenda='Selo: desenha no chão'),
]


CLIPES += [
    Clipe('orbita', .92, [
        (0, {}),
        (.18, dict(peito=(-2, 0, 10), coluna=(2, 0, 4), maoD=(-.120, -.262, .505), cajado=(0, -.10, 1), cotD=(-1, .2, -.6), maoE=(.205, -.150, .520), dedoE=(.6, -.6, .5), palmaE=(-.2, -.9, -.3), fechaE=.05, cabeca=(-6, 0, -10))),
        (.64, dict(peito=(3, 0, 14), coluna=(3, 0, 5), maoD=(-.105, -.275, .515), cajado=(0, -.10, 1), cotD=(-1, .2, -.6), maoE=(.215, -.150, .550), dedoE=(.6, -.6, .6), palmaE=(-.2, -.9, -.3), fechaE=.05, cabeca=(-8, 0, -14))),
        (.92, {})], parte=GUARDA, extra=lambda p, t, f: p.update(gira=720 * suaviza((t - .12) / .60), fechaD=1 - .55 * janela(t, .14, .68)), impacto=.34, legenda='Órbita: gira o cajado na frente do corpo'),
    Clipe('elo', .82, [
        (0, {}),
        (.16, dict(peito=(4, 0, -22), coluna=(4, 0, -10), maoE=(.060, -.285, .530), dedoE=(-.05, -1, .15), palmaE=(-.2, 0, 1), fechaE=.0, cotE=(1, .1, -.7), maoD=(-.215, -.065, .450), cajado=(-.15, -.25, 1), cabeca=(-6, 0, 20))),
        (.32, dict(peito=(6, 0, -24), coluna=(5, 0, -11), maoE=(.058, -.292, .530), dedoE=(-.05, -1, .15), palmaE=(-.2, 0, 1), fechaE=.0, cotE=(1, .1, -.7), maoD=(-.215, -.065, .450), cajado=(-.15, -.25, 1), cabeca=(-6, 0, 21))),
        (.46, dict(peito=(-6, 0, 24), coluna=(-3, 0, 10), corpo=(0, .020, -.046), maoE=(.120, -.150, .535), dedoE=(-.6, -.7, .2), palmaE=(-.3, .6, .4), fechaE=1., cotE=(1, .8, -.2), maoD=(-.190, -.150, .470), cabeca=(-4, 0, -18))),
        (.82, {})], parte=GUARDA, impacto=.32, legenda='Elo: alcança e puxa'),
]

# ---------- reações ----------
CLIPES += [
    Clipe('esquiva', .46, [
        (0, {}),
        # Mergulha para a frente: a esquerda protege o peito, a direita leva o cajado deitado ao lado do corpo.
        (.10, dict(corpo=(0, -.050, -.120), quadril=(26, 0, -8), coluna=(16, 0, 0), peito=(8, 0, 0), cabeca=(-34, 0, 0), maoD=(-.222, -.070, .440), cajado=(.16, -.52, .84), cotD=(-1, .6, -.1), maoE=(.128, -.205, .515), dedoE=(-.60, -.50, .35), palmaE=(-.35, .60, -.55), cotE=(1, .1, -.5), fechaE=.40, peE=(.060, -.215, .095), pisaE=(-14, 0), peD=(-.055, .190, .130), pisaD=(52, 0))),
        (.26, dict(corpo=(0, -.050, -.110), quadril=(24, 0, -4), coluna=(14, 0, 0), peito=(8, 0, 0), cabeca=(-32, 0, 0), maoD=(-.222, -.064, .445), cajado=(.16, -.54, .82), cotD=(-1, .6, -.1), maoE=(.133, -.200, .518), dedoE=(-.60, -.50, .35), palmaE=(-.35, .60, -.55), cotE=(1, .1, -.5), fechaE=.40, peE=(.060, -.200, .075), pisaE=(-8, 0), peD=(-.055, .200, .140), pisaD=(56, 0))),
        (.46, {})], parte=GUARDA, vento=(0, 1.6, .1), legenda='Esquiva'),
    Clipe('dano', .44, [
        (0, {}),
        (.07, dict(corpo=(-.006, .034, -.040), quadril=(-8, 0, -10), coluna=(-14, 4, -8), peito=(-16, 4, -14), cabeca=(20, 10, -10), maoD=(-.240, -.130, .520), cajado=(-.35, .10, 1), maoE=(.225, -.150, .560), dedoE=(.5, -.3, .8), palmaE=(-.3, -.9, 0), fechaE=.1, peE=(.086, -.140, .075), pisaE=(-14, 8))),
        (.18, dict(corpo=(-.004, .026, -.056), quadril=(2, 0, -14), coluna=(8, 2, -2), peito=(12, 2, -4), cabeca=(12, 6, 0), maoD=(-.190, -.165, .440), maoE=(.110, -.175, .470), dedoE=(-.7, -.4, .2), palmaE=(-.3, .9, 0))),
        (.44, {})], parte=GUARDA, legenda='Leva dano'),
    Clipe('empurrada', .70, [
        (0, dict(corpo=(0, .050, -.060), quadril=(16, 0, 0), coluna=(12, 0, 0), peito=(6, 0, 0), cabeca=(-18, 0, 0))),
        (.35, dict(corpo=(0, .056, -.066), quadril=(18, 0, 1), coluna=(13, 0, 0), peito=(7, 0, 0), cabeca=(-20, 0, 2), maoE=(.116, -.262, .565)))],
        True, dict(maoD=(-.110, -.255, .520), cajado=(.35, -.20, 1), maoE=(.110, -.258, .560), dedoE=(-.25, -.35, .9), palmaE=(-.1, -1, 0), fechaE=.05, cotE=(1, 0, -.7), peE=(.082, -.165, .060), peD=(-.082, .060, .070), pisaE=(-4, 6), pisaD=(20, -14)), vento=(0, 2.4, .2), legenda='Resiste ao vento'),
    Clipe('cair', .60, [
        (0, dict(maoE=(.235, -.090, .660), maoD=(-.235, -.090, .640), peE=(.076, -.100, .110), peD=(-.076, -.010, .085))),
        (.30, dict(maoE=(.228, -.120, .690), maoD=(-.240, -.070, .650), peE=(.078, -.040, .090), peD=(-.078, -.090, .120)))],
        True, dict(corpo=(0, 0, .010), coluna=(-4, 0, 0), peito=(-4, 0, 0), cabeca=(12, 0, 0), cajado=(-.55, -.3, .8), cotD=(-1, .3, -.4), dedoE=(.45, -.2, .85), palmaE=(-.4, -.9, 0), cotE=(1, .3, -.4), fechaE=.0, pisaE=(26, 8), pisaD=(30, -8)), vento=(0, 0, 2.6), legenda='Cai'),
    Clipe('pousar', .52, [
        (0, dict(maoE=(.215, -.110, .600), maoD=(-.225, -.100, .580), dedoE=(.45, -.2, .85), corpo=(0, 0, -.010))),
        (.09, dict(corpo=(0, .010, -.130), quadril=(18, 0, 0), coluna=(16, 0, 0), peito=(8, 0, 0), cabeca=(-20, 0, 0), maoE=(.225, -.150, .400), dedoE=(.5, -.6, -.5), palmaE=(-.2, -.2, -1), maoD=(-.225, -.150, .420), cajado=(-.2, -.6, .7), peE=(.096, -.070, .060), peD=(-.096, -.030, .060))),
        (.20, dict(corpo=(0, .008, -.105), quadril=(15, 0, 0), coluna=(12, 0, 0), peito=(6, 0, 0), cabeca=(-16, 0, 0), maoE=(.215, -.130, .400), dedoE=(.4, -.6, -.6), palmaE=(-.4, -.2, -1), maoD=(-.215, -.150, .425), cajado=(-.2, -.4, .9), peE=(.096, -.070, .060), peD=(-.096, -.030, .060))),
        (.52, {})], parte=dict(PLANTADO, segueD=1.), legenda='Pousa'),
    Clipe('flutuar', 2.4, [
        (0, dict(corpo=(0, 0, .010), maoE=(.232, -.095, .560), peE=(.070, .020, .120), peD=(-.066, -.075, .080))),
        (1.2, dict(corpo=(0, 0, .034), quadril=(4, 2, 4), maoE=(.226, -.120, .600), maoD=(-.226, -.110, .560), peE=(.074, -.010, .100), peD=(-.066, -.045, .105), cabeca=(6, 4, 4)))],
        True, dict(quadril=(-4, 0, 0), coluna=(-4, 0, 0), peito=(-3, 0, 0), cabeca=(8, -3, 0), maoD=(-.230, -.095, .520), cajado=(-.35, -.25, 1), dedoE=(.8, -.3, .3), palmaE=(0, -.35, -1), fechaE=.12, pisaE=(38, 8), pisaD=(34, -8)), respira(1.2, 1), vento=(.05, .1, .8), legenda='Flutua no Vapor'),
    Clipe('escorregar', 1.0, [
        (0, dict(quadril=(4, -7, 0), coluna=(2, 9, 0), corpo=(-.012, 0, -.060), maoE=(.245, -.080, .610), maoD=(-.240, -.090, .460), cabeca=(-6, -8, 0))),
        (.25, dict(quadril=(-6, 0, 10), coluna=(-8, 0, -6), corpo=(0, .010, -.050), maoE=(.225, -.170, .560), maoD=(-.235, -.030, .560), peE=(.105, -.150, .060))),
        (.50, dict(quadril=(4, 7, 0), coluna=(2, -9, 0), corpo=(.012, 0, -.060), maoE=(.245, -.090, .450), maoD=(-.240, -.080, .610), cabeca=(-6, 8, 0))),
        (.75, dict(quadril=(12, 0, -10), coluna=(8, 0, 6), corpo=(0, -.010, -.070), maoE=(.225, -.010, .560), maoD=(-.225, -.170, .560), cabeca=(-16, 0, 0), peD=(-.105, -.140, .060)))],
        True, dict(peE=(.105, -.080, .060), peD=(-.105, -.020, .060), pisaE=(0, 18), pisaD=(0, -18), cajado=(-.5, -.2, .9), dedoE=(.85, -.2, .3), palmaE=(0, -.2, -1), fechaE=.0), legenda='Escorrega no gelo'),
]

# ---------- abatida, ajuda e cura ----------
JOELHOS = dict(corpo=(0, .030, -.172), quadril=(10, 0, 0), peE=(.072, .150, .058), peD=(-.072, .150, .058), pisaE=(78, 0), pisaD=(78, 0), joelhoE=(.2, -1, -.4), joelhoD=(-.2, -1, -.4))
CAIDA = dict(JOELHOS, coluna=(20, 3, 0), peito=(14, 4, 0), pescoco=(2, 0, 0), cabeca=(6, 9, 6), maoE=(.155, -.200, .098), segueE=0., dedoE=(.25, -.95, -.12), palmaE=(0, 0, -1), fechaE=.1, cotE=(1, .3, .1), maoD=(-.180, -.205, .098), segueD=0., cajado=(-.62, -.80, .04), cotD=(-1, .3, .1))
CLIPES += [
    Clipe('abatida', .90, [
        (0, GUARDA),
        (.18, g(corpo=(0, .030, -.060), coluna=(-10, 6, -6), peito=(-12, 6, -10), cabeca=(18, 12, -6), maoE=(.200, -.150, .560), dedoE=(.4, -.3, .8), maoD=(-.240, -.110, .500), cajado=(-.3, -.1, 1), peE=(.080, -.090, .060), peD=(-.080, .030, .060))),
        (.46, dict(JOELHOS, coluna=(4, 2, 0), peito=(2, 2, 0), cabeca=(-4, 6, 0), maoE=(.200, -.130, .400), dedoE=(.4, -.6, -.4), maoD=(-.215, -.140, .390), cajado=(-.45, -.5, .7))),
        (.68, dict(CAIDA, coluna=(25, 3, 0), peito=(18, 4, 0), cabeca=(16, 9, 6))),
        (.90, CAIDA)], legenda='Cai de joelhos'),
    Clipe('abatida_fica', 2.6, [(0, {}), (1.3, dict(coluna=(17, 3, 0), peito=(11, 4, 0), cabeca=(1, 7, 3)))], True, CAIDA, legenda='Abatida, esperando ajuda'),
    Clipe('levantar', .95, [
        (0, CAIDA),
        (.30, dict(JOELHOS, coluna=(8, 0, 0), peito=(4, 0, 0), cabeca=(-8, 0, 0), maoE=(.150, -.180, .400), dedoE=(-.2, -.8, -.4), palmaE=(-.3, 0, -1), maoD=(-.190, -.190, .420), cajado=(-.05, -.12, 1))),
        (.58, dict(corpo=(0, .010, -.110), quadril=(16, 0, 0), coluna=(12, 0, 0), peito=(4, 0, 0), cabeca=(-18, 0, 0), peE=(.074, -.120, .060), peD=(-.074, .070, .085), pisaD=(38, -6), maoE=(.150, -.180, .420), dedoE=(-.1, -.7, -.6), palmaE=(-.3, 0, -1), maoD=(-.200, -.180, .420), cajado=(-.05, -.08, 1))),
        (.95, PLANTADO)], legenda='Levanta'),
    Clipe('reviver', 1.4, [
        (0, {}),
        (.70, dict(maoE=(.080, -.272, .458), peito=(12, 0, -4), cabeca=(4, 4, 2)))],
        True, dict(corpo=(0, .010, -.158), quadril=(10, 0, 0), coluna=(12, 0, 0), peito=(9, 0, -4), cabeca=(2, 3, 2), peE=(.078, -.125, .060), peD=(-.072, .140, .058), pisaD=(76, 0), joelhoD=(-.2, -1, -.5), maoE=(.084, -.268, .474), dedoE=(-.12, -.95, .10), palmaE=(-.25, .10, 1), fechaE=.08, cotE=(1, .2, -.5), maoD=(-.185, -.170, .330), segueD=0., cajado=(-.06, -.05, 1)), respira(1, 2), legenda='Ajuda o Rudeus a levantar'),
    Clipe('curar', 1.25, [
        (0, {}),
        (.28, dict(corpo=(0, 0, -.026), peito=(8, 0, 0), coluna=(5, 0, 0), cabeca=(8, 0, 0), maoE=(.045, -.150, .510), dedoE=(-.85, -.2, .35), palmaE=(0, 1, -.1), maoD=(-.150, -.190, .470), cajado=(.05, -.10, 1), segueD=1.)),
        (.58, dict(corpo=(0, 0, .006), peito=(-10, 0, 0), coluna=(-5, 0, 0), cabeca=(-12, 0, 0), maoE=(.230, -.130, .620), dedoE=(.45, -.3, .85), palmaE=(-.3, -.4, .8), fechaE=.0, maoD=(-.215, -.175, .620), cajado=(-.05, -.08, 1), segueD=1., pisaE=(10, 14), pisaD=(10, -10), peE=(.076, -.044, .066), peD=(-.070, -.066, .066))),
        (.88, dict(corpo=(0, 0, .004), peito=(-9, 0, 0), coluna=(-5, 0, 0), cabeca=(-10, 0, 0), maoE=(.234, -.125, .612), dedoE=(.5, -.3, .8), palmaE=(-.3, -.4, .8), fechaE=.0, maoD=(-.215, -.175, .612), cajado=(-.05, -.08, 1), segueD=1.)),
        (1.25, {})], parte=PLANTADO, impacto=.58, legenda='Cura'),
]

# ---------- objetos, livro e carona ----------
LENDO = dict(PLANTADO, livro=1., maoE=(.092, -.198, .462), dedoE=(-.42, -.80, .20), palmaE=(-.10, .42, .90), cotE=(1, .4, -.6), fechaE=.10, cabeca=(17, 3, 5), pescoco=(4, 0, 0), peito=(3, 0, 0))
SENTADA = dict(corpo=(0, .020, -.168), quadril=(-4, 0, 0), coluna=(5, 0, 0), peito=(2, 0, 0), cabeca=(-3, 0, 0), peE=(.066, -.225, .092), peD=(-.066, -.225, .092), pisaE=(-6, 6), pisaD=(-6, -6), joelhoE=(.1, -.4, 1), joelhoD=(-.1, -.4, 1),
               maoE=(.170, -.135, .392), dedoE=(-.15, -.75, -.55), palmaE=(-.2, .1, -1), fechaE=.55, maoD=(-.165, -.175, .440), cajado=(-.22, -.20, 1.), cotD=(-1, .5, -.4))
CLIPES += [
    Clipe('usar', .74, [
        (0, {}),
        (.24, dict(corpo=(0, -.012, -.036), quadril=(8, 0, -8), coluna=(12, 0, -8), peito=(6, 0, -14), cabeca=(-10, 0, 12), maoE=(.070, -.275, .500), dedoE=(-.05, -.9, .1), palmaE=(-.4, 0, -.9), fechaE=.15, segueD=1.)),
        (.40, dict(corpo=(0, .010, -.050), quadril=(6, 0, 4), coluna=(8, 0, 4), peito=(4, 0, 6), cabeca=(-8, 0, -4), maoE=(.090, -.205, .420), dedoE=(-.05, -.9, -.1), palmaE=(-.4, 0, -.9), fechaE=1., segueD=1.)),
        (.74, {})], parte=PLANTADO, impacto=.40, legenda='Puxa alavanca, pega item'),
    Clipe('abrir_livro', .60, [(0, {}), (.20, dict(maoE=(.165, -.095, .400), dedoE=(-.1, -.4, -.8), palmaE=(-.9, 0, 0), fechaE=.8, cabeca=(12, 4, 14), peito=(4, 2, 8))), (.34, dict(LENDO, livro=.15, maoE=(.120, -.190, .490))), (.44, dict(LENDO, livro=1.08, maoE=(.095, -.200, .480))), (.60, LENDO)], parte=PLANTADO, legenda='Abre o Grimório'),
    Clipe('ler_livro', 3.6, [(0, {}), (1.2, dict(cabeca=(18, 4, -5), maoE=(.092, -.198, .465))), (2.4, dict(cabeca=(16, 2, 8), corpo=(.005, 0, 0)))], True, LENDO, respira(.9, 2), legenda='Lê o Grimório'),
    Clipe('carona', 1.2, [(0, {}), (.6, dict(cabeca=(-1, 2, 2), maoE=(.172, -.133, .388)))], True, SENTADA, lambda p, t, f: (soma(p, 'corpo', .003 * sen(f * 2), 0, .006 * abs(sen(f * 3))), soma(p, 'coluna', 1.2 * sen(f * 3), 1.5 * sen(f * 2), 0), soma(p, 'cabeca', -1.6 * sen(f * 3 - .1), -1.2 * sen(f * 2), 0)), vento=(0, 1.1, .1), assento=.174, legenda='No banco de carona'),
    Clipe('carona_lancar', .54, [
        (0, {}),
        (.10, dict(peito=(-4, 0, -22), coluna=(2, 0, -8), maoD=(-.190, -.070, .510), cajado=(.0, -.6, .8), cabeca=(-3, 0, 18))),
        (.18, dict(peito=(10, 0, 26), coluna=(12, 0, 10), maoD=(-.238, -.180, .510), cajado=(-.50, -.84, .36), cotD=(-1, .1, -.6), cabeca=(-12, 0, -22))),
        (.28, dict(peito=(9, 0, 23), coluna=(11, 0, 9), maoD=(-.236, -.176, .510), cajado=(-.50, -.84, .42), cotD=(-1, .1, -.6), cabeca=(-11, 0, -20))),
        (.54, {})], parte=SENTADA, vento=(0, 1.1, .1), assento=.174, impacto=.18, legenda='Lança magia da carona'),
]

# ---------- conversa ----------
CLIPES += [
    Clipe('conversa', 2.8, [
        (0, {}),
        (.45, dict(maoE=(.150, -.205, .470), dedoE=(.25, -.8, .35), palmaE=(-.35, -.1, .95), fechaE=.12, cabeca=(-2, 3, 4), peito=(2, 0, -4))),
        (.95, dict(maoE=(.176, -.190, .452), dedoE=(.45, -.75, .15), palmaE=(-.3, -.1, .95), fechaE=.08, cabeca=(3, -2, -2), peito=(0, 0, 3))),
        (1.45, dict(maoE=(.120, -.200, .500), dedoE=(-.1, -.7, .6), palmaE=(-.6, .2, .7), fechaE=.2, cabeca=(-3, 4, 3), peito=(2, 0, -3))),
        (2.05, dict(maoE=(.165, -.170, .430), dedoE=(.3, -.75, 0), palmaE=(-.5, 0, .8), fechaE=.2, cabeca=(2, 0, 0)))],
        True, PLANTADO, respira(.8, 2), legenda='Conversa, gesticulando'),
    Clipe('conversa_brava', 1.5, [
        (0, dict(maoE=(.100, -.225, .530), dedoE=(-.1, -.45, .9))),
        (.18, dict(maoE=(.095, -.255, .500), dedoE=(-.1, -.95, .3), peito=(9, 0, -6), cabeca=(-2, 0, 4))),
        (.38, dict(maoE=(.100, -.225, .535), dedoE=(-.1, -.4, .9))),
        (.56, dict(maoE=(.095, -.258, .500), dedoE=(-.1, -.95, .3), peito=(10, 0, -7), cabeca=(0, 0, 4))),
        (1.0, dict(maoE=(.110, -.215, .540), dedoE=(-.05, -.4, .9), cabeca=(-5, -4, -4)))],
        True, dict(PLANTADO, corpo=(0, -.006, -.010), quadril=(3, 0, 0), coluna=(5, 0, 0), peito=(6, 0, -4), cabeca=(-4, 0, 2), palmaE=(-.9, -.2, -.2), fechaE=.7, cotE=(1, .2, -.6)), legenda='Dá bronca'),
    Clipe('tedio', 3.4, [(0, {}), (1.5, dict(cabeca=(3, -9, -8), corpo=(.020, 0, -.010))), (2.2, dict(cabeca=(-4, -8, -10), corpo=(.020, 0, -.008), peito=(-4, -2, 0)))],
          True, dict(PLANTADO, corpo=(.020, 0, -.008), quadril=(0, -7, -4), coluna=(0, 5, 2), peito=(0, 3, 2), cabeca=(2, -6, -4), maoE=(.158, -.070, .422), dedoE=(-.75, -.55, -.35), palmaE=(-.55, .75, -.1), cotE=(1, .25, .1), fechaE=.45, peE=(.100, -.085, .060), pisaE=(0, 26)), respira(.9, 2), legenda='Mão na cintura, sem paciência'),
    Clipe('apontar', 1.20, [
        (0, {}),
        (.16, dict(maoE=(.130, -.140, .520), dedoE=(-.2, -.4, .9), fechaE=.7, peito=(-3, 0, 14), cabeca=(-2, 0, -8))),
        (.30, dict(maoE=(.075, -.288, .550), dedoE=(-.05, -1, .10), palmaE=(-.95, 0, -.3), fechaE=.42, cotE=(1, .1, -.6), peito=(5, 0, -18), coluna=(4, 0, -8), cabeca=(-5, 0, 18))),
        (.85, dict(maoE=(.075, -.285, .548), dedoE=(-.05, -1, .10), palmaE=(-.95, 0, -.3), fechaE=.42, cotE=(1, .1, -.6), peito=(4, 0, -17), coluna=(4, 0, -7), cabeca=(-4, 0, 17))),
        (1.20, {})], parte=dict(PLANTADO, segueD=.0), legenda='Aponta'),
    Clipe('dar_de_ombros', 1.20, [
        (0, {}),
        (.24, dict(ombroE=(0, -20, 0), ombroD=(0, 20, 0), maoE=(.215, -.165, .480), dedoE=(.75, -.55, .15), palmaE=(-.1, -.2, 1), fechaE=.05, maoD=(-.225, -.150, .450), cajado=(-.28, -.15, 1), segueD=1., cabeca=(0, 13, 0), peito=(-3, 0, 0))),
        (.72, dict(ombroE=(0, -18, 0), ombroD=(0, 18, 0), maoE=(.215, -.163, .476), dedoE=(.75, -.55, .12), palmaE=(-.1, -.2, 1), fechaE=.05, maoD=(-.225, -.150, .448), cajado=(-.28, -.15, 1), segueD=1., cabeca=(1, 12, 3), peito=(-3, 0, 0))),
        (1.20, {})], parte=PLANTADO, legenda='Dá de ombros'),
    Clipe('rir', 1.0, [(0, {}), (.5, dict(cabeca=(-7, 5, 3)))], True, dict(PLANTADO, coluna=(3, 0, 0), cabeca=(-4, 3, 0), maoE=(.050, -.205, .585), dedoE=(-.75, -.1, .60), palmaE=(-.1, 1, -.1), cotE=(1, .1, -.6), fechaE=.45),
          lambda p, t, f: (soma(p, 'peito', 2.6 * abs(sen(f * 2)), 0, 0), soma(p, 'corpo', 0, 0, -.005 * abs(sen(f * 2))), soma(p, 'cabeca', -2.4 * abs(sen(f * 2 + .06)), 0, 0), soma(p, 'ombroE', 0, -5 * abs(sen(f * 2)), 0), soma(p, 'ombroD', 0, 5 * abs(sen(f * 2)), 0)), legenda='Ri com a mão na boca'),
    Clipe('susto', .90, [
        (0, {}),
        (.08, dict(corpo=(0, .010, -.030), coluna=(8, 0, 0), cabeca=(4, 0, 0))),
        (.18, dict(corpo=(0, .040, .024), quadril=(-6, 0, 0), coluna=(-8, 0, 0), peito=(-8, 0, 0), cabeca=(-6, 0, 0), ombroE=(0, -18, 0), ombroD=(0, 18, 0), maoE=(.120, -.190, .620), dedoE=(.15, -.2, 1), palmaE=(-.2, -.95, 0), fechaE=.0, maoD=(-.165, -.165, .580), cajado=(-.25, .05, 1), segueD=1., peE=(.070, .010, .085), pisaE=(24, 6), peD=(-.076, .000, .078), pisaD=(20, -6))),
        (.30, dict(corpo=(0, .036, -.020), coluna=(-4, 0, 0), peito=(-6, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -16, 0), ombroD=(0, 16, 0), maoE=(.118, -.190, .610), dedoE=(.15, -.2, 1), palmaE=(-.2, -.95, 0), fechaE=.0, maoD=(-.165, -.165, .570), cajado=(-.25, .05, 1), segueD=1., peE=(.080, .020, .060), peD=(-.080, .010, .060))),
        (.90, dict(corpo=(0, .030, -.014), coluna=(-2, 0, 0), peito=(-3, 0, 0), cabeca=(-3, 0, 0), ombroE=(0, -8, 0), ombroD=(0, 8, 0), maoE=(.120, -.185, .570), dedoE=(.1, -.25, 1), palmaE=(-.3, -.9, 0), fechaE=.15, maoD=(-.175, -.160, .520), cajado=(-.2, 0, 1), segueD=1., peE=(.080, .020, .060), peD=(-.080, .010, .060)))], parte=PLANTADO, legenda='Leva um susto'),
    Clipe('pensar', 3.4, [(0, {}), (1.6, dict(cabeca=(-7, 6, 9), corpo=(-.006, 0, 0))), (2.5, dict(cabeca=(3, 4, -3)))], True,
          dict(PLANTADO, maoE=(.062, -.190, .545), dedoE=(-.55, .10, .85), palmaE=(-.3, .95, 0), cotE=(1, 0, -.9), fechaE=.62, cabeca=(-2, 6, 4), peito=(2, 0, 0)), respira(.8, 2), legenda='Pensa, mão no queixo'),
    Clipe('comemorar', 1.30, [
        (0, {}),
        (.16, dict(corpo=(0, 0, -.095), quadril=(8, 0, 0), coluna=(10, 0, 0), peito=(6, 0, 0), cabeca=(-8, 0, 0), maoE=(.190, -.060, .390), fechaE=1., maoD=(-.190, -.120, .420), segueD=1.)),
        (.34, dict(corpo=(0, 0, .120), quadril=(-4, 0, 0), coluna=(-7, 0, 0), peito=(-8, 0, 0), cabeca=(-10, 0, 0), maoE=(.232, -.105, .705), dedoE=(.15, -.1, 1), palmaE=(-1, 0, 0), fechaE=1., maoD=(-.235, -.110, .690), cajado=(-.15, 0, 1), segueD=1., peE=(.076, .050, .220), pisaE=(48, 6), peD=(-.066, -.030, .170), pisaD=(38, -6))),
        (.52, dict(corpo=(0, 0, -.070), quadril=(6, 0, 0), coluna=(4, 0, 0), peito=(-2, 0, 0), cabeca=(-8, 0, 0), maoE=(.236, -.110, .690), dedoE=(.15, -.1, 1), palmaE=(-1, 0, 0), fechaE=1., maoD=(-.236, -.115, .670), cajado=(-.15, 0, 1), segueD=1., peE=(.088, -.060, .060), peD=(-.088, -.040, .060))),
        (.72, dict(corpo=(0, 0, .002), peito=(-6, 0, 0), cabeca=(-8, 8, 0), maoE=(.234, -.105, .705), dedoE=(.15, -.1, 1), palmaE=(-1, 0, 0), fechaE=1., maoD=(-.236, -.115, .680), cajado=(-.15, 0, 1), segueD=1.)),
        (.98, dict(peito=(-6, 0, 0), cabeca=(-8, 8, 0), maoE=(.234, -.105, .700), dedoE=(.15, -.1, 1), palmaE=(-1, 0, 0), fechaE=1., maoD=(-.236, -.115, .676), cajado=(-.15, 0, 1), segueD=1.)),
        (1.30, {})], parte=PLANTADO, legenda='Comemora'),
    Clipe('acenar', .90, [(0, dict(dedoE=(.50, -.15, .85), maoE=(.244, -.140, .625))), (.45, dict(dedoE=(-.30, -.15, .95), maoE=(.226, -.150, .632), cabeca=(0, 8, 2)))], True,
          dict(PLANTADO, palmaE=(0, -1, 0), fechaE=.02, cotE=(1, .1, -.8), cabeca=(-2, 5, 2), peito=(0, -3, 0)), legenda='Acena'),
    Clipe('triste', 3.8, [(0, {}), (1.9, dict(cabeca=(12, 4, -3), corpo=(0, 0, -.010)))], True,
          dict(PLANTADO, corpo=(0, .004, -.008), coluna=(7, 0, 0), peito=(9, 0, 0), pescoco=(4, 0, 0), cabeca=(9, 5, 0), ombroE=(0, 6, 0), ombroD=(0, -6, 0), maoE=(.080, -.150, .440), dedoE=(-.85, -.25, -.1), palmaE=(0, .9, -.4), fechaE=.5, peE=(.050, -.050, .060), peD=(-.050, -.060, .060), pisaE=(0, -8), pisaD=(0, 8)), respira(1, 2), legenda='Cabisbaixa'),
]
NOMES = [c.nome for c in CLIPES]
assert len(set(NOMES)) == len(NOMES)
