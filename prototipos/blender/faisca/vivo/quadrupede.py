"""Corpo de quatro patas em Python puro: a pose é um dicionário, as patas têm alvo no chão, orelhas, cauda e tufo têm molas.

Ângulos em graus, como em boneco.giro: (frente, lado E, torce para E). Com o corpo deitado, `frente` positivo abaixa o focinho.
"""
import math
import os
import sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.join(AQUI, '../../../../.claude/skills/animar-personagem/scripts'), os.path.join(AQUI, '../../../tripo/mine/ferramentas')]
from mathutils import Quaternion, Vector
import juntas
from boneco import Boneco, giro
from poses import pchip

PATAS = dict(FE=('braco_E', 'antebraco_E', 'mao_E', 'peito'), FD=('braco_D', 'antebraco_D', 'mao_D', 'peito'), TE=('coxa_E', 'canela_E', 'pe_E', 'quadril'), TD=('coxa_D', 'canela_D', 'pe_D', 'quadril'))
SOLA = dict(F=[(.060, -.088, 0), (.110, -.088, 0), (.050, -.205, 0), (.118, -.205, 0), (.084, -.222, .012)], T=[(.068, .150, 0), (.118, .150, 0), (.058, .045, 0), (.127, .045, 0), (.093, .028, .012)])
# Quanto cada osso da cauda gira para ela sair da curva parada e ficar reta para trás.
RETA = (-14, -26, -16, -17, -20)
BASE = dict(corpo=(0, 0, 0), quadril=(0, 0, 0), coluna=(0, 0, 0), peito=(0, 0, 0), pescoco=(0, 0, 0), cabeca=(0, 0, 0), cab=(0, 0, 0), vira=0.,
            FE=(0, 0, 0), FD=(0, 0, 0), TE=(0, 0, 0), TD=(0, 0, 0), gFE=(0, 0), gFD=(0, 0), gTE=(0, 0), gTD=(0, 0), ar=0.,
            orE=(0, 0, 0), orD=(0, 0, 0), dobra=0., cauda=(0, 0), ponta=(0, 0), reta=0., tufo=0.)


class Clipe:
    """chaves: [(tempo, {mudanças})]; cada chave parte de `parte`, não da anterior. extra(p, t, f) muda a pose por conta (f de 0 a 1)."""

    def __init__(self, nome, dura, chaves=None, laco=False, parte=None, extra=None, vento=(0, 0, 0), velocidade=0., impacto=None, legenda=''):
        self.nome, self.dura, self.laco, self.extra, self.vento, self.velocidade, self.impacto, self.legenda = nome, dura, laco, extra, vento, velocidade, impacto, legenda
        molde = {**BASE, **(parte or {})}
        self.chaves = [(t, {**molde, **m}) for t, m in (chaves or [(0, {})])]
        if laco and len(self.chaves) > 1 and self.chaves[-1][0] < dura - 1e-6:
            self.chaves.append((dura, self.chaves[0][1]))
        for _, k in self.chaves:
            assert not set(k) - set(BASE), f'{nome}: campo desconhecido {set(k) - set(BASE)}'

    def pose(self, t):
        ts, p = [c[0] for c in self.chaves], {}
        for campo, v in BASE.items():
            if isinstance(v, tuple):
                p[campo] = Vector([pchip(ts, [c[1][campo][i] for c in self.chaves], t, self.laco) for i in range(len(v))])
            else:
                p[campo] = pchip(ts, [c[1][campo] for c in self.chaves], t, self.laco)
        if self.extra:
            self.extra(p, t, t / self.dura)
        return p


class Raposa(Boneco):
    def __init__(self):
        self.ini, self.fim, self.pai, self.ordem = {}, {}, {}, []
        for n, a, b, p in juntas.lista():
            self.ini[n], self.fim[n], self.pai[n] = Vector(a), Vector(b), p
            self.ordem.append(n)
        self.ordem.sort(key=self.fundo)
        self.presa = {}
        self.zerar()

    def firmar(self, k, alvo, alto):
        """Pata no chão não escorrega: fica onde pisou até subir de verdade. Só fora da marcha, que tem a própria conta."""
        if alto > .018:
            self.presa.pop(k, None)
        elif k in self.presa:
            w = max(0., min(1., (alto - .003) / .015))
            w = w * w * (3 - 2 * w)
            x, y = self.presa[k]
            alvo.x, alvo.y = x + (alvo.x - x) * w, y + (alvo.y - y) * w
        elif alto < .003:
            self.presa[k] = alvo.x, alvo.y

    def posar(self, p, firme=False):
        self.zerar()
        self.desloca['quadril'] = p['corpo'].copy()
        self.desloca['cabeca'] = p['cab'].copy()
        roda = giro(torce=p['vira'])
        self.rot['raiz'] = roda
        for n in ('quadril', 'coluna', 'peito', 'pescoco', 'cabeca'):
            self.rot[n] = giro(*p[n])
        for s, k in (('E', 1), ('D', -1)):
            f, l, t = p['or' + s]
            self.rot['orelha1_' + s] = giro(f, l * k, t * k)
            self.rot['orelha2_' + s] = giro(f * .35 + p['dobra'], l * .45 * k, 0)
        X = Vector((1, 0, 0))
        for i in range(5):
            n = f'cauda{i + 1}'
            q = i / 4
            eixo = X.cross((self.fim[n] - self.ini[n]).normalized())
            ergue = RETA[i] * p['reta'] + p['cauda'][0] * (1 - q) + p['ponta'][0] * q
            abana = p['cauda'][1] * (1 - q) + p['ponta'][1] * q
            self.rot[n] = Quaternion(X, math.radians(ergue)) @ Quaternion(eixo, -math.radians(abana))
        self.rot['tufo1'] = giro(-p['tufo'])
        self.calcular()
        for k, (a, m, pe, tronco) in PATAS.items():
            s = -1 if k[1] == 'D' else 1
            G = self.G[tronco]
            Gq, off = G.to_quaternion(), p[k]
            # No chão o alvo é do chão; no ar a pata vai com o corpo.
            solo = roda @ (self.ini[pe] + off)
            alvo = solo.lerp(G @ (self.ini[pe] + off), p['ar'])
            passo = giro(p['g' + k][0], 0, p['g' + k][1] * s)
            q = (roda @ passo).slerp(Gq @ passo, p['ar'])
            fundo = min((q @ (Vector((v[0] * s, v[1], v[2])) - self.ini[pe])).z for v in SOLA[k[0]])
            # Com a ponta para baixo o tornozelo sobe junto: a pata sai do chão pelos dedos, sem raspar.
            alvo.z += max(0., -fundo - self.ini[pe].z) * (1 - p['ar'])
            alvo.z = max(alvo.z, -fundo)
            if firme:
                self.firmar(k, alvo, alvo.z + fundo)
            jo = Gq @ (Vector((.10 * s, -1, -.1)) if k[0] == 'T' else Vector((.05 * s, 1, -.1)))
            self.alcancar(a, m, alvo, jo)
            self.orientar(pe, q)
        self.calcular()


# osso: rigidez, freio, peso do vento, limite em graus
MOLAS = {}
for s in 'ED':
    MOLAS['orelha1_' + s] = (420, 21, .10, 16)
    MOLAS['orelha2_' + s] = (230, 14, .30, 30)
for i, (r, f, v, l) in enumerate([(320, 20, .10, 10), (240, 16, .15, 13), (180, 14, .2, 15), (140, 12, .3, 17), (115, 11, .4, 19)], 1):
    MOLAS[f'cauda{i}'] = (r, f, v, l)
MOLAS.update(tufo1=(260, 16, .1, 12), tufo2=(180, 13, .2, 16))


class Molas:
    """Cada osso solto persegue a pose com atraso: a pose diz para onde, a mola dá o balanço."""

    def __init__(self, b, vento):
        self.b, self.vento, self.p = b, Vector(vento), {}
        self.ossos = [n for n in b.ordem if n in MOLAS]

    def passo(self, dt, pose, primeiro=False):
        b = self.b
        for n in self.ossos:
            rig, freio, peso, lim = MOLAS[n]
            g, solto = b.G[b.pai[n]], b.fim[n] - b.ini[n]
            cab = g @ b.ini[n]
            rep = cab + g.to_quaternion() @ (pose[n] @ solto)
            if primeiro or n not in self.p:
                self.p[n] = [rep.copy(), Vector()]
            pos, vel = self.p[n]
            vel = vel + ((rep - pos) * rig - (vel - self.vento * peso) * freio * .5 - vel * freio * .5) * dt
            pos = pos + vel * dt
            pos = cab + (pos - cab).normalized() * solto.length
            r0 = (rep - cab).normalized()
            if r0.angle(pos - cab, 0) > math.radians(lim):
                pos = cab + Quaternion(r0.cross(pos - cab).normalized(), math.radians(lim)) @ r0 * solto.length
                vel *= .5
            self.p[n] = [pos, vel]
            d = (g.to_quaternion().inverted() @ (pos - cab)).normalized()
            b.rot[n] = (pose[n] @ solto).normalized().rotation_difference(d) @ pose[n]
            b.calcular([n])


def gravar(clipe, fps=30, sub=4):
    """[(giros, lugar do quadril, lugar da cabeça)] por quadro."""
    b = Raposa()
    molas, n, saida = Molas(b, clipe.vento), max(1, round(clipe.dura * fps)), []

    def quadro(i, guarda, primeiro=False):
        for k in range(sub):
            t = (i - 1 + (k + 1) / sub) / n * clipe.dura
            b.posar(clipe.pose(t % clipe.dura if clipe.laco else max(0., t)), not clipe.velocidade)
            molas.passo(1 / fps / sub, {o: b.rot[o].copy() for o in molas.ossos}, primeiro and not k)
        if guarda:
            saida.append(({o: b.rot[o].copy() for o in b.ordem}, b.desloca['quadril'].copy(), b.desloca['cabeca'].copy()))
    quadro(0, False, True)
    if not clipe.laco:
        for _ in range(12):
            quadro(0, False)
        for i in range(n + 1):
            quadro(i, True)
        return saida
    for i in range(-(-max(n, 45) // n) * n):
        quadro(i % n, False)
    for i in range(n + 1):
        quadro(i % n, True)
    for j in range(1, 6):
        if n + 1 - j > 0:
            for o in molas.ossos:
                saida[n + 1 - j][0][o] = saida[n + 1 - j][0][o].slerp(saida[0][0][o], 1 - j / 6)
    saida[n] = saida[0]
    return saida
