"""Manto violeta: um pano grosso que veste o ombro e o braço D, passa por trás do pescoço e entra sob a ombreira E.

As linhas do pano vão da beira da frente do lado D, pelas costas, até a beira do lado E.
"""
from atelie import *
import medidas as M
from partes.chapa import arcos, ouro, pano, placa

LINHAS = [
    (0, [(-.0510, -.0720, .5700), (-.0680, -.0300, .5880), (-.0600, .0320, .5930), (0, .0580, .5900), (.0560, .0360, .5830), (.0660, .0200, .5740), (.0700, .0080, .5660)]),
    (.09, [(-.0620, -.0980, .5400), (-.1060, -.0420, .5530), (-.0960, .0480, .5540), (0, .0760, .5520), (.0760, .0560, .5450), (.0900, .0530, .5360), (.0980, .0480, .5290)]),
    (.20, [(-.0740, -.1190, .4920), (-.1200, -.0500, .4960), (-.1120, .0580, .4960), (0, .0860, .4900), (.0850, .0720, .4900), (.1040, .0620, .4870), (.1130, .0560, .4830)]),
    (.34, [(-.0890, -.1130, .4180), (-.1300, -.0450, .4140), (-.1270, .0640, .4120), (0, .0960, .4100), (.1020, .0830, .4100), (.1290, .0680, .4100), (.1360, .0540, .4100)]),
    (.50, [(-.1350, -.0560, .3140), (-.1790, .0000, .3080), (-.1560, .0820, .3040), (0, .1160, .3000), (.1560, .0800, .3040), (.1830, .0360, .3060), (.1660, .0020, .3100)]),
    (.70, [(-.1770, -.0440, .1960), (-.2130, .0060, .1980), (-.1770, .1000, .2000), (0, .1460, .2000), (.1770, .1000, .2000), (.2130, .0060, .1980), (.1790, -.0400, .1960)]),
    (1., [(-.2000, -.0370, .0360), (-.2390, .0100, .0640), (-.2000, .1230, .0840), (0, .1750, .0940), (.2000, .1230, .0840), (.2390, .0100, .0640), (.2000, -.0370, .0360)])]
_S = arcos([l[0] for l in LINHAS], [l[1] for l in LINHAS])
# Dobras largas e desiguais: lugar na volta, largura e quanto o pano sai (crista) ou entra (vale).
DOBRAS = [(.07, .030, .006), (.15, .035, -.012), (.24, .045, .008), (.335, .035, -.013), (.43, .050, .008), (.545, .040, -.012), (.64, .045, .008), (.735, .035, -.012), (.83, .040, .008), (.91, .030, -.008)]
ESP = lambda d: .0030 + .0030 * suave(.004, .030, d)


def dobra(u, v):
    return sum(h * np.exp(-((u - c) / l) ** 2) for c, l, h in DOBRAS) * suave(.38, 1., v)


def S(u, v):
    P, h = _S(u, v), .01
    d = _S(np.minimum(u + h, 1), v) - _S(np.maximum(u - h, 0), v)
    n = normaliza(np.stack([d[..., 1], -d[..., 0], d[..., 0] * 0], -1))
    n = n * np.where((n * (P - (0, .0, 0))).sum(-1) < 0, -1, 1)[..., None]
    return P + n * dobra(np.asarray(u, float), np.asarray(v, float))[..., None]


def pano_manto():
    p = placa('manto', S, 30, 14, (0, 0, .30), esp=ESP, friso=.0006, raio=.008, borda=[0, .0014, .0060, .0100], tinta=tinta_manto, cor=M.COR['manto'], dens=.75, alisa=3, avesso_fino=True)
    return p


# ---------- manga ----------
# Centro (x, z), meio em y, meia altura, meia fundura e inclinação do eixo, em graus. Modelada no lado E e espelhada.
MANGA = np.array([
    (.0700, .5430, .000, .034, .046, -34), (.0880, .5250, .000, .041, .053, -42), (.1060, .4980, .000, .0475, .060, -49), (.1210, .4700, .000, .0530, .0640, -51), (.1360, .4420, -.001, .0570, .0665, -51), (.1510, .4160, -.002, .0610, .0690, -49),
    (.1660, .3910, -.003, .0640, .0710, -47), (.1780, .3710, -.004, .0660, .0720, -45), (.1815, .3660, -.004, .0670, .0730, -45), (.1835, .3638, -.004, .0725, .0780, -44), (.1950, .3480, -.005, .0745, .0795, -43), (.2040, .3360, -.005, .0745, .0795, -43),
    (.2065, .3330, -.005, .0715, .0765, -43), (.2045, .3355, -.005, .0665, .0715, -43), (.1800, .3680, -.004, .0580, .0630, -45), (.1560, .4070, -.002, .0440, .0480, -48), (.1500, .4170, -.002, .0250, .0250, -48)])
MARCA = [0, .1, .2, .3, .4, .5, .6, .7, .76, .8, .9, 1., 1.06, 1.2, 1.5, 1.9, 2.]


def manga():
    n = 26
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    A = []
    for (x, z, y, h, b, g), m in zip(MANGA, MARCA):
        g = np.radians(g)
        cima = np.array((-np.sin(g), 0, np.cos(g)))                    # perpendicular ao eixo, para o alto e para fora
        onda = .0030 * np.sin(m * 26 + 1.5 * np.cos(a) + 2.2 * np.sin(a)) * suave(.12, .3, m) * suave(.74, .6, m)
        A.append(np.array((x, y, z)) + ((h + onda) * np.cos(a))[:, None] * cima + ((b + onda) * np.sin(a))[:, None] * np.array((0, 1., 0)))
    p = loft('manto_manga_E', A, (True, True), corte=n // 2, tinta=tinta_manga, dens=.85, cor=M.COR['manto']).para_fora()
    p.st = np.stack([np.r_[np.tile(a, len(MARCA)), 0, 0], np.r_[np.repeat(MARCA, n), 0, 2.]], 1)[p.L]
    return p.espelho('manto_manga_D')


def broche():
    """Botão de ouro que prende a beira do manto no peitoral."""
    c, N = np.array((-.0550, -.1050, .5330)), normaliza((-.30, -.93, .20))
    B = normaliza(np.cross(N, (0, 0, 1)))
    C = np.cross(B, N)
    a = np.linspace(0, 2 * np.pi, 16, endpoint=False)
    roda = np.cos(a)[:, None] * B + np.sin(a)[:, None] * C
    A = [c + N * h + roda * r for r, h in ((.0115, -.0160), (.0135, -.0025), (.0130, .0005), (.0108, .0016), (.0088, .0002), (.0070, .0014), (.0036, .0032))]
    p = loft('manto_broche', A, (True, True), tinta=tinta_broche, cor=M.COR['ouro']).para_fora()
    return p


# ---------- pintura ----------
def tinta_broche(c):
    d = c.t
    return ouro(c, .7 * suave(.35, .6, d), .8 * np.exp(-((d - .72) / .06) ** 2))


def tinta_manto(c):
    avesso, d = c.s >= 1000, c.s % 1000
    v = c.t
    h = c.alto_dobra if hasattr(c, 'alto_dobra') else _marca_dobra(c)
    bainha = np.exp(-((d - 9.5) / 1.1) ** 2) * ~avesso
    r = pano(c, 'manto', .60 * np.clip(h, 0, 1) * ~avesso + .30 * suave(9, 5, d) * ~avesso, np.clip(.65 * np.clip(-h, 0, 1) * ~avesso + .62 * avesso + .45 * bainha + .25 * suave(.35, .15, v), 0, 1), luz=.35)
    r['alt'] = -.0007 * bainha
    return r


_U = np.linspace(0, 1, 241)
_Q = np.stack([_S(_U, np.full(241, v)) for v in np.linspace(0, 1, 41)])


def _marca_dobra(c):
    """Altura da dobra (-1 a 1) no ponto do manto mais perto na mesma linha do pano."""
    i = np.clip(np.round(c.t * 40).astype(int), 0, 40)
    h = np.zeros(c.n)
    for k in np.unique(i):
        m = i == k
        P = c.P[m]
        u = np.empty(len(P))
        for j in range(0, len(P), 20000):
            u[j:j + 20000] = _U[((P[j:j + 20000, None] - _Q[k][None]) ** 2).sum(-1).argmin(1)]
        h[m] = dobra(u, c.t[m]) / .010
    return h


def tinta_manga(c):
    m = c.t
    dentro = m > 1.10
    n = ruido(c.P * (1, 1, 1.5), 17, 5)
    # Vincos que descem do ombro e se juntam na dobra do cotovelo.
    vinco = np.exp(-((np.sin(m * 11 + 1.4 * np.cos(c.s) + .8 * n)) / .30) ** 2) * suave(.18, .34, m) * suave(.76, .62, m) * suave(-.35, .3, ruido(c.P, 21, 9))
    emenda = np.exp(-((m - .775) / .016) ** 2)
    r = pano(c, 'manto', (.22 * suave(0, .8, n) + .28 * suave(.79, .84, m) * suave(1.06, 1., m)) * ~dentro, np.clip(.45 * vinco + .70 * emenda + .70 * dentro, 0, 1), luz=.45)
    r['alt'] = -.0016 * vinco - .0008 * emenda
    return r


def construir():
    return [pano_manto(), manga(), broche()]
