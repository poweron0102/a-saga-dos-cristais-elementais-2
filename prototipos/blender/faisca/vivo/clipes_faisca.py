"""Os movimentos da Faísca. Posições em alturas dela, ângulos em graus; os campos estão em quadrupede.BASE.

Patas: F da frente, T de trás, E e D; deslocamento a partir do lugar parado (y negativo é para a frente). g: (ponta para baixo, vira para fora).
"""
import math
from mathutils import Vector
from quadrupede import Clipe

sen = lambda f, k=1, fase=0.: math.sin(2 * math.pi * (f * k + fase))


def pulso(t, t0, d):
    """Tremidinha: sobe, passa do ponto e volta."""
    u = (t - t0) / d
    return math.sin(u * 2 * math.pi) * (1 - u) * 1.6 if 0 < u < 1 else 0.


def respira(forca=1., k=1):
    def f(p, t, x):
        s = sen(x, k)
        p['corpo'].z += .0022 * forca * s
        p['peito'].x -= 1.0 * forca * s
        p['cabeca'].x += .8 * forca * sen(x, k, -.10)
        p['tufo'] += 2.5 * forca * s
    return f


def junto(*fs):
    def f(p, t, x):
        for g in fs:
            g(p, t, x)
    return f


def abana(lado, k, ponta=None, fase=0.):
    def f(p, t, x):
        p['cauda'].y += lado * sen(x, k, fase)
        p['ponta'].y += (ponta or lado * 1.2) * sen(x, k, fase - .14)
    return f


def treme_orelha(*quando):
    """quando: (orelha, segundo, graus)."""
    def f(p, t, x):
        for s, t0, g in quando:
            v = pulso(t, t0, .30)
            p['or' + s].x -= g * v
            p['or' + s].y += g * .6 * v
    return f


# ---------- marcha ----------
def passada(u, apoio, A, alto, puxa=0.):
    """(y, z, ponta para baixo) da pata na fase u. No apoio ela vai para trás com velocidade constante; no ar volta por cima."""
    if u < apoio:
        return -A + 2 * A * u / apoio, 0., 0.
    s = (u - apoio) / (1 - apoio)
    v = 2 * A / apoio * (1 - apoio)                       # derivada nas pontas igual à do apoio
    h00, h10, h01, h11 = 2 * s ** 3 - 3 * s * s + 1, s ** 3 - 2 * s * s + s, -2 * s ** 3 + 3 * s * s, s ** 3 - s * s
    y = A * h00 + v * h10 - A * h01 + v * h11
    z = alto * math.sin(math.pi * s ** .85) ** 1.15
    return y, z, puxa * (math.sin(math.pi * min(1, s * 1.45)) if s < .69 else -.18 * math.sin(math.pi * (s - .69) / .31))


def marcha(fases, apoio, A, alto, puxa):
    def f(p, t, x):
        for k, f0 in fases.items():
            y, z, g = passada((x - f0) % 1, apoio[k[0]], A[k[0]], alto[k[0]], puxa[k[0]])
            p[k].y += y
            p[k].z += z
            p['g' + k].x += g
    return f


ANDA = dict(T=.66, apoio=.62, A=.044)


def andar(p, t, x):
    # Quatro tempos: trás E, frente E, trás D, frente D.
    marcha(dict(TE=0, FE=.25, TD=.5, FD=.75), dict(T=ANDA['apoio'], F=ANDA['apoio']), dict(T=ANDA['A'], F=ANDA['A']), dict(T=.026, F=.030), dict(T=38, F=42))(p, t, x)
    p['corpo'].z += -.010 + .0035 * sen(x, 2, .06)
    p['corpo'].x += .0055 * sen(x, 1, -.06)
    p['quadril'].z += 3.5 * sen(x, 1, .22)
    p['quadril'].y += 2.0 * sen(x, 1, -.02)
    p['coluna'].z -= 3.0 * sen(x, 1, .22)
    p['peito'].z -= 3.0 * sen(x, 1, -.02)
    p['peito'].y -= 2.5 * sen(x, 1, .22)
    p['pescoco'].z += 1.5 * sen(x, 1, -.02)
    p['cabeca'].x += 1.8 * sen(x, 2, .20)
    p['cabeca'].y += 1.6 * sen(x, 1, .30)
    p['cauda'].y += 7 * sen(x, 1, .10)
    p['ponta'].y += 9 * sen(x, 1, -.08)


CORRE = dict(T=.46, apoio=.24, A=.068)


def correr(p, t, x):
    # Galope: trás E, trás D, estica no ar, frente E, frente D, agrupa no ar.
    a = CORRE['apoio']
    marcha(dict(TE=0, TD=.07, FE=.47, FD=.55), dict(T=a, F=a), dict(T=CORRE['A'], F=CORRE['A']), dict(T=.056, F=.046), dict(T=55, F=38))(p, t, x)
    # Nos dois voos (esticada e agrupada) corpo e patas sobem juntos: nenhuma pata no chão.
    voo = sum(math.sin(math.pi * (x - i) / (f - i)) for i, f in ((.31, .47), (.79, 1.)) if i < x < f)
    p['corpo'].z += .020 * voo
    for k in ('FE', 'FD', 'TE', 'TD'):
        p[k].z += .024 * voo
    estica = sen(x, 1, -.155)                              # 1 com o corpo esticado (x perto de 0,40), -1 agrupado (0,91)
    p['corpo'].z += -.006 + .030 * sen(x, 2, -.555)       # dois voos: depois de cada par de patas
    p['corpo'].y += -.008 * estica
    p['quadril'].x += 9 * estica + 4
    p['coluna'].x += -13 * estica
    p['peito'].x += -9 * estica
    p['pescoco'].x += 6 * estica
    p['cabeca'].x += 7 * estica - 2
    p['quadril'].z += 2 * sen(x, 1, .1)
    p['cauda'].x += -8 * estica
    p['ponta'].x += -10 * sen(x, 1, -.30)
    for s in 'ED':
        p['or' + s].x += 9 * sen(x, 1, -.30)


# ---------- poses de partida ----------
BAIXA = dict(corpo=(0, .010, -.042), quadril=(5, 0, 0), peito=(3, 0, 0), pescoco=(4, 0, 0), cabeca=(-8, 0, 0), cab=(0, -.012, -.022), FE=(.010, -.022, 0), FD=(-.010, -.022, 0), TE=(.010, .012, 0), TD=(-.010, .012, 0),
             orE=(-38, 16, 0), orD=(-38, 16, 0), reta=.62, cauda=(-3, 0))
SENTA = dict(corpo=(0, -.012, -.146), quadril=(-37, 0, 0), coluna=(3, 0, 0), peito=(6, 0, 0), pescoco=(12, 0, 0), cabeca=(15, 0, 0),
             FE=(-.006, .016, 0), FD=(.006, .016, 0), TE=(.026, -.088, 0), TD=(-.026, -.088, 0), gTE=(0, 16), gTD=(0, 16), reta=1., cauda=(28, 13), ponta=(0, 16))
DEITA = dict(corpo=(0, .010, -.116), quadril=(2, 0, 0), peito=(2, 0, 0), pescoco=(8, 0, 0), cabeca=(-6, 0, 0), cab=(0, -.050, -.145),
             FE=(.018, -.050, 0), FD=(-.018, -.050, 0), TE=(.026, -.055, 0), TD=(-.026, -.055, 0), gFE=(0, 8), gFD=(0, 8), gTE=(0, 14), gTD=(0, 14), reta=1., cauda=(-3, 6), ponta=(0, 12))
CAIDA = dict(orE=(-30, 44, 0), orD=(-30, 44, 0), dobra=-14.)
ALERTA = dict(orE=(6, -5, 0), orD=(6, -5, 0))


# ---------- movimentos ----------
def _parada(p, t, x):
    # O peso passa de um lado para o outro e a cabeça acompanha alguma coisa.
    p['corpo'].x += .0045 * sen(x, 1)
    p['cabeca'].z += 5 * sen(x, 1, -.12)
    p['cabeca'].y += 3 * sen(x, 1, .10)


def _sacudir(p, t, x):
    env = min(1, t / .16) * max(0, min(1, (1.12 - t) / .42))
    w = 2 * math.pi * 6.0 * t
    p['cabeca'].y += 24 * env * math.sin(w)
    p['cabeca'].z += 9 * env * math.sin(w + .6)
    p['pescoco'].y += 7 * env * math.sin(w - .3)
    p['peito'].y += 9 * env * math.sin(w - 1.1)
    p['coluna'].y += 6 * env * math.sin(w - 1.8)
    p['quadril'].y += 8 * env * math.sin(w - 2.6)
    p['cauda'].y += 14 * env * math.sin(w - 3.3)
    p['ponta'].y += 22 * env * math.sin(w - 4.0)
    for s, k in (('E', 1), ('D', -1)):
        p['or' + s].y += 26 * env * math.sin(w - .9) * k


def _cheirar(p, t, x):
    p['cabeca'].z += 13 * sen(x, 1)
    p['pescoco'].z += 7 * sen(x, 1, .04)
    p['cab'].x += .012 * sen(x, 1, .02)
    p['cabeca'].x += 1.3 * sen(x, 10) * (.5 + .5 * sen(x, 2, -.1))          # fungadas em rajada
    p['cab'].z += .0035 * sen(x, 10, .1) * (.5 + .5 * sen(x, 2, -.1))


PULOS = 6


def _comemorar(p, t, x):
    """Seis pulinhos por volta, girando só no ar."""
    u = (x * PULOS) % 1
    i = int(x * PULOS) % PULOS
    no_ar = max(0., min(1., (u - .30) / .52))
    g = max(0., min(1., (no_ar - .20) / .60))
    s = g * g * (3 - 2 * g)
    p['vira'] = 360 / PULOS * (i + s)
    voa = math.sin(math.pi * no_ar) if 0 < no_ar < 1 else 0.
    apoio = math.sin(math.pi * u / .30) if u < .30 else 0.
    pousa = math.sin(math.pi * (u - .82) / .36) if u > .82 else math.sin(math.pi * (u + .18) / .36) if u < .18 else 0.
    p['corpo'].z += .075 * voa - .028 * apoio - .014 * pousa
    p['ar'] = min(1., voa * 3)
    p['quadril'].x += -9 * math.cos(math.pi * no_ar) * (voa > 0) * min(1, voa * 2)
    for k in ('FE', 'FD'):
        p[k].z += .030 * voa
        p['g' + k].x += 30 * voa
    for k in ('TE', 'TD'):
        p[k].y += .018 * voa
        p['g' + k].x += 34 * voa
    p['cabeca'].x += -7 * voa + 5 * apoio
    p['cabeca'].y += (9 if i % 2 else -9) * voa
    p['cauda'].y += 15 * sen(x, PULOS)
    p['ponta'].y += 20 * sen(x, PULOS, -.15)
    for s_ in 'ED':
        p['or' + s_].x += -12 * voa


def _dorme(p, t, x):
    s = sen(x, 1)
    p['corpo'].z += .0035 * s
    p['peito'].x -= 1.2 * s
    p['coluna'].x -= .8 * s
    p['cab'].z += .0015 * s


def _abatida(p, t, x):
    s = sen(x, 1)
    p['corpo'].z += .0028 * s
    p['peito'].x -= 1.0 * s


def _susto(p, t, x):
    if t > .42:
        e = max(0, (.86 - t) / .44)
        p['corpo'].x += .0035 * e * math.sin(2 * math.pi * 13 * t)
        p['cabeca'].z += 2.0 * e * math.sin(2 * math.pi * 13 * t + 1)


VOO = dict(ar=1., gFE=(26, 0), gFD=(26, 0), gTE=(30, 0), gTD=(30, 0))

CLIPES = [
    Clipe('parada', 4., laco=True, extra=junto(respira(1., 2), _parada, abana(9, 2), treme_orelha(('E', 1.15, 16), ('D', 2.75, 18), ('E', 3.0, 9))), legenda='Parada'),
    Clipe('guarda', 1.6, laco=True, parte=BAIXA, extra=junto(respira(1.2), abana(4, 1, 13)), legenda='Em guarda'),
    Clipe('andar', ANDA['T'], laco=True, extra=andar, vento=(0, .3, 0), velocidade=2 * ANDA['A'] / (ANDA['apoio'] * ANDA['T']), legenda='Andar'),
    Clipe('correr', CORRE['T'], laco=True, parte=dict(orE=(-34, 6, 0), orD=(-34, 6, 0), reta=.70, cauda=(4, 0), pescoco=(4, 0, 0), cab=(0, -.010, -.008)), extra=correr, vento=(0, 1.6, 0), velocidade=2 * CORRE['A'] / (CORRE['apoio'] * CORRE['T']), legenda='Correr'),
    Clipe('cair', .8, laco=True, parte=dict(VOO, corpo=(0, 0, .10), quadril=(7, 0, 0), coluna=(4, 0, 0), cabeca=(-9, 0, 0), FE=(.020, -.035, -.004), FD=(-.020, -.035, -.004), TE=(.018, .040, .004), TD=(-.018, .040, .004), orE=(-4, 10, 0), orD=(-4, 10, 0), cauda=(10, 0), ponta=(8, 0)),
          extra=lambda p, t, x: [p[k].__setitem__(1, p[k].y + a * sen(x, 1, f)) or p[k].__setitem__(2, p[k].z + .012 * sen(x, 1, f + .25)) for k, a, f in (('FE', .022, 0), ('FD', .022, .5), ('TE', .024, .5), ('TD', .024, 0))] and abana(6, 1)(p, t, x), vento=(0, 0, 2.2), legenda='Caindo'),
    Clipe('pousar', .60, [
        (0, dict(corpo=(0, 0, .035), quadril=(8, 0, 0), cabeca=(-8, 0, 0), FE=(.008, -.014, 0), FD=(-.008, -.014, 0), TE=(.008, .010, .012), TD=(-.008, .010, .012), gTE=(24, 0), gTD=(24, 0), cauda=(12, 0), orE=(4, 0, 0), orD=(4, 0, 0))),
        (.10, dict(corpo=(0, -.006, -.078), quadril=(3, 0, 0), peito=(5, 0, 0), cabeca=(9, 0, 0), cab=(0, 0, -.030), FE=(.014, -.014, 0), FD=(-.014, -.014, 0), TE=(.014, .010, 0), TD=(-.014, .010, 0), cauda=(-14, 0), ponta=(-12, 0), orE=(-16, 16, 0), orD=(-16, 16, 0))),
        (.32, dict(corpo=(0, 0, .006), cabeca=(-4, 0, 0), FE=(.010, -.010, 0), FD=(-.010, -.010, 0), TE=(.010, .006, 0), TD=(-.010, .006, 0), cauda=(5, 0))),
        (.60, {})], legenda='Pousar'),
    Clipe('esquiva', .50, [
        (0, {}),
        (.08, dict(corpo=(-.012, 0, -.052), quadril=(0, -7, 0), peito=(0, -3, 0), cabeca=(0, 8, 8), orE=(-30, 8, 0), orD=(-30, 8, 0), reta=.4, cauda=(0, -10))),
        (.20, dict(VOO, corpo=(.020, 0, .088), quadril=(-2, 17, 7), peito=(2, 5, 4), cabeca=(0, -16, -6), FE=(.030, -.012, .014), FD=(-.004, -.012, .030), TE=(.030, .014, .010), TD=(-.004, .014, .026), orE=(-34, 4, 0), orD=(-34, 20, 0), reta=.3, cauda=(4, -18), ponta=(0, -20))),
        (.33, dict(corpo=(.014, 0, -.046), quadril=(2, -6, 2), cabeca=(0, 6, 0), FE=(.016, -.012, 0), FD=(-.010, -.012, 0), TE=(.016, .008, 0), TD=(-.010, .008, 0), orE=(-14, 14, 0), orD=(-14, 14, 0), cauda=(-6, 12), ponta=(0, 16))),
        (.50, {})], legenda='Esquiva: salto de lado'),
    Clipe('dano', .45, [
        (0, {}),
        (.09, dict(corpo=(0, .036, -.026), quadril=(-5, 0, -4), coluna=(8, 0, -3), peito=(5, 6, -4), pescoco=(-4, 0, 4), cabeca=(-11, 12, 14), FE=(.006, .006, 0), FD=(-.004, -.004, 0), orE=(-46, 24, 0), orD=(-46, 24, 0), reta=.5, cauda=(-6, 14))),
        (.22, dict(corpo=(0, .026, -.034), quadril=(-2, 0, -2), coluna=(4, 0, -2), peito=(5, 3, -2), cabeca=(4, 6, 8), FE=(.006, .006, 0), FD=(-.004, -.004, 0), orE=(-40, 26, 0), orD=(-40, 26, 0), reta=.4, cauda=(-4, -8))),
        (.45, {})], impacto=.05, legenda='Dano'),
    Clipe('susto', .90, [
        (0, {}),
        (.07, dict(corpo=(0, .004, -.040), cabeca=(-6, 0, 0), orE=(6, -4, 0), orD=(6, -4, 0))),
        (.21, dict(VOO, corpo=(0, .012, .115), quadril=(-13, 0, 0), coluna=(13, 0, 0), peito=(11, 0, 0), pescoco=(-3, 0, 0), cabeca=(-12, 0, 0), FE=(.022, -.018, .010), FD=(-.022, -.018, .010), TE=(.022, .020, .010), TD=(-.022, .020, .010), orE=(8, 2, 0), orD=(8, 2, 0), cauda=(18, 0), ponta=(-14, 0))),
        (.36, dict(corpo=(0, .016, -.030), quadril=(-10, 0, 0), coluna=(12, 0, 0), peito=(9, 0, 0), cabeca=(-7, 0, 0), FE=(.024, .010, 0), FD=(-.024, .010, 0), TE=(.024, .004, 0), TD=(-.024, .004, 0), orE=(-30, 10, 0), orD=(-30, 10, 0), cauda=(16, 0), ponta=(-10, 0))),
        (.56, dict(corpo=(0, .016, .000), quadril=(-11, 0, 0), coluna=(13, 0, 0), peito=(10, 0, 0), cabeca=(-8, 0, 0), FE=(.024, .010, 0), FD=(-.024, .010, 0), TE=(.024, .004, 0), TD=(-.024, .004, 0), orE=(-34, 10, 0), orD=(-34, 10, 0), cauda=(18, 0), ponta=(-12, 0))),
        (.90, dict(corpo=(0, .012, -.006), quadril=(-6, 0, 0), coluna=(7, 0, 0), peito=(5, 0, 0), cabeca=(-5, 0, 0), FE=(.024, .010, 0), FD=(-.024, .010, 0), TE=(.024, .004, 0), TD=(-.024, .004, 0), orE=(-26, 8, 0), orD=(-26, 8, 0), cauda=(10, 0), ponta=(-6, 0)))], extra=_susto, legenda='Susto: pula e eriça'),
    Clipe('comemorar', 2.6, laco=True, parte=ALERTA, extra=_comemorar, legenda='Comemorar: pulinhos em roda'),
    Clipe('triste', 4., laco=True, parte=dict(CAIDA, corpo=(0, .006, -.018), quadril=(2, 0, 0), peito=(5, 0, 0), pescoco=(8, 0, 0), cabeca=(12, 0, 0), cab=(0, -.010, -.040), reta=.85, cauda=(-16, 0), ponta=(-4, 0), TE=(0, -.008, 0), TD=(0, -.008, 0)),
          extra=junto(respira(1.5), abana(3, 1), lambda p, t, x: p['cabeca'].__setitem__(2, 6 * sen(x, 1, .1))), legenda='Triste'),
    Clipe('abatida_fica', 3., laco=True, parte={**DEITA, **CAIDA, 'cabeca': (-9, 7, 4), 'cauda': (-3, 10)}, extra=_abatida, legenda='Abatida, no chão'),
    Clipe('sentar', 4., laco=True, parte={**SENTA, **ALERTA}, extra=junto(respira(1.2, 2), abana(5, 1, 9), treme_orelha(('D', 1.0, 15), ('E', 2.9, 17)), lambda p, t, x: p['cabeca'].__iadd__(Vector((0, 5 * sen(x, 1, .05), 9 * sen(x, 1, -.1))))), legenda='Sentada'),
    Clipe('deitar', 4., laco=True, parte={**DEITA, 'quadril': (3, 0, 11), 'coluna': (0, 0, 16), 'peito': (4, 0, 18), 'pescoco': (8, 0, 14), 'cabeca': (0, 10, 17), 'cab': (.020, -.030, -.146), 'cauda': (-4, 22), 'ponta': (-12, 38),
                                          'FE': (.150, .100, 0), 'FD': (.195, -.015, 0), 'TE': (.040, -.052, 0), 'TD': (-.006, -.058, 0), 'gFE': (0, 45), 'gFD': (0, -45), 'gTE': (0, 22), 'gTD': (0, -8), 'orE': (-24, 20, 0), 'orD': (-20, 14, 0)}, extra=_dorme, legenda='Dormindo enrolada'),
    Clipe('cheirar', 3., laco=True, parte=dict(corpo=(0, -.004, -.030), quadril=(8, 0, 0), coluna=(4, 0, 0), peito=(7, 0, 0), pescoco=(9, 0, 0), cabeca=(6, 0, 0), cab=(0, -.045, -.092), FE=(.012, .006, 0), FD=(-.012, .006, 0), orE=(-14, 8, 0), orD=(-14, 8, 0), cauda=(6, 0)), extra=junto(_cheirar, abana(10, 3)), legenda='Cheirar o chão'),
    Clipe('sacudir', 1.3, [(0, {}), (.16, dict(corpo=(0, 0, -.020), FE=(.012, 0, 0), FD=(-.012, 0, 0), TE=(.012, 0, 0), TD=(-.012, 0, 0), cabeca=(6, 0, 0))), (.95, dict(corpo=(0, 0, -.014), FE=(.012, 0, 0), FD=(-.012, 0, 0), TE=(.012, 0, 0), TD=(-.012, 0, 0), cabeca=(3, 0, 0))), (1.3, {})], extra=_sacudir, legenda='Sacudir o pelo'),
    Clipe('chamar', 2.4, [
        (0, ALERTA),
        (.14, dict(ALERTA, corpo=(0, .010, -.020), quadril=(3, 0, 0), cabeca=(10, 0, 0))),
        (.24, dict(ALERTA, corpo=(0, -.010, .006), quadril=(-7, 0, 0), peito=(-4, 0, 0), cabeca=(-15, 0, 0), orE=(-12, 4, 0), orD=(-12, 4, 0), cauda=(6, 0))),
        (.42, dict(ALERTA, corpo=(0, .008, -.018), quadril=(3, 0, 0), cabeca=(8, 0, 0))),
        (.52, dict(ALERTA, corpo=(0, -.010, .006), quadril=(-7, 0, 0), peito=(-4, 0, 0), cabeca=(-15, 0, 0), orE=(-12, 4, 0), orD=(-12, 4, 0), cauda=(6, 0))),
        (.74, dict(ALERTA, cabeca=(0, 0, 0))),
        (1.08, dict(ALERTA, corpo=(.004, 0, -.006), quadril=(0, 0, 5), coluna=(0, 0, 11), peito=(0, 0, 15), pescoco=(0, 0, 22), cabeca=(-4, -8, 38), cauda=(4, -8))),
        (1.62, dict(ALERTA, corpo=(.004, 0, -.006), quadril=(0, 0, 5), coluna=(0, 0, 11), peito=(0, 0, 15), pescoco=(0, 0, 22), cabeca=(-7, 7, 40), cauda=(4, 8))),
        (2.0, dict(ALERTA, cabeca=(-3, 0, 4))),
        (2.4, ALERTA)], impacto=.24, extra=abana(8, 6), legenda='Chamar: late e olha para trás'),
    Clipe('conversa', 4., [
        (0, dict(ALERTA, cabeca=(0, 0, 0))), (.45, dict(ALERTA, cabeca=(-2, 17, 4), pescoco=(0, 4, 0))), (1.7, dict(ALERTA, cabeca=(-3, 18, 6), pescoco=(0, 4, 0))),
        (2.1, dict(ALERTA, cabeca=(3, -14, -5), pescoco=(0, -3, 0))), (3.3, dict(ALERTA, cabeca=(1, -16, -6), pescoco=(0, -3, 0)))], laco=True, extra=junto(respira(1., 2), abana(8, 4), treme_orelha(('D', 1.0, 14), ('E', 2.6, 14))), legenda='Conversa: ouve de cabeça torta'),
]
