"""Calça, numa malha só que se abre em duas pernas, e botas de cano alto com o punho dobrado."""
from atelie import *
import medidas as M
from partes.chapa import pano

BACIA = np.array([(.300, .108, -.0920, .0520), (.322, .1070, -.0945, .0530), (.350, .1015, -.0980, .0545), (.380, .0930, -.0995, .0545), (.410, .0850, -.0980, .0530), (.445, .0780, -.0920, .0500)])
PERNA = np.array([  # z, x do meio, meia largura, y da frente, y de trás
    (.286, .0615, .0530, -.0860, .0480), (.262, .0640, .0520, -.0825, .0455), (.238, .0650, .0495, -.0785, .0430), (.218, .0655, .0490, -.0745, .0450), (.203, .0660, .0505, -.0745, .0480), (.191, .0660, .0505, -.0740, .0480),
    (.180, .0660, .0470, -.0660, .0430), (.160, .0660, .0440, -.0600, .0400)])


def calca():
    n = 15
    a = np.radians(np.linspace(-90, 90, n))
    linhas = [M.contorno(BACIA, a, z) for z in (.445, .418, .390, .360, .3285)]
    for l in linhas:
        l[[0, -1], 0] = 0
    ult = linhas[-1]
    ult[:, 2] += .010 * np.cos(a) ** 2 * 0
    ponte = np.array([(0, .032, .3040), (0, -.018, .2930), (0, -.066, .3040)])       # o cavalo, das costas à frente
    V = [np.vstack(linhas), ponte]
    F, st = [], []
    for i in range(len(linhas) - 1):
        F += [(i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j) for j in range(n - 1)]
    q = len(linhas) * n
    anel = [q - n + j for j in range(n)] + [q, q + 1, q + 2]
    m = len(anel)
    q += 3
    # Ângulo de cada ponto do anel em volta do meio da perna.
    g = np.radians(np.r_[np.linspace(-122, 122, n), 151, 180, 209])
    for z, x, w, yf, yb in PERNA:
        e = 2 / 2.15
        c, s = np.cos(g), np.sin(g)
        V.append(np.stack([x + w * np.sign(c) * np.abs(c) ** e, (yf + yb) / 2 + (yb - yf) / 2 * np.sign(s) * np.abs(s) ** e, np.full(m, z)], 1))
        novo = list(range(q, q + m))
        if z == PERNA[0, 0]:
            coxa = novo
        F += [(anel[j], anel[(j + 1) % m], novo[(j + 1) % m], novo[j]) for j in range(m)]
        anel, q = novo, q + m
    V = np.vstack(V)
    V[q - m:q, 2] -= 0
    # Metade D e solda no meio.
    k = len(V)
    F2 = F + [tuple(i + k for i in f[::-1]) for f in F]
    V2 = np.vstack([V, V * (-1, 1, 1)])
    novo2 = np.arange(2 * k)
    meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo2[meio + k] = meio
    usa = np.unique(novo2)
    p = Peca('calca', V2[usa], [tuple(np.searchsorted(usa, novo2[list(f)])) for f in F2], tinta=tinta_calca, cor=M.COR['farda'])
    p.alisar(3, .5, suave(.345, .325, p.V[:, 2]) * suave(.235, .262, p.V[:, 2]) * .9)
    if p.volume() < 0:
        p.virar()
    # Corta atrás no meio e por dentro de cada perna.
    def corte(A, B, n1, n2):
        atras = lambda P: abs(P[0]) < 1e-6 and P[1] > -.02
        dentro = lambda P: P[2] < .300 and abs(P[0]) < .030 and abs(P[1] + .018) < .010
        return (atras(A) and atras(B)) or (dentro(A) and dentro(B) and abs(A[2] - B[2]) > .004) or (abs(A[0]) < 1e-6 and abs(B[0]) < 1e-6 and A[2] < .325 and B[2] < .325)
    # A UV também separa cada perna da bacia, senão o cavalo se dobra sobre ele mesmo.
    for l in (coxa, [i + k for i in coxa]):
        i = np.searchsorted(usa, novo2[l])
        p.costura |= {(min(a, b), max(a, b)) for a, b in zip(i.tolist(), np.roll(i, -1).tolist())}
    return cortar(p, corte)


BOTA = np.array([  # z, x do meio, meia largura, y da frente, y de trás, forma
    (.0000, .0700, .0370, -.0900, .0290), (.0022, .0700, .0420, -.0985, .0350), (.0118, .0700, .0430, -.1010, .0365), (.0138, .0700, .0405, -.0985, .0345), (.0160, .0700, .0422, -.1005, .0360), (.0260, .0695, .0430, -.1005, .0375),
    (.0365, .0685, .0418, -.0955, .0375), (.0450, .0670, .0398, -.0850, .0368), (.0530, .0655, .0384, -.0715, .0360), (.0620, .0640, .0385, -.0600, .0365), (.0720, .0635, .0372, -.0530, .0360),
    (.1150, .0655, .0395, -.0525, .0395), (.1420, .0660, .0420, -.0540, .0405)])
PUNHO = [  # z, quanto sai do cano, marca: a dobra larga da bota
    (.1450, -.0010, -1), (.1290, .0020, 0), (.1255, .0065, .15), (.1290, .0108, .3), (.1520, .0124, .6), (.1740, .0120, .85), (.1785, .0085, .95), (.1770, .0040, 1.1), (.1620, .0010, 1.6)]


def anel_bota(z, x, w, yf, yb, n=20, forma=2.25):
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    e = 2 / forma
    c, s = np.cos(a), np.sin(a)
    larg = w * np.where(s < 0, 1, 1 - .10 * suave(0, 1, s) * (z < .05))
    return np.stack([x + larg * np.sign(c) * np.abs(c) ** e, (yf + yb) / 2 + (yb - yf) / 2 * np.sign(s) * np.abs(s) ** e, np.full(n, z)], 1)


def gira_pe(V, graus=5.):
    """O bico abre um pouco para fora."""
    g = np.radians(graus) * suave(-.035, -.095, V[:, 1]) * suave(.075, .040, V[:, 2])
    W = V.copy()
    W[:, 0] += np.sin(g) * .055
    return W


def bota():
    A = [anel_bota(*l) for l in BOTA]
    p = loft('bota_E', A, (True, True), tinta=tinta_bota, cor=M.COR['bota']).aplicar(gira_pe)
    p.costura |= {(3 * 20 + j, 3 * 20 + (j + 1) % 20) if j < 19 else (60, 79) for j in range(20)}
    f = curva(BOTA[:, 0], BOTA[:, 1:])
    aneis = []
    for z, s, _ in PUNHO:
        x, w, yf, yb = f(min(z, .142))
        aneis.append(anel_bota(z, x, w + s, yf - s, yb + s))
    q = loft('bota_punho_E', aneis, tinta=tinta_punho, cor=M.COR['bota']).para_fora()
    q.st = np.stack([np.zeros(180), np.repeat([l[2] for l in PUNHO], 20)], 1)[q.L]
    return [p, q]


def tinta_calca(c):
    x, frente = np.abs(c.x), suave(0, -.03, c.y)
    n = ruido(c.P * (1, 1, 1.6), 26, 4)
    perto = suave(.235, .200, c.z)
    # Costura da braguilha e dobras que saem do cavalo e juntam em cima da bota.
    fio = lambda d, l: np.exp(-(d / l) ** 2)
    linha = fio(c.x, max(.0011, c.px)) * suave(.300, .312, c.z) * frente
    curva_ = fio(c.x - .0125 * np.sqrt(np.clip((c.z - .318) / .022, 0, 1)), max(.0010, c.px)) * suave(.317, .322, c.z) * frente * (c.x > .001)
    virilha = fio(c.z - .300 - .42 * (x - .008), .0055) * suave(.075, .02, x) * frente
    dobra = fio(np.sin(c.z * 150 + 9 * (c.x - np.sign(c.x) * .066) * np.sign(c.y + .02) * 6), .38) * perto
    escuro = np.clip(.55 * linha + .45 * curva_ + .40 * virilha + .40 * dobra + .22 * suave(-.1, -.7, n), 0, 1)
    r = pano(c, 'farda', .30 * suave(.1, .7, n) + .22 * perto * (1 - dobra), escuro)
    r['alt'] = -.0010 * (linha + curva_) - .0014 * virilha - .0012 * dobra
    return r


def couro_bota(c, claro=0., escuro=0.):
    r = pintura_base(c, M.COR['bota'], M.COR['bota_clara'], M.COR['bota_escura'], luz=.45, sombra=.6, mancha=.03, freq=24)
    r = mistura(r, hexa(M.COR['bota_clara']), np.clip(claro, 0, 1))
    r = mistura(r, hexa(M.COR['bota_escura']), np.clip(escuro, 0, 1))
    return dict(cor=r * 1.08, rug=M.RUG['bota'], metal=.25)


def tinta_bota(c):
    sola = suave(.0140, .0132, c.z)
    n = np.exp(-((c.z - .066 + .10 * (c.y + .02)) / .0042) ** 2) * suave(.02, -.02, c.y)
    bico = np.exp(-((np.abs(c.x) - .072) / .018) ** 2 - ((c.y + .083) / .014) ** 2) * suave(.030, .040, c.z)
    r = couro_bota(c, .45 * bico, .55 * sola + .45 * n + .6 * np.exp(-((c.z - .0140) / .0012) ** 2))
    r['alt'] = -.0014 * n
    return r


def tinta_punho(c):
    return couro_bota(c, .5 * np.exp(-((c.t - .90) / .07) ** 2) + .35 * np.exp(-((c.t - .28) / .09) ** 2), .8 * suave(1., 1.3, c.t) + .6 * suave(0, -.6, c.t))


def construir():
    b = bota()
    return [calca()] + b + [p.espelho() for p in b]
