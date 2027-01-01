"""Peito da Faísca: uma gola fofa que cobre a emenda do pescoço e desce em poucas pontas gordas, deitadas no peito."""
from atelie import *
import medidas as M
from partes.util import *

TRIS = 1750
PEITO = (0, -.138, .262), (.128, .100, .085)          # a massa de baixo das pontas


def no_peito(x, z, sobe):
    """Ponto da frente do peito em (x, z). Abaixo da massa ele recua, acompanhando a perna."""
    y = curva([.12, .15, .18, .21, .25, .29, .32], [-.186, -.206, -.224, -.238, -.244, -.238, -.222])(z)
    return np.array((x, y + .085 * (1 - np.sqrt(max(1 - (x / .150) ** 2, .02))) - sobe, z))


# De frente: (x, z, quanto sobe) da raiz à ponta, os raios e a maciez da emenda. A ordem é de baixo para cima.
CAMADA = [
    ([(0, .260, -.026), (0, .215, -.020), (.002, .175, -.012), (.000, .137, .000)], [.054, .056, .040, .0085], .006),
    ([(.045, .250, -.024), (.055, .215, -.014), (.052, .186, -.002), (.044, .160, .010)], [.034, .034, .023, .0075], .004),
    ([(-.045, .250, -.024), (-.060, .213, -.014), (-.064, .182, -.002), (-.058, .154, .010)], [.034, .034, .023, .0075], .004),
    ([(.080, .280, -.020), (.097, .244, -.008), (.100, .212, .004), (.091, .181, .017)], [.042, .042, .029, .0075], .004),
    ([(-.080, .285, -.020), (-.101, .250, -.008), (-.113, .221, .004), (-.119, .191, .017)], [.042, .042, .029, .0075], .004),
    # A de cima.
    ([(0, .305, -.014), (0, .268, .006), (-.002, .234, .018), (-.004, .199, .030)], [.044, .044, .031, .0075], .004),
    ([(.045, .308, -.014), (.062, .288, .004), (.072, .264, .015), (.076, .239, .026)], [.032, .031, .021, .0075], .004),
    ([(-.045, .308, -.014), (-.074, .291, .004), (-.094, .272, .015), (-.105, .249, .026)], [.032, .031, .021, .0075], .004),
]
# Dos lados, em 3D: pontas da gola que dão a volta no pescoço (lado E; o D é espelho).
LADO = [
    ([(.100, -.150, .300), (.130, -.150, .272), (.144, -.150, .246), (.152, -.152, .222)], [.040, .036, .024, .0075]),
    ([(.090, -.115, .315), (.126, -.104, .306), (.150, -.096, .301), (.170, -.090, .299)], [.036, .030, .020, .0075]),
    ([(.075, -.095, .330), (.098, -.078, .331), (.112, -.062, .325), (.122, -.050, .313)], [.036, .030, .020, .0075]),
    ([(.105, -.125, .300), (.134, -.116, .276), (.146, -.108, .256), (.151, -.102, .236)], [.036, .032, .021, .0075]),
]


def forma(P):
    d = elipsoide(P, *PEITO)
    d = smin(d, elipsoide(P, (0, -.125, .318), (.116, .098, .032)), .02)          # gola, sob a cabeça
    for pts, r, k in CAMADA:
        d = soma(d, P, [no_peito(*q) for q in pts], r, k, .50, (0, -1, .0))
    for lado in (1, -1):
        for pts, r in LADO:
            d = soma(d, P, np.array(pts) * (lado, 1, 1), r, .006, .70, (lado, -.4, .3))
    return d


def peito():
    p = guarda(__file__, 'peito', lambda: volume('peito', forma, (-.20, -.31, .11), (.20, -.02, .37), .0042, tris=TRIS, alisa=2))
    p.tinta, p.dens, p.cor = tinta_peito, 1.1, M.COR['branco']
    return rotula(p, lambda c, n: np.where(n[:, 1] > .25, 3, np.where(np.abs(c[:, 0]) < .085, 0, np.where(c[:, 0] > 0, 1, 2))))


# ---------- pintura ----------
def tinta_peito(c):
    return dict(cor=branco(c, luz=.4, sombra=.70), rug=M.RUG['branco'])


def construir():
    return [peito()]
