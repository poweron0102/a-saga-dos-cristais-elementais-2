"""Pernas de meia creme e sapato de boneca, com uma tira. Lado E; o eixo do pé é x=0 até `no_lugar`."""
from atelie import *
import medidas as M
from partes.placa import placa

PE_ABRE = 4.
A = np.radians([-90, -72, -54, -36, -16, 6, 28, 50, 70, 90, 110, 130, 152, 174, 196, 216, 234, 252])
BOCA_Y, BOCA_LARG = (-.0690, .0340), .0335       # abertura do sapato, vista de cima
BOCA_ALTO = curva([-.069, -.056, -.034, -.010, .012, .034], [.0375, .0405, .0455, .0520, .0575, .0610])
# Perna: altura, meia largura, y da frente, y de trás.
PERNA = np.array([(.330, .030, -.030, .030), (.315, .044, -.046, .046), (.260, .0455, -.048, .047), (.225, .0450, -.0475, .0455), (.205, .0445, -.0475, .0440), (.185, .0440, -.0465, .0440),
                  (.140, .0435, -.0450, .0455), (.105, .0425, -.0440, .0445), (.080, .0385, -.0400, .0405), (.066, .0350, -.0370, .0360)])
TIRA_Y, TIRA_MEIA = -.0400, .0085
CORPO = 10


def oval(a, y, larg, forma):
    e = 2 / forma
    s, c = np.sin(a), np.cos(a)
    return np.stack([larg * np.sign(c) * np.abs(c) ** e, (y[0] + y[1]) / 2 + (y[1] - y[0]) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def boca(a):
    xy = oval(a, BOCA_Y, BOCA_LARG, 2.1)
    return np.c_[xy, BOCA_ALTO(xy[:, 1])]


def no_lugar(V):
    g = np.radians(PE_ABRE)
    x, y = V[..., 0], V[..., 1]
    return np.stack([M.SAPATO['x'] + x * np.cos(g) - y * np.sin(g), x * np.sin(g) + y * np.cos(g), V[..., 2]], -1)


def sapato():
    s, a = M.SAPATO, A
    larg = mistura(s['meia_larg'], .0385, suave(-.35, .8, np.sin(a)))
    fora = oval(a, s['y'], larg, 2.35)
    fora[:, 0] -= .0030 * suave(-.045, -.090, fora[:, 1])
    para_fora = normaliza(fora - (0, -.026))
    anel = lambda sai, z: np.c_[fora + para_fora * sai, np.full(len(a), z)]
    alto, b = s['sola'], boca(a)
    sola = [anel(-.0060, 0.), anel(-.0010, .0018), anel(-.0004, alto - .0018), anel(-.0045, alto + .0004)]
    pe, corpo = anel(-.0036, alto - .0008), []
    for t in (0, .16, .40, .64, .88):
        g = t * np.pi / 2
        q = pe + (b - pe) * np.stack([1 - np.cos(g) ** 1.15] * 2 + [np.sin(g)], -1)
        q[:, :2] += para_fora * .0050 * np.sin(np.pi * t ** .6)
        corpo.append(q)
    dentro = normaliza(b[:, :2] - (0, np.mean(BOCA_Y)))
    corpo += [b + np.c_[dentro * x, np.full(len(a), z)] for x, z in ((.0024, .0002), (.0022, .0036), (-.0012, .0048), (-.0050, -.0030))]
    c = len(a) // 2
    s1 = loft('sola', [no_lugar(r) for r in sola], (True, False), corte=c)
    s2 = loft('corpo', [no_lugar(r) for r in corpo], corte=c)
    n = len(a)
    s1.st[:, 1] = np.r_[np.repeat(np.arange(4), n), 0][s1.L]
    s2.st[:, 1] = np.repeat(np.arange(9), n)[s2.L] + CORPO
    s1, s2 = (q if q.volume() > 0 else q.virar() for q in (s1, s2))
    return junta('sapato_E', [s1, s2], tinta=tinta_sapato, dens=.9, cor=M.COR['sapato'])


def tira(meia):
    """Tira que passa por cima do peito do pé, de uma beira da boca à outra."""
    t = np.linspace(-1, 1, 9)
    y = TIRA_Y + np.array([-1, 0, 1.]) * TIRA_MEIA
    x = .0335 * np.sin(t * np.pi / 2)[:, None] * (1 - .02 * np.array([1, 0, -1.]))
    z = .0400 + (.0215 * np.cos(t * np.pi / 2) ** .75)[:, None] + (y - TIRA_Y) * .55
    G = no_lugar(np.stack([x, np.broadcast_to(y, x.shape), np.broadcast_to(z, x.shape)], -1))
    # Assenta sobre a meia.
    v = meia.bvh()
    for i in range(1, 8):
        alto = max((h[0].z + .0052 - G[i, j, 2] for j in range(3) if (h := v.ray_cast(Vector((*G[i, j, :2], .10 if j < 2 else .085)), Vector((0, 0, -1))))[0] is not None and h[0].z < .072), default=0)
        G[i, :, 2] += max(alto, 0)
    G[1:-1, :, 2] = G[1:-1, :, 2] * .6 + (G[:-2, :, 2] + G[2:, :, 2]) * .2
    return placa('sapato_tira_E', G, .0034, para=(0, 0, 1), tinta=tinta_tira, dens=.9, cor=M.COR['sapato'])


def perna():
    a, aneis = A, []
    for z, w, f, b in PERNA:
        xy = oval(a, (f, b), w, 2.05)
        aneis.append(np.c_[xy[:, 0] + M.SAPATO['x'] - .0005, xy[:, 1], np.full(len(a), z)])
    b, fim = boca(a), aneis[-1]
    b[:, :2] *= .97
    pe = no_lugar(b - (0, 0, .0005))
    aneis += [fim + (pe - fim) * (g, g, h) for g, h in ((.30, .50), (.68, .82))]
    aneis += [pe, no_lugar(np.c_[b[:, :2] * .93, b[:, 2] - .014])]
    return loft('perna_E', aneis[::-1], (True, True), corte=len(a) // 2, tinta=tinta_meia, dens=.7, cor=M.COR['creme'])


def tinta_meia(c):
    r = pintura_base(c, M.COR['creme'], M.COR['creme_claro'], M.COR['creme_escuro'], luz=.4, sombra=.55)
    return dict(cor=mistura(r, hexa(M.COR['creme_escuro']), .35 * suave(.085, .125, c.z)), rug=M.RUG['pano'])


def tinta_sapato(c):
    cor = hexa(M.COR['sapato'])
    corpo = suave(CORPO - 1, CORPO, c.t)
    r = pintura_base(c, cor, M.COR['sapato_claro'], cor * .45, luz=.55 * corpo, sombra=.4)
    sulco = suave(CORPO + .9, CORPO, c.t) * corpo + np.exp(-((c.t - CORPO - 4.9) / .3) ** 2)
    return dict(cor=mistura(r, cor * .5, .6 * np.clip(sulco, 0, 1)), rug=M.RUG['sapato'])


def tinta_tira(c):
    cor = hexa(M.COR['sapato'])
    return dict(cor=pintura_base(c, cor, M.COR['sapato_claro'], cor * .45, luz=.5, sombra=.4), rug=M.RUG['sapato'])


def construir():
    r = []
    m = perna()
    for p in (m, sapato(), tira(m)):
        r += [p, p.espelho()]
    return r
