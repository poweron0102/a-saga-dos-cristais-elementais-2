"""Capa: um pano grosso com direito e avesso, preso debaixo das ombreiras."""
from atelie import *
import medidas as M
from partes.chapa import pano, placa

# Altura, meia largura, meio em y, fundura, ângulo da beira da frente (0 é o lado, 90 as costas)
FORMA = np.array([
    (.605, .058, .026, .034, 5), (.580, .086, .036, .042, 0), (.545, .118, .050, .042, 10), (.510, .141, .062, .042, 16), (.460, .166, .074, .047, 12), (.400, .189, .086, .042, -4), (.350, .202, .093, .042, -23),
    (.300, .215, .097, .046, -30), (.200, .240, .108, .056, -38), (.140, .249, .116, .064, -41), (.060, .252, .120, .070, -42)])
f = curva(FORMA[:, 0], FORMA[:, 1:])
BARRA = curva([-42, -30, -10, 8, 25, 40, 50, 58, 74, 90], [.0660, .0800, .1180, .1320, .1370, .1360, .1240, .1090, .1000, .0920])
# Dobras largas: ângulo na barra, largura em graus e quanto o pano sai (crista) ou entra (vale).
DOBRAS = [(90, 14, .012), (67, 8, -.020), (47, 10, .013), (26, 8, -.021), (4, 13, .007)]
ESP = lambda d: .0025 + .0035 * suave(.004, .030, d)          # mais fina na beira, onde o pano vira


def dobra(g, q):
    """Relevo no ângulo g (graus) para a queda q: 0 no ombro, 1 na barra."""
    g = np.where(g > 90, 180 - g, g)
    return sum(h * np.exp(-((g - c) / l) ** 2) for c, l, h in DOBRAS) * suave(.12, .95, q)


def S(u, v):
    u, v = np.asarray(u, float), np.asarray(v, float)
    t = 2 * u - 1
    ab = np.abs(t)
    def lugar(z):
        W, Y, B, g0 = np.moveaxis(f(z), -1, 0)
        g = 90 - (90 - g0) * ab
        return W, Y, B, g
    fundo = BARRA(90 - 132 * ab)
    z = .605 + (fundo - .605) * v
    W, Y, B, g = lugar(z)
    r = np.radians(g)
    e = 2 / 2.2
    x, y = W * np.sign(np.cos(r)) * np.abs(np.cos(r)) ** e, Y + B * np.sign(np.sin(r)) * np.abs(np.sin(r)) ** e
    # Sob as ombreiras o pano passa rente às costas.
    teto = .0625 + .036 * suave(.085, .025, x) + 1. * suave(.500, .400, z)
    y = -np.logaddexp(-y * 160, -teto * 160) / 160
    h = dobra(90 - 132 * ab, v)
    n = normaliza(np.stack([np.cos(r) / W, np.sin(r) / B], -1))
    x, y = x + n[..., 0] * h, y + n[..., 1] * h
    return np.stack([x * np.sign(t + 1e-12), y, z], -1)


def tinta(c):
    avesso = c.s >= 1000
    q = np.clip((.6 - c.z) / .5, 0, 1)
    # Ângulo aproximado na capa, para clarear as cristas e escurecer os vales.
    W, Y, B, _ = np.moveaxis(f(c.z), -1, 0)
    g = np.degrees(np.arctan2((c.y - Y) / B, np.abs(c.x) / W))
    h = dobra(g, q) / .013
    d = c.s % 1000
    bainha = np.exp(-((d - 9.) / 1.0) ** 2) * (c.z < .30) * ~avesso
    r = pano(c, 'capa', .55 * np.clip(h, 0, 1) * ~avesso, np.clip(.70 * np.clip(-h, 0, 1) + .55 * avesso + .30 * suave(.50, .58, c.z) + .5 * bainha, 0, 1), luz=.35)
    r['alt'] = -.0006 * bainha
    return r


def construir():
    return [placa('capa', S, 24, 8, (0, 0, .35), esp=ESP, friso=.0004, raio=.010, borda=[0, .0014, .0050, .0090], tinta=tinta, cor=M.COR['capa'], dens=.8, alisa=4, avesso_fino=True)]
