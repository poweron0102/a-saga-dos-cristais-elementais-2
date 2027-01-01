"""Placa: pano ou couro com espessura, a partir de uma grade de pontos. Serve para avental, alça, tira, laço e ponta de tecido.

Não é uma parte do corpo: as outras partes importam daqui.
"""
from atelie import *


def normais(G):
    """Normal de cada ponto de uma grade (m, n, 3)."""
    return normaliza(np.cross(np.gradient(G, axis=1), np.gradient(G, axis=0)))


def placa(nome, G, meia_esp, borda=.8, para=None, **k):
    """Placa fechada, com beira redonda, em volta da grade G (linha, coluna, xyz). A grade é a superfície do meio.

    meia_esp: número, ou um valor por linha. borda: quanto a beira avança, em meias espessuras. para: direção aproximada do lado direito.
    st = (coluna, linha), de 0 a 1; no avesso e na beira a linha vem somada de 10. A UV corta na volta do lado direito.
    """
    G = np.asarray(G, float)
    m, n = G.shape[:2]
    N = normais(G)
    if para is not None and (N * np.asarray(para, float)).sum() < 0:
        N = -N
    e = np.broadcast_to(np.asarray(meia_esp, float), (m,))[:, None, None]
    volta = [(0, j) for j in range(n)] + [(i, n - 1) for i in range(1, m)] + [(m - 1, j) for j in range(n - 2, -1, -1)] + [(i, 0) for i in range(m - 2, 0, -1)]
    sai = np.zeros_like(G)
    sai[0] += normaliza(G[0] - G[1])
    sai[-1] += normaliza(G[-1] - G[-2])
    sai[:, 0] += normaliza(G[:, 0] - G[:, 1])
    sai[:, -1] += normaliza(G[:, -1] - G[:, -2])
    beira = np.array([G[p] + sai[p] * e[p[0], 0] * borda for p in volta])
    V = np.vstack([(G + N * e).reshape(-1, 3), (G - N * e).reshape(-1, 3), beira])
    q, F, st = m * n, [], []
    S = np.stack(np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m)), -1).reshape(-1, 2)
    st = np.vstack([S, S + (0, 10), [S[i * n + j] + (0, 10) for i, j in volta]])
    for i in range(m - 1):
        for j in range(n - 1):
            a, b, c, d = i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j
            F += [(a, b, c, d), (q + d, q + c, q + b, q + a)]
    w, cost = len(volta), []
    for t in range(w):
        u = (t + 1) % w
        a, b = volta[t][0] * n + volta[t][1], volta[u][0] * n + volta[u][1]
        F += [(b, a, 2 * q + t, 2 * q + u), (q + a, q + b, 2 * q + u, 2 * q + t)]
        cost.append((a, b))
    return Peca(nome, V, F, st, cost, **k).para_fora()


def tira(pts, larg, cima, n=10, colunas=3, bojo=0.):
    """Grade de uma tira ao longo de pts. larg: meia largura, número ou lista de (t, valor). cima: para onde olha a face larga (uma direção, ou uma por ponto).

    bojo: quanto o meio da tira sobe além das beiras."""
    C = trilha(pts, n)
    cima = np.asarray(cima, float)
    if cima.ndim == 2 and len(cima) != n:
        cima = np.stack([np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(cima)), cima[:, i]) for i in range(3)], 1)
    T, B, N = quadros(C, cima)
    t = np.linspace(0, 1, n)
    w = curva(*zip(*larg))(t) if isinstance(larg, list) else np.full(n, float(larg))
    u = np.linspace(-1, 1, colunas)
    return C[:, None] + B[:, None] * (w[:, None] * u)[..., None] + N[:, None] * (bojo * (1 - u ** 2))[None, :, None]
