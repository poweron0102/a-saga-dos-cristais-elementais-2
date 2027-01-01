"""O rosto do Selênio no expressoes.py: o que é só dele.

A barba nasce logo abaixo do lábio. Quando a boca abre, ela desce inteira com o queixo, só as costeletas ficam; o bigode levanta.
De longe é a barba mexendo que se lê, e por isso a abertura é menor que a dos outros.
"""
import numpy as np

# As aberturas dos outros, mais baixas: larg, canto, cima, baixo, queda, bico, extras.
ROSTO = dict(sobr=.80, formas={
    'fala_A': (.0230, .0015, .0075, -.0150, .0050, 0, dict(redonda=.8, cheia=.70, dente=-.0010)),
    'fala_E': (.0255, .0025, .0070, -.0100, .0030, 0, dict(redonda=.8, cheia=.7, dente=-.0012)),
    'fala_O': (.0145, -.0015, .0080, -.0130, .0045, .0025, dict(dente=.0055, lingua=.2)),
    'boca_riso': (.0320, .0070, .0100, -.0170, .0050, 0, dict(redonda=.9, cheia=.8, dente=-.0030)),
    'boca_grito': (.0260, .0005, .0095, -.0190, .0070, 0, dict(redonda=.7, cheia=.6, dente=-.0012)),
    'boca_sorrisao': (.0340, .0085, .0075, -.0110, 0, 0, dict(redonda=1, cheia=.60, dc=0, db=0, lingua=-.2)),
})
# Bigode: quanto sobem o meio, a ponta E e a ponta D, quanto vem à frente e quanto estreita.
BIGODE = {
    'fala_A': (.0045, .0010, .0010, .0006, 1.), 'fala_E': (.0036, .0026, .0026, .0004, 1.), 'fala_I': (.0030, .0036, .0036, .0004, 1.01), 'fala_O': (.0040, -.0006, -.0006, .0024, .965), 'fala_U': (.0018, -.0008, -.0008, .0036, .945),
    'boca_sorriso': (.0012, .0056, .0056, 0, 1.01), 'boca_sorrisao': (.0040, .0075, .0075, .0004, 1.02), 'boca_riso': (.0056, .0085, .0085, .0006, 1.02), 'boca_triste': (-.0004, -.0050, -.0050, 0, .99),
    'boca_grito': (.0054, -.0020, -.0020, .0006, .98), 'boca_dentes': (.0050, .0034, .0034, .0004, 1.01), 'boca_bico': (.0008, -.0010, -.0010, .0028, .955), 'boca_torta': (.0008, .0060, -.0010, 0, 1.)}
FOLGA = .0016                    # quanto a beira da barba desce além do lábio de baixo


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def desce_a_barba(m, p, quanto):
    base = m.fechada
    q = m.da('barba', m.PC)
    x, z = np.abs(base[q, 0]), base[q, 2]
    # A costeleta fica; do canto da boca para o meio e dali para baixo, tudo vai com o queixo.
    fica = suave((x - .060) / .040) * suave((z - .640) / .070)
    p[q] = base[q]
    p[q, 2] -= quanto * (1 - fica)
    p[q, 1] += quanto * .25 * (1 - fica)          # o queixo gira: desce e recua


def bigode(m, p, meio, pe, pd, frente, estreita):
    R, base = m.R, m.fechada
    q = np.isin(m.PC, [m.NOMES.index(n) for n in ('bigode_E', 'bigode_D')])
    a = base[q]
    t = np.clip(np.abs(a[:, 0]) / .1035, 0, 1)
    n = a.copy()
    n[:, 0] *= 1 + (estreita - 1) * t
    n[:, 2] += meio * (1 - t) ** 1.5 + np.where(a[:, 0] > 0, pe, pd) * t ** 1.4
    y = lambda v: R._base(R.angulo(np.abs(v[:, 0]), v[:, 2]), v[:, 2])[:, 1]
    n[:, 1] += y(n) - y(a) - frente * (1 - .5 * t)
    p[q] = n


def formas(m, olhos, boca):
    k = m.b.k
    for nome, p in boca.items():
        _, _, cima, baixo, queda, _, ex = m.OP['formas'].get(nome, m.FORMAS[nome])
        fechada = ex.get('dc', 1) == 0 and baixo > -.005
        desce_a_barba(m, p, 0. if fechada else (-baixo + .45 * queda) * k + FOLGA)
        if nome in BIGODE:
            bigode(m, p, *BIGODE[nome])
