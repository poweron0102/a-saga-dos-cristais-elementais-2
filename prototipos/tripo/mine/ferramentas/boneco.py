"""Esqueleto em Python puro: poses por ângulo, mãos e pés por alvo, e molas para
cabelo, capa e saia. Os ângulos usam os eixos do modelo, não os de cada osso.
"""
import math
import numpy as np
from mathutils import Matrix, Quaternion, Vector
import ossos

X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))


def giro(frente=0., lado=0., torce=0.):
    """Graus. `frente` inclina para a frente dela, `lado` tomba para o lado E, `torce` vira para o lado E."""
    return (Quaternion(Z, math.radians(torce)) @ Quaternion(Y, math.radians(lado)) @ Quaternion(X, math.radians(frente)))


# Molas: osso -> (rigidez, freio, peso). Quanto mais na ponta, mais solta.
MOLAS = {}
for s in ('_E', '_D'):
    MOLAS.update({
        'frente1' + s: (150, 13, .4), 'frente2' + s: (95, 10, .8), 'frente3' + s: (70, 8, 1.),
        'lado1' + s: (120, 11, .5), 'lado2' + s: (75, 9, .9), 'lado3' + s: (55, 7.5, 1.1),
        'tras1' + s: (120, 11, .5), 'tras2' + s: (75, 9, .9), 'tras3' + s: (55, 7.5, 1.1),
        'mecha1' + s: (260, 15, .4), 'mecha2' + s: (110, 9, .8),
    })
MOLAS.update({'tras1': (120, 11, .5), 'tras2': (75, 9, .9), 'tras3': (55, 7.5, 1.1)})


class Boneco:
    def __init__(self):
        self.ini, self.fim, self.pai, self.ordem = {}, {}, {}, []
        for n, a, b, p in ossos.lista():
            self.ini[n], self.fim[n], self.pai[n] = Vector(a), Vector(b), p
            self.ordem.append(n)
        self.ordem.sort(key=self.fundo)
        self.zerar()

    def fundo(self, n):
        k = 0
        while self.pai[n]:
            n, k = self.pai[n], k + 1
        return k

    def zerar(self):
        self.rot = {n: Quaternion() for n in self.ordem}
        self.desloca = {'raiz': Vector(), 'quadril': Vector()}
        self.G = {}
        self.torcao = getattr(self, 'torcao', {})

    def calcular(self, so=None):
        """Matriz global de cada osso, a partir do repouso."""
        for n in (so or self.ordem):
            m = Matrix.Translation(self.ini[n] + self.desloca.get(n, Vector())) @ self.rot[n].to_matrix().to_4x4() @ Matrix.Translation(-self.ini[n])
            self.G[n] = self.G[self.pai[n]] @ m if self.pai[n] else m

    def ponto(self, n, p=None):
        return self.G[n] @ (self.ini[n] if p is None else Vector(p))

    def ponta(self, n):
        return self.G[n] @ self.fim[n]

    def mirar(self, n, para, torce=0.):
        """Gira o osso `n` para apontar a cauda para o lugar `para` (global)."""
        g = self.G[self.pai[n]]
        de = (self.fim[n] - self.ini[n]).normalized()
        q = g.to_quaternion().inverted()
        d = (q @ (Vector(para) - g @ self.ini[n])).normalized()
        self.rot[n] = Quaternion(d, math.radians(torce)) @ de.rotation_difference(d)
        self.calcular([n])

    def alcancar(self, a, b, alvo, dobra, estica=.995):
        """Dois ossos até o alvo. `dobra` é o lado para onde o cotovelo ou o joelho aponta (global)."""
        p0 = self.G[self.pai[a]] @ self.ini[a]
        la, lb = (self.ini[b] - self.ini[a]).length, (self.fim[b] - self.ini[b]).length
        v = Vector(alvo) - p0
        d = max(min(v.length, (la + lb) * estica), abs(la - lb) * 1.05 + .001)
        u = v.normalized()
        k = Vector(dobra)
        k = (k - u * k.dot(u)).normalized()
        c = (la * la + d * d - lb * lb) / (2 * la * d)
        meio = p0 + u * la * c + k * la * math.sqrt(max(0, 1 - c * c))
        # O osso `a` vai da própria cabeça até a cabeça do `b`.
        guarda = self.fim[a]
        self.fim[a] = self.ini[b]
        self.mirar(a, meio)
        self.fim[a] = guarda
        self.mirar(b, p0 + u * d)

    def orientar(self, n, q):
        """Dá ao osso `n` o giro global `q`, contado a partir do repouso."""
        self.rot[n] = self.G[self.pai[n]].to_quaternion().inverted() @ q
        self.calcular([n])


# Quanto cada trecho do cabelo pende na vertical, em vez de seguir a cabeça.
PENDE = {'1': .45, '2': .80, '3': .92}

class Rajada:
    """Vento que oscila sem quebrar o laço: cada mecha pega a onda num ponto diferente."""

    def __init__(self, vento, dura):
        self.v, self.forca = Vector(vento), Vector(vento).length
        volta = lambda hz: 2 * math.pi * max(1, round(hz * dura)) / dura
        self.w1, self.w2, self.w3 = volta(1.7), volta(2.6), volta(3.9)
        u = self.v.normalized() if self.forca > 1e-6 else X
        self.lado = u.cross(Z if abs(u.z) < .8 else Y).normalized()
        self.outro = u.cross(self.lado)

    def em(self, t, fase, fundo=0.):
        """`fundo` de 0 na raiz a 1 na ponta: a onda desce pela mecha."""
        a, f = .45 * self.forca + .05, fase - fundo * 2.2
        return (self.v * (1 + .30 * math.sin(self.w1 * t + f)) + self.lado * a * (math.sin(self.w2 * t + f * 1.7) + .5 * math.sin(self.w3 * t + f * 2.3))
                + self.outro * a * .8 * math.sin(self.w2 * t + f * 1.3 + 1.1))


    def em_varios(self, t, fase, fundo):
        a, f = .45 * self.forca + .05, fase - fundo * 2.2
        s = lambda w, k, m=0.: np.sin(w * t + f * k + m)[:, None]
        v, l, o = (np.array(q) for q in (self.v, self.lado, self.outro))
        return v * (1 + .30 * s(self.w1, 1)) + l * a * (s(self.w2, 1.7) + .5 * s(self.w3, 2.3)) + o * a * .8 * s(self.w2, 1.3, 1.1)


class Molas:
    """O cabelo: cada osso solto tem um peso na ponta, puxado para o repouso e freado."""

    def __init__(self, b, rajada):
        self.b, self.rajada = b, rajada
        self.ossos = [n for n in b.ordem if n in MOLAS]
        self.p = {}

    def capsulas(self):
        """O corpo já com a roupa por cima: o cabelo cai por fora da capa."""
        b = self.b
        g = [(b.ponto('coluna', (0, -.052, .44)), b.ponto('peito', (0, -.050, .56)), .108),
             (b.ponto('quadril', (0, -.052, .34)), b.ponto('quadril', (0, -.052, .42)), .124)]
        for s in ('_E', '_D'):
            g.append((b.ponto('braco' + s), b.ponto('antebraco' + s), .050))
            g.append((b.ponto('antebraco' + s), b.ponta('antebraco' + s), .046))
        return g

    def repouso(self, n, g, cab):
        """Para onde a ponta do osso vai quando nada mexe."""
        b = self.b
        d = b.fim[n] - b.ini[n]
        rep = g @ (b.ini[n] + d)
        chave = n.split('_')[0][-1]
        if n.startswith(('frente', 'lado', 'tras')):
            preso = (rep - cab).normalized()
            solto = (b.fim[n] - b.ini[n]).normalized()
            # O giro para os lados (olhar em volta) continua levando o cabelo junto.
            q = b.G['cabeca'].to_quaternion()
            frente = q @ Vector((0, -1, 0))
            solto = Quaternion(Z, math.atan2(frente.x, -frente.y)) @ solto
            rep = cab + preso.slerp(solto, PENDE[chave]) * d.length
        return rep

    def passo(self, dt, t=0., primeiro=False):
        b = self.b
        caps = self.capsulas()
        for n in self.ossos:
            g = b.G[b.pai[n]]
            cab = g @ b.ini[n]
            rep = self.repouso(n, g, cab)
            if primeiro or n not in self.p:
                self.p[n] = [rep.copy(), Vector()]
            pos, vel = self.p[n]
            rig, freio, peso = MOLAS[n]
            trecho = int(n.split('_')[0][-1]) if n.split('_')[0][-1].isdigit() else 1
            vento = self.rajada.em(t, b.ini[n].x * 9 + b.ini[n].y * 4, trecho / 3)
            if n.startswith('frente') and vento.z > 0:
                # As mechas da frente abrem para os lados em vez de subir no rosto.
                vento = Vector((vento.x + math.copysign(vento.z * .55, b.ini[n].x), vento.y - vento.z * .10, vento.z * .30))
            ac = (rep - pos) * rig - (vel - vento * peso) * freio * .5 - vel * freio * .5
            vel = vel + ac * dt
            pos = pos + vel * dt
            for a, c, raio in caps:
                if n.startswith('mecha'):
                    break
                e = c - a
                u = max(0, min(1, (pos - a).dot(e) / e.dot(e)))
                q = a + e * u
                r = pos - q
                # Mecha que já nasce perto do corpo guarda a distância dela, senão seria jogada para longe.
                raio = min(raio, self.perto(n, a, c, raio))
                if 1e-6 < r.length < raio:
                    pos = q + r.normalized() * raio
                    vel *= .6
            comp = (b.fim[n] - b.ini[n]).length
            pos = cab + (pos - cab).normalized() * comp
            # Trava: nenhuma mecha dobra mais do que isto em relação ao repouso.
            r0 = (rep - cab).normalized()
            ang = r0.angle(pos - cab, 0)
            # A raiz dobra mais que a ponta: ponta que dobra demais dá nó.
            lim = math.radians(LIMITE.get(n[:4], 60) * {1: 1, 2: .6, 3: .4}[trecho])
            if ang > lim:
                pos = cab + Quaternion(r0.cross(pos - cab).normalized(), lim) @ r0 * comp
                vel *= .5
            self.p[n] = [pos, vel]
            b.mirar(n, pos)

    def perto(self, n, a, c, raio):
        return raio * (.62 if n.startswith('frente') else 1.)


LIMITE = {'fren': 50, 'mech': 55, 'lado': 70, 'tras': 70}
