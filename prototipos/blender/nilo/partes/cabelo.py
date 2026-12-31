"""Cabelo do Nilo: uma coroa curta atrás e dos lados, da costeleta à nuca, que some dentro da aba do chapéu.

A malha é uma grade entre quatro linhas: a beira da frente, o alto (dentro da aba), a barra e o meio das costas. As colunas
correm do alto à barra, como as mechas, e cada ponto sai da pele conforme a distância até a beira, que fica redonda.
"""
from atelie import *
import medidas as M
from partes import rosto as R

COLUNAS, LINHAS = 34, 11
# Beira da frente, do alto à ponta da costeleta: y e z, vistos de lado.
FRENTE = [(-.1000, .8395), (-.0960, .8150), (-.0860, .7850), (-.0700, .7520), (-.0520, .7260), (-.0390, .7050), (-.0310, .6850), (-.0245, .6700)]
# Barra: da ponta da costeleta, por cima e por trás da orelha, até a nuca. 'l': y e z de lado; 'c': x e z de costas.
BARRA = [('l', -.0245, .6700), ('l', -.0130, .6630), ('l', .0010, .6660), ('l', .0090, .6800), ('l', .0190, .6960), ('l', .0330, .6960), ('l', .0440, .6800), ('l', .0500, .6550), ('l', .0520, .6280), ('l', .0545, .6060),
         ('c', .1420, .5960), ('c', .1270, .5850), ('c', .1100, .5800), ('c', .1040, .5850), ('c', .0850, .5710), ('c', .0640, .5630), ('c', .0560, .5675), ('c', .0330, .5570), ('c', .0100, .5555), ('c', 0., .5600)]
BEIRA = .0170                  # a que distância da beira o cabelo chega à espessura cheia
FUNDO = .0050                  # quanto a beira entra na pele
# Mechas: posição na volta (0 na beira da frente, 1 no meio das costas), meia largura, fundo do sulco, onde começa e acaba (0 no alto, 1 na barra) e quanto anda para trás ao descer
SULCOS = [(.070, .026, .0040, .14, .94, .012), (.165, .018, .0030, .45, 1.1, -.030), (.330, .030, .0036, .06, .70, .090), (.395, .044, .0058, .34, 1.1, .110), (.555, .018, .0024, .02, .46, .075),
          (.590, .050, .0060, .30, 1.1, .130), (.745, .020, .0026, .10, .60, .060), (.790, .044, .0056, .40, 1.1, .100), (.960, .030, .0030, .05, .50, -.030)]


def _ponto(q):
    tipo, u, z = q
    return (R.angulo_de_lado(np.array(u), np.array(z)) if tipo == 'l' else R.angulo_de_tras(np.array(u), np.array(z))).item(), z


def _linha(pts, n, t=None):
    """n pontos numa linha de (ângulo, altura), igualmente espaçados na pele."""
    q = np.array(pts)
    e = trilha(q * (.185, 1), 400) / (.185, 1)
    s = np.linspace(0, 1, 400)
    t = np.linspace(0, 1, n) if t is None else t
    return np.stack([np.interp(t, s, e[:, 0]), np.interp(t, s, e[:, 1])], 1)


def espessura(a, z):
    """Quanto o cabelo cheio sai da pele: mais dos lados, onde sustenta o chapéu, e mais em cima."""
    lado = np.exp(-((np.degrees(a) - 88) / 34) ** 2)
    return .0125 + .0070 * suave(.655, .705, z) + .0085 * lado * suave(.690, .735, z)


def grade():
    """Ângulo e altura de cada ponto (linha, coluna) e a distância dele até a beira."""
    frente = _linha([_ponto(('l', *q)) for q in FRENTE], LINHAS)
    barra_c = [_ponto(q) for q in BARRA]
    barra = _linha(barra_c, COLUNAS)
    v, u = np.linspace(0, 1, LINHAS), np.linspace(0, 1, COLUNAS)
    # O alto começa na beira da frente e vai até o meio das costas; anda junto com a barra.
    s = mistura(u, (barra[:, 0] - barra[0, 0]) / (np.pi - barra[0, 0]), .75)
    alto_a = frente[0, 0] + (np.pi - frente[0, 0]) * s
    # O alto segue o meio da grossura da aba, onde ninguém vê o cabelo acabar.
    c, f, cima = M.eixos_do_chapeu()
    z = np.full(COLUNAS, .80)
    for _ in range(6):
        z = c[2] - (R._base(alto_a, z)[:, 1] - c[1]) * cima[1] / cima[2]
    alto = np.stack([alto_a, z], 1)
    alto[0] = frente[0]
    A = alto[None] + (barra - alto)[None] * v[:, None, None]
    reto = alto[0] + (barra[0] - alto[0]) * v[:, None]
    A += ((frente - reto)[:, None] * ((1 - u) ** 2.5)[None, :, None])
    # Distância até a beira da frente e a barra, medida em alturas do modelo.
    borda = np.vstack([_linha([_ponto(('l', *q)) for q in FRENTE], 60), _linha(barra_c, 220)]) * (.185, 1)
    P = A.reshape(-1, 2) * (.185, 1)
    d = np.full(len(P), 1.)
    for p, q in zip(borda[:-1], borda[1:]):
        e = q - p
        h = np.clip((P - p) @ e / max(e.dot(e), 1e-12), 0, 1)
        d = np.minimum(d, np.linalg.norm(P - p - h[:, None] * e, axis=1))
    return A, d.reshape(LINHAS, COLUNAS)


def sulcos(u, v):
    """Fundo do vinco entre as mechas."""
    f = 0.
    for u0, larg, fundo, ini, fim, anda in SULCOS:
        d = (u - u0 - anda * v) / larg
        f = f + fundo * np.exp(-np.abs(d) ** 1.6) * suave(ini, ini + .18, v) * suave(fim, fim - .20, v)
    return f


def coroa():
    A, d = grade()
    m, n = A.shape[:2]
    P = R.pele(A[..., 0], A[..., 1])
    N = R._normal(R._base, A[..., 0], A[..., 1])
    uu, vv = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m))
    k = np.clip(d / BEIRA, 0, 1)
    redondo = np.sqrt(1 - (1 - k) ** 2)
    sai = espessura(A[..., 0], A[..., 1]) * redondo - FUNDO * (1 - redondo) - sulcos(uu, vv) * redondo
    V = P + N * sai[..., None]
    # O avesso é uma cópia dentro da cabeça: a peça fica fechada.
    dentro = P - N * .0100
    st = np.stack([uu, vv], -1)
    cols = np.concatenate([V, dentro[::-1]], 0)          # volta: de cima a baixo por fora, de baixo a cima por dentro
    marca = np.concatenate([st, st[::-1] + (0, 10)], 0)
    # O outro lado é espelho, com a coluna do meio das costas em comum.
    esq = cols[:, ::-1][:, 1:] * (-1, 1, 1)
    G = np.concatenate([cols, esq], 1).transpose(1, 0, 2)
    S = np.concatenate([marca, marca[:, ::-1][:, 1:]], 1).transpose(1, 0, 2)
    p = loft('cabelo', G, (True, True), corte=0, tinta=tinta_cabelo, dens=.95, cor=M.COR['cabelo'])
    nn = 2 * m
    p.st = np.vstack([S.reshape(-1, 2), [(0, 10), (0, 10)]])[p.L]
    c = G.shape[0]
    p.costura |= {(i * nn + m - 1, (i + 1) * nn + m - 1) for i in range(c - 1)}
    return p.para_fora()


# ---------- pintura ----------
def tinta_cabelo(c):
    cor = M.COR
    v = c.t - 10 * (c.t > 5)
    r = pintura_base(c, cor['cabelo'], cor['cabelo_claro'], cor['cabelo_escuro'], luz=.60, sombra=.50, mancha=.012)
    f = sulcos(c.s, v) / .0050
    r = mistura(r, hexa(cor['cabelo_escuro']), .58 * np.clip(f, 0, 1.1) ** 1.2)
    # Ao lado de cada vinco a mecha pega luz, só do lado de cima.
    luz = sulcos(c.s - .030, v) / .0050
    r = mistura(r, hexa(cor['cabelo_claro']), .50 * np.clip(luz - f, 0, 1))
    r = mistura(r, hexa(cor['cabelo_escuro']), .30 * suave(.62, .555, c.z) + .22 * suave(.76, .80, c.z + .20 * c.y))
    return dict(cor=r, rug=M.RUG['cabelo'], alt=-.0005 * np.clip(f, 0, 1))


def construir():
    return [coroa()]
