"""Roupas de baixo, com o calçado junto. A cintura some dentro do tronco; da barriga para baixo a calça fica por dentro do MOLDE e a saia por fora."""
from atelie import *
import medidas as M
from partes.roupa import *

FORA, DENTRO, ABRE = 9, 3, 118.
SOLA = [(0., 0., -.0960, .0420, .0300, .1160), (.0040, .0040, -.1010, .0470, .0250, .1205), (.0170, .0185, -.1010, .0470, .0250, .1205)]
PE = [(.0190, .0200, -.0975, .0450, .0275, .1180), (.0360, .0400, -.0965, .0480, .0260, .1180), (.0530, .0600, -.0740, .0465, .0270, .1120), (.0760, .0740, -.0500, .0460, .0265, .1095)]
CANO = [(.1100, .1100, -.0505, .0505, .0220, .1145), (.1420, .1420, -.0540, .0540, .0190, .1180)]


def _oval(a, x0, x1, y0, y1, exp=2.3):
    return M.anel((x1 - x0) / 2, y0, y1, a, exp) + ((x0 + x1) / 2, 0)


def bota(cano=CANO, mat='couro', nome='bota'):
    a = np.linspace(0, 2 * np.pi, 10, endpoint=False) + np.pi / 2
    A = []
    for zf, zt, yf, yt, xd, xf in SOLA + PE + cano:
        xy = _oval(a, xd, xf, yf, yt)
        xy[:, 0] -= .0050 * suave(-.02, -.10, xy[:, 1]) * suave(.060, .120, xy[:, 0])
        s = np.clip((xy[:, 1] - yf) / (yt - yf), 0, 1)
        A.append(np.column_stack([xy, zf + (zt - zf) * s]))
    c = A[-1].mean(0)
    A.append(c + (A[-1] - c) * (.84, .84, 1) - (0, 0, .002))
    p = loft(nome + '_E', np.array(A), (True, True), tinta=tinta('couro', .7, lambda c: .55 * suave(.0195, .0165, c.z)))
    return por(mat, pares([p]), .55)


def calca(zs=(.264, .245, .225, .205, .188, .170, .152, .139), dobra=1., cano=CANO, sobe=0.):
    """Calça larga, com o fundo inteiro: bacia e duas pernas numa malha só (a da Brasa, com menos anéis)."""
    n = FORA + DENTRO
    a_quadril = np.radians(np.linspace(-90, 90, FORA))
    a_perna = np.radians(np.r_[np.linspace(-ABRE, ABRE, FORA), np.linspace(ABRE, 360 - ABRE, DENTRO + 2)[1:-1]])
    q, k = curva(M.CALCA[:, 0], M.CALCA[:, 1:]), curva(M.CANELA[:, 0], M.CANELA[:, 1:])
    V, linhas = [], []

    def linha(P):
        i = sum(map(len, V))
        linhas.append(list(range(i, i + len(P))))
        V.append(P)
    alturas = (.400, .370, .340, .310, M.GANCHO_Z)
    for z in alturas:
        w, f, b = q(np.array(z))
        xy = M.anel(w, f, b, a_quadril, 2.3)
        xy[[0, -1], 0] = 0
        linha(np.column_stack([xy, np.full(FORA, z)]))
    f, b = V[-1][0, 1], V[-1][-1, 1]
    y = np.linspace(b, f, DENTRO + 2)[1:-1]
    linhas[-1] += list(range(sum(map(len, V)), sum(map(len, V)) + DENTRO))
    V.append(np.stack([0 * y, y, M.GANCHO_Z - .006 * np.sin(np.linspace(0, np.pi, DENTRO + 2)[1:-1])], 1))
    for i, z in enumerate(zs):
        x0, x1, y0, y1 = k(np.array(max(z, .137)))
        xy = _oval(a_perna, x0, x1, y0, y1, 2.35)
        c = np.array([(x0 + x1) / 2, (y0 + y1) / 2])
        fundo = dobra * .0055 * (np.sin((z - .139) / .066 * 2 * np.pi + 1.2 * np.sin(a_perna)) * .5 + .5) * suave(.24, .20, z)
        if i == len(zs) - 1:
            fundo = fundo * 0 + .010
        xy = xy - normaliza(xy - c) * (fundo * np.ones(n))[:, None]
        linha(np.column_stack([np.maximum(xy[:, 0], .0018), xy[:, 1], np.full(n, z + sobe)]))
    V, F = np.vstack(V), []
    na = len(alturas)
    for i, (p, r) in enumerate(zip(linhas, linhas[1:])):
        F += [(p[j], r[j], r[(j + 1) % n], p[(j + 1) % n]) for j in range(FORA - 1 if i < na - 1 else n)]
    cost = [(p[4], r[4]) for p, r in zip(linhas, linhas[1:])] + [(p[FORA + 1], r[FORA + 1]) for p, r in zip(linhas[na - 1:], linhas[na:])]
    T = len(V)
    meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo = np.arange(2 * T)
    novo[meio + T] = meio
    usa = np.unique(novo)
    acha = np.searchsorted(usa, novo)
    V2 = np.vstack([V, V * (-1, 1, 1)])[usa]
    F2 = [tuple(acha[list(f)]) for f in F + [tuple(i + T for i in f[::-1]) for f in F]]
    p = Peca('calca', V2, F2, None, [(acha[a + d], acha[b + d]) for a, b in cost for d in (0, T)], tinta=tinta('pano1', .8, lambda c: .35 * suave(.004, .0, np.abs(c.x)) * suave(.28, .30, c.z)))
    v = p.V[list(p.F[4])]
    p = p.virar() if np.cross(v[1] - v[0], v[2] - v[0])[0] < 0 else p
    return por('pano1', [p], .6) + bota(cano)


def calca_bota_alta():
    """Calça justa para dentro da bota alta: guardas e gente do campo."""
    alto = [(.1100, .1100, -.0530, .0520, .0210, .1150), (.1500, .1500, -.0620, .0580, .0140, .1215), (.1850, .1850, -.0740, .0640, .0080, .1270), (.2050, .2050, -.0820, .0650, .0050, .1290)]
    r = calca((.264, .245, .225, .208, .195), 0., alto)
    vira = alto[-1]
    a = np.linspace(0, 2 * np.pi, 10, endpoint=False) + np.pi / 2
    xy = _oval(a, vira[4], vira[5], vira[2], vira[3])
    c = np.array([(vira[4] + vira[5]) / 2, (vira[2] + vira[3]) / 2])
    A = [np.column_stack([c + (xy - c) * k, np.full(len(a), z)]) for z, k in ((.176, .94), (.177, 1.035), (.192, 1.06), (.207, 1.045), (.209, .92))]
    p = loft('bota_cano_E', np.array(A), tinta=tinta('couro', .5))
    p = p if p.volume() > 0 else p.virar()
    p.V[:, 0] = np.maximum(p.V[:, 0], .0025)
    return r + por('couro', pares([p]), .5)


def pes(meia_mat='pano2'):
    """Meia e sapato baixo, para debaixo de saia e túnica."""
    a = np.linspace(0, 2 * np.pi, 8, endpoint=False) + np.pi / 2
    A = [np.c_[_oval(a, .068 - w, .068 + w, -.004 - w, -.004 + w, 2.), np.full(8, z)] for z, w in ((.045, .030), (.090, .031), (.140, .036), (.200, .042))]
    meia = loft('perna_E', np.array(A), tinta=tinta(meia_mat, .6))
    meia = meia if meia.volume() > 0 else meia.virar()
    return bota([(.0800, .0780, -.0440, .0430, .0300, .1060)], nome='sapato') + por(meia_mat, pares([meia]), .3)


def _roda(nome, zs, folga, cols, dentro=.050, **k):
    """Saia: casca por fora do molde, com a barra virada para dentro até `dentro` de altura."""
    a = volta_toda(cols)
    A = [M.casca(M.MOLDE, a, z, folga(a, z)) for z in zs]
    z0 = zs[0]
    A = [M.casca(M.MOLDE, a, z0 + dentro, folga(a, z0 + dentro) - .007), M.casca(M.MOLDE, a, z0 + .003, folga(a, z0) - .006)] + A
    p = loft(nome, np.array(A), **k)
    return p if p.volume() > 0 else p.virar()


def saia():
    """Saia rodada até a canela, com pregas."""
    g = lambda a, z: .0030 + .0300 * suave(.34, .09, z) + (.0065 * np.cos(a * 12)) * suave(.33, .16, z)
    p = _roda('saia', (.096, .118, .150, .190, .230, .270, .305, .335, .360, .385), g, 24, tinta=tinta('pano1', .8, lambda c: .55 * (.5 - .5 * np.cos((np.arctan2(c.y + .01, c.x)) * 12 + np.pi * 0)) ** 2 * suave(.34, .20, c.z)))
    p.mat = lambda q, st: 'pano2' if q[2] < .1175 else 'pano1'
    p.dens = .6
    return [p, *pes()]


def tunica():
    """A túnica do Conclave da cintura ao tornozelo, com a barra e a tira da frente douradas."""
    g = lambda a, z: .0040 + .0100 * suave(.34, .06, z) + (.0045 * np.cos(a * 6)) * suave(.30, .10, z)
    p = _roda('saia', (.058, .090, .125, .165, .205, .245, .285, .320, .350, .385), g, 24, tinta=tinta('pano1', .8, lambda c: .40 * (.5 - .5 * np.cos(np.arctan2(c.y + .01, c.x) * 6)) ** 2 * suave(.32, .15, c.z)))
    p.mat = lambda q, st: 'pano2' if q[2] < .0899 else 'pano1'
    p.dens = .6
    tira = chapa('saia_tira', lambda z: 9., (.064, .090, .125, .165, .205, .245, .285, .320, .345), lambda a, z: g(a, z) + .0015, .0040, avesso=0., tab=M.MOLDE, cols=4, tinta=tinta('pano2', .4))
    return [p, *por('pano2', [tira]), *pes('pano1')]


def molde():
    """Só para a simulação: a superfície que as pernas empurram."""
    a = volta_toda(32)
    p = loft('molde', np.array([M.casca(M.MOLDE, a, z) for z in (.052, .09, .13, .17, .21, .25, .29, .32, .345, .385)]), tinta=None)
    p = p if p.volume() > 0 else p.virar()
    return por('pano1', [p], .02)


def construir():
    return {'pernas__calca': calca(), 'pernas__calca_bota_alta': calca_bota_alta(), 'pernas__saia': saia(), 'pernas__tunica': tunica(), 'molde__molde': molde()}
