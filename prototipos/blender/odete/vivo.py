"""O que é só do rosto da Dona Odete. As chaves de ROSTO estão em comum/expressoes.py."""
import numpy as np

ROSTO = dict()


def formas(m, olhos, boca):
    """Olho fechado: a asa do cílio deita na ponta da linha, e o fecho do canto some dentro dela. Sem isto viravam duas farpas."""
    o, Q = m.OL, m.OL.Q
    c = m.da('cilio_E', m.PC) | m.da('cilio_D', m.PC)
    onde = np.flatnonzero(c)
    pontas = [onde[g] for g in o.pontas_do_cilio(c)]
    for nome, lados, ergue in (('piscar_E', (1,), 0.), ('piscar_D', (-1,), 0.), ('olhos_riso', (1, -1), -.0030)):
        d = olhos[nome]
        for lado in lados:
            do_lado = c & (np.sign(Q[:, 0]) == lado)
            meus = [g for g in pontas if np.sign(Q[g[0], 0]) == lado]
            solto = np.zeros(len(Q), bool)
            for g in meus:
                solto[g] = True
            novo = Q + d
            novo[:, 0] *= lado
            arco = novo[do_lado & ~solto]
            fim = arco[arco[:, 0] > arco[:, 0].max() - .0015].mean(0)              # a ponta de fora da linha
            base = arco[np.abs(arco[:, 0] - (fim[0] - .0130)) < .0030].mean(0)
            meus.sort(key=lambda g: np.abs(Q[g, 0]).max())
            asa, fecho = meus[-1], meus[:-1]
            x = np.abs(Q[asa, 0])
            t = (x - x.min()) / np.ptp(x)
            k = np.linspace(0, 1, 6)
            meio = np.array([Q[asa][np.abs(t - v) < .16].mean(0) * (lado, 1, 1) for v in k])
            meio = np.stack([np.interp(t, k, meio[:, i]) for i in range(3)], 1)
            ponta = fim + (.0085, .0040, ergue - .0008)
            vai = np.where(t[:, None] < .55, base + (fim - base) * (t[:, None] / .55), fim + (ponta - fim) * ((t[:, None] - .55) / .45))
            p = vai + (Q[asa] * (lado, 1, 1) - meio) * (.6, .8, .55)
            p[:, 1] = np.minimum(p[:, 1], m.R.pele(m.R.angulo(p[:, 0], p[:, 2]), p[:, 2])[:, 1] - .0002)
            d[asa] = (p - Q[asa] * (lado, 1, 1)) * (lado, 1, 1)
            for g in fecho:
                q = Q[g] * (lado, 1, 1)
                p = fim + (-.0015, .0012, 0) + (q - q.mean(0)) * .12
                d[g] = (p - q) * (lado, 1, 1)
