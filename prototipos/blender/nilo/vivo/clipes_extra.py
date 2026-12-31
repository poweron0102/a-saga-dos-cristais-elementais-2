"""O jeito do Nilo: velho pescador, sossegado, contador de história, que ri com o corpo todo.

`n(x, y, z)` é o lugar do pulso E nas medidas DELE, com o corpo parado; vira a medida da Mine que o ateliê espera.
A mão direita sai do clipe `direita`, escrito como se fosse a esquerda: o jogo de espelho é do marionete.py.
"""
import json
import math
import os
from mathutils import Quaternion, Vector
import numpy as np
import boneco
import clipes
import marionete
import poses
from clipes import cos, janela, marcha, respira, sen, soma, suaviza
from poses import Clipe

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
    J = {k: Vector(v) for k, v in json.load(f)['juntas'].items()}
MINE = boneco.Boneco()
BRACO = (J['cotovelo'] - J['braco']).length + (J['pulso'] - J['cotovelo']).length
BRACO_MINE = (MINE.ini['antebraco_E'] - MINE.ini['braco_E']).length + (MINE.ini['mao_E'] - MINE.ini['antebraco_E']).length
X = Vector((-1, 1, 1))


def n(x, y, z):
    return tuple(MINE.ini['braco_E'] + (Vector((x, y, z)) - J['braco']) * BRACO_MINE / BRACO)


# ---------- a mão por fora da barriga, da cabeça e da aba ----------
# Meia largura, frente e costas por altura, com o boneco parado. Tirado de medidas.py, já com cinto, bigode, cabelo e orelha.
BARRIGA = np.array([(.150, .136, -.073, .070), (.2305, .134, -.077, .072), (.260, .135, -.097, .088), (.300, .135, -.113, .098), (.350, .135, -.116, .099), (.385, .128, -.110, .096), (.410, .121, -.106, .092), (.458, .114, -.097, .085), (.485, .104, -.086, .076), (.505, .080, -.072, .065), (.530, .050, -.058, .050)])
CABECA = np.array([(.500, .030, -.080, -.020), (.520, .095, -.135, .010), (.540, .125, -.160, .050), (.570, .165, -.180, .110), (.600, .195, -.208, .170), (.640, .222, -.212, .200), (.700, .222, -.200, .210), (.860, .218, -.190, .210)])
ABA = Vector((0, .022, .816)), Vector((0, math.sin(math.radians(16.5)), math.cos(math.radians(16.5)))), .335
MAO = .026                         # meia espessura da mão


def _fora(q, tab, folga):
    """Quanto falta para `q` (medida do boneco parado) sair, na horizontal, de um corpo descrito por alturas."""
    if not tab[0, 0] < q.z < tab[-1, 0]:
        return Vector()
    w, f, c = (float(np.interp(q.z, tab[:, 0], tab[:, i])) for i in (1, 2, 3))
    m, h = (f + c) / 2, (c - f) / 2
    r = ((abs(q.x) / (w + folga)) ** 2.2 + (abs(q.y - m) / (h + folga)) ** 2.2) ** (1 / 2.2)
    if not 1e-3 < r < 1:
        return Vector()
    borda = min(1, (q.z - tab[0, 0]) / .02, (tab[-1, 0] - q.z) / .02)
    return Vector((q.x * (1 / r - 1), (q.y - m) * (1 / r - 1), 0)) * borda


def _da_aba(q, folga):
    c, cima, raio = ABA
    h = (q - c).dot(cima)
    if (q - c - cima * h).length > raio or not -folga < h < .05:
        return Vector()
    return cima * (-folga - h)


def _mao(antes=marionete.Transfere.mao):
    def mao(self, s, m, P):
        b = self.b
        if getattr(self, 'dele', False):                   # nos clipes dele a mão nunca é medida pelo chão da Mine
            m = dict(m, chao=Vector((0, 0, 1)))
        if m['chao'].z > .20:
            L = BRACO * self.cfg.get('alcance', 1.)
            om, fecha = b.ponto('braco_' + s), max(0., min(1., m['fecha']))
            alvo = om + P @ m['rel'] * L
            d, p = P @ m['dedo'], P @ m['palma']
            meio = [(o, b.G[o], b.G[o].inverted(), t) for o, t in (('quadril', BARRIGA[:6]), ('peito', BARRIGA[5:]), ('cabeca', CABECA))]
            for _ in range(8):
                if (alvo - om).length > L * .99:           # braço curto: o que falta para a frente vai para o lado
                    alvo = om + (alvo - om).normalized() * L * .99
                for k in (0., .038, .070, .100):
                    x = alvo + d * k * (1 - .45 * fecha) + p * (.030 * fecha * k / .1)
                    for o, G, Gi, tab in meio:
                        x2 = G.to_3x3() @ _fora(Gi @ x, tab, MAO if k else MAO + .006)
                        alvo, x = alvo + x2, x + x2
                    G, Gi = meio[2][1:3]
                    x2 = G.to_3x3() @ _da_aba(Gi @ x, .042)
                    alvo, x = alvo + x2, x + x2
                    for l in 'ED':
                        x2 = poses.da_capsula(x, b.ponto('coxa_' + l), b.ponto('canela_' + l), .074 + MAO)
                        alvo, x = alvo + x2, x + x2
            m = dict(m, rel=P.inverted() @ (alvo - om) / L)
        w = getattr(self.b, 'na_aba', 0.) if s == 'E' else 0.
        if w:
            m = _pega_a_aba(b, m, P, w, BRACO * self.cfg.get('alcance', 1.))
        antes(self, s, m, P)
    return mao


PALMA_ABA = (-.30, -.95, 0)              # vista do peito: para a frente. Virada para a cabeça, o antebraço daria meia volta


def _pega_a_aba(b, m, P, w, L):
    """Dois dedos na beira da aba, atrás e do lado: é o lugar mais baixo dela e o único que o braço curto alcança."""
    c, cima, _ = ABA
    a, frente = math.radians(118), Vector((0, -cima.z, cima.y))
    G = b.G['cabeca'] @ boneco.Matrix.Translation(c) @ boneco.giro(*b.aba).to_matrix().to_4x4() @ boneco.Matrix.Translation(-c)
    beira = G @ (c + frente * .318 * math.cos(a) + Vector((.318 * math.sin(a), 0, 0)) - cima * .036)
    om = b.ponto('braco_E')
    d = (beira - om).normalized()
    p = P @ Vector(PALMA_ABA)
    p = (p - d * p.dot(d)).normalized()
    volta, Q = P.inverted(), lambda d, p: poses.base3(d, p).to_quaternion()
    q = Q(m['dedo'], m['palma']).slerp(Q(volta @ d, volta @ p), w).to_matrix()
    return dict(m, rel=m['rel'].lerp(volta @ (beira - d * .102 - om) / L, w), dedo=q.col[0].copy(), palma=q.col[1].copy(), dobra=m['dobra'].lerp(Vector((.6, .8, -.2)).normalized(), w))


# ---------- o que cada clipe pode pedir a mais: chapéu, linha esticada e a mão livre da saia da Mine ----------
AGUA = Vector((.02, -1.02, .090))              # onde a linha entra na água, quando está esticada


def _pose(antes=marionete.Transfere.pose, roupa=poses.fora_da_roupa):
    def pose(self, clipe, t, modo):
        f = t / clipe.dura
        self.b.aba = clipe.aba(f) if hasattr(clipe, 'aba') else (0, 0, 0)
        self.b.aponta = clipe.aponta(f) if hasattr(clipe, 'aponta') else 0.
        self.b.na_aba = clipe.na_aba(f) if hasattr(clipe, 'na_aba') else 0.
        self.b.tensa = clipe.tensa(f) if hasattr(clipe, 'tensa') else 0.
        self.b.voo = clipe.voo(t) if hasattr(clipe, 'voo') else None
        self.dele = getattr(clipe, 'dele', False)
        poses.fora_da_roupa = (lambda *a: Vector()) if getattr(clipe, 'dele', False) else roupa
        return antes(self, clipe, t, modo)
    return pose


def _passo(antes=marionete.Molas.passo):
    def passo(self, *a, **k):
        antes(self, *a, **k)
        b = self.b
        b.rot['chapeu1'] = b.rot['chapeu1'] @ boneco.giro(*getattr(b, 'aba', (0, 0, 0)))
        for i, d in (('indicador1', 'dedos_E'), ('indicador2', 'dedos2_E')):
            b.rot[i] = b.rot[d].slerp(Quaternion(), getattr(b, 'aponta', 0.))
        b.calcular(['chapeu1', 'indicador1', 'indicador2'])
        if getattr(b, 'voo', None):                    # a linha lançada: a boia passa por cima da ponta, estica à frente e cai
            cab, (w, d) = b.G[b.pai['linha1']] @ b.ini['linha1'], b.voo
            d = (self.p['linha1'][0] - cab).normalized().lerp(d, w).normalized()
            self.p['linha1'] = [cab + d * .47, self.p['linha1'][1] * (1 - w)]
            b.mirar('linha1', cab + d * .47)
        w = getattr(b, 'tensa', 0.)
        if w > 1e-3:
            linha = (self.p['linha1'][0] - b.G[b.pai['linha1']] @ b.ini['linha1']).normalized()
            for o in ('ponta1', 'ponta2', 'ponta3'):   # a vareta verga para onde o peixe puxa
                cab, fim = b.ponto(o), b.ponta(o)
                v = (fim - cab).normalized()
                puxa = (AGUA - cab).normalized()
                lado = v.cross(puxa)
                b.mirar(o, cab + Quaternion(lado.normalized(), min(v.angle(puxa), math.radians(9 * w))) @ (fim - cab))
            cab = b.G[b.pai['linha1']] @ b.ini['linha1']
            b.mirar('linha1', cab + linha.slerp((AGUA - cab).normalized(), min(1., w)) * .47)
    return passo


if not getattr(marionete, '_nilo', False):
    marionete._nilo = True
    marionete.Transfere.pose, marionete.Transfere.mao, marionete.Molas.passo = _pose(), _mao(), _passo()


def e(*ds, **k):
    r = {}
    for d in ds:
        r.update(d)
    return {**r, **k}


def dele(nome, dura, corpo, esquerda, direita, laco=False, parte=None, extra=None, extra_d=None, **k):
    """Um movimento próprio. `corpo`, `esquerda` e `direita` são chaves com tempos independentes."""
    mais = {c: k.pop(c) for c in ('aba', 'na_aba', 'aponta', 'tensa', 'voo') if c in k}
    tronco = Clipe('tronco', dura, corpo, laco, parte)
    campos = ('corpo', 'quadril', 'coluna', 'peito', 'pescoco', 'cabeca', 'ombroE', 'ombroD', 'peE', 'peD', 'pisaE', 'pisaD', 'joelhoE', 'joelhoD')

    def junta(seu):
        def f(p, t, x):
            q = tronco.pose(t)
            for c in campos:
                p[c] = q[c].copy()
            if extra:
                extra(p, t, x)
            if seu:
                seu(p, t, x)
        return f
    c = Clipe(nome, dura, esquerda, laco, parte, junta(None), **k)
    c.direita = Clipe(nome + '_direita', dura, direita, laco, parte, junta(extra_d))
    c.dele = c.direita.dele = True
    for a, v in mais.items():
        setattr(c, a, v)
    return c


# ---------- as poses de mão que voltam sempre ----------
PES = dict(peE=(.080, -.056, .060), peD=(-.078, -.044, .060), pisaE=(0, 17), pisaD=(0, -13))
BARRIGUDO = dict(PES, corpo=(0, .014, -.006), quadril=(-4, 0, 0), coluna=(-3, 0, 0), peito=(-1, 0, 0), cabeca=(6, 0, 0))        # o peso atrás, a barriga na frente
SOLTA = dict(maoE=n(.183, -.012, .316), dedoE=(.12, -.22, -1), palmaE=(-1, .12, -.12), cotE=(.8, 1, -.1), fechaE=.34)
ALCA = dict(maoE=n(.140, -.126, .420), dedoE=(-.95, -.12, .28), palmaE=(-.10, 1, .02), cotE=(1, .40, -.45), fechaE=.60)


marionete.PARADO = Clipe('solta', 6., [(0, e(SOLTA, maoE=n(.200, -.020, .330)))], True)          # a mão livre dos gestos da Mine: mais aberta, por fora do quadril dele


# ---------- parada: respira devagar e olha o tempo ----------
def balanca(forca=1., fase=0.):
    """A mão solta acompanha a respiração com atraso."""
    def f(p, t, x):
        p['maoE'] = p['maoE'] + Vector((0, .010 * forca * sen(x + fase), .003 * forca * sen(2 * x + fase)))
    return f


CLIPES = [
    dele('parada', 6.0, [
        (0, {}), (1.7, dict(corpo=(-.010, .015, -.007), quadril=(-4, -2, -1), coluna=(-3, 2.4, 0), cabeca=(5, -2, -7))), (2.7, dict(corpo=(-.011, .015, -.007), quadril=(-4, -2.2, -1), coluna=(-3, 2.6, 0), cabeca=(0, -3, -9))),
        (4.3, dict(corpo=(.008, .013, -.006), quadril=(-4, 1.6, 1), coluna=(-3, -2, 0), cabeca=(7, 2, 5)))],
        [(0, ALCA), (3.0, e(ALCA, maoE=n(.140, -.128, .427)))], [(0, SOLTA)], True, BARRIGUDO, respira(1.5, 2), balanca(), legenda='Parado, mão na alça, respira devagar')]


# ---------- andar e correr: passo curto, arrastado, o peso de um lado para o outro ----------
def anda(chao, amplo, alto, balanco, inclina, ginga, arrasta, mao, corre=False, rumo=0., vira=0.):
    base = marcha(chao, amplo, alto, balanco, inclina, rumo=rumo, corre=corre, quadril_vira=vira)

    def extra(p, t, f):
        base(p, t, f)
        s = sen(f - chao / 2 + .25)
        p['corpo'] = p['corpo'] + Vector((-.020 * s * ginga, 0, 0))
        soma(p, 'quadril', 0, -5.5 * s * ginga, 0)
        soma(p, 'coluna', 0, 3.2 * s * ginga, 0)
        soma(p, 'cabeca', 0, 3.4 * sen(f - chao / 2 + .19) * ginga, 0)
        for l, k in (('E', 1), ('D', -1)):          # a sola mal sai do chão
            p['pisa' + l] = Vector((p['pisa' + l].x * arrasta, 13 * k))
            q = p['pe' + l]
            q.z = .060 + (q.z - .060) * arrasta
            q.x += .012 * k
        mao(p, cos(f), f)
    return extra


def caidas(p, g, f):
    p['maoE'] = Vector(n(.186, -.022 + .052 * g, .322 + .012 * abs(g)))
    p['dedoE'], p['palmaE'], p['cotE'], p['fechaE'] = Vector((.14, -.30 + .30 * g, -1)), Vector((-1, .15, -.15)), Vector((.8, 1, -.1)), .40


def dobradas(p, g, f):
    p['maoE'] = Vector(n(.186, -.066 + .040 * g, .382 + .010 * abs(g)))
    p['dedoE'], p['palmaE'], p['cotE'], p['fechaE'] = Vector((-.10, -.95, -.10 + .20 * g)), Vector((-1, .08, -.10)), Vector((1, .8, -.3)), .80


vel = lambda amplo, chao, dura: 2 * amplo / (chao * dura)


def marchando(nome, dura, chao, amplo, legenda, vento=(0, 0, 0), **k):
    c = Clipe(nome, dura, laco=True, parte={}, extra=anda(chao, amplo, **k), vento=vento, velocidade=vel(amplo, chao, dura), legenda=legenda)
    c.dele = True
    return c


CORRE = dict(alto=.060, balanco=.012, ginga=.75, arrasta=.80, mao=dobradas, corre=True)
CLIPES += [
    marchando('andar', 1.06, .66, .118, 'Anda arrastado, balançando', alto=.026, balanco=.007, inclina=1, ginga=1.15, arrasta=.55, mao=caidas),
    marchando('correr', .50, .46, .150, 'Corre pesado, passo curto', (0, .6, .03), inclina=9, **CORRE),
    marchando('correr_tras', .54, .48, .105, 'Recua, olhando à frente', (0, -.35, 0), inclina=5, rumo=180, **CORRE),
    marchando('correr_E', .52, .46, .120, 'Corre para a esquerda dele', (-.4, 0, 0), inclina=7, rumo=90, vira=42, **CORRE),
    marchando('correr_D', .52, .46, .120, 'Corre para a direita dele', (.4, 0, 0), inclina=7, rumo=-90, vira=-42, **CORRE),
]

# ---------- conversa: o peixe era deste tamanho ----------
MEDE = dict(dedoE=(-.05, -.96, .26), palmaE=(-1, 0, .02), cotE=(1, .6, -.5), fechaE=.10)
PEQUENO = e(MEDE, maoE=n(.076, -.150, .418))
MEDIO = e(MEDE, maoE=n(.168, -.128, .428), dedoE=(.08, -.95, .28))
GRANDE = e(MEDE, maoE=n(.244, -.062, .446), dedoE=(.30, -.90, .30), palmaE=(-.94, -.25, .10))
CLIPES += [
    dele('conversa', 5.6, [
        (0, dict(cabeca=(7, 0, 0))), (.55, dict(peito=(2, 0, 0), cabeca=(9, 3, 2))), (1.25, dict(corpo=(0, .010, -.008), cabeca=(4, -3, -3))),
        (2.10, dict(corpo=(0, .022, -.004), quadril=(-6, 0, 0), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(3, 4, 4))), (2.50, dict(corpo=(0, .020, -.012), quadril=(-5, 0, 0), peito=(-2, 0, 0), cabeca=(10, 4, 4))), (2.85, dict(corpo=(0, .022, -.005), quadril=(-6, 0, 0), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(4, 4, 4))),
        (3.7, dict(peito=(0, 0, -5), cabeca=(4, -5, 6))), (4.5, dict(peito=(0, 0, -4), cabeca=(9, -3, 3)))],
        [(0, PEQUENO), (.55, e(PEQUENO, maoE=n(.070, -.152, .428))), (.85, PEQUENO), (1.25, MEDIO), (1.60, e(MEDIO, maoE=n(.162, -.130, .420))), (2.10, GRANDE), (2.50, e(GRANDE, maoE=n(.240, -.066, .428))), (2.85, e(GRANDE, maoE=n(.247, -.058, .450))), (3.7, ALCA), (4.7, ALCA)],
        [(0, e(PEQUENO, maoE=n(.076, -.150, .410))), (.60, e(PEQUENO, maoE=n(.072, -.152, .418))), (.90, e(PEQUENO, maoE=n(.076, -.150, .410))), (1.32, e(MEDIO, maoE=n(.172, -.124, .420))), (1.66, e(MEDIO, maoE=n(.166, -.126, .412))), (2.16, e(GRANDE, maoE=n(.246, -.056, .438))), (2.56, e(GRANDE, maoE=n(.242, -.062, .420))), (2.91, e(GRANDE, maoE=n(.248, -.054, .442))),
         (3.7, dict(maoE=n(.190, -.118, .430), dedoE=(.45, -.80, .30), palmaE=(-.20, .05, 1), cotE=(1, .6, -.5), fechaE=.14)), (4.6, dict(maoE=n(.178, -.126, .414), dedoE=(.30, -.92, .10), palmaE=(-.30, 0, 1), cotE=(1, .6, -.5), fechaE=.22))],
        True, BARRIGUDO, respira(.8, 2), legenda='Conversa, medindo o tamanho do peixe'),
]


# ---------- rir: segura a barriga e sacode inteiro ----------
def gargalha(p, t, f):
    forca = .55 + .45 * suaviza(janela(f, -.2, .55, .2) + janela(f, .72, 1.3, .2))
    h = abs(sen(f * 5)) ** 1.3 * forca                      # dez "ha" por volta
    a = abs(sen(f * 5 - .06)) ** 1.3 * forca
    soma(p, 'corpo', 0, 0, .014 * h - .008)
    soma(p, 'coluna', 2.2 * h, 0, 0)
    soma(p, 'peito', 3.6 * h, 0, 0)
    soma(p, 'cabeca', -4.2 * a, 1.4 * sen(f * 5), 0)
    soma(p, 'ombroE', 0, -9 * a, 0)
    soma(p, 'ombroD', 0, 9 * a, 0)


SEGURA = dict(maoE=n(.158, -.108, .352), dedoE=(-.86, -.46, -.12), palmaE=(-.45, .88, .05), cotE=(1, .5, -.1), fechaE=.16)
CLIPES += [
    dele('rir', 2.6, [
        (0, dict(quadril=(-8, 0, 0), coluna=(-6, 0, 0), peito=(-6, 0, 0), cabeca=(-7, 4, 3))), (.75, dict(corpo=(0, .020, -.010), quadril=(-9, 0, 0), coluna=(-7, 0, 0), peito=(-7, 0, 0), cabeca=(-9, -4, -3))),
        (1.55, dict(corpo=(0, .012, -.034), quadril=(6, 0, 0), coluna=(8, 0, 0), peito=(6, 0, 0), cabeca=(5, -3, 0))), (2.0, dict(corpo=(0, .012, -.030), quadril=(5, 0, 0), coluna=(7, 0, 0), peito=(5, 0, 0), cabeca=(3, 4, 0)))],
        [(0, SEGURA), (1.5, e(SEGURA, maoE=n(.152, -.114, .344)))], [(0, e(SEGURA, maoE=n(.156, -.112, .366), dedoE=(-.86, -.46, .06))), (1.5, e(SEGURA, maoE=n(.152, -.116, .356)))],
        True, dict(BARRIGUDO, corpo=(0, .018, -.010)), gargalha, legenda='Gargalhada, segurando a barriga'),
]

# ---------- pesca ----------
VARA = dict(PES, corpo=(0, .010, -.012), quadril=(-2, 0, -6), coluna=(-1, 0, -2), peito=(0, 0, -3), cabeca=(12, 0, 8), peE=(.080, -.090, .060), peD=(-.084, -.010, .060), pisaE=(0, 12), pisaD=(0, -22))
MAO_VARA = dict(maoE=n(.196, -.072, .352), cotE=(.7, 1, -.2), fechaE=.86)
CABO = (-.10, -.93, .325)


def vara(chaves, laco=None, mexe=None):
    """Para onde a vara aponta e para onde os dedos olham, no mundo e em espelho: assim o tronco pode dobrar sem levar a ponta ao chão.
    chaves: [(tempo, cabo, dedo)]"""
    ts = [c[0] for c in chaves]

    def f(p, t, x):
        h, d = (Vector([poses.pchip(ts, [c[k][i] for c in chaves], t, laco) for i in range(3)]) for k in (1, 2))
        if mexe:
            h = h + Vector(mexe(x, t))
        R = (boneco.giro(*p['quadril']) @ boneco.giro(*p['coluna']) @ boneco.giro(*p['peito'])).inverted()
        h, d = (((R @ (v * X)) * X).normalized() for v in (h, d))
        d = (d - h * d.dot(h)).normalized()
        p['dedoE'], p['palmaE'] = d, d.cross(h)
    return f


def boiando(x, t):
    """A ponta da vara desenha uma volta lenta; no meio o peixe cutuca duas vezes."""
    cutuca = sum(math.exp(-((t - c) / .08) ** 2) for c in (3.55, 3.90))
    return .014 * sen(x * 2), 0, .012 * sen(x * 2 + .2) - .030 * cutuca


BAIXO = (0, -.2, -1)
VOO_T = (.76, .86, .94, 1.06, 1.26, 1.50)
VOO = ((0, .70, .70), (0, .10, 1), (0, -.75, .65), (0, -1, .05), (0, -.75, -.65), (0, -.12, -1))
CLIPES += [
    dele('pescar', 6.4, [(0, {}), (1.6, dict(corpo=(.006, .012, -.012), coluna=(-1, 2, -2), cabeca=(10, 2, 4))), (3.2, dict(cabeca=(12, 0, 8))), (3.75, dict(corpo=(0, -.004, -.018), quadril=(2, 0, -6), coluna=(4, 0, -2), peito=(4, 0, -3), cabeca=(8, 3, 9))), (4.5, dict(corpo=(0, -.002, -.016), quadril=(1, 0, -6), coluna=(3, 0, -2), peito=(3, 0, -3), cabeca=(9, 4, 9))), (5.4, dict(cabeca=(9, -3, 3)))],
         [(0, ALCA)], [(0, MAO_VARA)], True, VARA, respira(1.1, 2), vara([(0, CABO, BAIXO)], True, boiando), legenda='Pescando, sem pressa nenhuma'),
    dele('lancar', 2.0, [
        (0, {}), (.46, dict(corpo=(-.010, .020, -.016), quadril=(-4, 0, -14), coluna=(-5, 0, -8), peito=(-5, 0, -14), pescoco=(0, 4, 0), cabeca=(4, 14, 26))), (.66, dict(corpo=(-.012, .024, -.018), quadril=(-5, 0, -16), coluna=(-6, 0, -10), peito=(-7, 0, -16), pescoco=(0, 5, 0), cabeca=(2, 14, 28))),
        (.78, dict(corpo=(-.004, .000, -.022), quadril=(0, 0, -7), coluna=(0, 0, -3), peito=(0, 0, -4), pescoco=(0, 5, 0), cabeca=(0, 15, 8))),
        (.88, dict(corpo=(.004, -.026, -.026), quadril=(6, 0, 2), coluna=(7, 0, 4), peito=(8, 0, 8), cabeca=(-6, 4, -8))), (1.14, dict(corpo=(.002, -.018, -.022), quadril=(4, 0, 0), coluna=(5, 0, 2), peito=(5, 0, 4), cabeca=(-8, 0, -2))), (1.5, dict(corpo=(.002, -.006, -.016), quadril=(1, 0, -3), coluna=(2, 0, 0), peito=(2, 0, 0), cabeca=(6, 0, 3))), (2.0, {})],
        [(0, ALCA), (.46, dict(maoE=n(.200, -.090, .430), dedoE=(.20, -.80, .20), palmaE=(-.6, .1, -.8), cotE=(1, .6, -.4), fechaE=.25)), (.88, dict(maoE=n(.222, .040, .360), dedoE=(.35, .20, -.90), palmaE=(-.9, .1, -.4), cotE=(.8, 1, 0), fechaE=.20)), (1.14, dict(maoE=n(.226, .010, .366), dedoE=(.35, .05, -.90), palmaE=(-.9, .1, -.4), cotE=(.8, 1, 0), fechaE=.20)),
         (1.55, dict(maoE=n(.212, -.090, .400), dedoE=(-.10, -.80, .10), palmaE=(-.8, .4, 0), cotE=(1, .8, -.2), fechaE=.30)), (2.0, ALCA)],
        [(0, MAO_VARA), (.22, e(MAO_VARA, maoE=n(.238, -.060, .440))), (.46, e(MAO_VARA, maoE=n(.236, -.045, .530), cotE=(1, .4, -.4))), (.66, e(MAO_VARA, maoE=n(.237, -.030, .545), cotE=(1, .4, -.4))), (.78, e(MAO_VARA, maoE=n(.237, -.050, .530), cotE=(1, .4, -.4))), (.88, e(MAO_VARA, maoE=n(.212, -.100, .430), cotE=(1, .6, -.4))), (1.14, e(MAO_VARA, maoE=n(.202, -.098, .390), cotE=(1, .7, -.3))), (2.0, MAO_VARA)],
        False, VARA, None, vara([(0, CABO, BAIXO), (.22, (.08, -.70, .70), (0, -.7, -.7)), (.46, (.15, .22, .95), (.3, -.90, 0)), (.66, (.10, .52, .84), (.3, -.78, .4)), (.78, (.12, -.35, .92), (.1, -.90, -.4)), (.88, (-.04, -.88, .46), (0, -.4, -.9)), (1.14, (-.08, -.93, .36), BAIXO), (2.0, CABO, BAIXO)]),
        voo=lambda t: (suaviza((t - .76) / .08) * suaviza((1.62 - t) / .30), Vector([poses.pchip(VOO_T, [v[i] for v in VOO], t) for i in range(3)]).normalized()) if .76 < t < 1.62 else None, impacto=.88, legenda='Lança a linha'),
    dele('fisgar', 3.0, [
        (0, {}), (.18, dict(corpo=(0, -.010, -.024), quadril=(4, 0, -6), coluna=(5, 0, -2), peito=(4, 0, -3), cabeca=(6, 0, 8))),
        (.38, dict(corpo=(0, .050, -.036), quadril=(-10, 0, -8), coluna=(-9, 0, -4), peito=(-8, 0, -4), cabeca=(20, 0, 10))), (.78, dict(corpo=(.004, .030, -.044), quadril=(-4, 0, -6), coluna=(-3, 0, -3), peito=(-2, 0, -4), cabeca=(15, 0, 9))),
        (1.10, dict(corpo=(-.004, .054, -.042), quadril=(-11, 0, -9), coluna=(-10, 0, -4), peito=(-8, 0, -4), cabeca=(22, 0, 11))), (1.46, dict(corpo=(.004, .034, -.050), quadril=(-4, 0, -6), coluna=(-3, 0, -3), peito=(-2, 0, -4), cabeca=(14, 0, 9))),
        (1.74, dict(corpo=(0, .060, -.020), quadril=(-12, 0, -10), coluna=(-10, 0, -4), peito=(-9, 0, -5), cabeca=(10, 0, 12))), (2.20, dict(corpo=(0, .036, -.014), quadril=(-7, 0, -8), coluna=(-5, 0, -3), peito=(-4, 0, -4), cabeca=(4, 0, 10))), (3.0, {})],
        [(0, ALCA), (.38, dict(maoE=n(.232, -.040, .420), dedoE=(.55, -.70, .20), palmaE=(-.5, -.1, -.85), cotE=(1, .7, -.3), fechaE=.10)), (1.10, dict(maoE=n(.238, -.030, .436), dedoE=(.60, -.65, .30), palmaE=(-.5, -.1, -.85), cotE=(1, .7, -.3), fechaE=.10)), (1.74, dict(maoE=n(.236, -.040, .470), dedoE=(.60, -.60, .45), palmaE=(-.4, -.3, -.85), cotE=(1, .6, -.4), fechaE=.10)),
         (2.40, dict(maoE=n(.212, -.090, .420), dedoE=(-.10, -.80, .30), palmaE=(-.8, .4, 0), cotE=(1, .8, -.2), fechaE=.30)), (3.0, ALCA)],
        [(0, MAO_VARA), (.18, e(MAO_VARA, maoE=n(.196, -.088, .354))), (.38, e(MAO_VARA, maoE=n(.200, -.078, .412))), (.78, e(MAO_VARA, maoE=n(.198, -.088, .392))), (1.10, e(MAO_VARA, maoE=n(.202, -.070, .420))), (1.46, e(MAO_VARA, maoE=n(.198, -.086, .394))), (1.74, e(MAO_VARA, maoE=n(.222, -.070, .470))), (2.20, e(MAO_VARA, maoE=n(.230, -.060, .425))), (3.0, MAO_VARA)],
        False, VARA, None, vara([(0, CABO, BAIXO), (.18, (-.10, -.94, .29), BAIXO), (.38, (-.02, -.78, .62), (0, -.6, -.8)), (.78, (-.06, -.86, .48), (0, -.5, -.9)), (1.10, (0, -.74, .67), (0, -.65, -.75)), (1.46, (-.05, -.85, .50), (0, -.5, -.9)), (1.74, (.16, -.42, .89), (0, -.9, -.4)), (2.20, (.10, -.66, .74), (0, -.75, -.65)), (3.0, CABO, BAIXO)]),
        tensa=lambda f: suaviza((f - .04) / .05) * suaviza((.60 - f) / .06), impacto=.38, legenda='Fisga e puxa'),
]

# ---------- ajeitar o chapéu: dois dedos na aba, um aceno de cabeça ----------
P1 = (-.90, -.40, .10)
_vai = lambda t: suaviza((t - .30) / .26) * suaviza((1.62 - t) / .26)
CUMPRIMENTA = dict(quadril=(-4, -2, 6), coluna=(-3, -4, 6), peito=(-1, -5, 6), pescoco=(0, 10, 0), cabeca=(-6, 20, -26), ombroE=(0, -32, 0))
CLIPES += [
    dele('ajeitar_chapeu', 2.6, [
        (0, {}), (.26, dict(cabeca=(5, 6, -6), coluna=(-3, -1, 2), ombroE=(0, -14, 0))), (.58, CUMPRIMENTA), (.82, e(CUMPRIMENTA, cabeca=(2, 21, -26))), (1.04, e(CUMPRIMENTA, cabeca=(4, 21, -25))), (1.34, e(CUMPRIMENTA, cabeca=(-8, 19, -25))), (1.75, dict(cabeca=(2, 6, -6), ombroE=(0, -8, 0))), (2.6, {})],
        [(0, ALCA), (.26, dict(maoE=n(.205, -.085, .470), dedoE=(.10, -.45, .88), palmaE=P1, cotE=(1, .6, -.3), fechaE=.35)), (.50, dict(maoE=n(.235, -.020, .540), dedoE=(.55, .05, .85), palmaE=PALMA_ABA, cotE=(1, .8, -.2), fechaE=.74)), (1.50, dict(maoE=n(.232, -.045, .500), dedoE=(.60, -.15, .70), palmaE=PALMA_ABA, cotE=(1, .8, -.2), fechaE=.62)),
         (1.90, dict(maoE=n(.205, -.085, .450), dedoE=(-.10, -.45, .88), palmaE=P1, cotE=(1, .6, -.3), fechaE=.35)), (2.6, ALCA)], [(0, SOLTA), (.6, e(SOLTA, maoE=n(.200, -.030, .330))), (1.4, e(SOLTA, maoE=n(.200, -.030, .330))), (2.6, SOLTA)],
        False, BARRIGUDO, respira(.8, 1), balanca(), aba=lambda f: (-2.5 * janela(f, .40, .53, .06), 7 * janela(f, .16, .56, .07) - 2 * janela(f, .55, .66, .05), 0), na_aba=lambda f: _vai(f * 2.6), aponta=lambda f: .92 * janela(f, .08, .70, .10), legenda='Dois dedos na aba do chapéu'),
]

# ---------- em combate: punhos de briga de porto, sem pressa ----------
PUNHOS = dict(corpo=(0, .012, -.030), quadril=(-2, 0, -14), coluna=(1, 0, 4), peito=(0, 0, 6), cabeca=(4, 0, 5), peE=(.090, -.110, .060), peD=(-.092, .030, .060), pisaE=(0, 10), pisaD=(0, -32), joelhoE=(.25, -1, 0), joelhoD=(-.5, -1, 0))
MURRO = dict(maoE=n(.150, -.126, .470), dedoE=(-.18, -.30, .93), palmaE=(-.75, .66, .05), cotE=(1, .3, -.8), fechaE=1.)


def roda(fase):
    def f(p, t, x):
        p['maoE'] = p['maoE'] + Vector((0, .016 * cos(x + fase), .020 * sen(x + fase)))
    return f


guarda = dele('guarda', 1.8, [(0, {}), (.9, dict(corpo=(.004, .008, -.038)))], [(0, MURRO)], [(0, e(MURRO, maoE=n(.146, -.110, .452)))], True, PUNHOS, respira(.9, 1), legenda='Guarda, punhos em roda')
_a, _b = guarda.extra, guarda.direita.extra
guarda.extra = lambda p, t, f: (_a(p, t, f), roda(0)(p, t, f))
guarda.direita.extra = lambda p, t, f: (_b(p, t, f), roda(.5)(p, t, f))
CLIPES.append(guarda)

# ---------- cansaço: de joelhos, mãos nas coxas, a cabeça baixa mas o rosto à vista ----------
JOELHOS = dict(corpo=(0, .020, -.212), quadril=(6, 0, 0), peE=(.082, .170, .060), peD=(-.082, .165, .060), pisaE=(74, 4), pisaD=(74, -4), joelhoE=(.3, -1, -.3), joelhoD=(-.3, -1, -.3))
NAS_COXAS = dict(maoE=n(.184, -.078, .336), dedoE=(-.08, -.58, -.76), palmaE=(-.15, .60, -.80), cotE=(1, .6, .1), fechaE=.18)
PASMO = dict(maoE=n(.222, -.060, .470), dedoE=(.45, -.45, .70), palmaE=(-.30, -.85, 0), cotE=(1, .5, -.4), fechaE=.10)
ABATIDO = dict(JOELHOS, coluna=(11, 2, 0), peito=(8, 3, 0), cabeca=(3, 5, 4))


def ofega(p, t, f):
    a = sen(f * 3 - .25)                            # três fôlegos curtos por volta
    soma(p, 'coluna', -1.2 * a, 0, 0)
    soma(p, 'peito', -2.2 * a, 0, 0)
    soma(p, 'cabeca', 1.4 * sen(f * 3 - .33), 0, 0)
    soma(p, 'ombroE', 0, -4 * a, 0)
    soma(p, 'ombroD', 0, 4 * a, 0)


DE_PE = dict(PES, corpo=(0, .010, -.012), cabeca=(4, 0, 0))
CLIPES += [
    dele('abatida', 1.0, [
        (0, PUNHOS), (.18, dict(corpo=(0, .030, -.050), quadril=(-6, 0, -8), coluna=(-8, 4, -4), peito=(-8, 4, -6), cabeca=(14, 8, -4), peE=(.086, -.080, .060), peD=(-.086, .040, .060))),
        (.52, dict(JOELHOS, corpo=(0, .020, -.214), coluna=(2, 1, 0), peito=(2, 1, 0), cabeca=(-2, 4, 0))), (.74, dict(ABATIDO, corpo=(0, .020, -.218), coluna=(15, 2, 0), peito=(11, 3, 0), cabeca=(10, 5, 4))), (1.0, ABATIDO)],
        [(0, MURRO), (.18, PASMO), (.52, e(NAS_COXAS, maoE=n(.196, -.060, .350))), (.74, NAS_COXAS), (1.0, NAS_COXAS)], [(0, e(MURRO, maoE=n(.146, -.110, .452))), (.20, e(PASMO, maoE=n(.226, -.040, .455))), (.56, e(NAS_COXAS, maoE=n(.196, -.060, .345))), (.78, NAS_COXAS), (1.0, NAS_COXAS)],
        parte={}, legenda='Cai de joelhos'),
    dele('abatida_fica', 3.0, [(0, {}), (1.5, dict(coluna=(9, 2, 0), peito=(6, 3, 0), cabeca=(-2, 4, 1)))], [(0, NAS_COXAS)], [(0, NAS_COXAS)], True, ABATIDO, ofega, legenda='Abatido, recuperando o fôlego'),
    dele('levantar', 1.5, [
        (0, ABATIDO), (.30, dict(JOELHOS, corpo=(0, .000, -.208), quadril=(12, 0, 0), coluna=(12, 0, 0), peito=(8, 0, 0), cabeca=(-6, 0, 0))),
        (.68, dict(corpo=(0, -.004, -.140), quadril=(16, 0, 0), coluna=(14, 0, 0), peito=(8, 0, 0), cabeca=(-14, 0, 0), peE=(.084, -.100, .060), peD=(-.080, .130, .075), pisaE=(0, 8), pisaD=(50, -6))),
        (1.02, dict(corpo=(0, .006, -.046), quadril=(12, 0, 0), coluna=(10, 0, 0), peito=(6, 0, 0), cabeca=(-8, 0, 0), peE=(.082, -.070, .060), peD=(-.080, .010, .062), pisaE=(0, 14), pisaD=(6, -10))), (1.26, dict(DE_PE, corpo=(0, .022, -.010), quadril=(-7, 0, 0), coluna=(-6, 0, 0), peito=(-4, 0, 0), cabeca=(6, 0, 0))), (1.5, BARRIGUDO)],
        [(0, NAS_COXAS), (.68, e(NAS_COXAS, maoE=n(.150, -.112, .330))), (1.02, e(NAS_COXAS, maoE=n(.168, -.090, .322))), (1.5, ALCA)], [(0, NAS_COXAS), (.68, e(NAS_COXAS, maoE=n(.172, -.080, .318))), (1.02, e(NAS_COXAS, maoE=n(.172, -.080, .318))), (1.5, SOLTA)],
        parte={}, legenda='Levanta com a mão no joelho'),
    dele('reviver', 1.6, [(0, {}), (.8, dict(coluna=(13, 0, 0), peito=(11, 0, -4), cabeca=(-6, 3, 2)))],
        [(0, dict(maoE=n(.092, -.146, .415), dedoE=(-.10, -.95, .05), palmaE=(-.25, .10, 1), cotE=(1, .4, -.5), fechaE=.10)), (.8, dict(maoE=n(.092, -.150, .398), dedoE=(-.10, -.95, .05), palmaE=(-.25, .10, 1), cotE=(1, .4, -.5), fechaE=.10))], [(0, e(NAS_COXAS, maoE=n(.180, -.070, .318)))],
        True, dict(corpo=(0, .006, -.180), quadril=(8, 0, 0), coluna=(10, 0, 0), peito=(8, 0, -4), cabeca=(-4, 2, 2), peE=(.086, -.110, .060), peD=(-.080, .150, .062), pisaE=(0, 10), pisaD=(72, 0), joelhoD=(-.2, -1, -.4)), respira(1, 2), legenda='Ajuda a levantar'),
]

# ---------- alegria e aceno de quem não pula mais ----------
VIVA = dict(maoE=n(.236, -.030, .556), dedoE=(.22, -.10, .97), palmaE=(-.95, -.25, .15), cotE=(1, .4, -.4), fechaE=1., ombroE=(0, -10, 0))
ACENA = dict(maoE=n(.246, -.040, .530), palmaE=(0, -1, .05), cotE=(1, .5, -.4), fechaE=.04)
CLIPES += [
    dele('comemorar', 1.8, [
        (0, BARRIGUDO), (.24, dict(corpo=(0, .010, -.050), quadril=(6, 0, 0), coluna=(6, 0, 0), peito=(4, 0, 0), cabeca=(-4, 0, 0))), (.46, dict(corpo=(0, .010, .016), quadril=(-6, 0, 0), coluna=(-4, 0, 0), peito=(-5, 0, 0), cabeca=(-3, 0, 0), peE=(.080, -.050, .074), peD=(-.080, -.046, .074), pisaE=(18, 15), pisaD=(18, -15))),
        (.68, dict(corpo=(.012, .010, -.024), quadril=(-3, 4, 0), coluna=(-3, -3, 0), peito=(-4, 0, 0), cabeca=(-2, 4, 0))), (.90, dict(corpo=(-.006, .010, .004), quadril=(-5, -2, 0), coluna=(-3, 1, 0), peito=(-5, 0, 0), cabeca=(-3, -2, 0))), (1.12, dict(corpo=(-.012, .010, -.022), quadril=(-3, -4, 0), coluna=(-3, 3, 0), peito=(-4, 0, 0), cabeca=(-2, -4, 0))), (1.8, BARRIGUDO)],
        [(0, ALCA), (.24, dict(maoE=n(.196, -.060, .380), dedoE=(-.10, -.90, .20), palmaE=(-1, 0, 0), fechaE=1.)), (.46, VIVA), (.68, e(VIVA, maoE=n(.240, -.040, .528))), (.90, VIVA), (1.12, e(VIVA, maoE=n(.240, -.040, .530))), (1.8, ALCA)],
        [(0, SOLTA), (.24, dict(maoE=n(.196, -.060, .374), dedoE=(-.10, -.90, .20), palmaE=(-1, 0, 0), fechaE=1.)), (.48, VIVA), (.70, e(VIVA, maoE=n(.240, -.040, .524))), (.92, VIVA), (1.14, e(VIVA, maoE=n(.240, -.040, .526))), (1.8, SOLTA)],
        parte=dict(PES, segueD=1.), impacto=.46, legenda='Comemora, punhos para cima'),
    dele('acenar', 1.4, [(0, dict(cabeca=(3, -3, 0))), (.7, dict(cabeca=(6, -6, 2), corpo=(-.006, .014, -.008)))],
        [(0, e(ACENA, dedoE=(.62, -.14, .78))), (.7, e(ACENA, maoE=n(.240, -.046, .536), dedoE=(.02, -.14, 1)))], [(0, e(SOLTA, maoE=n(.198, -.020, .328)))], True, e(BARRIGUDO, peito=(-1, -4, 0), ombroE=(0, -8, 0)), respira(.6, 1), balanca(.5), legenda='Acena devagar'),
]

# ---------- os da Mine que pedem mais braço do que ele tem ----------
MEXE = {'cair': dict(maoE=(.045, .02, -.085), dedoE=(.40, 0, -.10)), 'esquiva': dict(maoE=(.045, .02, -.02)), 'susto': dict(maoE=(.070, 0, -.035)), 'pensar': dict(maoE=(0, -.045, -.026)), 'conversa_brava': dict(maoE=(.010, -.020, -.055)), 'apontar': dict(maoE=(.030, -.040, -.030))}
for c in clipes.CLIPES:
    if c.nome in MEXE and not hasattr(c, 'do_nilo'):
        c.do_nilo = True
        for _, k in c.chaves:
            if k['maoE'][2] > .45:
                for campo, v in MEXE[c.nome].items():
                    k[campo] = tuple(a + b for a, b in zip(k[campo], v))
    if c.nome == 'pousar':                         # chega com a mão já virando: da outra forma ela rodaria 100 graus num quadro
        c.chaves[0][1].update(dedoE=(.60, -.50, .35), palmaE=(-.35, -.60, -.70))
    if c.nome == 'apontar':
        c.aponta = lambda f: janela(f, .08, .86, .10)
        for _, k in c.chaves[1:-1]:
            k['fechaE'] = max(k['fechaE'], .90)
    if c.nome == 'conversa_brava':
        c.aponta = lambda f: 1.
        for _, k in c.chaves:
            k['fechaE'] = .92
