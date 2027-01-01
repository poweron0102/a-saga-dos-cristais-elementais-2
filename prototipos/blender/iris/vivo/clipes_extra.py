"""O jeito da Íris: barda, leve, curiosa, sonhadora, com um resto de música no corpo.

`i(x, y, z)` é o lugar do pulso E nas medidas DELA, com o corpo parado; vira a medida da Mine que o ateliê espera.
A mão direita de cada movimento sai de outro clipe, escrito como se fosse a esquerda (`direita`).
Mão que encosta na lira é escrita nos eixos da lira (`na_lira`): assim nenhuma das duas escapa da outra. Os eixos estão em lira_viva.py.
"""
import copy
import json
import math
import os
from mathutils import Matrix, Quaternion, Vector
import numpy as np
import boneco
import clipes
import lira_viva as L
import marionete
import poses
from clipes import GUARDA, cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length
VOLTA = 2 * math.pi


def i(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


# ---------- a mão por fora do corpo ----------
# Meia largura, frente e costas por altura, com a boneca parada. Tirado de ferramentas/medidas.py, com cabelo e corpete.
SAIA = np.array([(.100, .206, -.156, .165), (.160, .202, -.152, .164), (.200, .191, -.141, .153), (.250, .174, -.130, .136), (.305, .154, -.117, .117), (.355, .131, -.100, .096), (.390, .106, -.096, .076), (.425, .098, -.092, .070)])
TRONCO = np.array([(.395, .100, -.096, .074), (.440, .085, -.080, .062), (.480, .093, -.090, .066), (.510, .099, -.098, .070), (.545, .092, -.076, .067), (.575, .050, -.048, .046)])
CABECA = np.array([(.612, .060, -.092, .100), (.630, .120, -.112, .170), (.660, .188, -.128, .190), (.690, .190, -.138, .190), (.760, .186, -.140, .190), (.860, .170, -.135, .180), (.950, .120, -.080, .120), (1.000, .040, -.020, .060)])
MAO = .021                                                 # meia espessura da mão


def _fora(q, tab, folga):
    """Quanto falta para `q` (medida da boneca parada) sair, na horizontal, de um corpo descrito por alturas."""
    if not tab[0, 0] < q.z < tab[-1, 0]:
        return Vector()
    w, f, c = (float(np.interp(q.z, tab[:, 0], tab[:, k])) for k in (1, 2, 3))
    m, h = (f + c) / 2, (c - f) / 2
    r = ((abs(q.x) / (w + folga)) ** 2.2 + (abs(q.y - m) / (h + folga)) ** 2.2) ** (1 / 2.2)
    if not 1e-3 < r < 1:
        return Vector()
    borda = min(1, (q.z - tab[0, 0]) / .02, (tab[-1, 0] - q.z) / .02)
    return Vector((q.x * (1 / r - 1), (q.y - m) * (1 / r - 1), 0)) * borda


def livre(self, s, m, P):
    """A mão dela nunca entra na saia, no corpete, na cabeça nem na lira do cinto: mede no pulso, na palma e nos dedos."""
    b = self.b
    om, fecha = b.ponto('braco_' + s), max(0., min(1., m['fecha']))
    alvo, d, p = om + P @ m['rel'] * BRACO, P @ m['dedo'], P @ m['palma']
    meio = [(b.G[o], b.G[o].inverted(), t) for o, t in (('quadril', SAIA), ('peito', TRONCO), ('cabeca', CABECA))]
    lira = [L.lugar(b) @ Vector((0, v, 0)) for v in (.039, -.050)]
    for _ in range(8):
        if (alvo - om).length > BRACO * .99:
            alvo = om + (alvo - om).normalized() * BRACO * .99
        for k in (0., .040, .070, .100):
            x = alvo + d * k * (1 - .45 * fecha) + p * (.030 * fecha * k / .1)
            for G, Gi, tab in meio:
                x2 = G.to_3x3() @ _fora(Gi @ x, tab, MAO if k else MAO + .010)
                alvo, x = alvo + x2, x + x2
            if s == 'E' and not getattr(self.clipe, 'toca', None):
                x2 = poses.da_capsula(x, *lira, .050 + MAO)
                alvo, x = alvo + x2, x + x2
            for l in 'ED':
                x2 = poses.da_capsula(x, b.ponto('coxa_' + l), b.ponto('canela_' + l), .060 + MAO)
                alvo, x = alvo + x2, x + x2
    return dict(m, rel=P.inverted() @ (alvo - om) / BRACO)


# ---------- o que cada clipe pede a mais ----------
def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        f = t / clipe.dura
        b = self.b
        b.aponta = clipe.aponta(f) if hasattr(clipe, 'aponta') else 0.
        b.dedilha = clipe.dedilha(f) if hasattr(clipe, 'dedilha') else (0., 0.)
        b.tempo = f
        self.clipe, self.tempo = clipe, t
        poses.fora_da_roupa = (lambda *a: Vector()) if getattr(clipe, 'dela', False) else roupa
        return antes(self, clipe, t, modo)
    return pose


def _mao(antes=marionete.Transfere.mao):
    def mao(self, s, m, P):
        b, c = self.b, self.clipe
        if getattr(c, 'dela', False):
            m = dict(m, chao=Vector((0, 0, 1)))            # nos clipes dela a mão nunca é medida pelo chão da Mine
        if m['chao'].z > .20:
            m = livre(self, s, m, P)
        toca = getattr(c, 'toca', {}).get(s)
        if toca:
            q = toca(self.tempo)
            w = q.get('peso', 1.)
            if w > 0:
                G = q['onde'](b) if 'onde' in q else b.G['peito'] @ c.lira(self.tempo) if hasattr(c, 'lira') else L.lugar(b)
                R, volta = G.to_3x3(), P.inverted()
                Q = lambda d, p: poses.base3(d, p).to_quaternion()
                a, z = Q(m['dedo'], m['palma']), Q(volta @ (R @ q['dedo']), volta @ (R @ q['palma']))
                k = (a.slerp(z, w)).to_matrix()
                m = dict(m, rel=m['rel'].lerp(volta @ (G @ q['pulso'] - b.ponto('braco_' + s)) / BRACO, w), dedo=k.col[0].copy(), palma=k.col[1].copy(),
                         dobra=m['dobra'].lerp(Vector(q['cot']).normalized(), w), fecha=m['fecha'] * (1 - w) + q['fecha'] * w)
        antes(self, s, m, P)
    return mao


MEUS = ('lira1', 'indicador1', 'indicador2', 'dedilhai1', 'dedilhai2', 'dedilham1', 'dedilham2')


def _passo(antes=marionete.Molas.passo):
    def passo(self, dt, primeiro=False):
        b, todos = self.b, self.ossos
        # Vento em rajadas, no compasso do clipe: cabelo e trança não ficam parados no ar durante a queda.
        if not hasattr(self, 'vento0'):
            self.vento0 = self.vento.copy()
            if self.vento0.z > 1:                          # caindo, o cabelo levanta mais do que no chão
                self.par = {n: (*p[:4], p[4] * 1.7) for n, p in self.par.items()}
        f = getattr(b, 'tempo', 0.)
        v = self.vento0
        sobe = 1.1 + .55 * math.sin(VOLTA * f)             # o vento da queda vem em rajadas, para a trança não parar no limite
        self.vento = Vector((v.x, v.y, 0)) * (1 + .45 * math.sin(VOLTA * 2 * f)) + v.z * Vector((.40 * math.sin(VOLTA * f + 1), .25 * math.cos(VOLTA * f), sobe))
        self.ossos = [n for n in todos if n not in MEUS]
        antes(self, dt, primeiro)
        self.ossos = todos
        solta = getattr(b, 'dedilha', (0., 0.))
        for meu, dele, k in (('indicador', 'E', getattr(b, 'aponta', 0.)), ('dedilhai', 'D', solta[0]), ('dedilham', 'D', solta[1])):
            b.rot[meu + '1'] = b.rot['dedos_' + dele].slerp(Quaternion(), k)
            b.rot[meu + '2'] = b.rot['dedos2_' + dele].slerp(Quaternion(), k)
        b.calcular(MEUS[1:])
        L.balanca(self, dt, primeiro)
    return passo


if not getattr(marionete, '_iris', False):
    marionete._iris = True
    marionete.Transfere.pose, marionete.Transfere.mao, marionete.Molas.passo = _pose(), _mao(), _passo()
    L.ligar()


def dela(nome, dura, chaves, laco=False, parte=None, extra=None, direita=None, extra_d=None, **k):
    """Um movimento próprio. direita: chaves da mão direita, escritas como se fosse a esquerda."""
    a_mais = {n: k.pop(n) for n in ('aponta', 'dedilha', 'toca', 'lira') if n in k}
    c = Clipe(nome, dura, chaves, laco, parte, extra, **k)
    c.dela = True
    if direita:
        c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, extra_d or extra)
    for n, v in a_mais.items():
        setattr(c, n, v)
    return c


# ---------- poses de partida ----------
PE = dict(peE=(.068, -.060, .060), peD=(-.062, -.046, .060), pisaE=(0, 14), pisaD=(0, -8), segueD=1.)
SOLTA = dict(maoE=i(.184, -.014, .366), dedoE=(.30, -.22, -.93), palmaE=(-.92, .15, -.32), fechaE=.26, cotE=(1, .75, -.1))
POUSADA = dict(pulso=Vector((.066, .046, .040)), dedo=Vector((-.56, -.78, -.20)).normalized(), palma=Vector((-.10, -.10, -1)).normalized(), cot=(1, .55, -.15), fecha=.12)


def na_coxa(peso=lambda t: 1.):
    """Mão D pousada na coxa, por cima da saia: anda com o pano."""
    return lambda t: dict(pulso=Vector((0, 0, .046)), dedo=Vector((1, -.22, -.15)).normalized(), palma=Vector((-.10, 0, -1)).normalized(), cot=(-1, .50, -.15), fecha=.12, peso=peso(t), onde=L.na_saia)


def pousa(peso=lambda t: 1., bate=None):
    """Mão E pousada na lira do cinto. bate(t): quanto os dedos levantam."""
    def q(t):
        k = bate(t) if bate else 0.
        return dict(POUSADA, peso=peso(t), fecha=POUSADA['fecha'] - .10 * k)
    return q


# ---------- parada: o peso passa de um pé para o outro numa canção que só ela ouve ----------
def cancao(compassos, forca=1.):
    """Balanço de quem tem música no corpo: o quadril vai, os ombros respondem e a cabeça chega por último."""
    r = respira(.9 * forca, 2)

    def extra(p, t, f):
        r(p, t, f)
        g = lambda atraso: sen(f * compassos - atraso)
        soma(p, 'corpo', .007 * forca * g(0), 0, -.0018 * forca * abs(g(.25)))
        soma(p, 'quadril', 0, 2.4 * forca * g(0), 1.2 * forca * g(.1))
        soma(p, 'coluna', 0, -2.6 * forca * g(.03), 0)
        soma(p, 'peito', 0, -.8 * forca * g(.08), -1.2 * forca * g(.1))
        soma(p, 'cabeca', .8 * forca * sen(f * compassos * 2 - .1), 3.0 * forca * g(.14), -1.5 * forca * g(.1))
    return extra


CLIPES = [
    dela('parada', 4.8, [(0, dict(cabeca=(0, 3, 2))), (1.5, dict(cabeca=(-3, 5, 7), peito=(-1, 0, 2))), (3.1, dict(cabeca=(2, -2, -6), peito=(0, 0, -2)))], True, e(PE, SOLTA, cabeca=(0, 2, 0)), cancao(2),
         direita=[(0, SOLTA), (1.6, e(SOLTA, maoE=i(.182, -.024, .368), fechaE=.36)), (3.2, e(SOLTA, fechaE=.20))],
         toca=dict(E=pousa(bate=lambda t: max(0., math.sin(VOLTA * t / .6)) * janela(t / 4.8, .30, .85, .1))), aponta=lambda f: .8 * max(0., math.sin(VOLTA * f * 8 + 1.6)) * janela(f, .30, .85, .1), legenda='Parada, com uma canção na cabeça'),
]


# ---------- andar: leve, na ponta do compasso ----------
def anda(**m):
    base = marcha(**m)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        s = sen(f - .05)
        soma(p, 'corpo', -.006 * s, 0, .004 * abs(sen(f)))
        soma(p, 'quadril', 0, -2.2 * s, 0)
        soma(p, 'peito', -2.5, 1.6 * s, 0)
        soma(p, 'cabeca', -1 + 1.2 * cos(2 * f - .15), 3.2 * sen(f - .18), 0)
        p['maoE'] = Vector(i(.190, -.030 + .062 * g, .376 + .014 * abs(g)))
        p['dedoE'] = Vector((.30, -.42 + .42 * g, -.80))
        p['palmaE'] = Vector((-.90, .15 - .25 * g, -.38))
        p['cotE'] = Vector((1, .9, -.1))
        p['fechaE'] = .22 + .10 * g
    return extra


def corre(rumo=0., vira=0., amplo=.150, chao=.40):
    base = marcha(chao, amplo, .062, .016, 11, rumo=rumo, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        g = cos(f)
        soma(p, 'cabeca', 0, 2 * sen(f - .15), 0)
        p['maoE'] = Vector(i(.196, -.058 + .060 * g, .436 + .016 * g))
        p['dedoE'] = Vector((.35, -.82, -.12 - .25 * g))
        p['palmaE'] = Vector((-.55, -.25, -.80))
        p['cotE'] = Vector((1, .9, -.2))
        p['fechaE'] = .25
    return extra


vel = lambda amplo, chao, dura: 2 * amplo / (chao * dura)
CLIPES += [
    dela('andar', .88, None, True, PE, anda(chao=.60, amplo=.112, alto=.040, balanco=.010, inclina=3, corre=False), velocidade=vel(.112, .60, .88), legenda='Anda leve, no compasso'),
    dela('correr', .48, None, True, PE, corre(), vento=(0, .8, .05), velocidade=vel(.150, .40, .48), legenda='Corre leve, mãos soltas'),
    dela('correr_tras', .52, None, True, PE, corre(180, 0, .115, .44), vento=(0, -.45, 0), velocidade=vel(.115, .44, .52), legenda='Recua, olhando à frente'),
    dela('correr_E', .50, None, True, PE, corre(90, 42, .125, .42), vento=(-.5, 0, 0), velocidade=vel(.125, .42, .50), legenda='Corre para a esquerda dela'),
    dela('correr_D', .50, None, True, PE, corre(-90, -42, .125, .42), vento=(.5, 0, 0), velocidade=vel(.125, .42, .50), legenda='Corre para a direita dela'),
]


# ---------- tocar e cantar ----------
def lira_no_peito(centro, frente, tomba, mexe=None):
    """Lugar da lira visto do peito parado. frente: para onde olha o tampo; tomba: graus que o alto pende para o lado E."""
    w = Vector(frente).normalized()

    def lugar(t):
        dz, dt = mexe(t) if mexe else (0., 0.)
        a = math.radians(tomba + dt)
        v = Vector((math.sin(a), 0, math.cos(a)))
        v = (v - w * v.dot(w)).normalized()
        M = Matrix((v.cross(w), v, w)).transposed().to_4x4()
        M.translation = Vector(centro) + Vector((0, 0, dz))
        return M
    return lugar


def segura(t):
    return dict(pulso=L.PEGA['pulso'], dedo=L.PEGA['dedo'], palma=L.PEGA['palma'], cot=(.75, .55, -.55), fecha=.76)


def dedilhar(onde):
    """onde(t): (lugar dos dedos ao longo das cordas em u, altura v, quanto a mão se afasta do tampo, peso)."""
    d = Vector((.86, .34, -.30)).normalized()
    n = Vector((0, -.10, -1))
    n = (n - d * n.dot(d)).normalized()

    def q(t):
        u, v, longe, peso = onde(t)
        return dict(pulso=Vector((u, v, .016 + longe)) - d * .088 - n * .036, dedo=d, palma=n, cot=(-.70, .05, -1.), fecha=.42, peso=peso)
    return q


BATIDA = .6


def no_compasso(t):
    """Passa os dedos pelas cordas: desce em metade da batida e volta por fora."""
    f = (t / BATIDA) % 1
    if f < .45:
        k = suaviza(f / .45)
        return -.022 + .046 * k, .016 - .010 * k, .003 * math.sin(math.pi * k), 1.
    k = suaviza((f - .45) / .55)
    return .024 - .046 * k, .006 + .010 * k, .020 * math.sin(math.pi * k), 1.


def dedos_soltos(f, batidas):
    a = VOLTA * f * batidas
    return .45 + .45 * math.sin(a), .45 + .45 * math.sin(a - 1.7)


CLIPES += [
    dela('tocar', 4.8, [(0, dict(cabeca=(7, 7, 8))), (1.8, dict(cabeca=(9, 9, 12))), (3.3, dict(cabeca=(-2, 6, -2)))], True, e(PE, SOLTA), cancao(2, 1.15), direita=[(0, SOLTA)],
         lira=lira_no_peito((.046, -.152, .466), (-.14, -.92, .36), 16), toca=dict(E=segura, D=dedilhar(no_compasso)), dedilha=lambda f: dedos_soltos(f, 8), legenda='Toca a lira'),
]


def no_canto(t):
    """Três batidas nas cordas e, na nota comprida, a mão solta a lira e se abre para quem ouve."""
    u, v, longe, _ = no_compasso(t)
    f = (t / 4.8) * 2 % 1
    return u, v, longe, 1 - janela(f, .50, .98, .13)


ABERTA = dict(maoE=i(.196, -.118, .520), dedoE=(.62, -.62, .42), palmaE=(-.30, -.35, .88), fechaE=.06, cotE=(1, .45, -.55))
CANTA = e(PE, SOLTA, corpo=(0, .004, 0), quadril=(-2, 0, 0), coluna=(-3, 0, 0), peito=(-5, 0, 0), cabeca=(-6, 3, 2))


def sopro(p, t, f):
    """A cantora enche o peito antes de cada frase e sobe na nota comprida."""
    cancao_(p, t, f)
    g = (f * 2) % 1
    enche, nota = janela(g, .36, .56, .09), janela(g, .48, .98, .13)
    soma(p, 'peito', -3.5 * enche - 2.5 * nota, 0, -4 * nota)
    soma(p, 'corpo', 0, 0, .006 * enche + .004 * nota)
    soma(p, 'cabeca', 3 * enche - 7 * nota, 0, -5 * nota)
    soma(p, 'ombroE', 0, -5 * enche, 0)
    soma(p, 'ombroD', 0, 5 * enche, 0)


cancao_ = cancao(2, 1.25)
CLIPES += [
    dela('cantar', 4.8, [(0, {}), (2.4, dict(cabeca=(-5, 5, 6)))], True, CANTA, sopro, direita=[(0, ABERTA), (2.4, e(ABERTA, maoE=i(.204, -.104, .538), dedoE=(.70, -.52, .46)))],
         lira=lira_no_peito((.050, -.156, .460), (-.06, -.93, .34), 20), toca=dict(E=segura, D=dedilhar(no_canto)), dedilha=lambda f: dedos_soltos(f, 8), legenda='Toca e canta de peito aberto'),
]

# ---------- lembrar: uma luz conhecida, os olhos se fecham, e a lembrança de trezentos anos chega ----------
CORACAO = dict(maoE=i(.050, -.140, .486), dedoE=(-.90, .10, .36), palmaE=(-.12, .97, -.20), fechaE=.14, cotE=(1, .30, -.65))
ALCANCA = dict(maoE=i(.120, -.185, .462), dedoE=(-.04, -.92, .32), palmaE=(-.35, .20, .88), fechaE=.14, cotE=(1, .45, -.5))
CLIPES += [
    dela('lembrar', 5.2, [
        (0, e(SOLTA, cabeca=(0, 2, 0))),
        (.55, e(SOLTA, corpo=(0, -.008, -.002), quadril=(2, 0, 0), coluna=(2, 0, 0), cabeca=(-5, 7, 5))),
        (.92, e(CORACAO, maoE=i(.156, -.136, .410), dedoE=(-.10, -.92, .10), palmaE=(-.86, .10, -.10), corpo=(0, -.006, -.003), cabeca=(1, 7, 3), coluna=(2, 0, 0), peito=(1, 0, 0))),
        (1.36, e(CORACAO, corpo=(0, -.002, -.004), cabeca=(6, 5, 0), coluna=(2, 0, 0), peito=(2, 0, 0))),
        (2.30, e(CORACAO, corpo=(-.005, .002, -.006), cabeca=(13, 4, -3), coluna=(3, 0, 0), peito=(4, 0, 0), pescoco=(2, 0, 0), fechaE=.22)),
        (3.10, e(CORACAO, corpo=(.005, .002, -.004), cabeca=(11, -3, 3), coluna=(3, 0, 0), peito=(3, 0, 0), pescoco=(2, 0, 0), fechaE=.22)),
        (3.95, e(CORACAO, corpo=(0, .004, .004), quadril=(-2, 0, 0), coluna=(-3, 0, 0), peito=(-7, 0, 0), cabeca=(-9, 3, 3), ombroE=(0, -6, 0), ombroD=(0, 6, 0), fechaE=.10)),
        (4.55, e(CORACAO, corpo=(0, -.004, .001), quadril=(0, 0, 0), coluna=(-1, 0, 0), peito=(-4, 0, 0), cabeca=(-7, 5, 3))),
        (5.20, e(CORACAO, corpo=(0, -.003, 0), coluna=(-1, 0, 0), peito=(-3, 0, 0), cabeca=(-6, 5, 2)))], parte=PE, extra=respira(.9, 2),
         direita=[(0, SOLTA), (.55, e(SOLTA, maoE=i(.180, -.040, .376))), (1.30, SOLTA), (3.10, SOLTA), (3.95, e(ALCANCA, maoE=i(.150, -.150, .440), fechaE=.20)), (4.55, ALCANCA), (5.20, e(ALCANCA, maoE=i(.122, -.180, .456)))],
         extra_d=respira(.9, 2), legenda='Fecha os olhos, mão no peito, e a lembrança chega'),
]

# ---------- conversa: curiosa, de cabeça inclinada, desenhando melodia no ar ----------
PALMA = dict(maoE=i(.146, -.150, .452), dedoE=(.10, -.95, .22), palmaE=(-.30, .12, .94), fechaE=.12, cotE=(1, .45, -.55))
ESCUTA = dict(corpo=(0, -.004, -.003), quadril=(1, 0, 0), coluna=(2, 0, 0), cabeca=(-2, 7, 3))
CLIPES += [
    dela('conversa', 4.4, [
        (0, e(SOLTA, cabeca=(-2, 8, 4))),
        (.70, e(SOLTA, cabeca=(2, 3, -4), peito=(2, 0, -4), corpo=(-.006, -.006, -.002))),
        (1.50, e(SOLTA, cabeca=(-5, -5, -6), peito=(-2, 0, -3), corpo=(-.008, 0, 0))),
        (2.30, e(PALMA, cabeca=(-3, 5, 4), peito=(1, 0, 3), corpo=(.004, -.004, -.002))),
        (3.00, e(PALMA, maoE=i(.172, -.136, .470), dedoE=(.38, -.84, .32), cabeca=(3, 8, 5), peito=(2, 0, 4), corpo=(.006, -.006, -.003))),
        (3.70, e(SOLTA, cabeca=(-1, 9, 5), peito=(0, 0, 1)))], True, e(PE, ESCUTA), cancao(1, .7), direita=[
            (0, SOLTA),
            (.55, e(PALMA, maoE=i(.130, -.165, .470), dedoE=(-.20, -.86, .45), palmaE=(-.50, .25, .82))),
            (1.00, e(PALMA, maoE=i(.176, -.140, .520), dedoE=(.30, -.66, .68), palmaE=(-.45, -.30, .80), fechaE=.06)),
            (1.45, e(PALMA, maoE=i(.214, -.096, .500), dedoE=(.72, -.58, .36), palmaE=(-.20, -.35, .90), fechaE=.04)),
            (2.20, e(PALMA, maoE=i(.168, -.140, .446), dedoE=(.30, -.90, .15))),
            (3.00, e(PALMA, maoE=i(.172, -.126, .440), dedoE=(.34, -.90, .10), fechaE=.20)),
            (3.80, SOLTA)],
         toca=dict(E=pousa(peso=lambda t: 1 - janela(t / 4.4, .36, .92, .11))), legenda='Conversa, curiosa, desenhando no ar'),
]


# ---------- rir: leve, a mão na frente da boca sem encostar, e o corpo que balança ----------
def risada(p, t, f):
    s, atraso = abs(sen(f * 2)), abs(sen(f * 2 - .08))
    soma(p, 'peito', 2.4 * s, 0, 0)
    soma(p, 'corpo', 0, 0, -.005 * s)
    soma(p, 'cabeca', -2.6 * atraso, 0, 0)
    soma(p, 'ombroE', 0, -6 * s, 0)
    soma(p, 'ombroD', 0, 6 * s, 0)


BOCA = dict(maoE=i(.082, -.166, .574), dedoE=(-.62, .04, .78), palmaE=(-.30, .94, -.10), fechaE=.34, cotE=(1, .10, -.75))
BARRIGA = dict(maoE=i(.070, -.140, .432), dedoE=(-.95, -.05, .05), palmaE=(-.08, .99, -.05), fechaE=.20, cotE=(1, .45, -.35))
CLIPES += [
    dela('rir', 1.2, [(0, {}), (.6, dict(cabeca=(-8, 7, 4), corpo=(.006, .003, 0)))], True, e(PE, BOCA, coluna=(2, 0, 0), cabeca=(-3, 3, 0)), risada, direita=[(0, BARRIGA)], legenda='Ri, mão na frente da boca'),
]

# ---------- pensar: o dedo perto do queixo e o olhar longe ----------
QUEIXO = dict(maoE=i(.061, -.149, .559), dedoE=(-.50, .06, .86), palmaE=(-.35, .92, .10), fechaE=.62, cotE=(1, .05, -.90))
CLIPES += [
    dela('pensar', 4.0, [(0, {}), (1.7, dict(cabeca=(-9, 7, 8), corpo=(-.006, 0, 0))), (2.9, dict(cabeca=(-5, 9, 2)))], True, e(PE, QUEIXO, cabeca=(-5, 6, 4), peito=(1, 0, 0)), cancao(1, .6), aponta=lambda f: .55,
         direita=[(0, BARRIGA)], legenda='Pensa, sonhando acordada'),
]

# ---------- susto, alegria, aceno e tristeza ----------
SUSTO = dict(maoE=i(.098, -.152, .500), dedoE=(-.15, -.30, .94), palmaE=(-.50, -.85, -.05), fechaE=.10, cotE=(1, .25, -.6))
DE_PE = e(PE, SOLTA)
ALTO = dict(maoE=i(.190, -.060, .640), dedoE=(.28, -.20, .94), palmaE=(-.55, -.82, 0), fechaE=.04, cotE=(1, .2, -.45))
GIRA = dict(maoE=i(.226, -.060, .560), dedoE=(.80, -.30, .50), palmaE=(-.20, -.60, .70), fechaE=.04, cotE=(1, .5, -.4))
CLIPES += [
    dela('susto', .90, [
        (0, DE_PE),
        (.10, e(DE_PE, maoE=i(.160, -.112, .420), dedoE=(.16, -.95, -.10), palmaE=(-.80, -.10, -.50), cotE=(1, .6, -.3), corpo=(0, .010, -.026), coluna=(6, 0, 0), cabeca=(4, 0, 0))),
        (.22, e(SUSTO, corpo=(0, .030, .016), quadril=(-5, 0, 0), coluna=(-6, 0, 0), peito=(-6, 0, 0), cabeca=(-4, 0, 0), ombroE=(0, -12, 0), ombroD=(0, 12, 0), peE=(.066, -.010, .078), pisaE=(20, 8), peD=(-.066, -.016, .072), pisaD=(16, -8))),
        (.34, e(SUSTO, corpo=(0, .028, -.016), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-3, 0, 0), ombroE=(0, -10, 0), ombroD=(0, 10, 0), peE=(.070, .000, .060), peD=(-.070, -.006, .060))),
        (.90, e(SUSTO, maoE=i(.090, -.148, .484), corpo=(0, .024, -.010), peito=(-3, 0, 0), cabeca=(-2, 2, 0), ombroE=(0, -5, 0), ombroD=(0, 5, 0), peE=(.070, .000, .060), peD=(-.070, -.006, .060)))], parte=PE, direita=[
            (0, SOLTA), (.10, e(SOLTA, maoE=i(.158, -.106, .416), dedoE=(.16, -.95, -.10), palmaE=(-.80, -.10, -.50), cotE=(1, .6, -.3))), (.22, e(SUSTO, maoE=i(.120, -.146, .520))), (.34, e(SUSTO, maoE=i(.118, -.146, .514))), (.90, e(SUSTO, maoE=i(.116, -.140, .490)))], legenda='Leva um susto, mãos no peito'),
    dela('comemorar', 1.50, [
        (0, {}),
        (.18, dict(corpo=(0, 0, -.058), quadril=(7, 0, 0), coluna=(8, 0, 0), peito=(4, 0, 0), cabeca=(-8, 0, 0), maoE=i(.196, -.060, .420), fechaE=.4)),
        (.38, e(ALTO, corpo=(0, 0, .062), quadril=(-3, 0, 0), coluna=(-5, 0, 0), peito=(-7, 0, 0), cabeca=(-10, 4, 0), peE=(.068, .010, .150), pisaE=(38, 6), peD=(-.062, -.050, .118), pisaD=(28, -6))),
        (.58, e(ALTO, corpo=(0, 0, -.038), quadril=(4, 0, 0), coluna=(3, 0, 0), peito=(-2, 0, 0), cabeca=(-7, 0, 0))),
        (.82, e(GIRA, corpo=(.008, 0, 0), quadril=(0, 3, 4), coluna=(0, -3, 0), peito=(-5, 0, 4), cabeca=(-7, 7, 4))),
        (1.10, e(GIRA, maoE=i(.222, -.070, .545), corpo=(-.006, 0, -.002), quadril=(0, -3, -4), coluna=(0, 3, 0), peito=(-4, 0, -4), cabeca=(-6, -5, -4))),
        (1.50, {})], parte=e(PE, SOLTA), direita=[
            (0, SOLTA), (.18, e(SOLTA, maoE=i(.194, -.070, .426), fechaE=.4)), (.38, e(ALTO, maoE=i(.196, -.070, .628))), (.58, ALTO), (.82, e(GIRA, maoE=i(.216, -.080, .590))), (1.10, e(GIRA, maoE=i(.224, -.066, .556))), (1.50, SOLTA)], legenda='Comemora, pulinho e braços abertos'),
    dela('acenar', 1.1, [(0, dict(dedoE=(.55, -.18, .82))), (.55, dict(dedoE=(-.18, -.18, .97), maoE=i(.196, -.092, .600), cabeca=(-1, 9, 3)))], True,
         e(PE, maoE=i(.208, -.084, .590), palmaE=(0, -1, -.1), fechaE=.04, cotE=(1, .15, -.75), cabeca=(-3, 5, 2), peito=(0, -2, 0)), cancao(1, .6), direita=[(0, SOLTA)], extra_d=respira(.5, 1), legenda='Acena'),
    dela('triste', 4.4, [(0, {}), (2.2, dict(cabeca=(13, 5, -3), corpo=(0, 0, -.008)))], True,
         e(PE, maoE=i(.046, -.156, .424), dedoE=(-.80, -.20, -.56), palmaE=(-.10, .96, -.25), fechaE=.22, cotE=(1, .40, -.45), corpo=(0, .004, -.006), coluna=(5, 0, 0), peito=(7, 0, 0), pescoco=(3, 0, 0), cabeca=(10, 6, 0), ombroE=(0, 8, -12), ombroD=(0, -8, 12), peE=(.054, -.052, .060), peD=(-.054, -.052, .060), pisaE=(0, 2), pisaD=(0, -2)),
         respira(1, 2), direita=[(0, dict(maoE=i(.050, -.136, .410), dedoE=(-.82, -.10, -.56), palmaE=(-.10, .96, -.25), fechaE=.18, cotE=(1, .40, -.45)))], legenda='Cabisbaixa, mãos juntas'),
]

# ---------- cair de joelhos: senta sobre os calcanhares, a mão direita no colo e a esquerda protegendo a lira deitada na coxa ----------
COLO = dict(maoE=i(.074, -.178, .404), dedoE=(-.45, -.78, -.42), palmaE=(-.12, .47, -.87), fechaE=.16, cotE=(1, .50, -.15))
NA_COXA = dict(maoE=i(.140, -.110, .404), dedoE=(-.10, -.80, -.55), palmaE=(-.25, .47, -.85), fechaE=.16, cotE=(1, .60, 0))
JOELHOS = e(PE, NA_COXA, corpo=(0, .060, -.212), quadril=(8, 0, 0), peE=(.062, .070, .046), peD=(-.062, .070, .046), pisaE=(150, 0), pisaD=(150, 0), joelhoE=(.20, -1, -.3), joelhoD=(-.20, -1, -.3))
CAIDA = dict(JOELHOS, coluna=(10, 3, 0), peito=(8, 3, 0), pescoco=(2, 0, 0), cabeca=(9, 7, 4), ombroE=(0, 5, -6), ombroD=(0, -5, 6))
OFERECE = dict(maoE=i(.076, -.186, .456), dedoE=(-.12, -.95, .05), palmaE=(-.25, .10, 1), fechaE=.08, cotE=(1, .3, -.5))
GUARDA_MAO = {n: GUARDA[n] for n in ('maoE', 'dedoE', 'palmaE', 'cotE', 'fechaE')}
CLIPES += [
    dela('abatida', 1.0, [
        (0, dict(GUARDA, segueD=1.)),
        (.18, dict(GUARDA, segueD=1., corpo=(0, .030, -.055), coluna=(-8, 5, -5), peito=(-9, 5, -8), cabeca=(14, 10, -5), maoE=i(.150, -.120, .520), dedoE=(.3, -.5, .8), palmaE=(-.4, -.9, 0), peE=(.074, -.085, .060), peD=(-.074, .020, .060))),
        (.50, dict(JOELHOS, corpo=(0, .050, -.186), coluna=(4, 2, 0), peito=(2, 2, 0), cabeca=(-3, 5, 0), maoE=i(.180, -.110, .430), dedoE=(.2, -.75, -.5))),
        (.74, dict(CAIDA, coluna=(14, 3, 0), peito=(11, 3, 0), cabeca=(13, 7, 4))),
        (1.0, CAIDA)], parte=PE, direita=[(0, GUARDA_MAO), (.18, dict(maoE=i(.160, -.100, .505), dedoE=(.3, -.5, .7), palmaE=(-.4, -.9, 0))), (.50, dict(maoE=i(.172, -.110, .426), dedoE=(.2, -.75, -.5))), (.74, COLO), (1.0, COLO)],
         toca=dict(E=pousa(peso=lambda t: suaviza((t - .44) / .34)), D=na_coxa(lambda t: suaviza((t - .46) / .30))), legenda='Cai de joelhos'),
    dela('abatida_fica', 2.8, [(0, {}), (1.4, dict(coluna=(8, 3, 0), peito=(5, 3, 0), cabeca=(4, 5, 1)))], True, CAIDA, respira(1.1, 1), direita=[(0, COLO)], toca=dict(E=pousa(), D=na_coxa()), legenda='Abatida, esperando ajuda'),
    dela('levantar', 1.15, [
        (0, CAIDA),
        (.38, dict(JOELHOS, corpo=(0, .026, -.158), coluna=(12, 0, 0), peito=(6, 0, 0), cabeca=(-8, 0, 0), peE=(.068, -.066, .062), pisaE=(4, 6), peD=(-.064, .076, .056), pisaD=(80, 0))),
        (.70, e(PE, NA_COXA, corpo=(0, .004, -.088), quadril=(13, 0, 0), coluna=(12, 0, 0), peito=(4, 0, 0), cabeca=(-16, 0, 0), peE=(.068, -.085, .060), peD=(-.064, .040, .080), pisaD=(32, -6))),
        (1.15, DE_PE)], parte=PE, direita=[(0, COLO), (.34, COLO), (.70, e(COLO, maoE=i(.120, -.130, .404))), (1.15, SOLTA)],
         toca=dict(E=pousa(peso=lambda t: 1 - suaviza((t - .62) / .46)), D=na_coxa(lambda t: 1 - suaviza((t - .30) / .46))), legenda='Levanta'),
    dela('reviver', 1.6, [(0, {}), (.80, dict(peito=(8, 0, 4), cabeca=(4, 6, -2)))], True,
         e(PE, NA_COXA, corpo=(0, .022, -.172), quadril=(8, 0, 0), coluna=(10, 0, 0), peito=(7, 0, 4), cabeca=(2, 5, -2), peE=(.072, -.085, .060), peD=(-.062, .082, .050), pisaD=(92, 0), joelhoD=(-.2, -1, -.4)),
         respira(1, 2), direita=[(0, OFERECE), (.80, e(OFERECE, maoE=i(.072, -.190, .440)))], toca=dict(E=pousa()), legenda='Ajuda alguém a levantar'),
]


# ---------- a mão solta nos movimentos da Mine ----------
def da_mine(nome, direita=SOLTA):
    """Movimento da Mine com a mão E solta por fora da saia. direita: onde a outra fica."""
    c = copy.copy(next(x for x in clipes.CLIPES if x.nome == nome))
    c.chaves = [(t, {**m, **SOLTA} if m['maoE'] == poses.BASE['maoE'] else m) for t, m in c.chaves]
    if direita:
        c.direita = Clipe(nome + '_direita', c.dura, [(0, direita)], c.laco, PE)
    c.dela = True
    return c


def curto(nome, passo=.6, **k):
    """Movimento da Mine com a passada menor, para a saia comprida."""
    c = da_mine(nome, None)
    c.chaves = [(t, {**m, **{p: (m[p][0], -.052 + (m[p][1] + .052) * passo, m[p][2]) for p in ('peE', 'peD')}}) for t, m in c.chaves]
    for n, v in k.items():
        setattr(c, n, v)
    return c


CLIPES += [da_mine(n) for n in ('usar', 'apontar', 'conversa_brava', 'tedio')] + [da_mine(n, None) for n in ('dar_de_ombros', 'pousar', 'guarda', 'dano', 'cair')]
CLIPES += [curto('esquiva'), curto('empurrada', .5), curto('escorregar', .8)]
next(c for c in CLIPES if c.nome == 'apontar').aponta = lambda f: janela(f, .10, .92, .10)
