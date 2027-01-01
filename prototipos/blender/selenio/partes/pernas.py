"""Pernas (calça escura, até o quadril) e botas curtas de bico redondo. A bota veio da Brasa, com outras medidas e sem correia."""
from atelie import *
import medidas as M

# Anéis de baixo para cima: z da frente, z de trás, y da frente, y de trás, x de dentro, x de fora.
SOLA = [(0., 0., -.1340, .0670, .0300, .1610), (.0030, .0030, -.1385, .0705, .0235, .1660), (.0190, .0190, -.1400, .0715, .0225, .1675), (.0225, .0225, -.1375, .0700, .0240, .1655)]
PE = [(.0210, .0210, -.1335, .0670, .0260, .1615), (.0350, .0350, -.1360, .0690, .0235, .1630), (.0500, .0500, -.1300, .0685, .0240, .1595), (.0640, .0640, -.1130, .0665, .0250, .1520), (.0760, .0740, -.0880, .0640, .0262, .1440), (.0870, .0830, -.0735, .0625, .0268, .1395)]
CANO = [(.1050, .1010, -.0690, .0620, .0270, .1370), (.1300, .1280, -.0690, .0620, .0270, .1365), (.1480, .1480, -.0680, .0610, .0280, .1355)]
LADOS = 20
PERNA = np.array([  # z, x de dentro, x de fora, y da frente, y de trás
    (.120, .0360, .1260, -.0580, .0520), (.150, .0340, .1270, -.0590, .0530), (.185, .0290, .1260, -.0600, .0540), (.205, .0260, .1260, -.0610, .0540), (.225, .0230, .1255, -.0610, .0550), (.300, .0120, .1220, -.0640, .0600), (.370, .0060, .1100, -.0620, .0580)])


def _oval(a, x0, x1, y0, y1, exp):
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([(x0 + x1) / 2 + (x1 - x0) / 2 * np.sign(c) * np.abs(c) ** e, (y0 + y1) / 2 + (y1 - y0) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def _anel(m, a, exp):
    zf, zt, yf, yt, xd, xf = m
    xy = _oval(a, xd, xf, yf, yt, exp)
    k = suave(-.03, -.13, xy[:, 1])
    xy[:, 0] -= .0090 * k * suave(.085, .165, xy[:, 0])            # o bico fecha para o lado de dentro
    s = np.clip((xy[:, 1] - yf) / (yt - yf), 0, 1)
    return np.column_stack([xy, zf + (zt - zf) * s])


def bota():
    a = np.radians(np.linspace(0, 360, LADOS, endpoint=False) + 90)
    aneis = [_anel(m, a, 2.5) for m in SOLA]
    vao = suave(-.030, -.010, aneis[0][:, 1]) * suave(.030, .015, aneis[0][:, 1])
    aneis[0][:, 2] += .0060 * vao                             # o vão antes do salto
    aneis[1][:, 2] += .0045 * vao
    sola = loft('sola', aneis, (True, True), corte=0)
    sola.st[:, 0] = 10
    cano = loft('cano', [_anel(m, a, 2.45 if i < 4 else 2.25) for i, m in enumerate(PE + CANO)], (True, True), corte=0)
    return junta('bota_E', [sola, cano], tinta=tinta_bota, dens=.8, cor=M.COR['bota'])


def perna():
    a = np.radians(np.linspace(0, 360, 14, endpoint=False) + 90)
    A = [np.column_stack([_oval(a, *m[1:], 2.1), np.full(14, m[0])]) for m in PERNA]
    return loft('perna_E', A, (True, True), tinta=tinta_perna, dens=.4, cor=M.COR['bota'])


def tinta_bota(c):
    k = M.COR
    sola = c.s > 5
    r = pintura_base(c, k['bota'], k['bota_clara'], k['bota_escura'], luz=.45, sombra=.70, mancha=.03, freq=20)
    m = np.abs(c.x)
    bico = np.exp(-((m - .096) / .034) ** 2 - ((c.y + .104) / .028) ** 2 - ((c.z - .060) / .020) ** 2)
    r = mistura(r, hexa(k['bota_clara']), .60 * bico)
    vinco = np.exp(-((c.z - .0850 - .10 * (c.y + .03)) / .0030) ** 2) * suave(.030, -.010, c.y)
    r = mistura(r, hexa(k['bota_escura']), .60 * vinco + .5 * suave(.030, .023, c.z))
    s = pintura_base(c, k['sola'], k['bota'], '#0E0B11', luz=.4, sombra=.6)
    return dict(cor=np.where(sola[:, None], s, r), rug=np.where(sola, .72, M.RUG['bota']), alt=-.0010 * vinco)


def tinta_perna(c):
    return dict(cor=pintura_base(c, M.COR['bota_escura'], M.COR['bota'], '#0E0B11'), rug=.85)


def construir():
    r = []
    for p in (bota(), perna()):
        r += [p, p.espelho()]
    return r
