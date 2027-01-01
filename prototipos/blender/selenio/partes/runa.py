"""Runa luminosa na frente do capuz: um losango com um traço no meio, em relevo gordo assentado no pano."""
from atelie import *
import medidas as M
from partes import capuz as C

ALTO, BAIXO, MEIA, MEIO_Z = .9870, .9330, .0330, .9595          # losango visto de frente
PE = .9210                       # até onde desce o traço
LARGURA, ALTURA, ENTRA = .0052, .0056, .0040          # meia largura do traço, quanto ele sai do pano e quanto entra


def no_capuz(q):
    q = np.asarray(q, float)
    P = C.ate_o_pano(np.stack([q[:, 0], np.full(len(q), .0), q[:, 1]], 1), np.tile((0, -1., 0), (len(q), 1)))
    return P, C.normal(P)


def secao(P, B, N, w, h):
    f = [(-1, -ENTRA), (-1.02, h * .35), (-.62, h * .92), (0, h * 1.05), (.62, h * .92), (1.02, h * .35), (1, -ENTRA)]
    return np.stack([P + B * (w * x)[:, None] + N * y for x, y in f], 1)


def losango():
    cantos = np.array([(0, ALTO), (MEIA, MEIO_Z), (0, BAIXO), (-MEIA, MEIO_Z)])
    lado = 5
    q = np.vstack([a + (b - a) * np.linspace(0, 1, lado, endpoint=False)[:, None] for a, b in zip(cantos, np.roll(cantos, -1, 0))])
    P, N = no_capuz(q)
    n = len(P)
    ida, volta = normaliza(np.roll(P, -1, 0) - P), normaliza(P - np.roll(P, 1, 0))
    B1, B2 = normaliza(np.cross(N, ida)), normaliza(np.cross(N, volta))
    B = normaliza(B1 + B2)
    w = LARGURA / np.maximum((B * B1).sum(1), .5)
    A = secao(P, B, N, w, ALTURA)
    m = A.shape[1]
    F, cost = [], []
    for i in range(n):
        i2 = (i + 1) % n
        F += [(i * m + j, i * m + (j + 1) % m, i2 * m + (j + 1) % m, i2 * m + j) for j in range(m)]
        cost += [(i * m, i2 * m), (i * m + m - 1, i2 * m + m - 1)]
    cost += [(j, (j + 1) % m) for j in range(m)] + [(2 * lado * m + j, 2 * lado * m + (j + 1) % m) for j in range(m)]
    s = np.tile(np.linspace(0, 1, m), n)
    return Peca('runa_losango', A.reshape(-1, 3), F, np.stack([s, 0 * s], 1), cost, tinta=tinta_runa, dens=1.2, cor=M.COR['runa']).para_fora()


def traco():
    z = np.linspace(ALTO - .002, PE, 11)
    P, N = no_capuz(np.stack([0 * z, z], 1))
    B = np.tile((1., 0, 0), (len(z), 1))
    w = LARGURA * .96 * np.where(np.arange(11) == 0, .55, np.where(np.arange(11) == 10, .45, np.where(np.arange(11) == 9, .82, 1)))
    A = secao(P, B, N, w, ALTURA + .0009)
    p = loft('runa_traco', A, (True, True), corte=0, tinta=tinta_runa, dens=1.2, cor=M.COR['runa'])
    return p


def tinta_runa(c):
    cor = c.cheia('#B0188A')
    return dict(cor=cor, rug=.5, emi=hexa(M.COR['runa_luz']))


def construir():
    return [losango(), traco()]
