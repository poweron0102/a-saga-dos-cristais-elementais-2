"""Chapéu de palha: um corpo só (copa, aba grossa e o forro por dentro) e a faixa marrom por cima.

Tudo é feito no espaço do chapéu, em pé, e só no fim é inclinado por `medidas.CHAPEU`.
"""
from atelie import *
import medidas as M

ESTICA = 1.075          # a copa é mais larga que funda, como a cabeça; no pé ainda mais, no alto menos
LADOS = 48
# Contorno de fora, do alto da copa ao meio do forro: raio na direção da frente, altura, marca (0 a 1 copa, 1 a 2 aba por cima, 2 a 3 beira, 3 a 4 por baixo, 4 a 5 forro)
CONTORNO = np.array([
    (.0300, .1755, .06), (.0640, .1732, .18), (.0960, .1690, .32), (.1210, .1625, .44), (.1385, .1520, .54), (.1490, .1370, .63), (.1575, .1160, .73), (.1660, .0900, .84), (.1745, .0660, .93), (.1880, .0195, 1.),
    (.2250, .0198, 1.25), (.2700, .0198, 1.62), (.3140, .0196, 1.94), (.3225, .0150, 2.15), (.3262, .0040, 2.45), (.3259, -.0080, 2.70), (.3205, -.0170, 2.90), (.3110, -.0196, 3.02),
    (.2650, -.0198, 3.40), (.2150, -.0198, 3.80), (.1860, -.0196, 4.), (.1760, .0000, 4.15), (.1640, .0600, 4.45), (.1400, .1180, 4.75), (.0800, .1460, 4.95)])
FAIXA = np.array([(.1840, .0150), (.1985, .0190), (.1990, .0260), (.1955, .0400), (.1860, .0600), (.1822, .0655), (.1780, .0672), (.1700, .0640)])
ONDA_ABA = .0016           # a palha não é um disco de máquina
TRANCA_LARGA = .0205       # largura de cada volta da palha trançada


def _rodada(tab):
    a = np.linspace(0, 2 * np.pi, LADOS, endpoint=False)
    r, w = tab[:, 0:1], tab[:, 1:2]
    estica = np.where(r > .2, 1 + (ESTICA - 1) * np.clip((.33 - r) / .13, 0, 1) + .012 * np.clip((r - .2) / .12, 0, 1), ESTICA)
    estica = estica + np.where(r < .2, .035 - .065 * suave(.06, .15, w), 0) * (w > .012)
    onda = ONDA_ABA * suave(.20, .32, r) * (np.sin(2 * a + .7) + .6 * np.sin(3 * a + 2.))
    C, X = M.eixos_do_chapeu(), np.array((1., 0, 0))
    centro, frente, cima = C
    return centro + (r * estica * np.cos(a))[..., None] * X - (r * np.sin(a))[..., None] * frente + (w + onda)[..., None] * cima


def local(P):
    """Raio, altura e lado (x) no espaço do chapéu."""
    c, f, u = M.eixos_do_chapeu()
    d = P - c
    return np.hypot(d[..., 0] / ESTICA, d @ f), d @ u, d[..., 0]


def copa():
    p = loft('chapeu', _rodada(CONTORNO), (True, True), corte=LADOS // 4, tinta=tinta_palha, dens=1.0, cor=M.COR['palha'])
    marca = np.r_[np.repeat(CONTORNO[:, 2], LADOS), 0., 5.]
    p.st[:, 1] = marca[p.L]
    # A UV abre no pé da copa, nas duas quinas da beira e no forro.
    for i in (9, 12, 17, 20):
        p.costura |= {tuple(sorted((i * LADOS + j, i * LADOS + (j + 1) % LADOS))) for j in range(LADOS)}
    return p


def faixa():
    p = loft('chapeu_faixa', _rodada(FAIXA), corte=LADOS // 4, tinta=tinta_faixa, dens=.8, cor=M.COR['faixa'])
    p.st[:, 1] = np.repeat(np.arange(len(FAIXA)) / (len(FAIXA) - 1), LADOS)[p.L]
    return p if p.volume() > 0 else p.virar()


# ---------- pintura ----------
_c = CONTORNO
_caminho = curva(np.r_[0, _c[:, 2], 5], np.r_[0, np.cumsum(np.r_[_c[0, 0], np.linalg.norm(np.diff(_c[:, :2], axis=0), axis=1)]), 1.10])


def trancado(c):
    """Voltas largas de palha, como um rolo costurado em espiral: cada uma é um gomo raso. Devolve de 0 no vinco a 1 no alto, e o número da volta."""
    s = _caminho(np.clip(c.t, 0, 5)) / TRANCA_LARGA
    n = np.floor(s)
    return np.sin(np.pi * (s - n)) ** .8, n


def tinta_palha(c):
    cor = M.COR
    r = pintura_base(c, cor['palha'], cor['palha_clara'], cor['palha_escura'], luz=.55, sombra=.60, mancha=.02, freq=9)
    gomo, n = trancado(c)
    forro, baixo = suave(3.98, 4.1, c.t), suave(2.85, 3.0, c.t)
    # Cada volta tem um tom um pouco diferente, em trechos largos.
    ang = np.arctan2(c.x, -(c.y - M.CHAPEU['c'][1]))
    tom = .5 + .5 * np.sin(n * 2.4 + 2 * ang + 1.3 * np.sin(n * 1.7))
    r = mistura(r, hexa(cor['palha_clara']), .22 * tom * (1 - baixo))
    r = mistura(r, hexa(cor['palha_escura']), .10 * (1 - tom))
    r = mistura(r, hexa(cor['palha_escura']), .26 * suave(.70, .0, gomo))
    r = mistura(r, hexa(cor['palha_baixo']), .60 * baixo)
    r = mistura(r, hexa('#7A5228'), .55 * forro)
    pe = np.exp(-((c.t - 1.) / .10) ** 2)
    r = mistura(r, hexa(cor['palha_escura']), .35 * pe)
    return dict(cor=r, rug=M.RUG['palha'], alt=.0015 * gomo)


def tinta_faixa(c):
    cor = M.COR
    r = pintura_base(c, cor['faixa'], cor['faixa_clara'], cor['faixa_escura'], luz=.55, sombra=.65, mancha=.03)
    r = mistura(r, hexa(cor['faixa_clara']), .45 * np.exp(-((c.t - .74) / .07) ** 2))
    r = mistura(r, hexa(cor['faixa_escura']), .40 * suave(.30, .12, c.t))
    return dict(cor=r, rug=M.RUG['faixa'])


def construir():
    r = [copa(), faixa()]
    for p in r:
        p.objeto = 'Chapeu'
    return r
