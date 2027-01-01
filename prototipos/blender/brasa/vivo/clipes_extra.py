"""Movimentos próprios da Brasa: ferreira forte, direta, de gesto largo.

Aqui as mãos são escritas nas medidas DELA (posição do pulso no boneco parado) e `m` converte para as da Mine, que o resto do código espera.
Nenhum destes clipes usa o cajado: a mão direita é sempre outro clipe, escrito como se fosse a esquerda (campo `direita`).
"""
import math
from mathutils import Vector
import marionete
import poses
from poses import Clipe
from clipes import marcha, respira, soma, sen, cos, suaviza, janela

KB = .889                                                 # braço dela sobre o da Mine
OMBRO, OMBRO_MINE = Vector((.084, .005, .551)), Vector((.090, -.056, .556))

# A Mine afasta a mão da saia e do livro dela. A Brasa não tem nenhum dos dois: nos clipes daqui isso fica desligado.
_livre = [False]
_fora, _pose = poses.fora_da_roupa, Clipe.pose
poses.fora_da_roupa = lambda b, alvo, dedo: Vector() if _livre[0] else _fora(b, alvo, dedo)


# A luva é mais grossa que a mão da Mine: nestes a mão chega ao rosto, então para um pouco antes (y, z). Em `rir` fica abaixo da boca aberta.
AFASTA = {'rir': (-.020, -.042), 'pensar': (-.022, -.008), 'susto': (-.030, 0)}


def _pose_da_mine(self, t):
    _livre[0] = _apoia[0] = False
    p = _pose(self, t)
    yz = AFASTA.get(self.nome.removesuffix('_d'))
    if yz:
        for k in ('maoE', 'maoD'):
            if k in p and p[k] is not None:
                p[k] = Vector(p[k]) + Vector((0, *yz)) * min(1., max(0., (p[k][2] - .45) / .10))
    return p


Clipe.pose = _pose_da_mine


# De joelhos a mão se apoia na coxa: ali o volume do tronco, que afasta as mãos do corpo, não vale.
APOIA = ('abatida', 'abatida_fica', 'levantar', 'reviver')
_apoia = [False]
_mao = marionete.Transfere.mao


def _mao_que_apoia(self, s, m_, P):
    antes = self.cfg.get('tronco', [])
    self.cfg['tronco'] = [] if _apoia[0] else antes
    try:
        _mao(self, s, m_, P)
    finally:
        self.cfg['tronco'] = antes


marionete.Transfere.mao = _mao_que_apoia


class Dela(Clipe):
    def pose(self, t):
        p = _pose(self, t)
        _livre[0] = True
        _apoia[0] = self.nome.removesuffix('_d') in APOIA
        return p


def m(x, y, z):
    """Pulso E nas medidas da Brasa para as da Mine."""
    return tuple(OMBRO_MINE + (Vector((x, y, z)) - OMBRO) / KB)


def pega(cabo, dedo):
    """dedoE e palmaE de uma mão esquerda que segura um cabo apontando para `cabo`, com os dedos para `dedo`."""
    h = Vector(cabo).normalized()
    d = Vector(dedo)
    d = (d - h * d.dot(h)).normalized()
    return dict(dedoE=tuple(d), palmaE=tuple(d.cross(h)))


def dois(nome, dura, esquerda, direita, laco=False, corpo=None, extra=None, extra_d=None, **k):
    """Um clipe com as duas mãos livres. `corpo` são as chaves do tronco e dos pés, iguais nos dois."""
    junta = lambda maos: [(t, {**dict(corpo or []).get(t, {}), **v}) for t, v in maos]
    parte = k.pop('parte', {})
    c = Dela(nome, dura, junta(esquerda), laco, {**parte, **k.pop('parte_e', {})}, extra, **k)
    c.direita = Dela(nome + '_d', dura, junta(direita), laco, {**parte, **k.pop('parte_d', {})}, extra_d or extra)
    return c


# ---------- parada: peso na perna direita, punho esquerdo na cintura ----------
PES = dict(peE=(.084, -.075, .060), peD=(-.066, -.045, .060), pisaE=(0, 20), pisaD=(0, -8))
PESO = dict(PES, corpo=(-.014, 0, -.006), quadril=(0, 4.5, 3), coluna=(-1, -4.5, -1), peito=(-2, -1.5, -2), cabeca=(-1, 2, 2))
CINTURA = dict(maoE=m(.176, -.022, .437), dedoE=(-.62, -.62, -.42), palmaE=(-.45, .35, -.82), cotE=(1, .55, .05), fechaE=.95)
SOLTA = dict(maoE=m(.186, -.028, .368), dedoE=(.10, -.30, -.95), palmaE=(-.97, .15, -.15), cotE=(1, .8, -.1), fechaE=.50)
SOLTA2 = dict(maoE=m(.188, -.036, .371), dedoE=(.12, -.38, -.92), palmaE=(-.97, .15, -.18), cotE=(1, .8, -.1), fechaE=.58)


def folego(forca=1., ritmo=1.):
    """Respira fundo: o peito abre e os ombros sobem."""
    base = respira(1.5 * forca, ritmo)

    def extra(p, t, f):
        base(p, t, f)
        soma(p, 'coluna', -.8 * forca * sen(f * ritmo - .22), 0, 0)
    return extra


parada = dois('parada', 4.0, [(0, CINTURA), (4.0, CINTURA)], [(0, SOLTA), (2.1, SOLTA2), (4.0, SOLTA)], True,
              [(0, {}), (2.1, dict(corpo=(-.011, .002, -.007), quadril=(0, 3.4, 2), coluna=(-1, -3.4, 0), cabeca=(-2, -1.5, -6)))], parte=PESO, extra=folego(1, 2), legenda='Parada, punho na cintura')

# ---------- andar: passo firme, punhos fechados, ombros que trabalham ----------
_marcha = marcha(.60, .150, .046, .013, 4, corre=False)


def firme(p, t, f):
    _marcha(p, t, f)
    g = cos(f)
    soma(p, 'peito', -2, -1.6 * sen(f), 3 * g)
    soma(p, 'ombroE', 0, -2.5 * abs(sen(f)), 0)
    p['maoE'] = Vector(m(.186, -.030 + .085 * g, .385 + .022 * abs(g)))
    p['dedoE'] = Vector((-.02, -.62 + .55 * g, -.72))
    p['palmaE'] = Vector((-1, .05, -.05))
    p['cotE'] = Vector((1, 1.1, -.1))
    p['fechaE'] = .80


andar = Dela('andar', .84, laco=True, parte={}, extra=firme, velocidade=2 * .150 / (.60 * .84), legenda='Andar firme')

# ---------- conversa: gestos largos, mãos que mostram o tamanho das coisas ----------
FALA = dict(PES, corpo=(0, 0, -.004), quadril=(1, 0, 0), cabeca=(-2, 0, 0))
ABRE = dict(maoE=m(.232, -.100, .468), dedoE=(.45, -.80, .28), palmaE=(-.25, -.25, .95), cotE=(1, .5, -.5), fechaE=.10)
conversa = dois('conversa', 4.0, [
    (0, CINTURA),
    (.55, dict(ABRE)),
    (1.05, dict(ABRE, maoE=m(.226, -.110, .452), dedoE=(.40, -.85, .15))),
    (1.65, dict(maoE=m(.110, -.165, .490), dedoE=(-.35, -.75, .50), palmaE=(-.55, .10, .80), cotE=(1, .3, -.6), fechaE=.25)),
    (2.30, dict(maoE=m(.128, -.165, .468), dedoE=(-.20, -.90, .20), palmaE=(-.45, 0, .90), cotE=(1, .3, -.6), fechaE=.18)),
    (3.10, CINTURA), (4.0, CINTURA)], [
    (0, SOLTA),
    (.60, dict(ABRE, maoE=m(.226, -.108, .455))),
    (1.10, dict(ABRE, maoE=m(.222, -.115, .442), dedoE=(.40, -.85, .12))),
    (1.70, dict(maoE=m(.122, -.150, .505), **pega((-.30, -.45, .85), (-.80, -.45, -.25)), cotE=(1, .4, -.5), fechaE=.95)),
    (2.00, dict(maoE=m(.118, -.165, .480), **pega((-.30, -.55, .78), (-.80, -.45, -.25)), cotE=(1, .4, -.5), fechaE=.95)),
    (2.30, dict(maoE=m(.122, -.150, .503), **pega((-.30, -.45, .85), (-.80, -.45, -.25)), cotE=(1, .4, -.5), fechaE=.95)),
    (3.20, SOLTA), (4.0, SOLTA)], True, parte=FALA, extra=respira(1, 2), legenda='Conversa de gestos largos')
_c = {0: {}, .55: dict(peito=(-4, 0, 4), cabeca=(-5, 3, -3)), 1.10: dict(peito=(-3, 0, 3), cabeca=(3, 2, -2)), 1.70: dict(peito=(3, 0, 7), coluna=(2, 0, 3), cabeca=(-3, -3, -8)), 2.00: dict(peito=(5, 0, 7), coluna=(3, 0, 3), cabeca=(4, -3, -8)),
      2.35: dict(peito=(3, 0, 6), coluna=(2, 0, 3), cabeca=(-3, -2, -6)), 3.15: dict(PESO), 4.0: {}}


def _tronco(clipe, chaves):
    """O tronco tem o próprio ritmo: as chaves dele não precisam cair nos mesmos tempos das mãos."""
    so = Clipe('tronco', clipe.dura, sorted(chaves.items()), clipe.laco, {k: v for k, v in clipe.chaves[0][1].items()})
    campos = ('corpo', 'quadril', 'coluna', 'peito', 'cabeca', 'ombroE', 'ombroD')
    for c in (clipe, clipe.direita):
        antes = c.extra

        def extra(p, t, f, antes=antes):
            q = _pose(so, t)
            for n in campos:
                p[n] = q[n].copy()
            if antes:
                antes(p, t, f)
        c.extra = extra
    return clipe


_tronco(conversa, _c)

# ---------- martelar: preparo, batida em três quadros, tremor e rebote ----------
BIGORNA = dict(corpo=(0, -.004, -.030), quadril=(6, 0, 0), coluna=(6, 0, 0), peito=(4, 0, -4), cabeca=(8, 0, 2), peE=(.092, -.110, .060), peD=(-.086, .030, .060), pisaE=(0, 16), pisaD=(0, -26), joelhoE=(.2, -1, 0), joelhoD=(-.35, -1, 0))
JUNTO = dict(maoE=m(.150, -.118, .462), dedoE=(-.35, -.80, .30), palmaE=(-.90, .30, -.20), cotE=(1, .8, -.3), fechaE=1.)
ERGUE = dict(maoE=m(.250, -.070, .640), **pega((.30, .30, .90), (.05, -.95, .30)), cotE=(1, .5, -.5), fechaE=1.)
BATE = dict(maoE=m(.098, -.160, .446), **pega((-.12, -.97, .05), (0, -.05, -1)), cotE=(1, .5, -.2), fechaE=1.)
PRONTO = dict(maoE=m(.150, -.150, .478), **pega((-.02, -.72, .70), (0, -.72, -.70)), cotE=(1, .6, -.3), fechaE=1.)


def tremor(p, t, f):
    k = math.exp(-max(0., t - .53) / .07) * (1 if t > .53 else 0)
    soma(p, 'peito', 1.6 * k * math.sin(t * 95), 0, 0)
    soma(p, 'cabeca', -2.2 * k * math.sin(t * 95 + .6), 0, 0)
    soma(p, 'maoE', 0, 0, .007 * k * math.sin(t * 95))


martelar = dois('martelar', 1.10, [(0, JUNTO), (.36, dict(JUNTO, maoE=m(.140, -.150, .480))), (.55, dict(JUNTO, maoE=m(.165, -.085, .450))), (1.10, JUNTO)],
                [(0, PRONTO), (.30, ERGUE), (.42, dict(ERGUE, maoE=m(.252, -.060, .654), **pega((.30, .45, .85), (.05, -.90, .45)))), (.53, BATE), (.60, dict(BATE, maoE=m(.102, -.158, .458), **pega((-.12, -.93, .28), (0, -.28, -.95)))), (.68, dict(BATE, maoE=m(.100, -.159, .450), **pega((-.12, -.96, .12), (0, -.12, -1)))), (1.10, PRONTO)],
                True, parte=BIGORNA, extra=tremor, impacto=.53, legenda='Martela na bigorna')
_tronco(martelar, {0: {}, .32: dict(corpo=(-.004, .012, -.016), coluna=(-4, 0, -8), peito=(-10, 0, -20), cabeca=(16, 0, 24), ombroD=(0, 10, 0)), .43: dict(corpo=(-.004, .012, -.012), coluna=(-5, 0, -8), peito=(-11, 0, -20), cabeca=(17, 0, 24), ombroD=(0, 12, 0)),
                   .53: dict(corpo=(0, -.018, -.060), quadril=(9, 0, 3), coluna=(13, 0, 7), peito=(13, 0, 14), cabeca=(-2, 0, -16)), .66: dict(corpo=(0, -.015, -.052), quadril=(8, 0, 2), coluna=(11, 0, 5), peito=(11, 0, 11), cabeca=(0, 0, -12)), 1.10: {}})

# ---------- limpar a testa: a cabeça vai ao encontro da luva, passa o dorso e sopra ----------
_d = [(0, SOLTA), (2.70, SOLTA)]
limpar_testa = dois('limpar_testa', 2.70, [
    (0, CINTURA),
    (.30, dict(cotE=(1, -.2, .5), fechaE=0.85, maoE=m(.215, -.150, .600), dedoE=(-.55, -.45, .70), palmaE=(-.25, -.90, -.35))),
    (.55, dict(cotE=(1, -.2, .5), fechaE=0.85, maoE=m(.150, -.215, .735), dedoE=(-0.45, -0.35, 0.82), palmaE=(-.20, -.97, -.05))),
    (.95, dict(cotE=(1, -.2, .5), fechaE=0.85, maoE=m(.190, -.195, .735), dedoE=(-0.35, -0.45, 0.82), palmaE=(-.40, -.90, -.05))),
    (1.20, dict(maoE=m(.255, -.090, .600), dedoE=(.30, -.60, .55), palmaE=(-.30, -.90, -.10), cotE=(1, .2, -.4), fechaE=.20)),
    (1.38, dict(maoE=m(.240, -.080, .470), dedoE=(.55, -.45, -.70), palmaE=(-.60, -.50, -.60), cotE=(1, .4, -.5), fechaE=.10)),
    (2.00, CINTURA), (2.70, CINTURA)], _d, parte=PESO, extra=respira(1, 1), legenda='Limpa a testa e sopra')
_tronco(limpar_testa, {0: {}, .30: dict(peito=(2, 3, -4), cabeca=(8, 6, 4), ombroE=(0, -14, 0)), .55: dict(peito=(5, 4, -8), coluna=(3, -2, -3), cabeca=(19, 22, 6), ombroE=(0, -36, 0)), .95: dict(peito=(4, 5, -4), coluna=(3, -2, -2), cabeca=(17, 22, -10), ombroE=(0, -36, 0)),
                       1.30: dict(peito=(-5, 0, 2), cabeca=(-8, 0, 0)), 1.62: dict(peito=(-7, 0, 2), coluna=(-3, -3, 0), cabeca=(-10, 0, 0)), 1.95: dict(peito=(6, 0, 0), coluna=(3, -3, 0), cabeca=(4, 2, 0)), 2.25: dict(peito=(3, 0, 0), cabeca=(0, 2, 2)), 2.70: {}})

# ---------- braços cruzados: o esquerdo por cima, o direito por baixo ----------
CIMA = dict(maoE=m(.020, -.182, .515), dedoE=(-.96, .12, -.10), palmaE=(-.10, .97, -.10), cotE=(1, .1, -.55), fechaE=.30)
BAIXO = dict(maoE=m(.030, -.150, .440), dedoE=(-.95, .16, .05), palmaE=(-.15, .97, .05), cotE=(1, .1, -.75), fechaE=.40)
cruzar_bracos = dois('cruzar_bracos', 4.0, [(0, CIMA), (4.0, CIMA)], [(0, BAIXO), (4.0, BAIXO)], True, parte=dict(PESO, peito=(-4, -1.5, -1), cabeca=(2, 3, 2)), extra=respira(1, 2), legenda='Braços cruzados')
_tronco(cruzar_bracos, {0: {}, 1.5: dict(cabeca=(1, -3, -7)), 2.6: dict(corpo=(-.012, 0, -.007), cabeca=(5, -2, -5)), 4.0: {}})

# ---------- caída: senta sobre os calcanhares, mãos nas coxas ----------
# O braço dela não chega ao chão como o da Mine. As mãos seguem o peito, então as da coxa valem para esta inclinação do tronco.
SENTADA = dict(corpo=(0, .095, -.208), quadril=(10, 0, 0), peE=(.074, .108, .058), peD=(-.074, .108, .058), pisaE=(78, 0), pisaD=(78, 0), joelhoE=(.25, -1, -.3), joelhoD=(-.25, -1, -.3))
DE_JOELHOS = dict(SENTADA, corpo=(0, .030, -.172), peE=(.072, .150, .058), peD=(-.072, .150, .058))
CAIDA = dict(SENTADA, coluna=(13, 2, 0), peito=(9, 1, 0), pescoco=(2, 0, 0), cabeca=(8, 5, 4))
NA_COXA = dict(maoE=m(.092, -.100, .400), dedoE=(-.10, -.88, -.47), palmaE=(0, .47, -.88), cotE=(1, .55, .1), fechaE=.12)
ALERTA = dict(corpo=(0, .010, -.040), quadril=(4, 0, -16), coluna=(5, 0, 4), peito=(2, 0, 6), cabeca=(-7, 0, 6), peE=(.086, -.128, .060), peD=(-.090, .040, .060), pisaE=(0, 8), pisaD=(0, -34), joelhoE=(.25, -1, 0), joelhoD=(-.5, -1, 0))
EM_GUARDA = dict(maoE=(.150, -.175, .470), dedoE=(.05, -.55, .80), palmaE=(-.15, -.9, -.45), cotE=(1, .4, -.7), fechaE=.18)
LARGADA = dict(maoE=m(.190, -.080, .400), dedoE=(.15, -.60, -.75), palmaE=(-.75, .15, -.55), cotE=(1, .8, 0), fechaE=.30)
_cai = [(0, EM_GUARDA), (.18, dict(maoE=(.200, -.150, .520), dedoE=(.4, -.4, .7), palmaE=(-.15, -.9, -.2), cotE=(1, .4, -.6), fechaE=.10)), (.46, LARGADA), (.70, NA_COXA), (.90, NA_COXA)]
abatida = dois('abatida', .90, _cai, _cai, corpo=[
    (0, ALERTA),
    (.18, dict(ALERTA, corpo=(0, .030, -.060), quadril=(0, 0, 0), coluna=(-8, 4, -4), peito=(-9, 4, -6), cabeca=(14, 8, -4), peE=(.080, -.090, .060), peD=(-.080, .030, .060))),
    (.46, dict(DE_JOELHOS, coluna=(4, 2, 0), peito=(2, 1, 0), cabeca=(-2, 4, 0))),
    (.70, dict(CAIDA, coluna=(16, 2, 0), peito=(11, 1, 0), cabeca=(14, 5, 4))),
    (.90, CAIDA)], legenda='Cai de joelhos, mãos nas coxas')
_fica = [(0, NA_COXA), (1.3, NA_COXA), (2.6, NA_COXA)]
abatida_fica = dois('abatida_fica', 2.6, _fica, _fica, True, [(0, CAIDA), (1.3, dict(CAIDA, coluna=(11, 2, 0), peito=(7, 1, 0), cabeca=(3, 4, 1))), (2.6, CAIDA)], legenda='Abatida, mãos nas coxas')
_ergue = [(0, NA_COXA), (.26, NA_COXA), (.56, dict(LARGADA, maoE=m(.176, -.070, .400))), (.95, SOLTA)]
levantar = dois('levantar', .95, _ergue, _ergue, corpo=[
    (0, CAIDA),
    (.26, dict(CAIDA, coluna=(15, 0, 0), peito=(9, 0, 0), cabeca=(-4, 0, 0))),
    (.56, dict(corpo=(0, .010, -.110), quadril=(16, 0, 0), coluna=(12, 0, 0), peito=(4, 0, 0), cabeca=(-16, 0, 0), peE=(.074, -.120, .060), peD=(-.074, .070, .085), pisaD=(38, -6))),
    (.95, PESO)], legenda='Levanta')

# ---------- reviver: esquerda firme no joelho, direita aberta para quem caiu ----------
AJUDA = dict(corpo=(0, .010, -.158), quadril=(10, 0, 0), coluna=(12, 0, 0), peito=(9, 0, 4), cabeca=(2, 3, -4), peE=(.078, -.125, .060), peD=(-.072, .140, .058), pisaD=(76, 0), joelhoD=(-.2, -1, -.5))
NO_JOELHO = dict(maoE=m(.088, -.175, .420), dedoE=(-.15, -.95, .05), palmaE=(0, 0, -1), cotE=(1, .4, .1), fechaE=.25)
OFERECE = dict(maoE=m(.060, -.205, .480), dedoE=(-.10, -.97, .15), palmaE=(-.35, .10, .93), cotE=(1, .3, -.5), fechaE=.10)
reviver = dois('reviver', 1.4, [(0, NO_JOELHO), (.70, NO_JOELHO), (1.4, NO_JOELHO)], [(0, OFERECE), (.70, dict(OFERECE, maoE=m(.056, -.210, .492), fechaE=.22)), (1.4, OFERECE)], True,
               [(0, AJUDA), (.70, dict(AJUDA, peito=(11, 0, 5), cabeca=(4, 4, -5))), (1.4, AJUDA)], legenda='Ajuda a levantar')

CLIPES = [parada, andar, conversa, martelar, limpar_testa, cruzar_bracos, abatida, abatida_fica, levantar, reviver]
