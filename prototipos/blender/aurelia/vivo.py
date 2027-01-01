"""O rosto da Aurélia no expressoes.py: o que é só dela."""
import numpy as np

ROSTO = dict()


def formas(m, olhos, boca):
    # A sobrancelha parada já é triste: a forma triste só acentua, e a brava precisa de mais caminho para descer.
    olhos['sobr_triste'] = olhos['sobr_triste'] * .45
    olhos['sobr_brava'] = olhos['sobr_brava'] * 1.45
    dentes_no_lugar(m, boca)


def dentes_no_lugar(m, boca):
    """O raio que recua dentes e língua atrás do lábio passa pela fresta em x = 0 e jogava o ponto do meio 0,1 para trás. Ele volta para o alinhamento dos vizinhos."""
    b = m.b
    for p in [m.fechada, *boca.values()]:
        for parte in (1, 2, 3):
            onde = np.flatnonzero(b.parte == parte)
            d = p[onde, 1] - b.Q[onde, 1]
            meio = onde[(np.abs(b.Q[onde, 0]) < 1e-5) & (d > .03)]
            for i in meio:
                viz = onde[(np.abs(b.Q[onde, 2] - b.Q[i, 2]) < 1e-4) & (np.abs(b.Q[onde, 1] - b.Q[i, 1]) < .004) & (np.abs(b.Q[onde, 0]) > 1e-5)]
                if len(viz):
                    viz = viz[np.argsort(np.abs(b.Q[viz, 0]))[:2]]
                    p[i, 1] = b.Q[i, 1] + (p[viz, 1] - b.Q[viz, 1]).mean()
        g = np.flatnonzero(b.parte == 4).reshape(6, 9)
        sobra = (p[g, 1] - b.Q[g, 1]).min()
        if sobra > .03:                                                  # a língua recua em fileira, então foi inteira
            print('língua longe demais:', round(float(sobra), 3))
