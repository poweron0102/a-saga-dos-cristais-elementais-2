"""Bigode e sobrancelhas: massas gordas assentadas na pele, com sulcos largos que correm da raiz à ponta.

`massa` faz as duas coisas: uma linha de centro vista de frente, a meia altura e quanto sai da pele em cada ponto.
"""
from atelie import *
import medidas as M
from partes import rosto as R

# x, z do meio, meia altura, quanto sai da pele, quanto as costas ficam acima da pele (a ponta descola)
BIGODE = np.array([
    (-.0030, .7310, .0080, .0200, -.006), (.0060, .7300, .0130, .0255, -.006), (.0160, .7280, .0185, .0290, -.006), (.0280, .7265, .0240, .0300, -.006), (.0400, .7225, .0252, .0292, -.006), (.0520, .7180, .0248, .0275, -.006),
    (.0640, .7140, .0228, .0250, -.005), (.0750, .7115, .0196, .0222, -.004), (.0850, .7115, .0156, .0190, -.002), (.0930, .7140, .0112, .0160, .001), (.0990, .7180, .0068, .0125, .004), (.1035, .7228, .0016, .0090, .006)])
# Sulcos: onde passam na largura (−1 embaixo, 1 em cima) na raiz e na ponta, largura, fundo, onde começam e acabam
SULCOS_BIGODE = [(-.52, -.30, .20, .0050, .10, .74), (.10, .26, .22, .0058, .20, .92), (.60, .62, .15, .0030, .36, .80)]

SOBRANCELHA = np.array([
    (.0225, .8395, .0062, .0060, -.004), (.0255, .8400, .0118, .0105, -.004), (.0330, .8425, .0140, .0135, -.004), (.0440, .8465, .0143, .0145, -.004), (.0560, .8490, .0140, .0145, -.004), (.0680, .8485, .0134, .0138, -.004),
    (.0790, .8445, .0126, .0128, -.004), (.0880, .8385, .0110, .0115, -.003), (.0955, .8315, .0084, .0098, -.001), (.1005, .8255, .0052, .0075, .002), (.1035, .8210, .0014, .0050, .003)])
SULCOS_SOBRANCELHA = [(-.36, -.10, .20, .0036, .10, .84), (.34, .44, .18, .0034, .26, .98)]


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
    r = pintura_base(c, cor['pelo'], cor['pelo_claro'], cor['pelo_escuro'], luz=.75, sombra=.40, mancha=.012)
    f = _fundo(c.s, t, sulcos) / max(s[3] for s in sulcos)
    r = mistura(r, hexa(cor['pelo_escuro']), .50 * np.clip(f, 0, 1) ** 1.3)
    r = mistura(r, hexa(cor['pelo_escuro']), .40 * suave(-.35, -1., c.s))              # a parte de baixo fica na sombra
    r = mistura(r, hexa(cor['pelo_claro']), .35 * np.exp(-((c.s - .45) / .28) ** 2) * suave(1., .6, t))
    return dict(cor=r, rug=M.RUG['pelo'], alt=-.0004 * np.clip(f, 0, 1))


def construir():
    b = massa('bigode_E', BIGODE, SULCOS_BIGODE, tinta=lambda c: pelo(c, SULCOS_BIGODE, .03), dens=1.5, cor=M.COR['pelo'])
    s = massa('sobrancelha_E', SOBRANCELHA, SULCOS_SOBRANCELHA, n=18, tinta=lambda c: pelo(c, SULCOS_SOBRANCELHA, .015), dens=1.5, cor=M.COR['pelo'])
    r = [b, b.espelho(), s, s.espelho()]
    for p in r:
        p.objeto = 'Rosto'
    return r
