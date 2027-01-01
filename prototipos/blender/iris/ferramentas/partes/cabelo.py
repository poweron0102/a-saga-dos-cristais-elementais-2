"""Cabelo da Íris, menos a trança.

É uma malha só: colunas que nascem na risca e na coroa e descem pelo contorno até a ponta. Cada mecha é um grupo de colunas
entre dois sulcos. As vizinhas dividem os pontos do sulco até a forquilha; dali para baixo cada uma tem borda, avesso e ponta.
"""
from atelie import *
import medidas as M

TOPO, FUNDO, EXPO = 1.0004, .566, 2.15
CENTRO = np.array((0, .02, .80))          # de onde as mechas são projetadas no contorno
LARG = {.78: .1855, .74: .190, .70: .194, .66: .1945, .64: .184, .62: .167, .60: .146, .58: .107}     # sem as mechas viradas para fora
FUNDURA = {.80: .1915, .78: .1925, .74: .194, .70: .194}      # costas um pouco mais cheias, sem cintura
FRENTE_BAIXA = {.78: -.1375, .74: -.131, .70: -.122, .66: -.110, .64: -.100, .62: -.088, .60: -.070, .58: -.040}
W = np.array((0, .09, .27, .5, .73, .91, 1))      # colunas de uma mecha, juntas perto do sulco
LINHAS = np.array((0, .035, .09, .165, .245, .33, .42, .51, .60, .69, .78, .86, .93, 1))      # da raiz à forquilha
Z_BAIXO = np.array((.772, .736, .702, .677, .658, .642, .628, .615, .603, .592, .582, .572))       # daí para baixo, nas mechas de trás
VIRA = len(LINHAS) + 3                    # linha em que as mechas viradas se soltam das vizinhas
N_PONTA = 8
DEGRAU = .0045                            # quanto o lado E começa mais baixo que o D, no alto da risca
ANEL_PESCOCO = (.028, .030, .588)         # raio em x, em y e altura de onde o fundo termina, dentro do pescoço
RISCA = curva((0, .35, .7, 1), ((.040, .012, .995), (.045, -.028, .989), (.050, -.062, .9765), (.0585, -.087, .9645)))      # da coroa à testa
MIOLO = curva((.59, .62, .645, .67, .70, .81), (.012, .016, .055, .085, .100, .110))      # x em que a parede entra no pescoço e no crânio


# ---------- contorno ----------
def tabela():
    z, a, f, t = np.vstack([(.571, .070, -.020, .080), M.CABELO]).T
    troca = lambda velho, novo: np.array([novo.get(round(q, 3), v) for q, v in zip(z, velho)])
    return curva(grau(z), np.stack([troca(a, LARG), troca(f, FRENTE_BAIXA), troca(t, FUNDURA)], 1))


def grau(z):
    # Em ângulo, o alto e o fundo fecham redondos; em altura, fechariam em bico.
    return np.arcsin(np.clip(2 * (np.asarray(z, float) - FUNDO) / (TOPO - FUNDO) - 1, -1, 1))


TAB = tabela()


def medida(z):
    """Meia largura, meio e meia profundidade do contorno na altura z."""
    a, f, t = np.moveaxis(TAB(grau(z)), -1, 0)
    k = np.minimum(1, np.cos(grau(z)) / .06)
    return np.maximum(a * k, 1e-5), (f + t) / 2, np.maximum((t - f) / 2 * k, 1e-5)


def fora(P):
    a, y0, b = medida(P[..., 2])
    return ((np.abs(P[..., 0]) / a) ** EXPO + (np.abs(P[..., 1] - y0) / b) ** EXPO) ** (1 / EXPO) - 1


def projeta(P, peso=1.):
    """Leva os pontos ao contorno, na linha que sai do CENTRO."""
    P = np.asarray(P, float)
    D = P - CENTRO
    lo, hi = np.full(P.shape[:-1], .3), np.full(P.shape[:-1], 3.)
    for _ in range(34):
        m = (lo + hi) / 2
        f = fora(CENTRO + D * m[..., None]) > 0
        lo, hi = np.where(f, lo, m), np.where(f, m, hi)
    return P + (CENTRO + D * lo[..., None] - P) * np.asarray(peso)[..., None]


def normal(P):
    e = 1e-3
    return normaliza(np.stack([fora(P + d) - fora(P - d) for d in np.eye(3) * e], -1))


def no_z(z, graus):
    """Ponto do contorno na altura z; 0 é o lado E, -90 a frente, 90 as costas."""
    a, y0, b = medida(z)
    r = np.radians(graus)
    c, s = np.cos(r), np.sin(r)
    e = 2 / EXPO
    return np.stack([a * np.sign(c) * np.abs(c) ** e, y0 + b * np.sign(s) * np.abs(s) ** e, np.broadcast_to(z, np.shape(a))], -1)


def frente(x, z):
    a, y0, b = medida(z)
    return np.array((x, y0 - b * max(1 - (abs(x) / a) ** EXPO, 0) ** (1 / EXPO), z))


def lado(y, z, s):
    a, y0, b = medida(z)
    return np.array((s * a * max(1 - (abs(y - y0) / b) ** EXPO, 0) ** (1 / EXPO), y, z))


# ---------- malha ----------
class Tecido:
    """Junta grades de pontos. Pontos iguais viram um só, e a face que perde um lado vira triângulo."""

    def __init__(self):
        self.V, self.num, self.F, self.st, self.costura = [], {}, [], [], []

    def ponto(self, p):
        k = tuple(np.round(np.asarray(p) * 1e6).astype(int))
        if k not in self.num:
            self.num[k] = len(self.V)
            self.V.append(p)
        return self.num[k]

    def face(self, cantos):
        f, st = [], []
        for i, a in cantos:
            if i not in f:
                f.append(i)
                st.append(a)
        if len(f) > 2:
            self.F.append(tuple(f))
            self.st += st

    def grade(self, P, S, T, avesso=False, raiz=None):
        """raiz: primeira linha com o dobro de pontos, para casar com duas mechas do outro lado da risca."""
        m, n = P.shape[:2]
        I = [[(self.ponto(P[i, j]), (S[i, j], T[i, j])) for j in range(n)] for i in range(m)]
        if raiz is not None:
            fina = [(self.ponto(p), (s, 0)) for p, s in zip(raiz, np.interp(np.arange(2 * n - 1) / 2, np.arange(n), S[0]))]
            for j in range(n - 1):
                self.face([fina[2 * j], fina[2 * j + 1], I[1][j]])
                self.face([fina[2 * j + 1], fina[2 * j + 2], I[1][j + 1], I[1][j]])
            self.corta([p[0] for p in fina])
        for i in range(raiz is not None, m - 1):
            for j in range(n - 1):
                q = [I[i][j], I[i][j + 1], I[i + 1][j + 1], I[i + 1][j]]
                self.face(q[::-1] if avesso else q)
        return [[p[0] for p in l] for l in I]

    def corta(self, ids):
        self.costura += [(a, b) for a, b in zip(ids, ids[1:]) if a != b]


# ---------- mechas ----------
def altura_raiz(u, monte):
    """A risca é um vale raso e macio, que some na coroa e antes da testa."""
    v = suave(0, .2, u) * suave(.85, .45, u)
    return np.interp(LINHAS, (0, .035, .09, .2, .5, 1), (-.0004 - .0032 * v, -.0002 - .0018 * v, monte * .5, monte, 0, 0))


class Sulco:
    """Divisa entre duas mechas, da raiz à forquilha ou ao fundo. fundo é quanto ela afunda em cada linha."""

    def __init__(self, u, guia, monte=0., fundura=1.):
        self.u = u
        c = trilha([projeta(RISCA(u))] + [projeta(p) for p in guia], 60)
        self.P = projeta(np.stack([np.interp(LINHAS, np.linspace(0, 1, 60), c[:, k]) for k in range(3)], 1))
        self.fundo = .0075 * suave(.42, .95, LINHAS) * fundura
        self.raiz = altura_raiz(u, monte)


class SulcoDeTras(Sulco):
    """Vai até a barra. graus: ângulos nas alturas GRAUS_Z; fundo: milésimos nas alturas FUNDO_Z; sobe: quanto a barra recorta ali."""
    GRAUS_Z = (.80, .755, .70, .65, .60, .565)
    FUNDO_Z = (.96, .90, .84, .78, .72, .66, .61, .575)

    def __init__(self, guia, graus, fundo, sobe=0.):
        super().__init__(0, guia)
        c = trilha(np.stack([self.GRAUS_Z, np.array(graus) / 300], 1), 90)[::-1]
        self.P = np.vstack([self.P, no_z(Z_BAIXO, np.interp(Z_BAIXO, c[:, 0], c[:, 1] * 300))])
        self.fundo = curva(self.FUNDO_Z, np.array(fundo) / 1000)(self.P[:, 2])
        self.raiz = np.r_[self.raiz, np.zeros(len(Z_BAIXO))]
        self.sobe = sobe


def da_ponta(w0):
    """Distância de cada coluna até a mais alta da mecha: 0 nela, 1 nas bordas."""
    return np.where(W < w0, (w0 - W) / w0, (W - w0) / (1 - w0))


def superficie(a, b, linhas, borda_a=None, borda_b=None, solto=None, gordo=1., w0=.5):
    """Pontos de fora de uma mecha entre os sulcos a e b: `linhas` seguem os sulcos, o resto segue as bordas até a ponta."""
    L, R, fa, fb, ra, rb = a.P[:linhas], b.P[:linhas], a.fundo[:linhas], b.fundo[:linhas], a.raiz[:linhas], b.raiz[:linhas]
    peso = np.ones(linhas)
    if borda_a is not None:
        L, R = np.vstack([L, trilha([L[-1], *borda_a], N_PONTA + 1)[1:]]), np.vstack([R, trilha([R[-1], *borda_b], N_PONTA + 1)[1:]])
        mais = lambda q: np.r_[q, np.full(N_PONTA, q[-1])]
        fa, fb, ra, rb = mais(fa), mais(fb), mais(ra), mais(rb)
        peso = np.r_[peso, solto(np.minimum(L[linhas:, 2], R[linhas:, 2]))]
    P = L[:, None] + (R - L)[:, None] * W[None, :, None]
    P = projeta(P, np.repeat(peso[:, None], len(W), 1))
    u = a.u + (b.u - a.u) * W
    P[0] = projeta(RISCA(u))
    alto = (fa + fb) / 2 * np.minimum(1, np.linalg.norm(R - L, axis=1) / .036)
    alto[0] = 0
    alto[linhas:] *= gordo
    h = (ra - fa)[:, None] + (rb - fb - ra + fa)[:, None] * W + alto[:, None] * (1 - da_ponta(w0) ** 2.8) ** .7
    h[0] = [altura_raiz(q, 0)[0] for q in u]
    P = P + normal(P) * h[..., None]
    # É o entalhe da risca na silhueta.
    x, y, z = np.moveaxis(P, -1, 0)
    P[..., 2] = z - DEGRAU * suave(.036, .062, x) * suave(.120, .066, x) * suave(.925, .965, z) * suave(.10, .04, y) * suave(-.075, -.025, y)
    if borda_a is not None:
        P[-1] = P[-1].mean(0)
    return P


def comprimento(P):
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P.mean(1), axis=0), axis=1))]
    return np.repeat((s / s[-1])[:, None], P.shape[1], 1)


class Cabelo(Tecido):
    """O tecido com as mechas. marcas guarda, por mecha, a fundura dos dois sulcos ao longo dela: a tinta escurece onde afunda."""

    def __init__(self):
        super().__init__()
        self.marcas = []

    def lista(self, P, a, b):
        k, T = len(self.marcas), comprimento(P)
        n = min(len(a.fundo), len(b.fundo), len(P))
        self.marcas.append((T[:n, 0], a.fundo[:n], b.fundo[:n]))
        return np.repeat((k + np.clip(W, .003, .997))[None], len(P), 0), T

    def solta(self, a, b, linhas, borda_a, borda_b, solto=lambda z: suave(.74, .80, z), gordo=1., raiz=None):
        """Mecha com ponta. O avesso só existe abaixo da forquilha; a primeira linha dele mergulha na cabeça e some."""
        P = superficie(a, b, linhas, np.array(borda_a, float), np.array(borda_b, float), solto, gordo)
        S, T = self.lista(P, a, b)
        I = self.grade(P, S, T, raiz=raiz)
        q = P[linhas - 1:]
        w = np.array((0, .3, .7, 1))
        J = q[:, :1] + (q[:, -1:] - q[:, :1]) * w[None, :, None]
        J[1:, 1:3] -= normal(J[1:, 1:3]) * (.010 * np.minimum(1, np.linalg.norm(q[1:, -1] - q[1:, 0], axis=1) / .03))[:, None, None]
        J[0, 1:3] += normaliza((CENTRO - J[0, 1:3]) * (1, 1, 0)) * .030 + (0, 0, .004)
        J[-1] = q[-1, 0]
        self.grade(J, 100 + np.repeat(w[None], len(J), 0), T[linhas - 1:, :4], avesso=True)
        for l in (0, -1):
            self.corta([i[l] for i in I[linhas - 1:]])
        if linhas > len(LINHAS):
            self.corta(I[linhas - 1])          # a ponta virada é uma ilha à parte, senão a UV se dobra
        return P

    def de_tras(self, a, b, w0, desce):
        """Mecha das costas: vai até a barra, faz uma ponta na coluna w0 e entra por baixo até o pescoço."""
        P = superficie(a, b, len(a.P), w0=w0)
        z = P[..., 2]
        fora_xy = normaliza((P - (0, .02, 0)) * (1, 1, 0))
        ponta = desce * (1 - da_ponta(w0) ** 1.3) * suave(.622, .575, z)
        P = P + fora_xy * ponta[..., None] * 1.1
        P[..., 2] += (a.sobe + (b.sobe - a.sobe) * W) * da_ponta(w0) ** 1.5 * suave(.632, .578, z) - ponta
        P = np.concatenate([P, (fora_xy[-1] * (ANEL_PESCOCO[0], ANEL_PESCOCO[1], 0) + (0, .005, ANEL_PESCOCO[2]))[None]])
        S, T = self.lista(P, a, b)
        I = self.grade(P, S, T)
        if len(self.marcas) % 2:
            self.corta([l[0] for l in I])
        self.corta(I[-3])
        return P

    def parede(self, B, s, cheia):
        """Fecha a frente do cabelo de trás, da borda B junto à orelha até o crânio e o pescoço: três mechas que correm ao lado da borda.

        cheia: quanto a parede vem para a frente, abaixo da orelha."""
        z = B[:, 2]
        dentro = np.stack([s * MIOLO(z), .02 - .02 * suave(.70, .80, z), z], 1)
        dentro[-1] = B[-1]
        w = np.array((0, .08, .19, .31, .43, .55, .67, .82, 1))
        volume, onda = np.array((0, .5, .8, .95, 1, .95, .85, .5, 0)), np.array((0, .2, .5, -1, .5, .5, -1, .3, 0))
        larg = np.maximum(np.linalg.norm(dentro - B, axis=1), .001)[:, None]
        # As mechas têm largura fixa; a última coluna antes do pescoço ocupa o que sobra.
        q = w * np.minimum(1, .100 / larg)
        q[:, -2:] = np.stack([(q[:, -3] + 1) / 2, np.ones(len(z))], 1)
        P = B[:, None] + (dentro - B)[:, None] * q[..., None]
        z = z[:-1, None]
        P[:-1, :, 1] -= suave(.755, .640, z) * suave(.575, .625, z) * (cheia * volume + .0022 * onda)
        S, T = np.repeat((201 + w)[None], len(P), 0), np.repeat(np.linspace(0, 1, len(P))[:, None], len(w), 1)
        if s < 0:
            P, S = P[:, ::-1], S[:, ::-1]
        self.corta([l[-1 if s < 0 else 0] for l in self.grade(P, S, T)])


def construir():
    m, f = len(LINHAS), frente
    # Divisas na volta da cabeça: testa, lado D, costas, lado E.
    vao = Sulco(1, [f(.0615, .937), f(.0645, .910), f(.066, .885)])
    franja = [Sulco(.70, [f(.038, .945), f(.033, .895), f(.017, .838)]),
              Sulco(.52, [f(.024, .955), f(-.002, .936), f(-.026, .893), f(-.044, .836)], .001),
              Sulco(.33, [f(-.010, .964), f(-.056, .936), f(-.106, .872), f(-.127, .800)], .001, .8)]
    testa_e = Sulco(.52, [f(.080, .932), f(.107, .893), f(.1235, .845), f(.1275, .800)], .001)
    borda_d = SulcoDeTras([lado(-.020, .93, -1), lado(-.036, .86, -1), lado(-.042, .805, -1)], (201.8, 186, 187, 192, 200, 206), (0, 1, 4, 4, 3, 5, 5, 4))
    borda_e = SulcoDeTras([lado(-.020, .93, 1), lado(-.036, .86, 1), lado(-.042, .805, 1)], (-21.8, -6, -7, -12, -20, -20), (0, 1, 4, 4, 3, 5, 5, 4))
    # Do lado D as mechas de baixo vêm para a frente, até o começo da trança. Duas divisas nascem de outras, no meio do caminho.
    tras = [SulcoDeTras([no_z(.885, meio), no_z(.805, g[0])], g, fundo, sobe) for meio, g, fundo, sobe in (
        (167, (170, 169, 171, 181, 196, 206), (0, 1, 2, 3, 5, 8, 7, 4), 0),
        (156, (152, 150, 152, 161, 175, 183), (0, 0, 1, 3.5, 6, 9, 9, 5), .002),
        (126, (121, 118, 117, 121, 130, 136), (0, 1, 4, 4.5, 4, 6, 8, 5), .005),
        (121, (114, 108, 104, 104, 108, 111), (0, 0, 0, .5, 3, 8, 13, 10), .013),
        (66, (72, 75, 77, 75, 71, 68), (0, 0, 2, 3, 3, 6, 9, 6), .004),
        (48, (53, 55, 53, 47, 41, 38), (0, 1, 4, 3.5, 2, 6, 12, 9), .012),
        (44, (47, 44, 36, 29, 24, 22), (0, 0, 0, 1, 4, 8, 9, 5), .004),
        (13, (10, 12, 9.5, 1, -10, -16), (0, 1, 2, 3, 5, 8, 7, 4), 0))]
    pontas = (.73, .004), (.27, .007), (.5, .011), (.5, .011), (.73, .004), (.27, .010), (.5, .004)

    # Bordas de cada mecha solta, da forquilha à ponta.
    p1, p2, p3, pe = f(-.0045, .785), f(-.0625, .787), f(-.124, .775), f(.1245, .777)
    perto = [(.1255, -.104, .770), (.1215, -.101, .735), (.115, -.097, .706), (.107, -.091, .688)]
    perto_e = [(.1325, -.102, .770), (.1265, -.100, .738), (.117, -.097, .706), (.107, -.091, .688)]
    longe = [(.163, -.052, .765), (.1435, -.068, .729), (.1215, -.0845, .703), (.107, -.091, .688)]
    vira_ad = [(-.194, .009, .650), (-.189, .004, .628), (-.177, -.002, .611), (-.152, .002, .600)]
    vira_bd = [(-.211, .046, .650), (-.205, .034, .624), (-.186, .012, .603), (-.152, .002, .600)]
    vira_ae = [(.190, .014, .650), (.187, .002, .628), (.177, -.010, .609), (.162, -.022, .593)]
    vira_be = [(.204, .046, .650), (.204, .036, .624), (.191, .010, .601), (.162, -.022, .593)]
    livre = lambda z: z * 0
    no_lado_d = lambda borda: [(-x, y, z) for x, y, z in borda]
    t = Cabelo()
    d1 = t.solta(vao, franja[0], m, [f(.054, .850), f(.035, .814), f(.015, .794), p1], [f(.0125, .820), f(.004, .800), p1])
    d2 = t.solta(franja[0], franja[1], m, [f(.006, .819), f(-.010, .802), f(-.034, .791), p2], [f(-.0485, .818), f(-.0555, .800), p2])
    d3 = t.solta(franja[1], franja[2], m, [f(-.057, .818), f(-.078, .803), f(-.103, .787), p3], [f(-.1265, .789), p3])
    d4 = t.solta(franja[2], borda_d, m, no_lado_d(perto), no_lado_d(longe))
    vd = t.solta(borda_d, tras[0], VIRA + 1, vira_ad, vira_bd, livre, 1.5)
    costas = [t.de_tras(a, b, *p) for a, b, p in zip(tras, tras[1:], pontas)]
    ve = t.solta(tras[-1], borda_e, VIRA + 1, vira_be, vira_ae, livre, 1.5)
    t.solta(borda_e, testa_e, m, longe, perto_e, raiz=np.vstack([d4[0, ::-1], d3[0, -2::-1]]))
    t.solta(testa_e, vao, m, [f(.1285, .789), pe], [f(.078, .858), f(.098, .826), f(.112, .798), pe], raiz=np.vstack([d2[0, ::-1], d1[0, -2::-1]]))
    # A parede sai da borda da orelha até onde a mecha virada se solta; dali para baixo, da mecha seguinte.
    t.parede(np.vstack([vd[m - 1:VIRA + 1, 0], costas[0][VIRA + 1:, 0]]), -1, .003)
    t.parede(np.vstack([ve[m - 1:VIRA + 1, -1], costas[-1][VIRA + 1:, -1]]), 1, .017)
    return [Peca('cabelo_calota', np.array(t.V), t.F, np.array(t.st), t.costura, tinta=lambda c: tinta(c, t.marcas), cor=M.COR['cabelo'])]


# ---------- pintura ----------
def tinta(c, marcas):
    """Cor quase chapada: degradê largo de cima para baixo e o fundo dos sulcos um pouco mais escuro. Quem dá o brilho é a luz do jogo."""
    k = M.COR
    escuro, claro = hexa(k['cabelo_escuro']), hexa(k['cabelo_claro'])
    qual, w = np.floor(c.s), c.s % 1
    fio = ruido(np.stack([c.s * 4.7, c.t * 1.5, qual * .7], 1), 1., 3)
    r = pintura_base(c, k['cabelo'], claro, escuro, luz=.10, sombra=.55)
    r = mistura(r, claro, .16 * suave(.58, .74, c.z) * suave(1., .86, c.z) + .09 * fio)
    r = mistura(r, escuro, .30 * suave(.70, .57, c.z))
    # Fios: riscos compridos e discretos, em lugar diferente em cada mecha, que aparecem e somem ao longo dela.
    for k in range(5):
        lugar = (k + .5 + .34 * np.sin(qual * 2.4 + k * 1.9)) / 5 + .018 * np.sin(c.t * 5 + qual + k)
        vai = suave(-.25, .45, ruido(np.stack([c.t * 2.2, qual * 1.3, np.full(c.n, k * 2.1)], 1), 1., 7))
        r = mistura(r, escuro, (.30 if k % 2 else .20) * np.exp(-((w - lugar) / .016) ** 2) * vai * suave(.10, .30, c.t) * suave(1., .85, c.t) * (c.s < 50))
    fundo = np.zeros(c.n)
    for i, (t, a, b) in enumerate(marcas):
        m = qual == i
        fundo[m] = np.maximum(np.exp(-(w[m] / .10) ** 2) * np.interp(c.t[m], t, a), np.exp(-((1 - w[m]) / .10) ** 2) * np.interp(c.t[m], t, b))
    r = mistura(r, escuro, .50 * suave(0, .010, fundo))
    # A risca é quase só pintada: um traço macio que some na coroa e antes da testa, sem brilho.
    u = np.linspace(0, 1, 80)
    alto = np.flatnonzero(c.z > .93)
    d = np.sqrt(((c.P[alto, None] - RISCA(u)) ** 2).sum(-1))
    risca = np.zeros(c.n)
    risca[alto] = suave(.014, .001, d.min(1)) * (suave(0, .3, u) * suave(1, .6, u))[d.argmin(1)]
    r = mistura(r, escuro, .38 * risca)
    # Avesso e parede da frente: mais escuros quanto mais para dentro.
    avesso, parede = (c.s > 50) & (c.s < 150), c.s > 150
    r = mistura(r, escuro, np.where(avesso, .45, np.where(parede, .05 + .45 * suave(.45, 1, w), 0)))
    r = mistura(r, escuro, np.where(parede, .30 * np.maximum(np.exp(-((w - .31) / .05) ** 2), np.exp(-((w - .67) / .05) ** 2)), 0))
    rug = M.RUG['cabelo'] + .20 * suave(.78, .90, c.z) + .25 * risca + .15 * suave(0, .006, fundo)
    return dict(cor=r, rug=rug, alt=.0006 * fio * suave(.05, .20, c.t) * (c.s < 50))
