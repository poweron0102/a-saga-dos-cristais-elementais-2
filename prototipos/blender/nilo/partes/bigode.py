"""Bigode e sobrancelhas: massas gordas assentadas na pele, com sulcos largos que correm da raiz à ponta.

`massa` faz as duas coisas: uma linha de centro vista de frente, a meia altura e quanto sai da pele em cada ponto.
"""
from atelie import *
import medidas as M
from partes import rosto as R

# x, z do meio, meia altura, quanto sai da pele, quanto as costas ficam acima da pele (a ponta descola)
BIGODE = np.array([
    (-.0035, .6440, .0085, .0170, -.006), (.0060, .6440, .0165, .0215, -.006), (.0160, .6425, .0240, .0245, -.006), (.0280, .6400, .0300, .0252, -.006), (.0420, .6375, .0338, .0242, -.006), (.0560, .6340, .0350, .0225, -.006),
    (.0700, .6300, .0328, .0208, -.005), (.0820, .6258, .0290, .0190, -.004), (.0930, .6218, .0242, .0168, -.002), (.1020, .6190, .0190, .0145, .001), (.1090, .6182, .0140, .0120, .0030), (.1145, .6198, .0088, .0092, .0045), (.1175, .6220, .0026, .0060, .0050)])
# Sulcos: onde passam na largura (−1 embaixo, 1 em cima) na raiz e na ponta, largura, fundo, onde começam e acabam
SULCOS_BIGODE = [(-.60, -.42, .17, .0052, .08, .66), (-.20, .02, .19, .0060, .14, .88), (.26, .40, .17, .0050, .24, .76), (.66, .62, .13, .0030, .40, .92)]

SOBRANCELHA = np.array([
    (.0420, .7745, .0062, .0045, -.004), (.0450, .7748, .0130, .0088, -.004), (.0530, .7752, .0166, .0115, -.004), (.0640, .7752, .0178, .0125, -.004), (.0760, .7740, .0176, .0125, -.004), (.0880, .7708, .0164, .0118, -.004),
    (.0990, .7656, .0146, .0108, -.004), (.1090, .7590, .0128, .0098, -.003), (.1180, .7520, .0106, .0086, -.002), (.1245, .7468, .0074, .0068, .0005), (.1278, .7440, .0022, .0040, .0015)])
SULCOS_SOBRANCELHA = [(-.34, -.10, .20, .0040, .10, .80), (.32, .40, .18, .0036, .28, .98)]


def _fundo(c, t, sulcos):
    """Profundidade dos sulcos no ponto da largura c e do comprimento t."""
    f = 0.
    for c0, c1, larg, fundo, ini, fim in sulcos:
        d = (c - (c0 + (c1 - c0) * t)) / larg
        f = f + fundo * np.exp(-d ** 2) * suave(ini, ini + .16, t) * suave(fim, fim - .22, t)
    return f


def massa(nome, tab, sulcos, n=22, quina=2.3, **k):
    """st = (posição na largura, de -1 embaixo a 1 em cima; comprimento). Nas costas o comprimento vem somado de 10."""
    x, z = tab[:, 0], tab[:, 1]
    P, N = R.na_pele(np.abs(x), z)
    P[:, 0] *= np.sign(x) + (x == 0)
    N[:, 0] *= np.sign(x) + (x == 0)
    # A bola do nariz não conta: o bigode assenta na pele de baixo dela.
    a = R.angulo(np.abs(x), z)
    P[:, 1] = np.maximum(P[:, 1], R._base(a, z)[:, 1] - .001)
    N = normaliza(R._normal(R._base, a, z) * np.stack([np.sign(x) + (x == 0), 1 + 0 * x, 1 + 0 * x], 1))
    T = normaliza(np.gradient(P, axis=0))
    N = normaliza(N - T * (N * T).sum(1, keepdims=True))
    B = np.cross(T, N)
    B *= np.sign(B[:, 2:3])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    t = s / s[-1]
    frente = n - 7
    f = np.r_[np.linspace(0, np.pi, frente), np.linspace(np.pi, 2 * np.pi, 9)[1:-1]]
    e = 2 / quina
    c = np.sign(np.cos(f)) * np.abs(np.cos(f)) ** e
    h = np.sign(np.sin(f)) * np.abs(np.sin(f)) ** e
    A, st = [], []
    for i in range(len(tab)):
        _, _, alto, sai, tras = tab[i]
        d = np.where(h > 0, h * (sai - tras * 0) - _fundo(c, t[i], sulcos) * np.clip(h, 0, 1) ** .5 * min(1, sai / .015), h * .0015 + tras)
        d = np.where(h > 0, np.maximum(d, tras + .001), d)
        # Assenta na curva da cabeça: cada ponto da largura mede a sua pele.
        q = P[i] + B[i] * (c * alto)[:, None]
        zz = q[:, 2]
        base = R._base(R.angulo(np.abs(q[:, 0]), zz), zz)[:, 1]
        q[:, 1] = q[:, 1] + (base - q[:, 1]) * .8
        A.append(q + N[i] * d[:, None])
        st.append(np.stack([c, np.full(n, t[i]) + 10 * (h < -1e-6)], 1))
    p = loft(nome, A, (True, True), corte=0, **k)
    p.st = np.vstack([*st, [(0, 0), (0, 1)]])[p.L]
    # As costas ficam numa ilha à parte.
    p.costura |= {(i * n + frente - 1, (i + 1) * n + frente - 1) for i in range(len(tab) - 1)}
    return p.para_fora()


# ---------- pintura ----------
def pelo(c, sulcos, meia):
    cor = M.COR
    t = c.t - 10 * (c.t > 5)
    r = pintura_base(c, cor['cabelo'], cor['cabelo_claro'], cor['cabelo_escuro'], luz=.75, sombra=.62, mancha=.012)
    f = _fundo(c.s, t, sulcos) / max(s[3] for s in sulcos)
    r = mistura(r, hexa(cor['cabelo_escuro']), .62 * np.clip(f, 0, 1) ** 1.3)
    r = mistura(r, hexa(cor['cabelo_escuro']), .45 * suave(-.35, -1., c.s))              # a parte de baixo fica na sombra
    r = mistura(r, hexa(cor['cabelo_claro']), .35 * np.exp(-((c.s - .45) / .28) ** 2) * suave(1., .6, t))
    return dict(cor=r, rug=M.RUG['cabelo'], alt=-.0004 * np.clip(f, 0, 1))


def construir():
    b = massa('bigode_E', BIGODE, SULCOS_BIGODE, tinta=lambda c: pelo(c, SULCOS_BIGODE, .03), dens=1.5, cor=M.COR['cabelo'])
    s = massa('sobrancelha_E', SOBRANCELHA, SULCOS_SOBRANCELHA, n=18, tinta=lambda c: pelo(c, SULCOS_SOBRANCELHA, .015), dens=1.5, cor=M.COR['cabelo'])
    r = [b, b.espelho(), s, s.espelho()]
    for p in r:
        p.objeto = 'Rosto'
    return r
