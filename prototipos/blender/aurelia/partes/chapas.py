"""Armadura do braço esquerdo dela: ombreira com crista, braçal, braçadeira com ponta no cotovelo, e a malha escura por baixo."""
from atelie import *
import medidas as M
from partes.chapa import arcos, ouro, pano, placa, sem_tampa_solta, tinta_placa

MEIO_Y = .006                              # a ombreira é simétrica em volta deste y


def arco(frente, canto, alto):
    """Meia volta da frente às costas: três pontos (x, distância do meio, z); as costas repetem a frente."""
    (x0, d0, z0), (x1, d1, z1), (x2, z2) = frente, canto, alto
    return [(x0, MEIO_Y - d0, z0), (x1, MEIO_Y - d1, z1), (x2, MEIO_Y, z2), (x1, MEIO_Y + d1, z1), (x0, MEIO_Y + d0, z0)]


def ombreira():
    k = dict(tinta=tinta_placa, cor=M.COR['ouro'], dens=1.1)
    dentro = (.092, MEIO_Y, .50)
    concha = arcos([0, .42, .76, 1], [
        arco((.0600, .063, .5180), (.0740, .050, .5600), (.0880, .5740)), arco((.0760, .070, .4970), (.1040, .057, .5440), (.1240, .5640)),
        arco((.0880, .070, .4820), (.1270, .057, .5180), (.1500, .5400)), arco((.0960, .068, .4730), (.1400, .056, .4900), (.1680, .4990))])
    crista = arcos([0, 1], [arco((.0560, .056, .5250), (.0600, .042, .5760), (.0690, .5980)), arco((.0660, .064, .5150), (.0760, .049, .5580), (.0900, .5760))])
    return [placa('ombreira_E', concha, 13, 6, dentro, esp=.007, friso=.0030, raio=.014, **k),
            placa('ombreira_crista_E', crista, 11, 1, (.14, MEIO_Y, .52), esp=.006, friso=.0020, raio=.008, **k).para_fora()]


def eixo(a, b):
    a, b = np.array(a, float), np.array(b, float)
    T = normaliza(b - a)
    fr = np.array((0, -1., 0))
    fr = normaliza(fr - T * fr.dot(T))
    B = np.cross(T, fr)
    return T, fr, B if B[0] > 0 else -B          # B: para fora do corpo


def tubo(nome, ini, T, fr, B, comp, r0, r1, n=18, dentro=.016):
    """Cano de metal com friso nas duas bocas, a do começo e a do fim."""
    raio = lambda d: r0 + (r1 - r0) * np.clip(d, 0, comp) / comp
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    roda = -B * np.cos(a)[:, None] + fr * np.sin(a)[:, None]
    perfil = [(dentro, -.0060, -1), (.0010, -.0050, -.4), (0., 0., 0), (.0012, .0026, .3), (.0070, .0026, .8), (.0092, 0, 1), (comp * .5, .0008, 1.5), (comp - .0110, 0, 2), (comp - .0088, .0030, 2.2), (comp - .0014, .0030, 2.8), (comp, .0002, 3), (comp - .0004, -.0050, 3.4), (comp - dentro, -.0060, 4)]
    A = [ini + T * d + roda * (raio(d) + s) for d, s, _ in perfil]
    p = loft(nome, A, corte=0, tinta=tinta_tubo, cor=M.COR['ouro']).para_fora()
    p.st = np.stack([np.zeros(len(perfil) * n), np.repeat([q[2] for q in perfil], n)], 1)[p.L]
    return p


def bracal():
    o, c = np.array(M.BRACO['ombro']), np.array(M.BRACO['cotovelo'])
    T, fr, B = eixo(o, c)
    return tubo('bracal_E', o + T * .0380, T, fr, B, .0410, .0340, .0320)


def bracadeira():
    c, b = np.array(M.BRACO['cotovelo']), np.array(M.BRACO['pulso'])
    T, fr, B = eixo(c, b)
    comp = .0840
    ini = b - T * (comp - .0015)
    r0, r1 = .0345, .0280

    def S(u, v):
        g = np.radians(-100 + 200 * u)
        d0 = .0040 - .0300 * np.cos(g) ** 2
        d = d0 + (comp - .0125 - d0) * v
        r = r0 + (r1 - r0) * np.clip(d, 0, comp) / comp + .0060 + .0050 * np.exp(-(d - d0) / .012)
        return ini + d[..., None] * T + (r * np.cos(g))[..., None] * B + (r * np.sin(g))[..., None] * fr
    return [tubo('bracadeira_E', ini, T, fr, B, comp, r0, r1), placa('bracadeira_placa_E', S, 10, 2, ini + T * comp / 2, esp=.0058, friso=.0026, raio=.008, tinta=tinta_placa, cor=M.COR['ouro'], dens=1.1)]


def malha():
    """Malha escura do ombro ao punho, que só aparece entre as chapas."""
    b, c = np.array(M.BRACO['pulso']), np.array(M.BRACO['cotovelo'])
    T = normaliza(b - c)
    n, m = 11, 14
    C = trilha([(.066, .006, .540), M.BRACO['ombro'], (.126, .008, .492), c, b - T * .060, b - T * .022], n)
    t = np.linspace(0, 1, n)
    _, B, N = quadros(C, (0, -1, 0))
    r = curva([0, .2, .45, .62, .8, 1], [.034, .0330, .0268, .0275, .0250, .0215])(t)
    a = np.linspace(0, 2 * np.pi, m, endpoint=False)
    A = [C[i] + (r[i] * np.cos(a))[:, None] * B[i] + (r[i] * np.sin(a))[:, None] * N[i] for i in range(n)]
    return sem_tampa_solta(loft('malha_E', A, (True, True), corte=4, tinta=lambda c: pano(c, 'malha'), dens=.6, cor=M.COR['malha']), m, 10)


def tinta_tubo(c):
    v = c.t
    r = ouro(c, np.maximum(suave(.05, .3, v) * suave(.95, .8, v), suave(2.05, 2.2, v) * suave(3., 2.85, v)), np.maximum(np.exp(-((v - 1.05) / .06) ** 2), np.exp(-((v - 1.95) / .06) ** 2)))
    r['cor'] = mistura(r['cor'], hexa(M.COR['ouro_escuro']) * .4, np.maximum(suave(0, -.4, v), suave(3., 3.4, v)) * .85)
    return r


def construir():
    return ombreira() + [bracal()] + bracadeira() + [malha()]
