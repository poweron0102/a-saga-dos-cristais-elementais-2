"""Caneca de madeira com espuma, acessório de mão. Fica fora de PARTES: exporte com --partes caneca --final --nome odete_caneca.

A origem é o meio da asa, onde a mão segura. A caneca fica de pé (+Z) e o corpo dela vai para a frente (-Y).
"""
from atelie import *
import medidas as M

RAIO, ALTO = .0430, .1020
ASA = .0270                       # do meio da asa à parede
C = np.array((0, -(RAIO + ASA), 0))
BASE, TOPO = -.0510, .0510
TABUAS = 12
AROS = -.0350, .0330


def parede(z):
    """Raio por altura: barriga leve."""
    return RAIO + .0022 * (1 - (z / .051) ** 2)


def girar(perfil, n, fundo=None):
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    r = [(q if fundo is None else q - fundo(a, z)) for q, z in perfil]
    return [C + np.stack([np.cos(a) * x, np.sin(a) * x, np.full(n, z)], 1) for x, (_, z) in zip(r, perfil)]


def corpo():
    junta_ = lambda a, z: .0016 * (np.arange(len(a)) % 3 == 0)
    f = [(RAIO * .80, BASE + .0020), (RAIO * .93, BASE), (parede(-.048), BASE + .0030), *[(parede(z), z) for z in (-.030, 0., .030)], (parede(.048), TOPO - .0030), (RAIO * .965, TOPO), (RAIO * .86, TOPO - .0015), (RAIO * .84, TOPO - .0160)]
    return loft('caneca', girar(f, TABUAS * 3, junta_), (True, True), tinta=tinta_madeira, cor=M.COR['madeira'])


def aro(z0):
    r = parede(z0)
    f = [(r - .0030, -.0066), (r + .0018, -.0062), (r + .0034, -.0040), (r + .0034, .0040), (r + .0018, .0062), (r - .0030, .0066)]
    p = loft('aro', girar([(x, z0 + z) for x, z in f], 32), tinta=tinta_ouro, cor=M.COR['ouro'])
    return p if p.volume() > 0 else p.virar()


def asa():
    y = -ASA
    pts = [(0, y - .010, .0265), (0, y + .006, .0285), (0, -.0055, .0225), (0, 0, 0), (0, -.0055, -.0225), (0, y + .006, -.0285), (0, y - .010, -.0265)]
    return mecha('caneca_asa', pts, .0085, .0072, (0, 0, 1), n=21, volta=12, forma=2.6, ponta=(False, False), tinta=tinta_asa, cor=M.COR['madeira'])


BOLHAS = [(0, 0, .0560, .0310), (.022, .012, .0590, .0215), (-.021, .014, .0600, .0225), (.004, -.024, .0590, .0225), (-.002, .004, .0720, .0230), (.028, -.016, .0540, .0170), (-.028, -.012, .0545, .0180), (.004, .030, .0545, .0170)]
ESCORRE = [(-.026, -.036, .050, .034, .0085), (.040, -.021, .051, .041, .0070)]        # dois pingos na beira: x, y, z de cima, z de baixo, raio


def forma_espuma(P):
    q = P - C
    d = None
    for x, y, z, r in BOLHAS:
        e = elipsoide(q, (x, y, z), (r, r, r * .82))
        d = e if d is None else smin(d, e, .009)
    d = smax(d, .0465 - q[..., 2], .004)
    for x, y, z0, z1, r in ESCORRE:
        d = smin(d, capsula(q, (x * .85, y * .85, z0 + .004), (x, y, z0), r, r), .008)
        d = smin(d, capsula(q, (x, y, z0), (x * 1.05, y * 1.05, z1), r * .85, r), .005)
    return d


def espuma():
    p = volume('espuma', forma_espuma, C + (-.062, -.062, .02), C + (.062, .062, .10), .0026, tris=1100, alisa=2, tinta=tinta_espuma, cor=M.COR['creme'])
    return cortar(p, lambda a, b, n1, n2: (n1[2] > -.1) != (n2[2] > -.1))


# ---------- pintura ----------
def madeira(c):
    k = M.COR
    r = pintura_base(c, k['madeira'], k['madeira_clara'], k['madeira_escura'], luz=.4, sombra=.6, mancha=.03)
    return r


def tinta_madeira(c):
    q = c.P - C
    a = np.degrees(np.arctan2(q[:, 1], q[:, 0])) % 360
    d = np.abs((a + 15) % 30 - 15) / 57.3 * RAIO
    fora = np.hypot(q[:, 0], q[:, 1]) > RAIO * .90
    vao = np.exp(-(d / .0011) ** 2) * fora
    tom = np.sin(np.floor(a / 30) * 2.4) * .10
    r = madeira(c) * (1 + tom)[:, None]
    veio = np.sin((a * .9 + 5 * np.sin(c.z * 60 + np.floor(a / 30))) * 1.1) ** 8
    r = mistura(r, hexa(M.COR['madeira_escura']), np.clip(.75 * vao + .16 * veio * fora, 0, 1))
    return dict(cor=r, rug=M.RUG['madeira'], alt=-.0012 * vao)


def tinta_asa(c):
    return dict(cor=madeira(c), rug=M.RUG['madeira'])


def tinta_ouro(c):
    return dict(cor=pintura_base(c, M.COR['ouro'], '#F0C868', '#8A5C1E', sombra=.6), rug=M.RUG['metal'], metal=1.)


def tinta_espuma(c):
    return dict(cor=pintura_base(c, '#F3E7CE', '#FBF4E4', '#CDB38C', luz=.5, sombra=.6), rug=.55)


def construir():
    return [corpo(), aro(AROS[0]), aro(AROS[1]), asa(), espuma()]
