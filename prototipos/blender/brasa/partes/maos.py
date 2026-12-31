"""Luvas grossas de couro, com cinco dedos e punho largo. Um volume macio dá a forma da mão; uma malha de anéis, costurada dedo a dedo, é puxada até ele.

Para outro personagem: M.BRACO diz onde ela fica; ESCALA, DEDOS, RAIO_PUNHO e BOCA dão o tamanho. Mão nua: ESCALA 1, RAIO_PUNHO fino e as unhas da Íris.

Espaço da mão, em tamanho de mão nua: origem no pulso, u para a ponta dos dedos, v para o lado do indicador, n para o dorso.
"""
from atelie import *
import medidas as M

PULSO, PONTA = np.array(M.BRACO['pulso']), np.array(M.BRACO['ponta'])
COTOVELO, POLEGAR = np.array(M.BRACO['cotovelo']), np.array(M.BRACO['polegar'])
GIRO = .07               # radianos: quanto o dorso vira para a frente
ESCALA = 1.22            # a luva sobre o tamanho da mão nua da Íris
CURTO = .92              # dedos e palma mais curtos em relação à largura
RAIO_PUNHO = .0300, .0290     # do pulso da luva, dentro do punho e na dobra
# Punho: eixo da boca até a dobra do pulso e o perfil (distância da boca, raio, 0 couro, 1 debrum claro, 2 avesso). Fundura em y sobre a largura.
BOCA, DOBRA = (.1800, .0110, .4395), (.2220, .0040, .3850)
PUNHO = [(.0360, .0360, 2), (.0060, .0480, 2), (-.0010, .0515, 1), (-.0014, .0545, 1), (.0020, .0565, 1), (.0105, .0560, 1), (.0128, .0535, 0), (.0136, .0515, 0), (.0300, .0490, 0), (.0470, .0450, 0),
         (.0585, .0420, 0), (.0640, .0405, 0), (.0690, .0432, 0), (.0745, .0438, 0), (.0795, .0405, 0), (.0800, .0300, 0)]
PUNHO_Y = 1.05
PUNHO_LADOS = 20

# Do indicador ao mínimo: nó, duas juntas e centro da ponta (u, v, n); raio em cada um.
DEDOS = [
    dict(eixo=[(.054, .0262, .0085), (.0715, .0308, .0085), (.0855, .0343, .0058), (.0970, .0370, .0012)], raio=(.0112, .0095, .0091, .0089)),
    dict(eixo=[(.056, .0090, .0108), (.0755, .0106, .0110), (.0930, .0121, .0086), (.1075, .0132, .0043)], raio=(.0115, .0097, .0093, .0091)),
    dict(eixo=[(.054, -.0090, .0095), (.0725, -.0106, .0080), (.0885, -.0121, .0030), (.1010, -.0132, -.0035)], raio=(.0112, .0095, .0091, .0089)),
    dict(eixo=[(.049, -.0258, .0058), (.0640, -.0305, .0030), (.0762, -.0342, -.0036), (.0850, -.0370, -.0106)], raio=(.0104, .0088, .0084, .0082)),
]
MEMBRANA = (.0600, .0605, .0565)      # u do fundo do vão entre os dedos
# Polegar no espaço do modelo: raiz dentro da palma, junta da base, junta do meio, centro da ponta.
EIXO_POLEGAR = np.array([(.2235, -.0080, .3640), (.2235, -.0300, .3480), (.2290, -.0465, .3310), POLEGAR + (0, .0030, .0010)])
RAIO_POLEGAR = (.0160, .0128, .0114, .0106)
FRENTE_POLEGAR = (-.12, -1., .10)     # para onde olha o dorso dele
ANEIS_PALMA = (.000, .0115, .0230, .0345, .0455)
FURO = 1                 # o polegar nasce entre os anéis FURO e FURO + 2 da palma, nas colunas 18, 19 e 0
CUPULA = np.radians((12, 42, 68))         # anéis da ponta redonda
SOLTO = 1., .8, .4       # quanto os primeiros anéis de cada dedo escorregam, para a pele não dobrar no fundo dos vãos
FUNDO_PUNHO = .024, .014, .006          # anéis do pulso, para dentro do punho
for _d in DEDOS:
    _d['eixo'] = [(u * CURTO, v * 1.05, n) for u, v, n in _d['eixo']]
    _d['raio'] = tuple(r * 1.08 for r in _d['raio'])
MEMBRANA, ANEIS_PALMA = tuple(u * CURTO for u in MEMBRANA), tuple(u * CURTO for u in ANEIS_PALMA)


def _base():
    u = normaliza(PONTA - PULSO)
    n = normaliza(np.array((.644, 0, .765)) - u * u.dot((.644, 0, .765)))
    v = np.cross(u, n)
    v = v if v[1] < 0 else -v
    return np.stack([u, v * np.cos(GIRO) - n * np.sin(GIRO), n * np.cos(GIRO) + v * np.sin(GIRO)])


BASE = _base()


def para_mao(P):
    return (np.asarray(P, float) - PULSO) @ BASE.T / ESCALA


def para_mundo(P):
    return PULSO + np.asarray(P, float) * ESCALA @ BASE


ANTEBRACO = normaliza(PULSO - COTOVELO) @ BASE.T
EIXO_POLEGAR_MAO = para_mao(EIXO_POLEGAR)
CIMA_POLEGAR = normaliza(FRENTE_POLEGAR) @ BASE.T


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
    palma = capsula(P, -ANTEBRACO * .09, ANTEBRACO * .002, *RAIO_PUNHO)
    for d in DEDOS:
        palma = smin(palma, capsula(P, _raiz_dedo(d), d['eixo'][0], .0165, d['raio'][0] - .0012), .009)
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
        """Dentro do manguito bastam 10 lados; na dobra já são os 20 da palma."""
        n = normaliza(np.array((0, 0, 1)) - ANTEBRACO * ANTEBRACO[2])
        v = np.cross(n, ANTEBRACO)
        a = np.arange(20)[:, None] * np.pi / 10
        roda = np.cos(a) * v + np.sin(a) * n
        fundo, meio, fim = (self.anel(-ANTEBRACO * s, roda[::k]) for s, k in zip(FUNDO_PUNHO, (2, 2, 1)))
        self.F.append(tuple(fundo[::-1]))
        self.liga(fundo, meio)
        for j in range(10):
            j2, m = (j + 1) % 10, fim[2 * j + 1]
            self.F += [(meio[j], m, fim[2 * j]), (meio[j], meio[j2], m), (meio[j2], fim[(2 * j + 2) % 20], m)]
        self.costura += [(fundo[j], fundo[(j + 1) % 10]) for j in range(10)]
        self.costura += [(fundo[0], meio[0]), (meio[0], fim[0]), (fundo[5], meio[5]), (meio[5], fim[10])]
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
    p = Peca('luva_E', ate_a_pele(m.O, m.D, np.array(m.teto)), m.F, None, m.costura, tinta=tinta_luva, dens=1., cor=M.COR['luva'])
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


def punho():
    """Cano da luva: boca larga com debrum claro grosso, avesso à vista e uma dobra gorda no pulso. st = (tipo do anel, distância da boca)."""
    b, d = np.array(BOCA), np.array(DOBRA)
    T = normaliza(d - b)
    F = normaliza(np.array((0, -1., 0)) - T * -T[1])
    L = np.cross(T, F)
    a = np.linspace(0, 2 * np.pi, PUNHO_LADOS, endpoint=False)
    A = [b + T * u + (L * np.cos(a)[:, None] + F * np.sin(a)[:, None] * PUNHO_Y) * r for u, r, _ in PUNHO]
    p = loft('luva_punho_E', A, (False, True), corte=0, tinta=tinta_punho, dens=1., cor=M.COR['luva'])
    n, m = PUNHO_LADOS, len(PUNHO)
    # O tipo é por face, para a cor trocar seca na beira do debrum.
    u = np.r_[np.repeat([q[0] for q in PUNHO], n), PUNHO[-1][0]]
    tipo = np.repeat([PUNHO[min(i // n, m - 1)][2] for i in range(len(p.F))], [len(f) for f in p.F])
    p.st = np.stack([tipo, u[p.L]], 1)
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in (2, 6) for j in range(n)}
    if p.volume() < 0:
        p.virar()
    return p


# ---------- pintura ----------
def couro(c, claro=0., escuro=0.):
    r = pintura_base(c, M.COR['luva'], M.COR['luva_clara'], M.COR['luva_escura'], luz=.40, sombra=.80, mancha=.03, freq=30)
    r = mistura(r, hexa(M.COR['luva_clara']), .55 * np.clip(claro, 0, 1))
    return mistura(r, hexa(M.COR['luva_escura']), .80 * np.clip(escuro, 0, 1))


def tinta_luva(c):
    lado = (np.sign(c.P[:1, 0]).item(), 1, 1)          # a mão D é pintada como se fosse a E
    P, N = para_mao(c.P * lado), (c.N * lado) @ BASE.T
    perto = lambda q, r: np.exp(-((P - q) ** 2).sum(1) / r ** 2)
    maior = lambda qs, r: np.max([perto(np.asarray(q), r) for q in qs], 0)
    dorso = suave(.1, .8, N[:, 2])
    entre = suave(.048, .060, P[:, 0]) * suave(.55, 1., np.abs(N[:, 1])) * (np.abs(P[:, 1]) < .036)
    juntas = [np.array(d['eixo'][1]) + (0, 0, d['raio'][1]) for d in DEDOS]
    nos = [np.array(d['eixo'][0]) + (0, 0, d['raio'][0]) for d in DEDOS]
    pontas = [np.array(d['eixo'][3]) + (.004, 0, .006) for d in DEDOS]
    claro = np.max([.8 * dorso * maior(nos, .0100), .6 * dorso * maior(juntas, .0070), .5 * maior(pontas, .0110)], 0)
    # Três costuras no dorso, dos vãos dos dedos para o pulso.
    risco = np.zeros(c.n)
    for k in range(3):
        v = _vao(k)
        d = np.abs(P[:, 1] - v[1] * mistura(.62, 1, np.clip(P[:, 0] / v[0], 0, 1)))
        risco = np.maximum(risco, suave(.0014, .0004, d) * dorso * suave(.012, .022, P[:, 0]) * suave(v[0], v[0] - .004, P[:, 0]))
    escuro = np.max([.75 * maior([_vao(k) for k in range(3)], .0075), .55 * entre, .8 * risco], 0)
    return dict(cor=couro(c, claro, escuro), rug=M.RUG['couro'], alt=-.0010 * risco)


def tinta_punho(c):
    r = couro(c, .30 * np.exp(-((c.t - .022) / .008) ** 2) + .4 * np.exp(-((c.t - .0725) / .003) ** 2), np.exp(-((c.t - .0635) / .0035) ** 2) + .7 * suave(.0175, .0140, c.t))
    deb = pintura_base(c, M.COR['punho'], '#EADDBE', M.COR['punho_escuro'], luz=.4, sombra=.7)
    r = np.where((c.s > .5)[:, None], deb, r)
    r = mistura(r, hexa(M.COR['punho_escuro']) * .55, 1. * (c.s > 1.5))
    return dict(cor=r, rug=np.where(c.s > .5, .75, M.RUG['couro']))


def construir():
    ps = [malha(), punho()]
    return ps + [p.espelho() for p in ps]
