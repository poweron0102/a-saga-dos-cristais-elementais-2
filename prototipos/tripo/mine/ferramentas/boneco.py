"""Esqueleto em Python puro: poses por ângulo, mãos e pés por alvo, e molas para
cabelo, capa e saia. Os ângulos usam os eixos do modelo, não os de cada osso.
"""
import math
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
        'capa_f' + s: (170, 14, .5), 'capa_l' + s: (170, 14, .5),
        'saia_f1': (620, 30, .3), 'saia_f2': (420, 24, .5), 'saia_t1': (620, 30, .3), 'saia_t2': (420, 24, .5),
    })
    for n in 'dlc':
        MOLAS[f'saia_{n}1{s}'] = (620, 30, .3)
        MOLAS[f'saia_{n}2{s}'] = (420, 24, .5)
MOLAS.update({'tras1': (120, 11, .5), 'tras2': (75, 9, .9), 'tras3': (55, 7.5, 1.1), 'capa_t': (150, 13, .6)})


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
# Quanto cada gomo da saia sobe com a coxa: (coxa do mesmo lado, coxa do outro).
SOBE = {'f': (.95, .95), 'd': (1.25, .60), 'l': (1., .20), 'c': (.35, 0)}
DESCE = {'t': (.70, .70), 'c': (1.1, .30), 'l': (.60, 0)}

# Quanto a capa acompanha o giro do braço que está por baixo dela.
CAPA_SEGUE = {'f': .75, 'l': 1.}
CAPA_MAX = 55


class Molas:
    """Cada osso solto tem um peso na ponta, puxado para o repouso e freado."""

    def __init__(self, b, vento=Vector()):
        self.b, self.vento = b, Vector(vento)
        self.ossos = [n for n in b.ordem if n in MOLAS]
        self.p = {}

    def capsulas(self):
        b = self.b
        g = []
        for s in ('_E', '_D'):
            g.append((b.ponto('coxa' + s), b.ponto('canela' + s), .062, 'saia'))
        g.append((b.ponto('coluna', (0, -.052, .44)), b.ponto('peito', (0, -.050, .56)), .104, 'cabelo'))
        g.append((b.ponto('quadril', (0, -.052, .36)), b.ponto('quadril', (0, -.052, .42)), .118, 'cabelo'))
        return g

    def balanco_coxa(self, s):
        """Graus que a coxa está à frente (+) ou atrás (-) da vertical do quadril."""
        b = self.b
        d = b.G['quadril'].to_quaternion().inverted() @ (b.ponto('canela' + s) - b.ponto('coxa' + s))
        return math.degrees(math.atan2(-d.y, -d.z))

    def repouso(self, n, g, cab):
        """Para onde a ponta do osso vai quando nada mexe."""
        b = self.b
        d = b.fim[n] - b.ini[n]
        if n.startswith('saia'):
            gomo, trecho = n[5], n[6]
            lado = n[7:] or '_E'
            perto, outro = self.coxas[lado], self.coxas['_D' if lado == '_E' else '_E']
            ang = 0.
            if gomo in SOBE:
                w = SOBE[gomo]
                ang = max(max(0, perto) * w[0], max(0, outro) * w[1])
                if gomo == 'f' and min(perto, outro) > 0:
                    # Sentada, as duas coxas empurram o meio juntas.
                    ang = max(perto, outro) * (.62 + .36 * min(perto, outro) / max(perto, outro))
            if gomo in DESCE:
                w = DESCE[gomo]
                ang -= max(max(0, -perto) * w[0], max(0, -outro) * w[1])
            # Com a coxa muito alta o pano primeiro sobe por cima dela e depois deita.
            alto = max(0, min(1, (ang - 35) / 45))
            volta = -ang * (.92 + .46 * alto) if trecho == '1' else -ang * (.10 - .50 * alto)
            d = Quaternion(X, math.radians(volta)) @ d
        if n.startswith('capa_') and n[5] in CAPA_SEGUE:
            s = n[6:]
            v0 = b.ini['antebraco' + s] - b.ini['braco' + s]
            v = g.to_quaternion().inverted() @ (b.ponto('antebraco' + s) - b.ponto('braco' + s))
            # Braço solto junto do corpo não leva o pano para dentro.
            e0, e = (x.angle(Vector((0, 0, -1))) for x in (v0, v))
            t = max(0., min(1., (e - e0 * .45) / (e0 * .55)))
            q = v0.rotation_difference(v)
            # O pano escorrega de cima do braço quando ele sobe demais.
            solta = math.radians(CAPA_MAX) / max(q.angle, math.radians(CAPA_MAX), 1e-6)
            d = Quaternion().slerp(q, CAPA_SEGUE[n[5]] * solta * t * t * (3 - 2 * t)) @ d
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

    def passo(self, dt, primeiro=False):
        b = self.b
        caps = self.capsulas()
        self.coxas = {s: self.balanco_coxa(s) for s in ('_E', '_D')}
        for n in self.ossos:
            g = b.G[b.pai[n]]
            cab = g @ b.ini[n]
            rep = self.repouso(n, g, cab)
            if primeiro or n not in self.p:
                self.p[n] = [rep.copy(), Vector()]
            pos, vel = self.p[n]
            rig, freio, peso = MOLAS[n]
            ac = (rep - pos) * rig - (vel - self.vento * peso) * freio * .5 - vel * freio * .5
            if n.startswith('saia'):
                ac -= self.vento * peso * freio * .5 * .65
            vel = vel + ac * dt
            pos = pos + vel * dt
            tipo = 'saia' if n.startswith('saia') else 'capa' if n.startswith('capa') else 'cabelo'
            for a, c, raio, quem in caps:
                if quem != tipo:
                    continue
                e = c - a
                t = max(0, min(1, (pos - a).dot(e) / e.dot(e)))
                q = a + e * t
                r = pos - q
                if r.length < raio and r.length > 1e-6:
                    pos = q + r.normalized() * raio
                    vel *= .6
            comp = (b.fim[n] - b.ini[n]).length
            d = pos - cab
            pos = cab + d.normalized() * comp
            # Trava: nenhuma mecha dobra mais do que isto em relação ao repouso.
            r0 = (rep - cab).normalized()
            ang = r0.angle(pos - cab, 0)
            lim = math.radians(75 if tipo == 'cabelo' else 60 if tipo == 'saia' else 48)
            if ang > lim:
                pos = cab + Quaternion(r0.cross(pos - cab).normalized(), lim) @ r0 * comp
                vel *= .5
            self.p[n] = [pos, vel]
            b.mirar(n, pos)
