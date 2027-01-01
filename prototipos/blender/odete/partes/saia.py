"""Saia rodada, com forro, faixa laranja e poucas dobras largas. As dobras só entram: por fora fica a medida, onde o avental encosta."""
from atelie import *
import medidas as M

ARCO = .012                    # quanto a barra sobe dos lados do corpo
FAIXA = (.136, .157)
# Dobras: ângulo na barra (-90 é a frente, 0 o lado E), quanto anda até a cintura, fundura, largura (graus), altura em que nasce e quanto um lado cai mais seco que o outro.
DOBRAS = [(-43, -8, .0270, 14, .350, 1), (-137, 8, .0270, 14, .350, -1), (41, 8, .0260, 14, .350, -1), (139, -8, .0270, 14, .350, 1),
          (2, 0, .0075, 17, .290, 0), (178, 0, .0070, 17, .280, 0), (78, 3, .0060, 15, .270, 0), (108, -3, .0060, 14, .270, 0)]
COLUNAS = 64
ESP = .0065
_r = curva(M.SAIA[:, 0], M.SAIA[:, 1:])


def dobra(a, z):
    """0 fora das dobras, 1 no fundo da mais funda; e quanto o pano entra ali."""
    g, entra = np.degrees(a), 0.
    for ang, anda, fundo, larg, nasce, seco in DOBRAS:
        t = np.clip((nasce - z) / (nasce - .105), 0, 1.05)
        c = ang + anda * (1 - t)
        d = (g - c + 180) % 360 - 180
        w = larg * np.where(d * seco > 0, .42, 1.) if seco else larg
        entra = entra + fundo * t ** .9 * np.exp(-(np.abs(d) / w) ** 1.7)
    return entra


def superficie(a, z, sai=0., lisa=False):
    """a: ângulo; z: altura no pano, antes de a barra subir dos lados."""
    a, z = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float))
    r = _r(z)
    fora = sai - (0 if lisa else dobra(a, z)) - .004 * np.clip((.150 - z) / .045, 0, 1.2) ** 2.2
    xy = M.anel(r[..., 0] + fora, r[..., 1] - fora, r[..., 2] + fora, a, 2.08)
    return np.concatenate([xy, (z + ARCO * np.cos(a) ** 2 * suave(.36, .10, z))[..., None]], -1)


def angulos(n):
    """Colunas mais juntas onde a dobra é seca."""
    a = np.linspace(np.pi / 2, np.pi * 2.5, 1441)
    P = superficie(a, .11)
    d = np.linalg.norm(np.diff(P, axis=0), axis=1)
    T = np.diff(P, axis=0) / d[:, None]
    v = np.r_[0, np.linalg.norm(np.diff(T, axis=0), axis=1)]
    w = np.cumsum(np.r_[0, d * 1.2 + v * .055 + .0002])
    return np.interp(np.arange(n) / n * w[-1], w, a)       # a costura fica atrás


def saia():
    a = angulos(COLUNAS)
    linhas = [(.110, -ESP, 0.), (.0995, -ESP * .8, 0.), (.0985, -ESP * .3, 0), (.1020, 0, 0), (.118, 0, 0), (FAIXA[0], 0, 0), (FAIXA[1], 0, 0), (.190, 0, 0), (.225, 0, 0), (.262, 0, 0), (.300, 0, 0), (.330, 0, 0), (.355, 0, 0), (.380, 0, 0)]
    p = loft('saia', [superficie(a, z, s) for z, s, _ in linhas], tinta=tinta_saia, dens=.85, cor=M.COR['vestido'])
    n = COLUNAS
    i = np.array([f[0] // n for f in p.F]).repeat(4)
    zz = np.array([l[0] for l in linhas])
    g = np.tile(a, len(linhas))[p.L]
    g = np.where(g < np.repeat(g.reshape(-1, 4).max(1), 4) - np.pi, g + 2 * np.pi, g)        # a coluna da costura fecha a volta
    p.st = np.stack([g, zz[p.L // n] + (i == 5)], 1)
    for k in (5, 6):
        p.costura |= {tuple(sorted((k * n + j, k * n + (j + 1) % n))) for j in range(n)}
    f = loft('saia_forro', [superficie(a[::2], z, s) for z, s in ((.110, -ESP - .0002), (.160, -ESP - .003), (.225, -ESP - .003), (.290, -ESP - .003))], (False, True), tinta=tinta_forro, dens=.4, cor=M.COR['vestido_escuro'])
    p = p if p.volume() > 0 else p.virar()
    f = f if f.volume() < 0 else f.virar()
    f.para_dentro = True
    return [p, f]


def tinta_saia(c):
    k = M.COR
    na_faixa = c.t > 1
    z = c.t - na_faixa
    fundo = np.clip(dobra(c.s, z) / .019, 0, 1)
    r = pintura_base(c, mistura(hexa(k['vestido']), hexa(k['vestido_claro']), .5), k['vestido_claro'], k['vestido_escuro'], luz=.5, sombra=.5)
    r = mistura(r, hexa(k['vestido_escuro']), np.clip(.62 * fundo + .30 * suave(.33, .375, z), 0, .9))
    f = mistura(c.cheia(k['faixa']), hexa(k['faixa_escura']), np.clip(.60 * fundo + .3 * (1 - c.ao), 0, 1))
    return dict(cor=np.where(na_faixa[:, None], f, r), rug=M.RUG['pano'])


def tinta_forro(c):
    e = hexa(M.COR['vestido_escuro'])
    return dict(cor=pintura_base(c, e * .85, e, e * .45, sombra=.8), rug=.85)


def construir():
    return saia()
