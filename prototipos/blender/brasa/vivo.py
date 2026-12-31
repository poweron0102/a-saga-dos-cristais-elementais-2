"""O que é próprio da Brasa em comum/expressoes.py."""
import numpy as np

ROSTO = dict()


def formas(m, olhos, boca):
    solta_a_bochecha(m, boca)
    fecha_a_asa(m, olhos)


def solta_a_bochecha(m, boca):
    """Com a boca parada, a bochecha fica exatamente onde foi pintada: o puxão do canto achatava o respingo de fuligem."""
    x = np.abs(m.b.Q[:, 0])
    k = m.B.suave((x - .047) / .013) * (m.b.parte == 0)
    volta = (m.b.Q - m.fechada) * k[:, None]
    m.fechada[:] += volta
    for p in boca.values():
        p += volta


def fecha_a_asa(m, olhos):
    """Olho fechado: as duas pontas do canto afinam junto com o arco, e a de baixo se recolhe para dentro da de cima."""
    o = m.OL
    c = np.flatnonzero(m.da('cilio_E', m.PC) | m.da('cilio_D', m.PC))
    base = m.b.Q
    for nome in ('piscar_E', 'piscar_D', 'olhos_riso'):
        d = olhos[nome]
        asa, pontas = {}, o.pontas_do_cilio(np.isin(np.arange(len(base)), c))
        arco = np.setdiff1d(c, c[np.concatenate(pontas)])
        for g in sorted(pontas, key=lambda g: -np.ptp(np.abs(base[c[g], 0]))):
            i = c[g]
            if np.abs(d[i]).max() < 1e-5:
                continue
            p, lado = base[i] + d[i], np.sign(base[i, 0].mean())
            if lado not in asa:                                      # a asa: afina em volta da linha do meio, mais na raiz
                ax = np.abs(p[:, 0])
                t = (ax - ax.min()) / np.ptp(ax)
                meio = np.polyval(np.polyfit(ax, p[:, 2], 2), ax)
                p[:, 2] = meio + (p[:, 2] - meio) * (.45 + .35 * t)
                a = arco[np.sign(base[arco, 0]) == lado]             # e nasce da ponta do arco, não abaixo dela
                a = a[np.argsort(-np.abs(base[a, 0]))[:6]]
                p[:, 2] += ((base[a] + d[a])[:, 2].mean() - p[t < .3][:, 2].mean()) * .9
                asa[lado] = p[t < .5].mean(0)
            else:                                                    # a de baixo: some dentro da asa
                p = asa[lado] + (p - p.mean(0)) * .06 + (0, .0015, 0)
            d[i] = p - base[i]
