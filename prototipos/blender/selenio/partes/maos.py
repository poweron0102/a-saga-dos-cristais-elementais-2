"""Mãos e braços nus, numa malha só (adaptada da Íris). Um volume macio dá a forma; uma malha de anéis, costurada dedo a dedo, é puxada até ele.

Espaço da mão: origem no pulso, u para a ponta dos dedos, v para o lado do indicador, n para o dorso.
"""
from atelie import *
import medidas as M

PULSO, PONTA = np.array(M.BRACO['pulso']), np.array(M.BRACO['ponta'])
COTOVELO, OMBRO = np.array(M.BRACO['cotovelo']), np.array(M.BRACO['ombro'])
TAMANHO = 1.36            # a mão dele é bem maior que a da Odete, de onde veio a forma
GIRO = .07               # radianos: quanto o dorso vira para a frente
RAIO_PUNHO = .0195, .0225     # no fundo e na boca do manguito
BRACO_S = (.086, .066, .048, .034)      # anéis do braço: distância do pulso para trás; os do meio são o cotovelo
BRACO_FORMA = [(.090, .0275), (.060, .0270), (.025, .0255), (0, .0250)]       # idem, com o raio
ENGORDA = 1.04, (1.26, 1.12, 1.0, .92)     # quanto os dedos são mais grossos e, em cada junta, mais abertos que os da Íris: aqui saem quase paralelos

# Do indicador ao mínimo: nó, duas juntas e centro da ponta (u, v, n); raio em cada um.
DEDOS = [
    dict(eixo=[(.054, .0262, .0085), (.0715, .0308, .0085), (.0855, .0343, .0058), (.0970, .0370, .0012)], raio=(.0112, .0095, .0091, .0089)),
    dict(eixo=[(.056, .0090, .0108), (.0755, .0106, .0110), (.0930, .0121, .0086), (.1075, .0132, .0043)], raio=(.0115, .0097, .0093, .0091)),
    dict(eixo=[(.054, -.0090, .0095), (.0725, -.0106, .0080), (.0885, -.0121, .0030), (.1010, -.0132, -.0035)], raio=(.0112, .0095, .0091, .0089)),
    dict(eixo=[(.049, -.0258, .0058), (.0640, -.0305, .0030), (.0762, -.0342, -.0036), (.0850, -.0370, -.0106)], raio=(.0104, .0088, .0084, .0082)),
]
for _d in DEDOS:
    _d['raio'] = tuple(x * ENGORDA[0] for x in _d['raio'])
    _d['eixo'] = [(u, v * k, n) for (u, v, n), k in zip(_d['eixo'], ENGORDA[1])]
MEMBRANA = (.0600, .0605, .0565)      # u do fundo do vão entre os dedos
# Polegar no espaço do modelo: raiz dentro da palma, junta da base, junta do meio, centro da ponta.
EIXO_POLEGAR = np.array([(.2165, -.0060, .3530), (.2185, -.0230, .3370), (.2240, -.0385, .3190), (.2305, -.0490, .3020)])      # medidas na mão da Odete, cujo pulso e ponta estão em ODETE
ODETE = np.array((.219, .006, .365)), np.array((.2985, .006, .2860))
RAIO_POLEGAR = (.0165, .0130, .0108, .0092)
FRENTE_POLEGAR = (-.12, -1., .10)     # para onde olha a unha dele
CLARO = M.COR['pele_clara']          # pele virada para cima, como no rosto
UNHA_CLARA = '#F8D3BE'
# Unha: meia largura, meio comprimento, quanto o centro recua da ponta, e quanto ela gira para fora do leque.
UNHAS = [(.0054, .0070, .0014, .10), (.0054, .0072, .0014, .03), (.0053, .0070, .0014, -.03), (.0047, .0062, .0012, -.10)]
UNHA_POLEGAR = (.0050, .0072, .0014, 0.)
ALTURA_UNHA, FUNDO_UNHA = (.0009, .0013), .0024      # quanto a borda e o meio ficam acima da pele; quanto a parede dela entra
ANEIS_PALMA = (.000, .0115, .0230, .0345, .0455)
FURO = 1                 # o polegar nasce entre os anéis FURO e FURO + 2 da palma, nas colunas 18, 19 e 0
CUPULA = np.radians((12, 42, 68))         # anéis da ponta redonda
SOLTO = 1., .8, .4       # quanto os primeiros anéis de cada dedo escorregam, para a pele não dobrar no fundo dos vãos


def _base(pulso, ponta):
    u = normaliza(ponta - pulso)
    n = normaliza(np.array((.644, 0, .765)) - u * u.dot((.644, 0, .765)))
    v = np.cross(u, n)
    v = v if v[1] < 0 else -v
    return np.stack([u, v * np.cos(GIRO) - n * np.sin(GIRO), n * np.cos(GIRO) + v * np.sin(GIRO)])


BASE = _base(PULSO, PONTA)


def para_mao(P):
    return (np.asarray(P, float) - PULSO) @ BASE.T / TAMANHO


def para_mundo(P):
    return PULSO + np.asarray(P, float) @ BASE * TAMANHO


ANTEBRACO = normaliza(PULSO - COTOVELO) @ BASE.T
EIXO_POLEGAR_MAO = (EIXO_POLEGAR - ODETE[0]) @ _base(*ODETE).T
CIMA_POLEGAR = normaliza(FRENTE_POLEGAR) @ _base(*ODETE).T


def _corrente(P, pts, raios, k):
    d = None
    for a, b, ra, rb in zip(pts[:-1], pts[1:], raios[:-1], raios[1:]):
        c = capsula(P, a, b, ra, rb)
        d = c if d is None else smin(d, c, k)
    return d


def _raiz_dedo(d):
    """Começo do osso da palma que leva ao dedo."""
    no = np.array(d['eixo'][0])
    return np.array((.004, no[1] * .36, no[2] * .12))


def forma(P):
    """Distância até a superfície da mão E, no espaço da mão."""
    palma = _corrente(P, [-ANTEBRACO * s for s, _ in BRACO_FORMA], [q for _, q in BRACO_FORMA], .012)
    for d in DEDOS:
        palma = smin(palma, capsula(P, _raiz_dedo(d), d['eixo'][0], .0180, d['raio'][0] - .0012), .009)
    palma = smin(palma, elipsoide(P, (.024, -.0150, -.0055), (.026, .0145, .0145)), .010)
    dedos = None
    for d in DEDOS:
        c = _corrente(P, np.array(d['eixo']), d['raio'], .004)
        dedos = c if dedos is None else np.minimum(dedos, c)
    for a, b, u in zip(DEDOS, DEDOS[1:], MEMBRANA):
        pa, pb = (np.array(q['eixo'][0]) * (0, 1, 1) + (u - .0062, 0, .0015) for q in (a, b))
        palma = smin(palma, capsula(P, pa, pb, .0062, .0062), .004)
    r = smin(palma, dedos, .005)
    return smin(r, _corrente(P, EIXO_POLEGAR_MAO, RAIO_POLEGAR, .006), .024)


def ate_a_pele(origem, direcao, teto):
    """Anda de cada origem, dentro da mão, até a superfície, no máximo `teto`."""
    o, d = np.asarray(origem, float), normaliza(direcao)
    t = np.zeros(len(o))
    for _ in range(50):
        t += np.maximum(-forma(o + d * t[:, None]), 0) * .95
    return o + d * np.minimum(t, teto)[:, None]


def assenta(P, folga=0.):
    """Leva pontos próximos até a superfície, ou até `folga` acima dela."""
    P, h = np.array(P, float), 2e-4
    for _ in range(3):
        g = np.stack([forma(P + e) - forma(P - e) for e in np.eye(3) * h], -1) / (2 * h)
        P -= normaliza(g) * (np.clip(forma(P) - folga, -.004, .004))[:, None]
    return P


def _no_eixo(pts, u):
    """Ponto do eixo do dedo na altura u."""
    pts = np.asarray(pts, float)
    return np.array([np.interp(u, pts[:, 0], pts[:, k]) for k in range(3)])


def _vao(k):
    """Fundo do vão entre o dedo k e o seguinte."""
    u = MEMBRANA[k]
    return (_no_eixo(DEDOS[k]['eixo'], u) + _no_eixo(DEDOS[k + 1]['eixo'], u)) / 2 * (0, 1, 1) + (u, 0, 0)


class Malha:
    """Costura de anéis. Cada ponto é um raio (origem, direção, alcance) que para na pele; todos andam juntos no fim.

    solto: quanto o ponto pode escorregar depois, para igualar a malha onde os tubos se encontram.
    """

    def __init__(self):
        self.O, self.D, self.teto, self.solto, self.F, self.costura = [], [], [], [], [], []

    def anel(self, O, D, teto=1., solto=0.):
        D = np.atleast_2d(D)
        i = len(self.O)
        self.O += list(np.broadcast_to(np.asarray(O, float), D.shape))
        self.D += list(D)
        self.teto += [teto] * len(D)
        self.solto += [solto] * len(D)
        return list(range(i, len(self.O)))

    def liga(self, a, b):
        n = len(a)
        self.F += [(a[j], a[(j + 1) % n], b[(j + 1) % n], b[j]) for j in range(n)]

    def dedo(self, raiz, eixo, raios, cima, lado, paradas, deita=(0., 0.)):
        """Tubo de 8 lados da raiz à ponta. paradas: número da junta mais a fração até a próxima. A UV corta nos dois lados.

        deita: inclina os primeiros anéis, com o lado de `cima` mais para a ponta, para o tubo sair de viés da palma.
        """
        C = trilha(eixo, 121)
        marcas = [np.argmin(np.linalg.norm(C - p, axis=1)) for p in np.asarray(eixo)]
        T, B, N = quadros(C, cima)
        if B[0].dot(lado) < 0:
            B = -B
        a = np.arange(8) * np.pi / 4
        roda = lambda i, k=0.: np.cos(a)[:, None] * B[i] + np.sin(a)[:, None] * (N[i] + T[i] * k)
        antes = raiz
        aneis = []
        for k, s in enumerate(paradas):
            i = int(round(np.interp(s, range(len(marcas)), marcas)))
            aneis.append(self.anel(C[i], roda(i, deita[k] if k < len(deita) else 0.), np.interp(s, range(len(raios)), raios) * 1.25, SOLTO[k] if k < len(SOLTO) else 0.))
        for g in CUPULA:
            aneis.append(self.anel(C[-1], roda(-1) * np.cos(g) + T[-1] * np.sin(g)))
        for q in aneis:
            self.liga(antes, q)
            self.costura += [(antes[0], q[0]), (antes[4], q[4])]
            antes = q
        b = self.anel(C[-1], T[-1])[0]
        self.F += [(antes[j], antes[(j + 1) % 8], b) for j in range(8)]
        self.costura += [(antes[0], b), (antes[4], b)]

    def punho(self):
        """O braço, de dentro da manga até a dobra do pulso: 10 lados, e 20 no último anel, que casa com a palma."""
        n = normaliza(np.array((0, 0, 1)) - ANTEBRACO * ANTEBRACO[2])
        v = np.cross(n, ANTEBRACO)
        a = np.arange(20)[:, None] * np.pi / 10
        roda = np.cos(a) * v + np.sin(a) * n
        aneis = [self.anel(-ANTEBRACO * s, roda[::2]) for s in (*BRACO_S, .022)]
        fim = self.anel(-ANTEBRACO * .010, roda)
        self.F.append(tuple(aneis[0][::-1]))
        for p, q in zip(aneis, aneis[1:]):
            self.liga(p, q)
            self.costura += [(p[5], q[5])]
        meio = aneis[-1]
        for j in range(10):
            j2, m = (j + 1) % 10, fim[2 * j + 1]
            self.F += [(meio[j], m, fim[2 * j]), (meio[j], meio[j2], m), (meio[j2], fim[(2 * j + 2) % 20], m)]
        self.costura += [(aneis[0][j], aneis[0][(j + 1) % 10]) for j in range(10)]
        self.costura += [(meio[5], fim[10])] + [(fim[j], fim[(j + 1) % 20]) for j in range(20)]
        return fim

    def palma(self):
        """Anéis de 20: coluna 0 no lado do indicador, 1 a 9 no dorso, 10 no lado do mínimo, 11 a 19 na palma."""
        lado = lambda a: np.stack([np.zeros_like(a), np.cos(a), np.sin(a)], -1)
        redondo = lado(np.arange(20) * np.pi / 10)
        reto = lado(np.radians([0, 45, *[90] * 7, 135, 180, 225, *[270] * 7, 315]))
        dono = [0, 0, 0, .5, 1, 1.5, 2, 2.5, 3, 3, 3, 3, 3, 2.5, 2, 1.5, 1, .5, 0, 0]
        ossos = [np.stack([_raiz_dedo(d), d['eixo'][0]]) for d in DEDOS]
        r = []
        for u in ANEIS_PALMA:
            t = suave(-.004, .034, u)
            O = np.array([(_no_eixo(ossos[int(k)], u) + _no_eixo(ossos[int(np.ceil(k))], u)) / 2 for k in dono])
            O[:, 0] = u
            r.append(self.anel(O * (1, max(t, .02), 1), redondo * (1 - t) + reto * t, solto=1.))
        # O último anel fica nos nós dos dedos; entre eles, logo antes do fundo do vão.
        O = [_no_eixo(DEDOS[int(k)]['eixo'], DEDOS[int(k)]['eixo'][0][0] + .002) if k % 1 == 0 else _vao(int(k)) - (.0030, 0, 0) for k in dono]
        r.append(self.anel(O, reto, solto=.6))
        return r


def _unhas():
    """De cada unha: centro, eixos do comprimento, da largura e do dorso, e as duas meias medidas."""
    r = []
    for eixo, cima, (larg, comp, recuo, giro) in [*((d['eixo'], (0, 0, 1), q) for d, q in zip(DEDOS, UNHAS)), (EIXO_POLEGAR_MAO, CIMA_POLEGAR, UNHA_POLEGAR)]:
        C = trilha(eixo, 121)
        T, B, N = (q[-1] for q in quadros(C, cima))
        B = B if B[1] > 0 else -B
        r.append((C[-1] - T * recuo, T, B * np.cos(giro) - N * np.sin(giro), N * np.cos(giro) + B * np.sin(giro), comp, larg))
    return r


def unhas(mao):
    """Conchas ovais assentadas no dorso das pontas. A borda entra na malha da mão, e não no volume, para o contorno sair limpo."""
    pele = mao.bvh()
    a = (np.arange(12) + .5) * np.pi / 6
    oval = lambda x: np.sign(x) * np.abs(x) ** .85
    ps = []
    for c, t, b, n, comp, larg in _unhas():
        q = np.stack([oval(np.cos(a)) * comp, oval(np.sin(a)) * larg], 1)
        q = np.vstack([q, q * .975, [(0, 0)]])
        O = c + q[:, :1] * t + q[:, 1:] * b
        V = ate_a_pele(O, np.tile(n, (len(O), 1)), 1.)
        V[12:] = assenta(V[12:], np.repeat(ALTURA_UNHA, (12, 1)))
        V, n = para_mundo(V), n @ BASE
        for j in range(12):
            V[j] = np.array(pele.ray_cast(Vector(V[j] + n * .01), Vector(-n))[0]) - n * FUNDO_UNHA
        F = [(j, (j + 1) % 12, 12 + (j + 1) % 12, 12 + j) for j in range(12)] + [(12 + j, 12 + (j + 1) % 12, 24) for j in range(12)]
        p = Peca('unha_E', V, F, q / (comp, larg), tinta=tinta_unha, dens=2., cor=M.COR['unha'])
        ps.append(p if np.cross(V[12] - V[24], V[13] - V[24]) @ n > 0 else p.virar())
    return junta('unha_E', ps)


def malha():
    m = Malha()
    palma = [m.punho(), *m.palma()]
    f = FURO + 1
    for i, (p, q) in enumerate(zip(palma, palma[1:])):
        no_furo = f <= i < f + 2
        m.F += [(p[c], p[(c + 1) % 20], q[(c + 1) % 20], q[c]) for c in range(18 if no_furo else 20)]
        m.costura += [(p[10], q[10])] + [(p[0], q[0])] * (not no_furo)
    a, b, c = palma[f:f + 3]
    furo = [b[0], c[0], c[19], c[18], b[18], a[18], a[19], a[0]]
    # A metade da unha do polegar fica ligada ao dorso, e a de dentro, à palma.
    m.costura += [(a[0], a[19]), (a[19], a[18]), (a[18], b[18]), (b[0], c[0])]
    m.dedo(furo, EIXO_POLEGAR_MAO, RAIO_POLEGAR, -CIMA_POLEGAR, (0, 0, 1), (1.3, 1.6, 1.85, 2.1, 2.5), (.7, .35))
    nos = palma[-1]
    vaos = [m.anel(_vao(k) - (.0062, 0, -.0015), (1, 0, .8), .0064, 1.)[0] for k in range(3)]
    lados = [nos[0], *vaos, nos[10]]
    for k, d in enumerate(DEDOS):
        i = 2 * k + 1
        raiz = [lados[k], *nos[i:i + 3], lados[k + 1], *[nos[20 - i - j] for j in (2, 1, 0)]]
        m.dedo(raiz, d['eixo'], d['raio'], (0, 0, 1), (0, 1, 0), (.52, .97, 1.35, 1.75, 2.05, 2.4))
    p = Peca('mao_E', ate_a_pele(m.O, m.D, np.array(m.teto)), m.F, None, m.costura, tinta=tinta_pele, dens=1.4, cor=M.COR['pele'])
    for _ in range(40):
        p.alisar(1, .5, m.solto).aplicar(assenta)
    # O quadrado é partido entre os cantos 0 e 2: começa no canto que deixa a dobra mais perto da pele.
    meio = lambda f, i: np.abs(forma((p.V[f[:, i]] + p.V[f[:, i + 2]]) / 2))
    q = [i for i, f in enumerate(p.F) if len(f) == 4]
    f = np.array([p.F[i] for i in q])
    for i in np.array(q)[meio(f, 1) < meio(f, 0)]:
        p.F[i] = p.F[i][1:] + p.F[i][:1]
    p.L = np.concatenate([np.asarray(f) for f in p.F])
    return p.aplicar(para_mundo).para_fora()


def tinta_pele(c):
    lado = (np.sign(c.P[:1, 0]).item(), 1, 1)          # a mão D é pintada como se fosse a E
    P, N = para_mao(c.P * lado), (c.N * lado) @ BASE.T
    perto = lambda q, r: np.exp(-((P - q) ** 2).sum(1) / r ** 2)
    maior = lambda qs, r: np.max([perto(np.asarray(q), r) for q in qs], 0)
    dorso, sola = suave(.1, .8, N[:, 2]), suave(.1, .8, -N[:, 2])
    cor = pintura_base(c, M.COR['pele'], CLARO, M.COR['pele_sombra'], sombra=.55, mancha=.012)
    # Sombra no fundo dos vãos e nos lados dos dedos que se olham.
    entre = suave(.052, .066, P[:, 0]) * suave(.55, 1., np.abs(N[:, 1])) * (np.abs(P[:, 1]) < .036)
    cor = mistura(cor, hexa(M.COR['pele_sombra']), np.maximum(.40 * maior([_vao(k) for k in range(3)], .0070), .35 * entre))
    # Rosado nos nós, nas pontas e na palma.
    pontas = [d['eixo'][3] for d in DEDOS] + [EIXO_POLEGAR_MAO[3]]
    juntas = [np.array(d['eixo'][1]) + (0, 0, d['raio'][1]) for d in DEDOS]
    nos = [np.array(d['eixo'][0]) + (0, 0, d['raio'][0]) for d in DEDOS]
    rosa = np.max([.50 * maior(pontas, .0125), .30 * dorso * maior(juntas, .0065), .24 * dorso * maior(nos, .0085), .16 * sola], 0)
    cor = mistura(cor, hexa(M.COR['corado']), rosa)
    # Pele um pouco mais escura em volta das unhas.
    for q, t, b, n, comp, larg in _unhas():
        d = P - q
        r = np.hypot(d @ t / comp, d @ b / larg)
        cor = mistura(cor, hexa(M.COR['pele_sombra']), .45 * np.exp(-((r - 1) / .22) ** 2) * suave(.003, .006, d @ n))
    antebraco = suave(-.02, -.05, P[:, 0])          # some na sombra da manga
    cor = mistura(cor, hexa(M.COR['pele_sombra']), .55 * antebraco)
    cotovelo = 0 * np.exp(-(((P - (-ANTEBRACO * .076 + np.array((0, 0, .030)))) / .016) ** 2).sum(1))
    return dict(cor=mistura(cor, hexa(M.COR['corado']), .25 * cotovelo), rug=M.RUG['pele'])


def tinta_unha(c):
    r = np.hypot(c.s, c.t)
    cor = pintura_base(c, M.COR['unha'], UNHA_CLARA, M.COR['corado'], luz=.3, sombra=.3, mancha=0)
    cor = mistura(cor, hexa(UNHA_CLARA), .45 * np.exp(-((c.t + .15) / .40) ** 2 - (c.s / .60) ** 2))
    return dict(cor=mistura(cor, hexa(M.COR['corado']), .55 * suave(.72, 1., r)), rug=.40)


def construir():
    mao = malha()
    ps = [mao, unhas(mao)]
    return ps + [p.espelho() for p in ps]
