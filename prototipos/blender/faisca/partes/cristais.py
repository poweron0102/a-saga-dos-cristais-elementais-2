"""Cristais da Faísca: o losango da testa e os três da cauda. Cada faceta tem os próprios pontos, então a quina sai viva.

Vão num objeto só deles, `Cristais`: o jogo troca a cor conforme a história.
"""
from atelie import *
import medidas as M
from partes.util import *
from partes import cabeca as K


def facetas(nome, polis, centro):
    """polis: polígonos planos em 3D. Cada um vira um leque a partir do meio, com st = (0 na quina e 1 no meio, tom da faceta)."""
    V, F, st = [], [], []
    for i, q in enumerate(polis):
        q = np.asarray(q, float)
        c = q.mean(0)
        if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), c - centro) < 0:
            q = q[::-1]
        b = len(V)
        V += [*q, c]
        tom = (i * .618) % 1
        for k in range(len(q)):
            F.append((b + k, b + (k + 1) % len(q), b + len(q)))
            st += [(0, tom), (0, tom), (1, tom)]
    return Peca(nome, V, F, np.array(st), tinta=tinta_cristal, dens=1.4, objeto='Cristais', cor=M.COR['cristal'])


def da_testa():
    z0, z1, w = .6165, .7400, .0375
    P = K.de_frente(np.zeros(2), np.array([z0 + .02, z1 - .02]))
    eixo = normaliza(P[1] - P[0])
    n = normaliza(np.cross((1., 0, 0), eixo))
    n = n if n[1] < 0 else -n
    meio = P.mean(0)
    h = (z1 - z0) / 2 / eixo[2]
    lugar = lambda u, v, s: meio + np.array((1., 0, 0)) * u + eixo * v + n * s
    fora = [(0, h), (w, h * .46), (w, -h * .36), (0, -h), (-w, -h * .36), (-w, h * .46)]
    base = [lugar(u, v, -.020) for u, v in fora]
    borda = [lugar(u, v, .0125) for u, v in fora]
    mesa = [lugar(u * .52, v * .60, .0310) for u, v in fora]
    p = [mesa]
    for i in range(6):
        j = (i + 1) % 6
        p += [[borda[i], borda[j], mesa[j], mesa[i]], [base[i], base[j], borda[j], borda[i]]]
    return facetas('cristal_testa', p + [base], meio)


def prisma(nome, raiz, ponta, r, ombro=.66, gira=0., chato=.85):
    """Prisma de seis lados com ponta de pirâmide, um pouco mais largo no ombro."""
    a, b = np.array(raiz, float), np.array(ponta, float)
    t = normaliza(b - a)
    u = normaliza(np.cross(t, (0, 1., 0) if abs(t[1]) < .8 else (1., 0, 0)))
    v = np.cross(t, u)
    g = np.radians(gira + np.arange(6) * 60)
    volta = lambda f, k: [a + (b - a) * (f + .035 * np.cos(2 * x)) + (u * np.cos(x) + v * np.sin(x) * chato) * r * k for x in g]
    pe, om = volta(0., .74), volta(ombro, 1.)
    p = [pe]
    for i in range(6):
        j = (i + 1) % 6
        # O ombro sobe e desce: cada lado vira dois triângulos planos só quando precisa.
        p += [[pe[i], pe[j], om[j], om[i]], [om[i], om[j], b]]
    return facetas(nome, p, (a + b) / 2)


def tinta_cristal(c):
    # Degradê de cima para baixo, um tom por faceta e a quina clara.
    alto = suave(-.6, .9, c.N[:, 2]) * .45 + .55 * c.t
    r = mistura(c.cheia(M.COR['cristal_escuro']), hexa(M.COR['cristal']), suave(.05, .85, alto))
    r = mistura(r, hexa(M.COR['cristal_claro']), .55 * suave(.6, 1., alto) + .25 * suave(.3, 1., c.s))
    r = mistura(r, hexa(M.COR['cristal_escuro']), .35 * suave(.75, .2, c.ao))
    r = mistura(r, hexa('#C4FFF9'), .55 * suave(.12, .05, c.s))
    return dict(cor=r, rug=M.RUG['cristal'], emi=r * r * .85)


def construir():
    r = [da_testa(), prisma('cristal_cauda_alto', (0, .232, .470), (0, .209, .648), .0440, gira=30)]
    e = prisma('cristal_cauda_E', (.085, .292, .380), (.226, .272, .488), .0490, gira=0)
    return r + [e, e.espelho()]
