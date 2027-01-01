"""O rosto da Varga no expressoes.py: o que é só dela."""
ROSTO = dict(sobr=.62)                 # a franja passa logo acima: sobrancelha alta não pode sumir nela


def formas(m, olhos, boca):
    # Olho risonho com a linha mais baixa: ela sorri pouco, e a cicatriz de cima, que nasce na pálpebra, esticava o dobro.
    o, np = m.OL, m.np
    X = o.X
    t = np.clip((X - X[0]) / (X[-1] - X[0]), 0, 1)
    z0, z1 = o.z_cantos
    arco = np.clip(1 - ((X - (X[0] + X[-1]) / 2) / (o.larg / 2)) ** 2, 0, 1)
    riso = np.clip(z0 + (z1 - z0) * t + o.alto * .13 * arco, o.L, o.U)
    linha = lambda x: np.interp(x, X, riso)
    olhos['olhos_riso'] = o.palpebra(linha, linha, .62, recua=.0022)
