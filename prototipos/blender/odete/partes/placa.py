"""Placa: pano com espessura, avesso e beira redonda, a partir de uma grade de pontos. As outras partes importam daqui."""
from atelie import *


def normais(G):
    return normaliza(np.cross(np.gradient(G, axis=1), np.gradient(G, axis=0)))


def placa(nome, G, meia_esp, borda=.8, para=None, usa=None, **k):
    """Placa fechada em volta da grade G (linha, coluna, xyz), que é a superfície do meio.

    usa: máscara (linhas - 1, colunas - 1) das casas que existem, para recortes. para: direção aproximada do lado direito.
    st = (coluna, linha), de 0 a 1; no avesso e na beira a linha vem somada de 10. A UV corta na volta do lado direito.
    """
    G = np.asarray(G, float)
    m, n = G.shape[:2]
    usa = np.ones((m - 1, n - 1), bool) if usa is None else usa
    N = normais(G)
    q, Q = m * n, G.reshape(-1, 3)
    frente = [(i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j) for i in range(m - 1) for j in range(n - 1) if usa[i, j]]
    if para is not None and (N * np.asarray(para, float)).sum() < 0:
        N = -N
    N = N.reshape(-1, 3)
    e = np.broadcast_to(np.asarray(meia_esp, float), (m,)).repeat(n)[:, None]
    meias = {(a, b) for f in frente for a, b in zip(f, f[1:] + f[:1])}
    volta = [(a, b) for a, b in meias if (b, a) not in meias]
    centro = {(a, b): Q[list(f)].mean(0) for f in frente for a, b in zip(f, f[1:] + f[:1])}
    sai = np.zeros_like(Q)
    for a, b in volta:
        d = np.cross(Q[b] - Q[a], N[a])
        d = normaliza(d * np.sign(d @ ((Q[a] + Q[b]) / 2 - centro[(a, b)])))
        sai[a] += d
        sai[b] += d
    pts = sorted({a for a, _ in volta})
    pos = {a: 2 * q + i for i, a in enumerate(pts)}
    V = np.vstack([Q + N * e, Q - N * e, Q[pts] + normaliza(sai[pts]) * e[pts] * borda])
    S = np.stack(np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m)), -1).reshape(-1, 2)
    st = np.vstack([S, S + (0, 10), S[pts] + (0, 10)])
    F = [*frente, *[tuple(q + i for i in f[::-1]) for f in frente]]
    for a, b in volta:
        F += [(b, a, pos[a], pos[b]), (q + a, q + b, pos[b], pos[a])]
    return Peca(nome, V, F, st, [e for e in volta], **k).sem_soltos().para_fora()


def tira(pts, larg, cima, n=10, colunas=3, bojo=0.):
    """Grade de uma tira ao longo de pts. larg: meia largura, número ou lista de (t, valor). cima: para onde olha a face larga."""
    C = trilha(pts, n)
    cima = np.asarray(cima, float)
    if cima.ndim == 2 and len(cima) != n:
        cima = np.stack([np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(cima)), cima[:, i]) for i in range(3)], 1)
    T, B, N = quadros(C, cima)
    t = np.linspace(0, 1, n)
    w = curva(*zip(*larg))(t) if isinstance(larg, list) else np.full(n, float(larg))
    u = np.linspace(-1, 1, colunas)
    return C[:, None] + B[:, None] * (w[:, None] * u)[..., None] + N[:, None] * (bojo * (1 - u ** 2))[None, :, None]
