"""Armadura solta do peitoral: ombreiras, braçadeiras e as placas que caem do cinto."""
from atelie import *
import medidas as M
from partes.chapa import aco, arcos, placa, sem_tampa_solta, tinta_placa
from partes.tronco import eixo_antebraco, tinta_couro

MEIO_Y = .009                              # as ombreiras são simétricas em volta deste y


def arco(frente, canto, alto, meio=MEIO_Y):
    """Meia volta da frente às costas: três pontos (x, distância do meio, z); as costas repetem a frente."""
    (x0, d0, z0), (x1, d1, z1), (x2, z2) = frente, canto, alto
    return [(x0, meio - d0, z0), (x1, meio - d1, z1), (x2, meio, z2), (x1, meio + d1, z1), (x0, meio + d0, z0)]


def ombreira():
    k = dict(tinta=tinta_placa, cor=M.COR['aco'], dens=1.1)
    dentro = (.10, MEIO_Y, .54)
    concha = arcos([0, .45, .78, 1], [
        arco((.0650, .068, .5560), (.0790, .055, .6010), (.0960, .6170)), arco((.0850, .073, .5330), (.1160, .060, .5860), (.1370, .6100)),
        arco((.0970, .072, .5210), (.1420, .058, .5600), (.1660, .5870)), arco((.1050, .070, .5150), (.1530, .056, .5380), (.1835, .5530))])
    de_baixo = arcos([0, 1], [arco((.1130, .049, .5230), (.1540, .044, .5420), (.1720, .5530), .011), arco((.1270, .051, .4985), (.1700, .046, .5085), (.1905, .5185), .011)])
    crista = arcos([0, 1], [arco((.0600, .063, .5560), (.0690, .047, .6170), (.0830, .6410)), arco((.0720, .068, .5530), (.0850, .053, .6000), (.1030, .6130))])
    return [placa('ombreira_baixa_E', de_baixo, 7, 0, dentro, esp=.007, friso=.0026, **k), placa('ombreira_E', concha, 10, 4, dentro, esp=.008, friso=.0030, raio=.016, **k),
            placa('ombreira_crista_E', crista, 7, 0, (.14, MEIO_Y, .56), esp=.007, friso=.0016, raio=.008, **k).para_fora()]


def bracadeira():
    b, T, fr, B = eixo_antebraco()
    B = B if B[0] > 0 else -B                # para fora do corpo
    comp = .0915
    ini = b - T * (comp - .0015)
    raio = lambda d: .0365 + (.0315 - .0365) * d / comp
    a = np.linspace(0, 2 * np.pi, 16, endpoint=False)
    roda = -B * np.cos(a)[:, None] + fr * np.sin(a)[:, None]
    perfil = [(.016, -.0060, -1), (.0010, -.0050, -.4), (0., 0., 0), (.0012, .0026, .3), (.0070, .0026, .8), (.0092, 0, 1), (comp * .5, 0, 1.5), (comp - .0110, 0, 2), (comp - .0088, .0030, 2.2), (comp - .0014, .0030, 2.8), (comp, .0002, 3), (comp - .0004, -.0050, 3.4), (comp - .018, -.0060, 4)]
    A = [ini + T * d + roda * (raio(np.clip(d, 0, comp)) + s) for d, s, _ in perfil]
    tubo = loft('bracadeira_E', A, corte=0, tinta=tinta_tubo, cor=M.COR['aco']).para_fora()
    tubo.st = np.stack([np.zeros(len(perfil) * 16), np.repeat([p[2] for p in perfil], 16)], 1)[tubo.L]

    def S(u, v):
        g = np.radians(-97 + 194 * u)
        d0 = .001 - .021 * np.cos(g) ** 2
        d = d0 + (comp - .0125 - d0) * v
        r = raio(np.clip(d, 0, comp)) + .0060 + .0035 * np.exp(-(d - d0) / .012)
        return ini + d[..., None] * T + (r * np.cos(g))[..., None] * B + (r * np.sin(g))[..., None] * fr
    return [tubo, placa('bracadeira_placa_E', S, 7, 1, ini + T * comp / 2, esp=.0058, friso=.0024, raio=.010, tinta=tinta_placa, cor=M.COR['aco'], dens=1.1)]


def escarcela():
    """Placa do quadril e a menor por baixo dela, e a tira de couro que as prende no cinto."""
    k = dict(tinta=tinta_placa, cor=M.COR['aco'], dens=1.1)
    # Da frente para trás, em cima e embaixo.
    alto = [(.0530, -.1010, .3985), (.0800, -.0800, .4120), (.1010, -.0140, .4240), (.0960, .0380, .4200), (.0820, .0630, .4120)]
    baixo = [(.0900, -.0880, .3080), (.1200, -.0700, .3230), (.1440, -.0080, .3370), (.1400, .0440, .3300), (.1220, .0700, .3180)]
    meio = [(a + np.array(b)) / 2 + (.0040, 0, 0) for a, b in zip(np.array(alto), baixo)]
    grande = arcos([0, .5, 1], [alto, meio, baixo])
    a2 = [(.0930, -.0760, .3220), (.1200, -.0580, .3380), (.1370, -.0060, .3480), (.1330, .0340, .3440), (.1190, .0560, .3340)]
    b2 = [(.1030, -.0770, .2745), (.1310, -.0600, .2860), (.1495, -.0060, .2965), (.1450, .0380, .2920), (.1290, .0610, .2840)]
    pequena = arcos([0, 1], [a2, b2])
    dentro = (.06, -.01, .35)
    u, v = np.full(5, .20), np.array([-.02, .02, .08, .16, .24])
    q = grande(u, np.maximum(v, 0)) + np.array([(0, 0, -.0030), (0, 0, .0006), (0, 0, 0), (0, 0, 0), (0, 0, 0)])
    n = normaliza(np.cross(grande(u + .05, v * 0 + .1) - grande(u - .05, v * 0 + .1), grande(u, v * 0 + .2) - grande(u, v * 0 + .05)))
    n = n * np.sign((n * (q - np.array(dentro))).sum(1, keepdims=True))
    tira = mecha('escarcela_tira_E', q + n * np.array([-.0050, .0044, .0052, .0042, .0032])[:, None], [(0, .0085), (.8, .0085), (1, .0060)], .0030, n, n=5, volta=8, forma=3.2, ponta=(False, False), tinta=tinta_couro, cor=M.COR['couro'])
    tira.st = np.zeros_like(tira.st)
    return [sem_tampa_solta(tira, 8), placa('escarcela_baixa_E', pequena, 6, 0, dentro, esp=.007, friso=.0024, **k), placa('escarcela_E', grande, 7, 2, dentro, esp=.008, friso=.0028, raio=.014, **k)]


def tinta_tubo(c):
    v = c.t
    r = aco(c, np.maximum(suave(.05, .3, v) * suave(.95, .8, v), suave(2.05, 2.2, v) * suave(3., 2.85, v)), np.maximum(np.exp(-((v - 1.05) / .06) ** 2), np.exp(-((v - 1.95) / .06) ** 2)))
    r['cor'] = mistura(r['cor'], hexa(M.COR['aco_escuro']) * .4, np.maximum(suave(0, -.4, v), suave(3., 3.4, v)) * .85)
    return r


def construir():
    ps = ombreira() + bracadeira() + escarcela()
    return ps + [p.espelho() for p in ps]
