"""A forma `largo`: um campo que engorda tudo que veste o corpo. Como é o mesmo campo para todas as peças, quem está por cima continua por cima."""
from atelie import *
import medidas as M

_sx = curva([.05, .15, .25, .33, .38, .43, .48, .53, .57, .605], [.15, .19, .28, .38, .43, .43, .36, .23, .11, 0])
_sy = curva([.05, .15, .25, .33, .38, .43, .48, .53, .57, .605], [.13, .18, .28, .44, .57, .60, .47, .26, .11, 0])
OMBRO, COTOVELO, PULSO = (np.array(M.BRACO[k]) for k in ('ombro', 'cotovelo', 'pulso'))


def tronco(V):
    x, y, z = V.T
    d = np.zeros_like(V)
    d[:, 0] = x * _sx(z)
    yc = -.012
    d[:, 1] = (y - yc) * _sy(z) * np.where(y < yc, 1., .62)
    return d


def braco(V):
    """Engrossa em volta do braço, com a raiz acompanhando o ombro."""
    lado = np.sign(V[:, :1])
    espelha = np.hstack([lado, np.ones_like(lado), np.ones_like(lado)])
    Q = V * espelha
    eixo = np.array([OMBRO - (COTOVELO - OMBRO) * .5, OMBRO, COTOVELO, PULSO])
    melhor, perto, t0 = np.full(len(Q), 9.), np.zeros_like(Q), np.zeros(len(Q))
    for i, (a, b) in enumerate(zip(eixo, eixo[1:])):
        e = b - a
        t = np.clip((Q - a) @ e / e.dot(e), 0, 1)
        p = a + t[:, None] * e
        d = np.linalg.norm(Q - p, axis=1)
        m = d < melhor
        melhor[m], perto[m], t0[m] = d[m], p[m], (i + t)[m]
    k = curva([0, 1, 2, 2.75, 3], [.20, .30, .30, .20, .05])(t0)
    d = (Q - perto) * k[:, None]
    d[:, 0] += .0100 * suave(2.2, .8, t0)
    d[:, 2] += .0030 * suave(2.0, .8, t0)
    return d * espelha


def perna(V):
    """Da virilha para baixo cada perna engorda para fora; acima dela vale o campo do tronco."""
    x, y, z = V.T
    lado = np.where(x >= 0, 1, -1)
    k = curva([0, .07, .13, .20, .28], [.04, .07, .16, .26, .31])(z)
    d = np.zeros_like(V)
    d[:, 0] = lado * np.maximum((np.abs(x) - .030) * k, 0)
    d[:, 1] = (y + .010) * k * .9
    w = suave(.25, .33, z)[:, None]
    return d * (1 - w) + tronco(V) * w


def campo(p):
    n = p.nome.split('_')[0]
    if n in ('tigela', 'caldo', 'colher'):
        return np.zeros_like(p.V)
    if n in ('manga', 'punho', 'mao', 'luva', 'ombreira'):
        return braco(p.V)
    if n in ('calca', 'bota', 'perna', 'sapato'):
        return perna(p.V)
    if n in ('capuz', 'xale', 'capa', 'cachecol'):            # por cima dos ombros: cobre tronco e manga já engordados
        a, b = tronco(p.V), braco(p.V)
        w = suave(.07, .12, np.abs(p.V[:, 0]))[:, None] * suave(.60, .56, p.V[:, 2])[:, None]
        d = a * (1 - w) + (a * .5 + b) * w
        return d + normaliza(p.V * (1, 1, 0)) * (.004 * suave(.605, .56, p.V[:, 2]))[:, None]
    return tronco(p.V)
