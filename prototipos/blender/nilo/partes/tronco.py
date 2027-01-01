"""Tronco: colo e pescoço, camisa creme com decote em V, mangas curtas e o punho azul dobrado.

A camisa é uma grade em volta do corpo: a coluna é o ângulo (0 é +X, -90 graus é a frente) e a linha é a altura na tabela M.CORPO.
"""
from atelie import *
import medidas as M

_tab = curva(np.arange(len(M.CORPO)), M.CORPO)
DECOTE = curva([0, .0045, .0100, .0150, .0230, .0340, .0450, .0560], [.4660, .4740, .4850, .4925, .4965, .5025, .5110, .5400])      # boca da camisa na frente, por |x|
# ---------- mangas ----------
MANGA = np.array([  # vista de frente: x e z do lado de cima, x e z do lado de baixo; y do meio e meia fundura
    (.0600, .5030, .0640, .4300, .0080, .0420), (.0800, .5085, .0850, .4120, .0090, .0465), (.1000, .5078, .1000, .4040, .0100, .0490), (.1130, .5050, .1080, .4005, .0105, .0498), (.1270, .4995, .1150, .3965, .0110, .0500),
    (.1440, .4890, .1230, .3910, .0110, .0498), (.1640, .4735, .1325, .3838, .0110, .0494), (.1850, .4568, .1425, .3755, .0110, .0488), (.2045, .4405, .1525, .3672, .0110, .0478), (.2130, .4310, .1590, .3610, .0110, .0465)])
DOBRA = dict(ini=(.1762, .0110, .4052), fim=(.2122, .0110, .3752), raio=(.0440, .0452), fundo=(.0508, .0516))    # centro das duas bocas do punho; meia altura e meia fundura em cada uma


def corpo(a, u, sai=0.):
    """Parede da camisa: coluna a, linha u da tabela, sai para fora."""
    a, u = np.broadcast_arrays(np.asarray(a, float), np.asarray(u, float))
    zl, zf, zt, W, F, B = np.moveaxis(_tab(np.maximum(u, 0)), -1, 0)
    e = 2 / (2.35 - .30 * suave(6., 9., u))
    c, s = np.cos(a), np.sin(a)
    x = (W + sai) * np.sign(c) * np.abs(c) ** e
    y = (F + B) / 2 + ((B - F) / 2 + sai) * np.sign(s) * np.abs(s) ** e
    z = zl + (np.where(s < 0, zf, zt) - zl) * s * s
    return np.stack([x, y, z], -1)


def ate(a, regra, lo=0., hi=None):
    """Linha u em que cada coluna cruza a borda z = regra(|x|); hi se não cruza."""
    hi = len(M.CORPO) - 1. if hi is None else hi
    u = np.linspace(lo, hi, 500)
    P = corpo(a[:, None], u[None])
    d = P[..., 2] - regra(np.abs(P[..., 0]))
    r = np.full(len(a), hi)
    for i in range(len(a)):
        k = np.flatnonzero((d[i, :-1] < 0) & (d[i, 1:] >= 0))
        if len(k):
            r[i] = np.interp(0, d[i, k[0]:k[0] + 2], u[k[0]:k[0] + 2])
    return r


def coluna(x, u=3.):
    """Ângulo da coluna que passa por x na frente, na linha u."""
    t = np.linspace(-np.pi / 2, 0, 800)
    return np.interp(x, corpo(t, np.full(800, u))[:, 0], t)


def grade(nome, A, marca, cortes=(), **k):
    """loft com a marca (dois números por ponto) no lugar do st. cortes: linhas onde a UV abre."""
    A, marca = np.asarray(A, float), np.asarray(marca, float)
    m, n = A.shape[:2]
    p = loft(nome, A, **k)
    p.st = np.vstack([marca.reshape(-1, 2), np.zeros((len(p.V) - m * n, 2))])[p.L]
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in cortes for j in range(n)}
    return p


def camisa():
    meia = np.r_[-np.pi / 2, coluna(np.array([.0060, .0130, .0205, .0300, .0410, .0530, .0670, .0820]), 5.), np.radians([-22, -5, 14, 34, 52, 71, 90])]
    a = np.r_[meia, np.pi - meia[-2:0:-1]]
    fim = len(M.CORPO) - 1.
    ut = mistura(ate(a, DECOTE), fim - .6, suave(-.55, -.12, np.sin(a)))
    n = len(a)
    linhas = [(0., 0), (.12, 0), (.25, 0), (.38, 0), (.50, 0), (.62, 0), (.73, 0), (.83, 0), (.91, .0004), (.965, .0014), (1., .0006), (1.006, -.0026), (.98, -.0050), (.92, -.0070)]
    A = [corpo(a, .4 + (ut - .4) * t, sai) for t, sai in linhas]
    marca = [np.stack([a, np.full(n, float(i))], 1) for i in range(len(linhas))]
    return grade('camisa', A, marca, corte=len(meia) - 1, cortes=(11,), tinta=tinta_camisa, cor=M.COR['camisa'])


def colo():
    """Do peito, por baixo da camisa, ao pescoço, que some dentro da cabeça: uma peça só."""
    b = np.linspace(0, 2 * np.pi, 24, endpoint=False) + np.pi / 2
    A = [corpo(b, u, -.0046) for u in (4.6, 5.6, 6.6, 7.6)]
    (cx, cy), (rx, ry) = M.PESCOCO['c'], M.PESCOCO['raio']
    for z, dy, k, tomba in ((.5150, 0, 1.06, .0165), (.5230, 0, 1.0, .0150), (.5360, .0010, .985, .0090), (.5650, .0030, 1., 0)):
        A.append(np.stack([cx + rx * k * np.cos(b), cy + dy + ry * k * np.sin(b), np.full(24, z) + tomba * np.sin(b)], 1))
    return loft('colo', A, tinta=tinta_colo, dens=.8, cor=M.COR['pele'])


def manga():
    n = 22
    cima, baixo = (np.stack([MANGA[:, i], MANGA[:, 4], MANGA[:, i + 1]], 1) for i in (0, 2))
    meio, meia, fundura = (cima + baixo) / 2, (cima - baixo) / 2, MANGA[:, 5:6]
    a = np.arange(n) * 2 * np.pi / n
    e = 2 / 2.02
    c, s = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e
    A = meio[:, None] + meia[:, None] * c[None, :, None] - np.array((0, 1, 0)) * (s[None] * fundura)[..., None]
    p = loft('manga_E', A, corte=n // 2, tinta=tinta_manga, cor=M.COR['camisa'])
    return p if p.volume() > 0 else p.virar()


def eixo_dobra():
    ini, fim = np.array(DOBRA['ini']), np.array(DOBRA['fim'])
    T = normaliza(fim - ini)
    N = normaliza(np.array((0, -1, 0)) + T * T[1])
    return ini, T, np.linalg.norm(fim - ini), np.cross(N, T), N


def dobra():
    """O punho: um rolo grosso de pano, com o avesso escuro em volta do braço."""
    ini, T, comp, B, N = eixo_dobra()
    B = B if B[2] > 0 else -B
    n = 24
    a = np.arange(n) * 2 * np.pi / n
    perfil = [  # distância da boca de cima, quanto sai, marca
        (.0080, -.0060, 0), (-.0006, .0000, .02), (.0004, .0034, .08), (.0070, .0054, .2), (.0230, .0052, .5), (.0400, .0044, .82), (.0462, .0024, .95), (.0474, -.0014, 1.), (.0445, -.0056, 1.15), (.0200, -.0100, 1.6)]
    A, marca = [], []
    e = 2 / 2.1
    ca, sa = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e
    for d, sai, m in perfil:
        t = np.clip(d / comp, 0, 1)
        rb, rn = (DOBRA[k][0] + (DOBRA[k][1] - DOBRA[k][0]) * t for k in ('raio', 'fundo'))
        # O pano enrolado não é um cano: ondula de leve.
        onda = .0013 * np.sin(3 * a + .6) * np.sin(np.pi * np.clip(m, 0, 1))
        A.append(ini + T * d + B * ((rb + sai + onda) * ca)[:, None] + N * ((rn + sai + onda) * sa)[:, None])
        marca.append(np.stack([a, np.full(n, m)], 1))
    p = grade('punho_E', A, marca, cortes=(1, 7), corte=n // 2, tinta=tinta_punho, cor=M.COR['punho'])
    return p if p.volume() > 0 else p.virar()


# ---------- pintura ----------
def faixa_macia(d, meia, px=0.):
    return suave(max(meia, 2.4 * px), 0, np.abs(d))


def pano(c):
    return pintura_base(c, M.COR['camisa'], M.COR['camisa_clara'], M.COR['camisa_escura'], luz=.45, sombra=.62)


def tinta_camisa(c):
    r = pano(c)
    bainha = faixa_macia(c.t - 8.1, .42)
    r = mistura(r, hexa(M.COR['camisa_escura']), .30 * bainha + .55 * suave(11., 12.5, c.t))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0005 * bainha)


def tinta_colo(c):
    r = pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], sombra=.45, mancha=.012)
    return dict(cor=mistura(r, hexa(M.COR['pele_sombra']), .62 * suave(.488, .512, c.z)), rug=M.RUG['pele'])


def tinta_manga(c):
    """Uma prega larga na axila, na frente e atrás, onde a manga encontra o corpo."""
    r = pano(c)
    m = np.abs(c.x)
    prega = np.exp(-((m - .1230 - .30 * (c.z - .410)) / .0045) ** 2) * suave(.455, .415, c.z)
    r = mistura(r, hexa(M.COR['camisa_escura']), .45 * prega + .22 * suave(.1, -.9, c.N[:, 2]))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0010 * prega)


def tinta_punho(c):
    cor = M.COR
    r = pintura_base(c, cor['punho'], cor['punho_claro'], cor['punho_escuro'], luz=.55, sombra=.70)
    costura = faixa_macia(c.t - .84, .05)
    r = mistura(r, hexa(cor['punho_escuro']), .50 * costura + .75 * suave(1., 1.3, c.t))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0009 * costura)


def construir():
    mg, db = manga(), dobra()
    return [colo(), camisa(), mg, mg.espelho(), db, db.espelho()]
