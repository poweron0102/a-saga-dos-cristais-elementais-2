"""Barbas e bigodes, assentados no queixo mais largo. Descem com a boca, pelas mesmas formas do rosto."""
from atelie import *
import medidas as M
from partes.cranio import *
from partes.rosto import BOCAS


def no_rosto(x, z, sobe=0.):
    x, z = np.asarray(x, float), np.asarray(z, float)
    P, n = R.na_pele(x, np.clip(z, .632, None))
    P = P + n * np.asarray(sobe, float)[..., None] if np.ndim(sobe) else P + n * sobe
    P[..., 2] = np.where(z < .632, z, P[..., 2])
    return P


def _bigode(nome, pts, larg, esp, sobe=.008):
    """Metade E, do meio do lábio à ponta."""
    q = np.array(pts, float)
    P = no_rosto(q[:, 0], q[:, 1], np.full(len(q), sobe))
    n = R.na_pele(trilha(P, 7)[:, 0], trilha(P, 7)[:, 2])[1]
    return mecha(nome + '_E', P, larg, esp, n, n=7, volta=7, forma=2., ponta=(False, True), tinta=tinta('cabelo', .7))


def _prende(ps, com_boca=True):
    """Formas da boca: o bigode acompanha o lábio de cima, a barba acompanha o queixo."""
    for p in ps:
        p.formas = {}
        x, y, z = p.V.T
        for n, (larg, canto, cima, baixo, queda) in BOCAS.items():
            d = np.zeros_like(p.V)
            if p.nome.startswith('bigode'):
                d[:, 2] = cima * .9 + canto * .5 * np.clip(np.abs(x) / .03, 0, 1.3) ** 2
            else:
                w = suave(.110, .030, np.abs(x)) * suave(-.02, -.08, y) * suave(.690, .660, z)
                d[:, 2] = (baixo * .9 - queda * .3) * w
            if np.abs(d).max() > 1e-5:
                p.formas[n] = d
    return ps


def cheia():
    ang = np.linspace(-80, 80, 17)
    A = []
    for a in ang:
        q = abs(a) / 80
        zt = .6520 + .104 * q ** 2.0 + .010 * np.exp(-((abs(a) - 26) / 12) ** 2)
        onda = .0045 * np.sin(np.radians(a * 9 + 90))
        g = .006 + .024 * (1 - q ** 2.2)
        zb = .586 + .070 * q ** 1.7 + onda
        d = direcao(a, 0.)

        def p(z, sobe):
            e = np.degrees(np.arctan2(z - .8, .135))
            k = no_cranio(a, e)
            k = k - np.array((0, 1, 0)) * (.0060 * np.exp(-((z - .642) / .016) ** 2) * np.exp(-(k[0] / .034) ** 2))
            return k + d * sobe
        pe = p(.640, 0.)
        A.append([p(zt, -.004), p(zt - .002, g * .55), p(zt * .62 + zb * .38, g), np.array((pe[0], pe[1], zb + .022)) + d * g * .9, np.array((pe[0] * .9, pe[1] * .94, zb)) + d * g * .35, np.array((pe[0] * .6, pe[1] * .55 - .010, zb + .030)), p(.645 if zt < .72 else zt - .02, -.008)])
    barba = loft('barba', A, (True, True), tinta=tinta('cabelo', .7, lambda c: .28 * (np.sin(np.degrees(np.arctan2(c.x, -c.y)) * .30 + c.z * 30) * .5 + .5) ** 4 * suave(.72, .66, c.z)))
    big = _bigode('bigode', [(.000, .6845), (.018, .6835), (.036, .6740), (.050, .6590)], [(0, .0085), (.4, .0115), (.8, .0080), (1, .001)], [(0, .008), (.5, .010), (1, .002)], .007)
    return _prende(por('cabelo', [barba, *pares([big])], .5))


def bigode():
    big = _bigode('bigode', [(.000, .6850), (.022, .6835), (.045, .6720), (.064, .6660), (.073, .6720)], [(0, .0095), (.35, .0135), (.75, .0090), (1, .001)], [(0, .009), (.4, .012), (1, .002)], .008)
    return _prende(por('cabelo', pares([big]), .5))


def cavanhaque():
    big = _bigode('bigode', [(.002, .6840), (.018, .6815), (.032, .6720), (.037, .6600)], [(0, .0045), (.4, .0062), (1, .0015)], [(0, .004), (.5, .005), (1, .001)], .004)
    P = no_rosto([0, 0, 0, 0], [.6540, .6400, .6180, .5960], np.array([.002, .007, .012, .006]))
    P[2:, 1] = (-.131, -.126)
    tufo = mecha('barba', P, [(0, .010), (.3, .022), (.7, .016), (1, .001)], [(0, .005), (.4, .013), (.8, .010), (1, .001)], (0, -1, 0), n=7, volta=8, forma=2., tinta=tinta('cabelo', .7))
    return _prende(por('cabelo', [tufo, *pares([big])], .5))


def construir():
    return {'barba__' + f.__name__: f() for f in (cheia, bigode, cavanhaque)}
