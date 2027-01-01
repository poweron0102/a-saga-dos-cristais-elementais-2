"""Cauda da Faísca: uma massa em amêndoa que sobe, com pontas gordas deitadas no sentido do pelo."""
from atelie import *
import medidas as M
from partes.util import *

TRIS = 2300
# Eixo (y, z) e raio, da raiz à ponta. Serve também para os ossos.
EIXO = np.array([(.105, .285, .050), (.150, .290, .068), (.205, .312, .102), (.262, .362, .134), (.312, .440, .137), (.341, .512, .117), (.355, .585, .086), (.358, .655, .050), (.348, .705, .023), (.340, .738, .004)])
_t = trilha(EIXO, 30)
LINHA, RAIO = np.stack([np.zeros(30), _t[:, 0], _t[:, 1]], 1), _t[:, 2]
_tang = normaliza(np.gradient(LINHA, axis=0))


def ponto(s, g, sobe):
    """Ponto na pele da cauda: s de 0 a 1 no comprimento, g graus em volta (0 atrás e embaixo, 90 lado E, 180 na frente)."""
    i = np.clip(s, 0, 1) * 29
    f = lambda A: np.array([np.interp(i, np.arange(30), A[:, k]) for k in range(3)])
    c, t = f(LINHA), normaliza(f(_tang))
    r = np.interp(i, np.arange(30), RAIO)
    tras = normaliza(np.cross((1., 0, 0), t))
    if tras[1] < 0 and s > .3 or tras[2] > 0 and s <= .3:
        tras = -tras
    g = np.radians(g)
    n = tras * np.cos(g) + np.array((1., 0, 0)) * np.sin(g)
    return c + n * (r + sobe), n


# (volta, começo, fim, raio, quanto a ponta se levanta)
PONTAS = [(30, .34, .60, .048, .014), (-30, .44, .72, .050, .014), (82, .42, .72, .050, .015), (-88, .40, .70, .050, .015), (12, .66, .88, .034, .006), (-58, .70, .90, .030, .006),
          (135, .34, .62, .042, .013), (-135, .36, .64, .042, .013), (-74, .12, .42, .044, .015), (80, .10, .40, .044, .015)]


def forma(P):
    d = np.min([capsula(P, a, b, ra, rb) for a, b, ra, rb in zip(LINHA, LINHA[1:], RAIO, RAIO[1:])], 0)
    for g, s0, s1, r, h in PONTAS:
        ss = np.linspace(s0, s1, 5)
        q = [ponto(s, g, e) for s, e in zip(ss, np.array([-1.0, -.60, -.35, -.10, .05]) * r * .62 + np.array([0, .1, .3, .7, 1]) * h)]
        d = soma(d, P, [x for x, _ in q], [r * .8, r, r * .9, r * .55, .006], .005, .55, q[2][1])
    return d


def cauda():
    p = guarda(__file__, 'cauda', lambda: volume('cauda', forma, (-.19, .04, .18), (.19, .50, .76), .0060, tris=TRIS, alisa=2))
    p.tinta, p.dens, p.cor = tinta_cauda, .95, M.COR['pelo']
    return rotula(p, lambda c, n: c[:, 0] > 0)


# ---------- pintura ----------
def tinta_cauda(c):
    d = np.linalg.norm(c.P[:, None] - LINHA, axis=2) - RAIO * .6
    w = np.exp(-(d - d.min(1, keepdims=True)) / .012)
    s = (w * np.linspace(0, 1, 30)).sum(1) / w.sum(1)
    s = s + .022 * ruido(c.P * (1, .5, .5), 16) - .03 * suave(.30, .15, c.y)          # a frente fica azul até mais alto
    r = mistura(azul(c, sombra=.6), pelo(c, sombra=.6), suave(.32, .56, s))
    r = mistura(r, branco(c, sombra=.6), suave(.55, .76, s))
    return dict(cor=r, rug=mistura(M.RUG['pelo'], M.RUG['branco'], suave(.55, .76, s)), metal=M.AZUL_METAL * suave(.50, .27, s))


def construir():
    return [cauda()]
