"""Pernas, que quase não aparecem, e botinas de ouro."""
from atelie import *
import medidas as M
from partes.chapa import ouro

BOTA = np.array([  # z, x do meio, meia largura, y da frente, y de trás
    (.0000, .0575, .0330, -.0970, .0230), (.0022, .0575, .0400, -.1040, .0275), (.0125, .0575, .0412, -.1065, .0290), (.0146, .0575, .0385, -.1040, .0270), (.0168, .0575, .0402, -.1060, .0285), (.0270, .0570, .0402, -.1050, .0290),
    (.0370, .0565, .0385, -.0990, .0290), (.0460, .0560, .0350, -.0870, .0285), (.0550, .0552, .0330, -.0720, .0280), (.0650, .0545, .0318, -.0600, .0280), (.0780, .0540, .0315, -.0530, .0280), (.0960, .0540, .0325, -.0510, .0290),
    (.1010, .0540, .0330, -.0515, .0295), (.1020, .0540, .0300, -.0480, .0265), (.0900, .0540, .0280, -.0460, .0245)])
PERNA = np.array([(.085, .0540, .0250, -.0420, .0220), (.130, .0535, .0300, -.0420, .0320), (.180, .0530, .0325, -.0430, .0340), (.215, .0520, .0350, -.0460, .0330), (.270, .0480, .0390, -.0520, .0370), (.335, .0420, .0370, -.0560, .0340), (.380, .0380, .0280, -.0500, .0240)])


def anel(l, n, forma=2.3):
    z, x, w, yf, yb = l
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    e = 2 / forma
    c, s = np.cos(a), np.sin(a)
    return np.stack([x + w * np.sign(c) * np.abs(c) ** e, (yf + yb) / 2 + (yb - yf) / 2 * np.sign(s) * np.abs(s) ** e, np.full(n, z)], 1)


def bota():
    p = loft('bota_E', [anel(l, 20) for l in BOTA], (True, False), tinta=tinta_bota, dens=.9, cor=M.COR['ouro'])
    p.costura |= {(60 + j, 60 + (j + 1) % 20) if j < 19 else (60, 79) for j in range(20)}

    def abre(V):                                         # o bico abre um pouco para fora
        V = V.copy()
        V[:, 0] += .0040 * suave(-.035, -.095, V[:, 1])
        return V
    p.aplicar(abre)
    return p if p.volume() > 0 else p.virar()


def perna():
    return loft('perna_E', [anel(l, 12, 2.05) for l in PERNA], (True, True), tinta=lambda c: dict(cor=pintura_base(c, M.COR['pele'], '#FBE6DD', M.COR['pele_sombra']), rug=M.RUG['pele']), dens=.4, cor=M.COR['pele'])


def tinta_bota(c):
    sola = np.exp(-((c.z - .0146) / .0014) ** 2)
    # Biqueira: uma emenda em arco no peito do pé.
    linha = np.exp(-((c.y + .062 + .012 * ((np.abs(c.x) - .0585) / .034) ** 2) / .0017) ** 2) * suave(.016, .020, c.z)
    r = ouro(c, .35 * suave(.03, .045, c.z) * suave(-.055, -.075, c.y), np.clip(sola + .8 * linha + .25 * suave(.0140, .0120, c.z), 0, 1))
    return r


def construir():
    b, p = bota(), perna()
    return [b, b.espelho(), p, p.espelho()]
