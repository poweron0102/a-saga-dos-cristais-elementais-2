"""A lira da Íris: uma pende do cinto, a outra aparece na mão em `tocar` e `cantar` (campo `mostra` do corpo.json). Nunca as duas juntas.

No cinto ela gira em volta da travessa, que a alça de couro segura: o peso a puxa, e a saia a empurra para fora. Assim ela nunca entra na coxa.
Eixos dela: u para o lado E de quem a vê de frente, v para cima, w para fora do tampo. A origem é o meio da altura.
"""
import math
from mathutils import Matrix, Quaternion, Vector
import numpy as np
import marionete
import vivo_pano as VP

# ---------- onde ela está no modelo parado: linhas u, v, w (medidas na malha aprovada) ----------
EIXOS = np.array([(.77714, .59233, .21260), (-.36207, .14450, .92088), (.51474, -.79263, .32676)])
CENTRO = np.array((.10800, -.08217, .33500))
TRAVESSA = np.array((0, .039, 0))                          # o pivô, nos eixos dela
PIVO = TRAVESSA @ EIXOS + CENTRO
COSTAS, ACIMA, FUNDO, MEIA = .0130, .032, .113, .062         # costas da tábua, da travessa ao alto e ao fundo, meia largura com folga

# ---------- a mão esquerda que a segura, nos eixos dela: pega o braço do lado E por fora ----------
PEGA = dict(pulso=Vector((.0760, -.0280, -.0380)), dedo=Vector((-.22, .10, .97)).normalized(), palma=Vector((-.95, .05, -.20)).normalized())


def na_mao(J, palma):
    """Matriz da lira no modelo parado, presa à mão E."""
    import poses
    d0, n0 = (Vector(J['ponta']) - Vector(J['pulso'])).normalized(), Vector(palma).normalized()
    R = poses.base3(d0, n0) @ poses.base3(PEGA['dedo'], PEGA['palma']).transposed()
    return Matrix.Translation(Vector(J['pulso']) - R @ PEGA['pulso']) @ R.to_4x4()


# ---------- no cinto ----------
def entra(P, t, v=0.):
    """Quanto a saia passa das costas da lira aberta em t radianos e virada v em volta da alça (um número ou vários). P: pontos da saia vistos do quadril parado."""
    q = (P - PIVO) @ EIXOS.T
    q = q[np.einsum('ij,ij->i', q, q) < (FUNDO + MEIA) ** 2]
    t, v = np.atleast_1d(t)[:, None], np.atleast_1d(v)[:, None]
    u, w = q[:, 0] * np.cos(v) - q[:, 2] * np.sin(v), q[:, 2] * np.cos(v) + q[:, 0] * np.sin(v)
    ao_longo, fora = -q[:, 1] * np.cos(t) + w * np.sin(t), q[:, 1] * np.sin(t) + w * np.cos(t)
    return np.where((np.abs(u) < MEIA) & (ao_longo > -ACIMA) & (ao_longo < FUNDO), fora, -1.).max(1) + COSTAS


def fina(grade, x):
    """A grade do pano com três pontos onde havia um, só na frente e do lado E, em que a lira encosta."""
    L, C = grade.f['linhas'], grade.f['colunas']
    G = x.reshape(L, C, 3)
    G = G[:, :C // 2 + 1]                                   # a coluna 0 é a frente, e a conta vai pelo lado E até as costas
    for eixo in (0, 1):
        n = G.shape[eixo]
        t = np.linspace(0, n - 1, (n - 1) * 3 + 1)
        i = np.minimum(t.astype(int), n - 2)
        k = (t - i).reshape((-1, 1, 1) if eixo == 0 else (1, -1, 1))
        G = np.take(G, i, eixo) * (1 - k) + np.take(G, i + 1, eixo) * k
    return G.reshape(-1, 3)


CORPO = VP.Grade.do_corpo
PESO = 6.0                                                 # gravidade em alturas por segundo ao quadrado
U, V, W = (Vector(e) for e in EIXOS)
TOMBO0 = math.atan2(-U.z, V.z)


def balanca(molas, dt, primeiro):
    b = molas.b
    g = getattr(b, 'saia', None)
    Q = b.G['quadril'].to_quaternion()
    onde = b.G['quadril'] @ Vector(PIVO)
    e = getattr(molas, 'lira', None)
    if e is None or primeiro:
        e = molas.lira = dict(t=0., vt=0., s=0., vs=0., v=0., vv=0., sai=0., onde=onde.copy(), vel=Vector(), ac=Vector())
    vel = (onde - e['onde']) / dt if dt > 1e-3 else Vector()
    ac = (vel - e['vel']) / dt if dt > 1e-3 else Vector()
    e['ac'] = e['ac'].lerp(ac, .15)
    e['onde'], e['vel'] = onde.copy(), vel
    puxa = Vector((0, 0, -PESO)) - Vector([max(-5., min(5., v)) for v in e['ac']]) * .6 + molas.vento * 1.5
    puxa = Q.inverted() @ puxa
    # Para fora: pende a prumo, mas a saia manda quando está na frente. Entre abrir, virar e sair do lugar, o que mexer menos.
    alvo, vira = max(-.6, min(1.35, math.atan2(puxa.dot(W), max(.8, -puxa.dot(V))))), 0.
    P = None
    if g is not None and g.x is not None:
        if not hasattr(g, 'entra0'):
            g.entra0 = entra(fina(g, g.P0), 0.)[0]
        P = fina(g, CORPO(g))
        ts, vs = (m.ravel() for m in np.meshgrid(np.linspace(alvo, 1.35, 14), np.linspace(-.9, .9, 13)))
        i = np.argmin(np.maximum(0, entra(P, ts, vs) - g.entra0) + .045 * (ts - alvo) + .025 * np.abs(vs))
        alvo, vira = float(ts[i]), float(vs[i])
    e['vt'] += ((alvo - e['t']) * 130 - e['vt'] * 13) * dt
    e['t'] = max(-.6, min(1.35, e['t'] + e['vt'] * dt))
    e['vv'] += ((vira - e['v']) * 130 - e['vv'] * 20) * dt
    e['v'] += e['vv'] * dt
    falta = min(.08, max(0., entra(P, e['t'], e['v'])[0] - g.entra0)) if P is not None else 0.
    e['sai'] = max(falta, e['sai'] + (falta - e['sai']) * min(1., 9 * dt))
    # De lado: a alça segura, então balança pouco.
    lado = (math.atan2(puxa.dot(U), max(2., -puxa.dot(V))) - TOMBO0) * .45
    lado = max(-.20, min(.20, lado))
    e['vs'] += ((lado - e['s']) * 110 - e['vs'] * 9) * dt
    e['s'] += e['vs'] * dt
    b.rot['lira1'] = b.giro_lira = Quaternion(V, e['v']) @ Quaternion(U, -e['t']) @ Quaternion(W, e['s'])
    b.sai_lira = Quaternion(V, e['v']) @ (W * math.cos(e['t']) + V * math.sin(e['t'])) * e['sai']
    b.calcular(['lira1'])


NO_CINTO = Matrix.Translation(Vector(CENTRO)) @ Matrix(EIXOS.T.tolist()).to_4x4()


def movida(b):
    """O que a lira do cinto andou e girou, vista do quadril parado."""
    g, p = getattr(b, 'giro_lira', Quaternion()), Vector(PIVO)
    return Matrix.Translation(p + getattr(b, 'sai_lira', Vector())) @ g.to_matrix().to_4x4() @ Matrix.Translation(-p)


def lugar(b):
    """Onde a lira do cinto está agora, no mundo: leva dos eixos dela para lá."""
    return b.G['quadril'] @ movida(b) @ NO_CINTO


def na_saia(b, colunas=(28, 29, 30, 31), linhas=(1.6, 3.6)):
    """Um lugar no pano em cima da coxa direita, no mundo. Eixos: descendo pelo pano, para o lado D dela e para fora."""
    g = getattr(b, 'saia', None)
    if g is None or g.x is None:
        return b.G['quadril']
    X = g.x.reshape(g.f['linhas'], g.f['colunas'], 3)
    fio = lambda c, l: X[int(l), c] * (1 - l % 1) + X[int(l) + 1, c] * (l % 1)
    alto, baixo = (sum(fio(c, l) for c in colunas) / len(colunas) for l in linhas)
    lado = sum(fio(colunas[0], l) - fio(colunas[-1], l) for l in linhas)
    d = VP.unit(baixo - alto)
    n = VP.unit(np.cross(lado, d))
    return Matrix.Translation(Vector(alto)) @ Matrix(np.stack((d, np.cross(n, d), n), 1).tolist()).to_4x4()


CHAO = .021                                                 # a barra é grossa: deitada, a grade fica a esta altura


def no_chao(x, fora, chao=CHAO):
    """De joelhos sobra saia: o que passaria do chão deita para fora. Devolve também quanto sobra em cada ponto."""
    falta = np.maximum(0, chao - x[:, 2])[:, None]
    return np.where(falta > 0, x + fora * (1, 1, 0) * falta + falta * (0, 0, 1), x), falta


def sem_dobra(g, x):
    """Onde sobra pano no chão, cada linha fica para fora da linha de cima, e não mais alta. Sem isto a barra dobra para dentro, sobe e fura a própria saia."""
    L, C = g.f['linhas'], g.f['colunas']
    forte = np.clip(g.sobra.reshape(L, C).max(0) / .03, 0, 1) * .5
    if forte.any():
        x = x.reshape(L, C, 3)
        for l in range(2, L):
            volta = np.minimum(0, ((x[l] - x[l - 1]) * g.rumo.reshape(L, C, 3)[l]).sum(1))
            x[l] -= g.rumo.reshape(L, C, 3)[l] * (volta * forte)[:, None]
            sobe = np.maximum(0, x[l, :, 2] - np.maximum(x[l - 1, :, 2], CHAO))
            x[l, :, 2] = np.maximum(x[l, :, 2] - sobe * 2 * forte, CHAO * 2 * forte)
        x = x.reshape(-1, 3)
    return x


def ligar():
    """Guarda a saia no boneco, para a lira saber onde encostar, e deita no chão o pano que sobra."""
    if getattr(VP.Grade, '_lira', False):
        return
    VP.Grade._lira = True
    passo = VP.Grade.passo

    def novo(self, *a, **k):
        passo(self, *a, **k)
        self.b.saia = self
    VP.Grade.passo = novo
    alvo, bater = VP.Grade.alvo, VP.Grade.bater

    def novo_alvo(self):
        x, fora = alvo(self)
        self.rumo = VP.unit(fora * (1, 1, 0))
        x, self.sobra = no_chao(x, fora)
        return x, fora
    VP.Grade.alvo, VP.Grade.bater = novo_alvo, lambda self, x, fora: sem_dobra(self, bater(self, x, fora))
    # A lira sai do lugar além de girar: quatro pontos dela vão no fim da grade gravada e viram o osso `lira1`, com giro e lugar como os do pano.
    matrizes = VP.Leitor.matrizes

    def com_lira(self, x):
        o, *e = x[-4:]
        c0 = VP.unit(e[0] - o)
        c1 = VP.unit(e[1] - o - c0 * ((e[1] - o) @ c0))
        R, m = np.stack((c0, c1, np.cross(c0, c1)), 1), np.eye(4)
        m[:3, :3], m[:3, 3] = R, o - R @ PIVO
        return {**matrizes(self, x[:-4]), 'lira1': m}
    VP.Leitor.matrizes = com_lira
    VP.Grade.do_corpo = lambda self: np.concatenate((CORPO(self), [list(movida(self.b) @ Vector(p)) for p in (PIVO, *(PIVO + np.eye(3)))]))
