"""Capuz erguido: uma meia de pano só, da boca dourada até a ponta mole de trás, com espessura, avesso e fundo fechado.

Um volume dá a forma (a casca da tabela CAPUZ e a corrente da ponta, com emenda macia). Anéis que saem da boca são levados até ele.
O avesso entra da boca como um funil e termina dentro da cabeça: entre o rosto e o pano há fundo escuro, nunca buraco.
"""
from atelie import *
import medidas as M
from partes import pano

COLUNAS = 60
CENTRO = np.array((0, .010, .790))          # de onde saem os raios
# Contorno sem a ponta: z, meia largura, y de trás. A frente sai da linha da boca.
CAPUZ = np.array([
    (.596, .040, .030), (.604, .086, .070), (.612, .112, .090), (.622, .134, .108), (.640, .160, .131), (.660, .1785, .1445), (.680, .1895, .1530), (.700, .1950, .1560), (.720, .1935, .1580), (.740, .1890, .1575), (.760, .1825, .1560),
    (.780, .1750, .1530), (.800, .1680, .1480), (.820, .1615, .1420), (.840, .1560, .1360), (.860, .1505, .1330), (.880, .1445, .1310), (.900, .1375, .1280), (.920, .1280, .1260), (.940, .1155, .1220),
    (.960, .0970, .1060), (.975, .0755, .0880), (.987, .0530, .0640), (.9945, .0345, .0370), (.9980, .0210, .0230), (1.000, .0030, .0030)])
# Boca, lado E, do meio de baixo ao meio de cima: beira de fora e beira de dentro da barra dourada.
FORA = np.array([(0, -.092, .604), (.046, -.086, .606), (.094, -.076, .612), (.130, -.0700, .631), (.152, -.0725, .655), (.162, -.0760, .680), (.165, -.0785, .700), (.160, -.0805, .720), (.1525, -.0835, .740), (.1435, -.0875, .760), (.1355, -.0925, .780),
                 (.129, -.0990, .800), (.122, -.1070, .820), (.113, -.1165, .840), (.103, -.1295, .860), (.0855, -.1460, .880), (.0575, -.1640, .900), (.0300, -.1750, .912), (0, -.1790, .9175)])
DENTRO = np.array([(0, -.106, .621), (.040, -.100, .623), (.083, -.090, .629), (.1150, -.0845, .645), (.1355, -.0870, .6625), (.1455, -.0905, .682), (.1485, -.0930, .700), (.1425, -.0955, .720), (.1345, -.0985, .740), (.126, -.1025, .760), (.1190, -.1085, .780),
                   (.1125, -.1150, .799), (.1050, -.1235, .817), (.0955, -.1340, .835), (.0830, -.1490, .8545), (.0650, -.1660, .8730), (.0420, -.1800, .8865), (.0210, -.1885, .8935), (0, -.1915, .8960)])
# Ponta mole: centro (x, y, z), raio visto de lado e quantas vezes ela é mais larga que grossa, da raiz ao fim. Cai um pouco para o lado E.
PONTA = np.array([(0, .070, .895, .078, 1.50), (.001, .122, .893, .0530, 1.62), (.004, .157, .8765, .0335, 2.10), (.010, .1775, .851, .0215, 2.45), (.015, .1845, .8285, .0165, 2.35)])
# Dobras: por onde passa cada vinco (x, y, z), profundidade e largura.
VINCOS = [
    ([(-.052, .158, .868), (-.020, .184, .880), (.018, .189, .889), (.058, .160, .890)], .0050, .0085),         # duas dobras atravessadas na ponta caída
    ([(-.026, .186, .850), (.012, .2005, .856), (.046, .180, .866)], .0038, .0070),
    ([(-.006, .160, .745), (-.002, .156, .700), (.004, .140, .650)], .0040, .015),
    ([(.118, -.060, .860), (.146, .000, .862), (.138, .060, .876)], .0040, .020),
    ([(-.122, -.060, .852), (-.150, .004, .850), (-.140, .064, .868)], .0040, .020),
    ([(.160, -.030, .652), (.166, .030, .660), (.140, .090, .668)], .0050, .018),
    ([(-.162, -.030, .660), (-.166, .030, .672), (-.138, .092, .684)], .0050, .018)]


def _frente():
    """y da frente da casca em cada altura, para ela passar pela beira da boca."""
    z, w, yb = CAPUZ.T
    x, y = (np.interp(z, FORA[3:, 2], FORA[3:, k]) for k in (0, 1))
    q = np.clip(x / w, 0, .93)
    yc = .012
    f = yc - (yc - y) / (1 - q ** 2.1) ** (1 / 2.1)
    alto = curva([.915, .920, .940, .960, .975, .987, .9945, .998, 1.], [-.1820, -.1745, -.1520, -.1235, -.0960, -.0660, -.0390, -.0210, -.0010])
    f = np.where(z > .912, alto(np.clip(z, .915, 1)), f)
    return np.where(z < .640, np.interp(z, [.596, .604, .612, .622, .640], [-.050, -.075, -.092, -.112, -.140]), f)


_tab = curva(CAPUZ[:, 0], np.column_stack([CAPUZ[:, 1], _frente(), CAPUZ[:, 2]]))
_vincos = [(trilha(p, 40), f, l) for p, f, l in VINCOS]


def fundo_vinco(P):
    """0 no pano liso, 1 no fundo do vinco mais marcado."""
    r = np.zeros(len(P))
    for q, _, larg in _vincos:
        d = np.linalg.norm(P[:, None] - q[None], axis=2)
        k = d.argmin(1)
        r = np.maximum(r, np.exp(-(d.min(1) / larg) ** 2) * np.sin(np.pi * np.clip(k / 39 * .9 + .05, 0, 1)) ** .7)
    return r


def liso(P):
    z = np.clip(P[:, 2], CAPUZ[0, 0], CAPUZ[-1, 0])
    w, y0, y1 = np.moveaxis(_tab(z), -1, 0)
    r = ((np.abs(P[:, 0]) / w) ** 2.1 + (np.abs(P[:, 1] - (y0 + y1) / 2) / ((y1 - y0) / 2)) ** 2.1) ** (1 / 2.1)
    corpo = (r - 1) * np.minimum(w, (y1 - y0) / 2) + np.abs(P[:, 2] - z)
    larga = np.interp(P[:, 1], PONTA[:, 1], PONTA[:, 4])
    Q = np.stack([(P[:, 0] - _desvio(P[:, 1])) / larga, P[:, 1], P[:, 2]], 1)
    c = [np.array((0, y, h)) for y, h in PONTA[:, 1:3]]
    ponta = None
    for a, b, ra, rb in zip(c, c[1:], PONTA[:, 3], PONTA[1:, 3]):
        d = capsula(Q, a, b, ra, rb)
        ponta = d if ponta is None else smin(ponta, d, .008)
    # Embaixo, no meio, o vinco fica marcado (é a silhueta de lado); para os lados a emenda vira uma rampa larga.
    return smin(corpo, ponta, .010 + .055 * suave(.015, .065, np.abs(P[:, 0])) * suave(.150, .105, np.abs(P[:, 0])))


def _desvio(y):
    return np.interp(y, PONTA[:, 1], PONTA[:, 0])


def forma(P):
    P = np.asarray(P, float)
    f = liso(P)
    for q, fundo, larg in _vincos:
        d = np.linalg.norm(P[:, None] - q[None], axis=2)
        k = d.argmin(1)
        f = f + fundo * np.exp(-(d.min(1) / larg) ** 2) * np.sin(np.pi * np.clip(k / 39 * .9 + .05, 0, 1)) ** .7
    return f


def ate_o_pano(O, D):
    O, D = np.asarray(O, float), normaliza(D)
    t = np.full(len(O), .02)
    for _ in range(45):
        t -= forma(O + D * t[:, None]) * .55
    return O + D * t[:, None]


def normal(P, h=6e-4):
    P = np.asarray(P, float)
    return normaliza(np.stack([forma(P + e) - forma(P - e) for e in np.eye(3) * h], -1) / (2 * h))


def assenta(P, vezes=3, passo=.006):
    for _ in range(vezes):
        P = P - normal(P) * np.clip(forma(P), -passo, passo)[:, None] * .8
    return P


def boca():
    """Beiras de fora e de dentro da barra, com COLUNAS pontos: 0 é o meio de baixo, depois sobe pelo lado E."""
    m = COLUNAS // 2
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(FORA, axis=0), axis=1))]
    q = np.linspace(0, s[-1], m + 1)
    r = []
    for tab in (FORA, DENTRO):
        P = curva(s, tab)(q)
        P[[0, -1], 0] = 0
        r.append(np.vstack([P, P[-2:0:-1] * (-1, 1, 1)]))
    return r


def conferir_dobra(p):
    """Para tudo se algum pedaço do direito dobrou: a face tem de olhar para fora do volume e ficar perto dele."""
    F = [f for f in p.F if max(f) < (BARRA - 2) * COLUNAS]
    q = np.array([p.V[list(f)[:3]] for f in F])
    c = np.array([p.V[list(f)].mean(0) for f in F])
    n = normaliza(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]))
    virada, longe = (n * normal(c)).sum(1) < .2, (np.abs(forma(c)) > .012) & (c[:, 2] > .62) & (c[:, 2] < .985)          # nas pontas da tabela a distância não é exata
    if (virada | longe).any():
        raise ValueError(f'capuz: {virada.sum()} faces dobradas e {longe.sum()} longe do pano, perto de {c[virada | longe][:3].round(3).tolist()}')


def capuz():
    fora, dentro = boca()
    # Direito: da boca para trás, os raios giram até a raiz da ponta; dali em diante os anéis seguem o eixo dela.
    d0 = normaliza(fora - CENTRO)
    polo = normaliza(np.array((0, .150, .090)))
    ang = np.arccos(np.clip(d0 @ polo, -1, 1))
    ld = normaliza(d0 - polo * (d0 @ polo)[:, None])
    FIM = np.radians(25 + 19 * np.abs(ld[:, 0]))         # abertura do último cone, por coluna: contorna a raiz da ponta, que é larga
    direito = []
    for t in (.035, .095, .17, .25, .33, .42, .51, .60, .69, .79, .89, 1.):
        a = (FIM + (ang - FIM) * (1 - t))[:, None]
        direito.append(ate_o_pano(np.tile(CENTRO, (COLUNAS, 1)), polo * np.cos(a) + ld * np.sin(a)))
    eixo = trilha(PONTA[:, :3], 60)
    T = normaliza(np.gradient(eixo, axis=0))
    lado = np.array((1., 0, 0))
    q = np.arctan2(ld @ normaliza(np.cross(lado, polo)), ld @ lado)
    ponta = []
    for i in (45, 48, 51, 54, 57, 59):
        D = np.cos(q)[:, None] * lado + np.sin(q)[:, None] * normaliza(np.cross(lado, T[i]))
        ponta.append(ate_o_pano(np.tile(eixo[i], (COLUNAS, 1)), D))
    # Entre a casca e a ponta: meio do caminho, levado até o volume.
    direito += [assenta(direito[-1] + (ponta[0] - direito[-1]) * t, 14, .012) for t in (.20, .40, .60, .80)] + ponta
    fim = eixo[-1]
    g = .85
    direito.append(ate_o_pano(np.tile(fim, (COLUNAS, 1)), D * np.cos(g) + T[-1] * np.sin(g)))
    polo_ponta = ate_o_pano(fim[None], T[-1][None])
    # O pano junta-se à beira da boca aos poucos.
    alvo = ate_o_pano(np.tile(CENTRO, (COLUNAS, 1)), fora - CENTRO)
    for i, k in ((0, .85), (1, .5), (2, .15)):
        direito[i] = direito[i] + (fora - alvo) * k
    G = np.array(direito)
    for _ in range(8):              # iguala a malha sem sair do volume
        m = (np.roll(G, 1, 1) + np.roll(G, -1, 1)) / 4
        m[1:-1] += (G[:-2] + G[2:]) / 4
        novo = G.copy()
        novo[3:-2] = (G * .4 + m * .6)[3:-2]
        novo[3:-2] = assenta(novo[3:-2].reshape(-1, 3)).reshape(novo[3:-2].shape)
        G = novo
    # Barra: gorda, com a beira de trás um degrau acima do pano, dobra para dentro e vira avesso.
    centro_boca = np.array((0, -.10, .775))
    sai = normaliza((fora - centro_boca) * (1, 0, 1))
    n = normaliza(np.cross(np.roll(fora, -1, 0) - np.roll(fora, 1, 0), dentro - fora))
    n = n * np.sign((n * sai).sum(1))[:, None]
    frente = normaliza(dentro - fora)
    meio = (fora + dentro) / 2 + n * .0050
    barra = [fora - frente * .0010 + n * .0002, fora + n * .0036, meio, dentro + n * .0030 - frente * .0015, dentro + frente * .0018 - sai * .0022, dentro - sai * .0062 - frente * .0020, dentro - sai * .0060 + (0, .0105, 0)]
    alvo = np.stack([dentro[:, 0] * .74, np.full(COLUNAS, .030), .770 + (dentro[:, 2] - .770) * .74], 1)
    pa = dentro - sai * .0030 + (0, .024, 0)
    funil = [pa, pa + (alvo - pa) * (.5, .45, .5) + sai * .008, alvo]
    A = [G[-1], *G[-2::-1], *barra, *funil]
    p = pano.aneis('capuz', A, (True, True), cortes=(BARRA, BARRA + 5), tinta=tinta_capuz, cor=M.COR['roxo'])
    p.V[len(A) * COLUNAS] = polo_ponta[0]
    # A UV também corta na raiz da ponta, para ela não esticar.
    r = 10
    p.costura |= {tuple(sorted((r * COLUNAS + j, r * COLUNAS + (j + 1) % COLUNAS))) for j in range(COLUNAS)}
    p.costura -= {tuple(sorted((j, (j + 1) % COLUNAS))) for j in range(COLUNAS)} | {tuple(sorted((j, len(A) * COLUNAS))) for j in range(COLUNAS)}
    p.para_fora()
    conferir_dobra(p)
    return p


BARRA = 23           # número do anel em que o pano vira barra: 12 da casca + 11 da ponta


def tinta_capuz(c):
    r = c.t
    # A folga de 0,05 é para o texel da beira de uma ilha não pegar a cor da outra.
    na_barra = (r > BARRA + .05) & (r < BARRA + 4.95)
    dentro = r >= BARRA + 4.95
    f = fundo_vinco(c.P)
    baixo = suave(.700, .625, c.z)
    alto = suave(.80, .97, c.z)
    # A sombra de contato pesa menos em volta da ponta, para não abrir duas covas escuras dos lados dela.
    perto = suave(.02, .09, c.y) * suave(.76, .82, c.z) * (r < BARRA - 2)
    c.ao = 1 - (1 - c.ao) * (1 - .85 * perto)
    roxo = pano.roxo(c, luz=.45, fundo=np.clip(.60 * f + .50 * baixo + .35 * suave(BARRA - 1.2, BARRA, r), 0, 1), crista=.45 * alto)
    beira = np.minimum(np.abs(r - BARRA - .5) * .006, np.abs(BARRA + 4 - r) * .008)
    ouro = pano.ouro(c, beira, fundo=.70 * suave(BARRA + 3.6, BARRA + 4.4, r))
    s = pano.junto(c, na_barra, ouro, roxo)
    a = pano.avesso(c)
    k = suave(BARRA + 5, BARRA + 7.5, r)[:, None]
    a['cor'] = a['cor'] * (1 - .35 * k)
    s['cor'] = np.where(dentro[:, None], a['cor'], s['cor'])
    s['rug'] = np.where(dentro, .92, s['rug'])
    return s


def construir():
    return [capuz()]
