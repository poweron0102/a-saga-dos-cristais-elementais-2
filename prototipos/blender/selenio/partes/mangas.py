"""Mangas em sino: ocas, com barra dourada, avesso escuro e fundo fechado no antebraço."""
from atelie import *
import medidas as M
from partes import pano

COLUNAS = 32
# Contorno visto de frente: alto (x, z), baixo (x, z), y do meio e meia fundura. A última fila é a boca.
MANGA = np.array([
    (.050, .6260, .055, .5150, -.002, .0400), (.105, .6330, .092, .5010, -.003, .0530), (.1500, .6210, .1170, .4970, -.004, .0610), (.1920, .5830, .1330, .4830, -.005, .0630), (.2320, .5440, .1500, .4560, -.006, .0640),
    (.2700, .5130, .1680, .4200, -.0065, .0670), (.3030, .4870, .1850, .3830, -.0065, .0720), (.3190, .4750, .1965, .3580, -.0065, .0750), (.3375, .4615, .2085, .3340, -.0065, .0775)])
T = (0, .5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 4.5, 5, 5.5, 6.1, 6.7)          # filas do direito até a barra, em linhas da tabela
EXPO = 2.15
# Pregas ao comprido: ângulo (graus: 0 é o alto, 90 a frente, 180 embaixo), fundo na boca, fila em que nasce e meia largura.
PREGAS = [(62, .0060, 3.0, 16), (128, .0085, 1.6, 15), (-55, .0065, 3.4, 16), (-122, .0085, 1.8, 15)]
COTOVELO = [(158, 3.6, .0050, .55, 40), (170, 2.7, .0045, .45, 38)]          # dobras curtas por baixo: ângulo, fila, fundo, meia largura em filas e em graus


def entra(a, t):
    f = 0.
    for a0, prof, nasce, larg in PREGAS:
        d = (a - a0 + 180) % 360 - 180
        f = f + prof * np.exp(-(d / larg) ** 2) * suave(nasce, 8, t)
    for a0, t0, prof, lt, la in COTOVELO:
        d = (a - a0 + 180) % 360 - 180
        f = f + prof * np.exp(-(d / la) ** 2 - ((t - t0) / lt) ** 2)
    return f


_tab = curva(np.arange(len(MANGA)), MANGA)


def fila(a, t, dentro=0., avanca=0.):
    """Pontos da fila t, no ângulo a (graus). avanca: quanto anda ao longo do braço, para fora da boca."""
    xa, za, xb, zb, y, fund = _tab(np.asarray(min(t, 8.), float))
    alto, baixo = np.array((xa, y, za)), np.array((xb, y, zb))
    meio, meia = (alto + baixo) / 2, (alto - baixo) / 2
    r = np.radians(a)
    e = 2 / EXPO
    c, s = np.sign(np.cos(r)) * np.abs(np.cos(r)) ** e, np.sign(np.sin(r)) * np.abs(np.sin(r)) ** e
    k = np.linalg.norm(meia)
    f = entra(a, t) + dentro
    u = normaliza(meia)
    eixo = normaliza(np.array((u[2], 0, -u[0])))
    P = meio + u * (c * k)[:, None] - np.array((0, 1., 0)) * (s * fund)[:, None]
    n = normaliza(u * (c / k)[:, None] - np.array((0, 1., 0)) * (s / fund)[:, None])
    return P - n * f[:, None] + eixo * avanca


def manga():
    a = np.arange(COLUNAS) * 360 / COLUNAS
    A = [fila(a, t) for t in T]
    b = len(A)                       # a barra dourada começa aqui
    A += [fila(a, 6.73, -.0022), fila(a, 7.35, -.0030), fila(a, 7.92, -.0022), fila(a, 8, .0010, .0022), fila(a, 8, .0055, .0004), fila(a, 7.75, .0062)]
    fim = len(A) - 1
    A += [fila(a, t, d) for t, d in ((6.4, .0080), (5.0, .0110))]
    # O fundo encosta no braço.
    c = np.array(M.BRACO['cotovelo']) + (.006, 0, -.005)
    q = fila(a, 4.4, .012)
    A.append(c + normaliza(q - c) * .020)
    p = pano.aneis('manga_E', A, (True, True), cortes=(b - 1, fim), corte=COLUNAS // 2, tinta=tinta_manga, dens=.9, cor=M.COR['roxo'])
    t = np.array([*T, 6.73, 7.35, 7.92, 8, 8, 7.75, 6.4, 5., 4.])
    n = len(T) - 1
    q = p.st[:, 1]
    p.st = np.stack([p.st[:, 0] * 360 / COLUNAS, np.interp(q, np.arange(len(t)), t)], 1)
    i = 0
    for f in p.F:                    # a barra soma 10, o avesso soma 20
        r = q[i:i + len(f)]
        p.st[i:i + len(f), 1] += 20 if r.min() >= fim else 10 if r.min() >= n else 0
        i += len(f)
    return p


def tinta_manga(c):
    pano.alivia_axila(c)
    dentro, na = c.t >= 21, (c.t > 9) & (c.t < 21)
    t = c.t - 20 * dentro - 10 * na
    f = np.clip(entra(c.s, t) / .0085, 0, 1)
    baixo = suave(105, 165, np.abs((c.s + 180) % 360 - 180))
    r = pano.roxo(c, luz=.40, sombra=.60, fundo=np.clip(.75 * f + .30 * baixo, 0, 1), crista=.35 * suave(3, 6, t) * suave(60, 15, np.abs((c.s + 180) % 360 - 180)))
    beira = np.minimum(np.abs(t - 6.76), np.abs(8 - t)) * .024
    o = pano.ouro(c, beira, fundo=.55 * f + .15 * baixo)
    s = pano.junto(c, na, o, r)
    e = pano.avesso(c)
    s['cor'] = np.where(dentro[:, None], e['cor'], s['cor'])
    s['rug'] = np.where(dentro, .92, s['rug'])
    return s


def construir():
    m = manga()
    return [m, m.espelho()]
