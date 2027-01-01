"""Túnica: um pano só, da gola (dentro do capuz) à barra dourada, com pregas largas e forro."""
from atelie import *
import medidas as M
from partes import pano

COLUNAS = 80
BARRA_Z, FAIXA_Z = .0890, .1290           # beira de baixo e alto da barra dourada
ESPESSURA = .0065
FILAS = (.150, .185, .225, .270, .315, .360, .400, .440, .475, .505, .530, .555, .580, .605, .625, .645)
FILAS_FORRO = (.125, .185, .270, .360)
ARCO = .0130                      # quanto a barra sobe dos lados do corpo
# Vales das pregas: ângulo na barra (graus; -90 é a frente, 90 as costas), ângulo no alto, profundidade na barra, altura em que nasce, meia largura na barra (graus).
VALES = np.array([
    (90, 90, .0110, .575, 6.0), (59, 74, .0200, .470, 11.5), (124, 107, .0205, .485, 12.0), (20, 30, .0150, .420, 10.0), (159, 150, .0140, .400, 10.5),
    (-15, -22, .0125, .360, 10.0), (-167, -159, .0130, .380, 9.0), (-44, -54, .0135, .400, 9.5), (-134, -125, .0125, .370, 10.5), (-71, -75, .0070, .270, 7.0), (-101, -99, .0065, .290, 8.0)])


def vale(a, z):
    """Quanto o pano entra (em alturas) e o maior fundo relativo, de 0 a 1. a em graus."""
    f, r = 0., 0.
    for a0, a1, prof, nasce, larg in VALES:
        t = np.clip((nasce - z) / (nasce - BARRA_Z), 0, 1.1)
        c = a1 + (a0 - a1) * t
        d = (np.asarray(a) - c + 180) % 360 - 180
        w = larg * (.55 + .45 * t)
        k = np.exp(-(d / w) ** 2) * (.25 * suave(0, .10, t) * suave(1.05, .3, t) + t ** .9)
        f = f + prof * k
        r = np.maximum(r, k * prof / .0185)
    return f, r


def crista(a, z):
    f = 0.
    for a0, a1, prof, nasce, larg in VALES:
        t = np.clip((nasce - z) / (nasce - BARRA_Z), 0, 1.1)
        d = (np.asarray(a) - (a1 + (a0 - a1) * t) + 180) % 360 - 180
        f = np.maximum(f, np.exp(-((np.abs(d) - 1.9 * larg) / (.75 * larg)) ** 2) * t * prof / .0185)
    return f


def superficie(a, z, dentro=0.):
    a, z = np.broadcast_arrays(np.asarray(a, float), np.asarray(z, float))
    P = M.contorno(M.TUNICA, np.radians(a), np.maximum(z, .088), 2.15)
    c = np.stack([0 * z, 0 * z - .012, z], -1)
    f, _ = vale(a, z)
    n = normaliza((P - c) * (1, 1, 0))
    forca = 1 if dentro < .004 else .8
    # A prega entra e o resto do pano sai um pouco, para a silhueta não encolher.
    P = P - n * (f * forca - .0030 * suave(.40, .12, z) + dentro)[..., None]
    P[..., 2] = z + (ARCO * np.cos(np.radians(a)) ** 2 + .08 * f) * suave(.36, BARRA_Z, z)
    return P


def colunas():
    """Mais colunas onde a barra é mais curva."""
    fino = np.linspace(0, 360, 2001)
    P = superficie(fino, BARRA_Z)
    d = np.diff(P, axis=0)
    passo = np.linalg.norm(d, axis=1)
    dobra = np.linalg.norm(np.diff(normaliza(d), axis=0), axis=1)
    p = np.r_[0, np.cumsum(np.sqrt((dobra + .0012) * passo[1:]))]
    return np.interp(np.arange(COLUNAS) / COLUNAS * p[-1], p, fino[1:])


def tunica():
    a = colunas()
    filas = [(BARRA_Z + .012, ESPESSURA), (BARRA_Z + .0010, ESPESSURA * .75), (BARRA_Z - .0010, ESPESSURA * .2), (BARRA_Z + .0030, -.0018), (.109, -.0026), (FAIXA_Z - .0030, -.0022), (FAIXA_Z, .0002), *[(z, 0.) for z in FILAS]]
    A = np.array([superficie(a, z, d) for z, d in filas])
    corte = int(np.abs(a - 90).argmin())
    p = pano.aneis('tunica', A, (False, True), cortes=(1, 6), corte=corte, tinta=tinta_tunica, dens=.9, cor=M.COR['roxo'])
    p.st = angulo_altura(p, a, [f[0] for f in filas], [1, 6])
    F = np.array([superficie(a, *filas[0])] + [superficie(a, z, ESPESSURA + .002) for z in FILAS_FORRO])
    f = pano.aneis('forro', F, (False, True), corte=corte, tinta=pano.avesso, dens=.4, cor=M.COR['avesso']).virar()
    f.para_dentro = True
    return [p, f]


def angulo_altura(p, a, alturas, faixa):
    """st = (ângulo em graus, altura no pano); nas faces da barra dourada a altura vem somada de 1."""
    n = len(a)
    cheio = np.r_[a, a + 360, a + 720]
    s = cheio[np.round(p.st[:, 0] * 1).astype(int)] if np.allclose(p.st[:, 0], np.round(p.st[:, 0])) else np.interp(p.st[:, 0], np.arange(3 * n), cheio)
    z = np.interp(p.st[:, 1], np.arange(len(alturas)), alturas)
    i = 0
    for f in p.F:
        fila = p.st[i:i + len(f), 1]
        if fila.min() >= faixa[0] and fila.max() <= faixa[1]:
            z[i:i + len(f)] += 1
        i += len(f)
    return np.stack([s, z], 1)


def tinta_tunica(c):
    pano.alivia_axila(c)
    na = c.t > .8
    z = c.t - na
    _, f = vale(c.s, z)
    k = crista(c.s, z)
    sob_capuz = suave(.560, .625, z)
    baixo = suave(.40, .13, z)
    r = pano.roxo(c, luz=.30, sombra=.60, fundo=np.clip(.95 * f + .60 * sob_capuz + .18 * suave(.30, .12, z), 0, 1), crista=np.clip(.55 * k + .25 * suave(.50, .30, z) * suave(.13, .30, z), 0, 1))
    beira = np.minimum(np.abs(z - BARRA_Z - .002), np.abs(z - FAIXA_Z + .001))
    o = pano.ouro(c, beira, fundo=.75 * f)
    return pano.junto(c, na, o, r)


def construir():
    return tunica()
