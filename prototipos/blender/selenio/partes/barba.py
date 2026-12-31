"""Barba: uma massa fechada só. Uma grade vai da linha em que ela nasce no rosto até a barra recortada em mechas; as colunas correm com os pelos.

A linha do meio da grade (`meio`) manda na forma; a espessura cresce rápido na beira e some nas pontas.
"""
from atelie import *
import medidas as M
from partes import rosto as R

COLUNAS, FILAS = 30, 20               # por lado; de cima para baixo
# Lado E, por coluna u: onde nasce (x, z) e onde acaba (x, z). Os altos e baixos do fim são as mechas.
U = np.array([0, .10, .21, .32, .40, .47, .58, .70, .79, .865, .93, 1.])
NASCE = np.array([(0, .6945), (.012, .6955), (.026, .6990), (.041, .7050), (.052, .7105), (.061, .7160), (.076, .7270), (.092, .7420), (.1015, .7540), (.108, .7660), (.113, .7770), (.1175, .7880)])
ACABA_E = np.array([(0, .4300), (.0130, .4460), (.0300, .4680), (.0465, .4960), (.0570, .5200), (.0640, .4880), (.0830, .5220), (.0970, .5560), (.1030, .5960), (.1100, .5720), (.1160, .5980), (.1170, .6300)])
ACABA_D = np.array([(0, .4300), (.0120, .4460), (.0275, .4660), (.0430, .4920), (.0530, .5130), (.0610, .4980), (.0800, .5260), (.0955, .5580), (.1015, .5880), (.1095, .5790), (.1155, .6000), (.1170, .6320)])
# Frente vista de lado, no meio, e quanto ela recua para os lados.
FRENTE = curva([.425, .440, .460, .480, .500, .540, .580, .600, .620, .640, .660, .680, .695], [-.1720, -.1800, -.1900, -.1965, -.2000, -.2025, -.2005, -.1970, -.1930, -.1880, -.1810, -.1735, -.1680])
LADO_Y = curva([.42, .50, .56, .60, .64, .70, .76], [-.150, -.135, -.106, -.090, -.080, -.080, -.075])          # y da beira de fora
MEIA_X, EXPO = .1300, 2.35
GROSSO = curva([.43, .47, .52, .60, .68, .74, .79], [.0120, .0215, .0265, .0290, .0250, .0160, .0090])           # meia espessura
# Sulcos: coluna no fim e no começo (com sinal: + é o lado E), largura, fundo, onde começam (0 em cima) e onde o fundo é máximo.
SULCOS = [
    (.400, .31, .032, .0115, .46, .88), (.790, .72, .030, .0095, .34, .82), (-.400, -.34, .034, .0110, .38, .88), (-.790, -.72, .032, .0095, .42, .82),
    (.150, .20, .075, .0040, .14, .50), (-.235, -.15, .055, .0048, .40, .74), (-.600, -.50, .060, .0035, .10, .45)]


def fundo(u, v):
    f = 0.
    for u1, u0, larg, prof, ini, pico in SULCOS:
        c = u0 + (u1 - u0) * v ** 1.2
        f = f + prof * np.exp(-((u - c) / larg) ** 2) * suave(ini, pico, v)
    return f


def frente(x, z):
    """y da frente da barba: elipse larga embaixo; em cima acompanha a pele e fica acima dela."""
    q = np.clip(np.abs(x) / MEIA_X, 0, .985)
    zz = np.clip(z, .425, .695)
    y0 = LADO_Y(z) + .012
    elipse = y0 + (FRENTE(zz) - y0) * (1 - q ** EXPO) ** (1 / EXPO)
    return elipse


def beira(v, u):
    """0 na beira, 1 dentro: quanto da espessura já existe."""
    a = np.clip(v / .16, 0, 1)
    b = np.clip((1 - v) / .22, 0, 1)
    c = np.clip((1 - np.abs(u)) / .13, 0, 1)
    f = lambda t: np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1))
    return f(a) * f(b) ** .9 * f(c)


def barba():
    u = np.linspace(-1, 1, 2 * COLUNAS + 1)
    # As colunas passam exatamente pelas pontas e pelos vãos das mechas.
    chaves = U
    i = np.interp(np.abs(u), np.linspace(0, 1, len(chaves)), chaves)
    fixo = np.sort(np.r_[chaves, np.interp(np.linspace(0, 1, COLUNAS + 1 - len(chaves) + 2)[1:-1], np.linspace(0, 1, len(chaves)), chaves) + 1e-4])
    i = np.interp(np.linspace(0, 1, COLUNAS + 1), np.linspace(0, 1, len(fixo)), fixo)
    for k in chaves:                                    # e a coluna mais perto de cada chave cai nela
        i[np.abs(i - k).argmin()] = k
    u = np.r_[-i[:0:-1], i]
    v = np.r_[0, .035, .08, .14, .21, .285, .36, .43, .50, .565, .63, .69, .745, .80, .85, .895, .93, .96, .985, 1.]
    m, n = len(v), len(u)
    a = np.abs(u)
    s = np.where(u < 0, -1., 1.)
    nas = curva(U, NASCE)(a)
    aca = np.where((u >= 0)[:, None], np.stack([np.interp(a, U, ACABA_E[:, k]) for k in (0, 1)], 1), np.stack([np.interp(a, U, ACABA_D[:, k]) for k in (0, 1)], 1))
    # As beiras das mechas são um pouco barrigudas, não retas.
    vv = v[:, None]
    x = nas[:, 0] + (aca[:, 0] - nas[:, 0]) * vv ** 1.05
    z = nas[:, 1] + (aca[:, 1] - nas[:, 1]) * vv
    x = x + .0085 * np.sin(np.pi * vv ** .85) * a ** 2.5 + .004 * np.sin(np.pi * vv) * suave(.2, .6, a) * suave(1, .7, a)
    x = x * s
    b = beira(vv, u)
    h = GROSSO(z) * b
    f = fundo(u, vv)
    y = frente(x, z) + GROSSO(z) * (1 - b) * .9           # a beira recua até a linha do meio
    # No rosto: a raiz fica dentro da pele e a massa sobe dela.
    pele = R.na_pele(np.clip(x, -.118, .118), np.clip(z, .655, .90))[0][..., 1]
    no_rosto = suave(.655, .700, z)
    sobe = -.0060 + .0215 * suave(0, .16, vv) * (.45 + .55 * suave(1., .72, a)) + .004 * suave(.1, .4, vv)
    y = np.where(no_rosto > 0, mistura(y, np.minimum(pele - sobe, np.where(vv > .1, y, 9.)), no_rosto), y)
    front = np.stack([x, y + f * np.sqrt(b), z], -1)
    tras = np.stack([x * (1 - .02 * b), y + 2 * h + .0004, z], -1)
    # Atrás da parte de cima há a cabeça: o avesso entra nela.
    fr, tr = front.reshape(-1, 3), tras.reshape(-1, 3)
    q = m * n
    F, st = [], []
    for i in range(m - 1):
        for j in range(n - 1):
            F.append((i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1))
    # O avesso tem metade das colunas onde ninguém vê, mas os mesmos pontos de beira: aqui ele usa a grade inteira só nas filas de baixo.
    frente_f = list(F)
    volta = [(0, j) for j in range(n)] + [(i, n - 1) for i in range(1, m)] + [(m - 1, j) for j in range(n - 2, -1, -1)] + [(i, 0) for i in range(m - 2, 0, -1)]
    cols, filas = list(range(0, n, 2)), [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 19]
    V, novo = [fr], {}
    k = q
    for i in filas:
        for j in cols:
            V.append(tr[i * n + j][None])
            novo[(i, j)] = k
            k += 1
    for p, r in zip(filas, filas[1:]):
        for c, d in zip(cols, cols[1:]):
            F.append((novo[(p, c)], novo[(p, d)], novo[(r, d)], novo[(r, c)]))
    # Costura a beira: cada ponto da frente liga ao mais perto do avesso.
    cost = []
    borda_f = [i * n + j for i, j in volta]
    borda_t = [(0, j) for j in cols] + [(i, n - 1) for i in filas[1:]] + [(m - 1, j) for j in cols[-2::-1]] + [(i, 0) for i in filas[-2:0:-1]]
    pos = {p: i for i, p in enumerate(volta)}
    ini = [pos[p] for p in borda_t]
    L = len(volta)
    for a0, b0, p, r in zip(ini, ini[1:] + [L], borda_t, borda_t[1:] + borda_t[:1]):
        lado = [borda_f[t % L] for t in range(a0, b0 + 1)]
        meio_ = len(lado) // 2
        for t in range(len(lado) - 1):
            F.append((lado[t], lado[t + 1], novo[p] if t < meio_ else novo[r]))
        F.append((novo[p], lado[meio_], novo[r]))
    cost = [(borda_f[t], borda_f[(t + 1) % L]) for t in range(L)]
    V = np.vstack(V)
    S = np.zeros((len(V), 2))
    S[:q] = np.stack(np.broadcast_arrays(u, vv), -1).reshape(-1, 2)
    for (i, j), k in novo.items():
        S[k] = (u[j], v[i] + 10)
    p = Peca('barba', V, F, S, cost, tinta=tinta_barba, dens=1.05, cor=M.COR['pelo'])
    return p.para_fora()


def tinta_barba(c):
    k = M.COR
    tras = c.t > 5
    v = c.t - 10 * tras
    r = pintura_base(c, k['pelo'], k['pelo_claro'], k['pelo_escuro'], luz=.6, sombra=.38, mancha=.012, freq=10)
    f = np.clip(fundo(c.s, np.clip(v, 0, 1)) / .0105, 0, 1)
    r = mistura(r, hexa(k['pelo_escuro']), .62 * f ** 1.2)
    # As pontas escurecem um pouco, como no desenho, e o meio da massa clareia.
    r = mistura(r, hexa(k['pelo_escuro']), .30 * suave(.80, 1., v) + .20 * suave(.80, 1., np.abs(c.s)))
    r = mistura(r, hexa(k['pelo_claro']), .35 * suave(.30, .50, v) * suave(.85, .60, v) * (1 - f))
    a = c.cheia('#827C95')          # o avesso fica na sombra e recorta as mechas da frente
    return dict(cor=np.where(tras[:, None], a, r), rug=M.RUG['pelo'], alt=-.0008 * f)


def construir():
    return [barba()]
