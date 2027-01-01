"""Corpo e pernas da Faísca, num volume só: tronco, pescoço, coxas, canelas e patas com dois sulcos."""
from atelie import *
import medidas as M
from partes.util import *
from partes import cabeca as K

TRIS = 3950
PATA_F, PATA_T = (.0845, -.1520), (.0930, .0930)          # centro de cada pata
SULCOS = (-.0195, .0195)


def _abs(P):
    Q = np.array(P, float)
    Q[:, 0] = np.abs(Q[:, 0])
    return Q


def tronco(Q):
    d = elipsoide(Q, (0, .050, .248), (.128, .122, .113))
    d = smin(d, elipsoide(Q, (0, -.090, .245), (.130, .118, .115)), .06)
    return smin(d, capsula(Q, (0, -.105, .300), (0, -.130, .420), .085, .070), .03)          # pescoço, até dentro da cabeça


def perna_f(Q):
    return smin(elipsoide(Q, (.0830, -.118, .215), (.0600, .060, .075)), capsula(Q, (.0830, -.121, .190), (.0815, -.126, .050), .0550, .0490), .03)


def perna_t(Q):
    d = elipsoide(Q, (.0960, .078, .195), (.0670, .080, .088))
    d = smin(d, capsula(Q, (.0950, .118, .120), (.0950, .121, .050), .0475, .0430), .035)
    return smin(d, elipsoide(Q, (.0920, .138, .112), (.034, .036, .030)), .02)          # calcanhar


def pata(Q, c, comp):
    cx, cy = c
    d = elipsoide(Q, (cx, cy, .0290), (.0615, comp, .0440))
    d = smin(d, elipsoide(Q, (cx, cy - comp * .30, .0300), (.0590, comp * .72, .0420)), .02)
    for s in SULCOS:
        pts = [(cx + s * 1.02, cy - comp * .30, .0800), (cx + s * 1.05, cy - comp * .84, .0610), (cx + s * 1.05, cy - comp * 1.10, .0330), (cx + s, cy - comp * 1.02, -.004)]
        d = smax(d, -np.min([capsula(Q, a, b, .0085, .0085) for a, b in zip(pts, pts[1:])], 0), .010)
    return smax(d, .0005 - Q[:, 2], .012)


def pernas(Q):
    f = smin(perna_f(Q), pata(Q, PATA_F, .0680), .014)
    t = smin(perna_t(Q), pata(Q, PATA_T, .0620), .014)
    return f, t


def forma(P):
    Q = _abs(P)
    f, t = pernas(Q)
    return smin(tronco(Q), np.minimum(f, t), .022)


def corpo():
    p = guarda(__file__, 'corpo', lambda: volume('corpo', forma, (-.20, -.26, -.01), (.20, .21, .43), .0050, tris=TRIS, alisa=2))
    p.tinta, p.cor = tinta_corpo, M.COR['azul']
    p.V[:, 2] -= p.V[:, 2].min()
    # O alto do pescoço fica fundo na cabeça e ninguém vê: sai, para sobrar triângulo.
    fundo = K.sdf(p.V) < -.060
    p = Peca(p.nome, p.V, [q for q in p.F if not fundo[list(q)].all()], tinta=p.tinta, cor=p.cor).sem_soltos()

    def regiao(c, n):
        q = np.abs(c)
        lado = (c[:, 0] > 0) * 1
        frente = (c[:, 1] < -.02) * 2
        eixo = np.where(c[:, 1] < -.02, PATA_F[0], PATA_T[0])
        fora = (q[:, 0] > eixo) * 4
        r = np.where(c[:, 2] < .135, 10 + lado + frente + fora, lado)
        r = np.where((c[:, 2] < .012) & (n[:, 2] < -.5), 30 + lado + frente, r)
        return np.where((r < 2) & (n[:, 2] < -.55), 40, r)
    return rotula(p, regiao)


# ---------- pintura ----------
def tinta_corpo(c):
    Q = _abs(c.P)
    f = np.minimum(perna_f(Q), perna_t(Q))
    # O turquesa das pernas sobe em mancha oval no azul das costas.
    perna = suave(.014, .001, f + .004 * ruido(c.P, 22)) * suave(.018, .034, Q[:, 0] + .4 * np.maximum(.17 - c.z, 0))
    r = mistura(azul(c, sombra=.55), pelo(c, sombra=.45), perna)
    r = mistura(r, azul(c, luz=.8, sombra=.4), .78 * suave(.130, .062, c.z))
    # Meia branca, mais alta na frente do pé.
    cy = np.where(c.y < -.02, PATA_F[1], PATA_T[1])
    alto = .0540 + .0160 * suave(.030, -.045, c.y - cy) + .0022 * np.sin(np.arctan2(c.y - cy, Q[:, 0] - .088) * 5)
    b = c.dentro(c.z - alto, .0011)
    metal = M.AZUL_METAL * (1 - perna) * (1 - b)
    r = mistura(r, branco(c, sombra=.60), b)
    # Sombra no fundo dos sulcos.
    comp = np.where(c.y < -.02, .068, .062)
    cx = np.where(c.y < -.02, PATA_F[0], PATA_T[0])
    s = np.min([np.abs(Q[:, 0] - cx - k * 1.04) for k in SULCOS], 0)
    s = suave(.0062, .0, s) * suave(-.35, -.62, (c.y - cy) / comp) * b * suave(.003, .012, c.z)
    r = mistura(r, hexa(M.COR['branco_escuro']), .60 * s)
    # Almofadas lisas na sola.
    sola = suave(-.6, -.85, c.N[:, 2]) * suave(.012, .006, c.z)
    u, v = Q[:, 0] - cx, c.y - cy
    alm = np.hypot(u / .026, (v - .012) / .021) - 1
    for k in (-.036, 0, .036):
        alm = np.minimum(alm, np.hypot((u - k) / .0125, (v + comp * .62 - abs(k) * .35) / .0145) - 1)
    r = mistura(r, hexa(M.COR['almofada']), sola * suave(.08, -.02, alm))
    return dict(cor=r, rug=mistura(M.RUG['pelo'], M.RUG['branco'], b), metal=metal, alt=.0010 * sola * suave(.12, -.2, alm))


def construir():
    return [corpo()]
