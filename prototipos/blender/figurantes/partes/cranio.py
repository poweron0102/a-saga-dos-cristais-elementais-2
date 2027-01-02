"""Contas para assentar cabelo, barba e chapéu na cabeça. Direções em graus: a é a volta (0 na frente, 90 no lado E, 180 atrás) e e a altura (0 no centro do crânio, 90 no topo)."""
from atelie import *
import medidas as M
from partes.rosto import Rosto, tinta

R = Rosto('velho')                # o queixo mais largo: o que assenta nele serve em todos
Z = np.array((0, 0, 1.))


def direcao(a, e):
    a, e = np.broadcast_arrays(np.radians(a), np.radians(e))
    return np.stack([np.sin(a) * np.cos(e), -np.cos(a) * np.cos(e), np.sin(e)], -1)


def _dentro(q):
    z = np.clip(q[..., 2], .6226, .9679)
    w, y0, y1 = np.moveaxis(R.aneis(z), -1, 0)
    u, v = np.abs(q[..., 0]) / w, np.abs(q[..., 1] - (y0 + y1) / 2) / ((y1 - y0) / 2)
    e = np.where(q[..., 1] < (y0 + y1) / 2, 2.38, 2.15)
    return (u ** e + v ** e < 1) & (q[..., 2] > .6226) & (q[..., 2] < .9679)


def no_cranio(a, e, sobe=0.):
    """Ponto da cabeça naquela direção, afastado `sobe`."""
    d = direcao(a, e)
    lo, hi = np.zeros(d.shape[:-1]), np.full(d.shape[:-1], .30)
    for _ in range(26):
        m = (lo + hi) / 2
        k = _dentro(M.CENTRO + d * m[..., None])
        lo, hi = np.where(k, m, lo), np.where(k, hi, m)
    return M.CENTRO + d * (lo + sobe)[..., None]


def volta(tab):
    """Curva em graus a partir de pontos (ângulo, valor). Só com ângulos de 0 a 180, os dois lados são iguais."""
    tab = np.asarray(sorted(tab), float)
    f = curva(tab[:, 0], tab[:, 1:])
    if tab[0, 0] >= 0:
        return lambda a: f(np.abs((np.asarray(a, float) + 180) % 360 - 180))[..., 0]
    return lambda a: f((np.asarray(a, float) + 180) % 360 - 180)[..., 0]


def calota(nome, borda, esp, linhas=(0, .12, .3, .5, .7, .87), cols=24, entra=.004, **k):
    """Casca sobre o crânio, da borda ao topo. borda: volta(...) em graus. esp: número ou f(a, t). A borda vira para dentro até a pele."""
    a = np.linspace(0, 360, cols, endpoint=False)
    b = borda(a)
    f = esp if callable(esp) else (lambda a, t: np.full(np.shape(a), float(esp)))
    A = [no_cranio(a, b, -entra), no_cranio(a, b - 1.5, f(a, 0.) * .55)] + [no_cranio(a, b + (90 - b) * t + 2.5 * (t == 0), f(a, t)) for t in linhas]
    A = np.array(A)
    topo = A[-1].mean(0)
    p = loft(nome, A, (False, True), corte=cols // 2, **k).para_fora()
    p.V[-1] = no_cranio(0., 90., float(np.mean(f(a, 1.))))
    p.V[-1, :2] = topo[:2]
    return p


def cortina(nome, angulos, fora, dentro, **k):
    """Cabelo que cai dos lados e atrás: uma seção fechada que dá a volta. fora(a) e dentro(a) -> lista de (raio, z), de cima para baixo."""
    A = []
    for a in angulos:
        d = direcao(a, 0.)
        sec = [*fora(a), *dentro(a)[::-1]]
        A.append([np.array((0, .004, 0)) + d * r + Z * z for r, z in sec])
    return loft(nome, A, (True, True), **k)


def mecha_deitada(nome, pts, larg, esp, n=7, lados=6, forma=1.7, **k):
    """Mecha gorda que corre deitada no crânio. pts: (a, e, quanto sobe)."""
    q = np.array(pts, float)
    P = no_cranio(q[:, 0], q[:, 1], q[:, 2])
    C = trilha(P, n)
    return mecha(nome, P, larg, esp, normaliza(C - M.CENTRO), n=n, volta=lados, forma=forma, **k)


def bola(nome, c, r, cols=10, aneis=6, lombo=0., **k):
    f = np.linspace(0, np.pi, aneis + 2)[1:-1]
    a = np.linspace(0, 2 * np.pi, cols, endpoint=False)
    r = np.broadcast_to(np.asarray(r, float), 3)
    A = [np.stack([np.sin(q) * np.cos(a), np.sin(q) * np.sin(a), np.full(cols, -np.cos(q))], 1) for q in f]
    A = np.array(A)
    if lombo:
        A = A * (1 + lombo * ruido(A, 3.1, 5))[..., None]
    p = loft(nome, np.asarray(c) + A * r, (True, True), **k)
    p.V[-2:] = np.asarray(c) + np.array([(0, 0, -1.), (0, 0, 1.)]) * r
    return p


def por(mat, ps, dens=.6):
    for p in ps:
        p.mat, p.dens = mat, dens
        if p.tinta is None:
            p.tinta = tinta(mat if isinstance(mat, str) else 'pano1')
    return ps


def pares(ps):
    return [q for p in ps for q in (p, p.espelho())]
