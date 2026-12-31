"""Cabeça da Dona Odete (adaptada da Brasa): pele do rosto, nuca, olhos, cílios, sobrancelhas e orelha redonda.

Para outro personagem: troque as constantes daqui até `_aneis`, as cores em medidas.COR e as da seção de pintura.
O rosto é uma grade regular em (ângulo em volta da cabeça, altura) com um bloco trocado por anéis em volta de cada olho.
Assim as linhas da malha contornam a pálpebra, e piscar vai ser só fechar esses anéis.
"""
from atelie import *
import medidas as M

# ---------- forma da cabeça ----------
QUINA_ROSTO = 2.38                 # o rosto é um pouco mais chato que o crânio (2,15), como nos protagonistas
BORDA = math.radians(120), math.pi       # até onde a pele vai para trás: em cima (daí em diante é a nuca) e embaixo do queixo, onde fecha
FIOS_Z = [.5505, .5560, .5630, .5730, .5850, .5960, .6035, .6105, .6200, .6300, .6370, .6430, .6490, .6555, .6630, .6720, .6820, .6920, .7040, .7180, .7400, .7700, .8150, .8450]
MEIO_X = [0., .0055, .0140]        # colunas finas entre os olhos, para o nariz
BLOCO_X, BLOCO_Z = (.0215, .1100), (.6300, .7180)       # região dos anéis do olho
LADO = (.20, .44, .70)             # colunas entre o olho e a borda de trás
QUEIXO = (0., -.075, .5465)        # polo de baixo
PERFIL = curva([.5480, .5560, .5700, .5950, .6200, .6420], [.0120, .0125, .0110, .0090, .0070, 0])      # quanto a frente avança da boca ao queixo
ZONAS = dict(face=2.2, lado=.8, alto=.8, baixo=.8)      # ilhas da pele e quanta textura cada uma ganha: só a face tem desenho

# ---------- nariz ----------
NARIZ_Z, NARIZ_SALTA, NARIZ_LARG = M.NARIZ_Z, .0285, .0165

# ---------- olho ----------
# Distância da borda da pálpebra ao centro do olho, por ângulo: 0 no canto de fora, 90 em cima.
OLHO_BORDA = np.array([(0, .0300), (19, .0288), (35, .0265), (50, .0245), (70, .0213), (90, .0206), (112, .0216), (135, .0250), (155, .0266), (175, .0272), (195, .0268), (215, .0254), (235, .0236), (258, .0218), (280, .0218), (302, .0236), (325, .0268), (342, .0290)])
OLHO_FUNDO = .0030                 # quanto o branco fica atrás da borda da pálpebra
IRIS = dict(x=.0600, z=.6775, rx=.0195, rz=.0216)       # encosta na pálpebra de baixo e entra sob o cílio
PALPEBRA = (.14, .32, .60)         # anéis de pele entre a borda do olho e o bloco

# ---------- sobrancelha: por onde passa, de dentro para fora ----------
SOBRANCELHA = [(.0370, .7262), (.050, .7270), (.064, .7262), (.080, .7212), (.092, .7148), (.1010, .7075)]

# ---------- boca ----------
SORRISO = .0105                    # quanto o canto sobe
BOCA_TRACO = .00165                # meia espessura da linha

# ---------- orelha redonda E ----------
ORELHA_CENTRO = 95., .6530        # onde ela nasce: ângulo em volta da cabeça (graus, a partir da frente) e altura
ORELHA_ALTO, ORELHA_LARGO = .0395, .0310       # meia altura e meia largura
ORELHA_ABRE = 36.                  # graus: quanto a beira de trás se afasta da cabeça
ORELHA_PENDE = 8.                  # graus: quanto o alto cai para trás
ORELHA_SAI = .0100                 # quanto a beira da frente fica acima da pele
ORELHA_LOBULO = .08                # quanto ela estreita embaixo
ORELHA_COLUNAS = 20

_aneis = curva(M.CRANIO[:, 0], M.CRANIO[:, 1:])


def g(x, centro, largura):
    return np.exp(-((x - centro) / largura) ** 2)


# ---------- superfície da pele ----------
def _base(a, z):
    """Cabeça lisa. a é o ângulo a partir da frente, positivo para o lado E."""
    w, y0, y1 = np.moveaxis(_aneis(z), -1, 0)
    e = np.where(np.cos(a) > 0, QUINA_ROSTO, 2.15)
    r = (np.abs(np.sin(a)) ** e + np.abs(np.cos(a)) ** e) ** (-1 / e)
    return np.stack([w * r * np.sin(a), (y0 + y1) / 2 - (y1 - y0) / 2 * r * np.cos(a), np.asarray(z, float)], -1)


def _normal(f, a, z, h=.002):
    da = f(a + h * 6, z) - f(a - h * 6, z)
    dz = f(a, z + h) - f(a, z - h)
    return normaliza(np.cross(da, dz))


def linha_boca(x):
    """Altura da linha da boca: sorriso que sobe nos cantos."""
    q = np.minimum(np.abs(x) / M.BOCA_MEIA, 1.25)
    return M.BOCA_Z - .0018 + SORRISO * q ** 2


def pele(a, z):
    """A cabeça com bochecha, testa, nariz, boca e queixo."""
    P = _base(a, z)
    n = _normal(_base, a, z)
    x, m, zb = P[..., 0], np.abs(P[..., 0]), z - linha_boca(P[..., 0])
    fora = .0065 * g(m, .080, .034) * g(z, .628, .022)                 # bochecha
    frente = .0030 * g(z, .745, .030) * suave(.105, .02, m)            # testa
    frente -= .0025 * g(z, .690, .020) * g(m, 0, .028)                 # recuo entre os olhos
    sobe = np.where(z > NARIZ_Z, .0190, .0125)
    frente += NARIZ_SALTA * np.exp(-(np.abs(z - NARIZ_Z) / sobe) ** 2 - (m / NARIZ_LARG) ** 2)
    na_boca = suave(M.BOCA_MEIA + .006, M.BOCA_MEIA - .008, m)
    frente -= .0010 * g(zb, 0, .0022) * na_boca
    frente += .0008 * g(zb, -.0050, .0034) * g(m, 0, .014)             # lábio de baixo
    frente += PERFIL(z) * g(m, 0, .050) * suave(-.1, .6, np.cos(a))    # boca e queixo
    P = P + n * fora[..., None]
    P[..., 1] -= frente
    return P


def angulo(x, z):
    """Ângulo da pele lisa que fica nesse x, na frente da cabeça."""
    q = np.clip(np.abs(x) / _aneis(z)[..., 0], 0, .9999)
    return np.sign(x) * np.arctan2(q, (1 - q ** QUINA_ROSTO) ** (1 / QUINA_ROSTO))


def na_pele(x, z, folga=0.):
    """Ponto e normal da pele vistos de frente em (x, z)."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    a = angulo(x, z)
    n = _normal(pele, a, z)
    return pele(a, z) + n * folga, n


_borda = curva(np.r_[OLHO_BORDA[:, 0] - 360, OLHO_BORDA[:, 0], OLHO_BORDA[:, 0] + 360], np.tile(OLHO_BORDA[:, 1], 3))


def raio_olho(f):
    return _borda(np.degrees(f) % 360)


def contorno_olho(f, escala=1.):
    """Borda do olho E de frente. f é o ângulo: 0 no canto de fora, 90 graus em cima."""
    r = raio_olho(f) * escala
    return M.OLHO['x'] + r * np.cos(f), M.OLHO['z'] + r * np.sin(f)


def no_olho(x, z):
    """Distância ao centro do olho E em raios do contorno (1 é a borda) e o ângulo."""
    u, v = np.abs(x) - M.OLHO['x'], z - M.OLHO['z']
    f = np.arctan2(v, u)
    return np.hypot(u, v) / raio_olho(f), f


def _plano_do_olho():
    f = np.radians([0, 90, 180, 270])
    x, z = contorno_olho(f)
    y = na_pele(x, z)[0][:, 1]
    sx, sz = (y[0] - y[2]) / (x[0] - x[2]), (y[1] - y[3]) / (z[1] - z[3])
    return max(y[0] - sx * (x[0] - M.OLHO['x']), y[2] - sx * (x[2] - M.OLHO['x'])), sx, sz


PLANO = _plano_do_olho()


def fundo_olho(x, z):
    """y do branco do olho E: um plano virado para fora, de leve côncavo."""
    r, _ = no_olho(x, z)
    y0, sx, sz = PLANO
    return y0 + sx * (x - M.OLHO['x']) + sz * (z - M.OLHO['z']) + OLHO_FUNDO + .0018 * (1 - np.minimum(r, 1) ** 2)


# ---------- malha do rosto ----------
def malha_rosto():
    """Metade E do rosto: a grade, os anéis do olho, a parede da pálpebra e o polo do queixo. Devolve pontos, faces e a zona de cada face."""
    a0, a1 = angulo(np.array(BLOCO_X), np.full(2, M.OLHO['z']))
    cols = np.r_[angulo(np.array(MEIO_X), np.full(len(MEIO_X), M.OLHO['z'])), np.linspace(a0, a1, 9), a1 + (BORDA[0] - a1) * np.r_[LADO, 1]]
    j0, j1 = len(MEIO_X), len(MEIO_X) + 8
    i0, i1 = FIOS_Z.index(BLOCO_Z[0]), FIOS_Z.index(BLOCO_Z[1])
    A, Z = np.meshgrid(cols, FIOS_Z)
    # Embaixo do queixo as colunas de trás se abrem até se encontrar, para a pele dar a volta no pescoço.
    abre = mistura(1, (BORDA[1] - a1) / (BORDA[0] - a1), suave(.625, .580, Z))
    A = np.where(A > a1, a1 + (A - a1) * abre, A)
    x = _base(A, Z)[..., 0]
    # Perto da boca as linhas da malha sobem junto com o sorriso.
    Z = Z + (linha_boca(x) - M.BOCA_Z) * g(Z, M.BOCA_Z, .0085) * suave(.085, .036, np.abs(x))
    ni, nj = A.shape
    P2 = [np.stack([A, Z], -1).reshape(-1, 2)]
    F, zona = [], []
    for i in range(ni - 1):
        for j in range(nj - 1):
            if not (i0 <= i < i1 and j0 <= j < j1):
                F.append((i * nj + j, i * nj + j + 1, (i + 1) * nj + j + 1, (i + 1) * nj + j))
                zona.append('baixo' if i == 0 else 'alto' if i == ni - 2 else 'lado' if j >= j1 else 'face')
    volta = [(i0, j) for j in range(j0, j1)] + [(i, j1) for i in range(i0, i1)] + [(i1, j) for j in range(j1, j0, -1)] + [(i, j0) for i in range(i1, i0, -1)]
    fora = np.array([(A[p], Z[p]) for p in volta])
    # Cada ponto do bloco vai para a borda do olho na direção em que está.
    u = (fora[:, 0] - (a0 + a1) / 2) / ((a1 - a0) / 2)
    v = (fora[:, 1] - sum(BLOCO_Z) / 2) / ((BLOCO_Z[1] - BLOCO_Z[0]) / 2)
    ang = np.unwrap(np.arctan2(v, u))
    ang = ang + .5 * (np.linspace(ang[0], ang[0] + 2 * np.pi, len(ang), endpoint=False) - ang)
    xr, zr = contorno_olho(ang)
    borda = np.stack([angulo(xr, zr), zr], -1)
    m, q = len(volta), ni * nj
    ant = [i * nj + j for i, j in volta]
    for f in PALPEBRA[::-1] + (0.,):
        P2.append(borda + (fora - borda) * f)
        novo = list(range(q, q + m))
        F += [(ant[k], ant[(k + 1) % m], novo[(k + 1) % m], novo[k]) for k in range(m)]
        ant, q = novo, q + m
    P2 = np.vstack(P2)
    V = pele(P2[:, 0], P2[:, 1])
    # Parede da pálpebra: entra reto até passar do branco do olho.
    parede = V[ant].copy()
    parede[:, 1] = fundo_olho(xr, zr) + .003
    V = np.vstack([V, parede])
    F += [(ant[k], ant[(k + 1) % m], q + (k + 1) % m, q + k) for k in range(m)]
    zona += ['face'] * (len(F) - len(zona))
    # Embaixo do queixo a malha fecha num polo.
    q += m
    meio = np.array(QUEIXO) + (V[:nj] - QUEIXO) * (.55, .55, .35)
    V = np.vstack([V, meio, [QUEIXO]])
    F += [(q + j, q + j + 1, j + 1, j) for j in range(nj - 1)]
    F += [(q + nj, q + j + 1, q + j) for j in range(nj - 1)]
    zona += ['baixo'] * (len(F) - len(zona))
    # Os pontos da grade que os anéis do olho substituíram saem.
    usa = np.unique(np.concatenate(F))
    return V[usa], [tuple(np.searchsorted(usa, f)) for f in F], zona


def rosto():
    V, F, zona = malha_rosto()
    n = len(V)
    F2 = F + [tuple(i + n for i in f[::-1]) for f in F]
    V2 = np.vstack([V, V * (-1, 1, 1)])
    # Solda a coluna do meio.
    novo = np.arange(2 * n)
    meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo[meio + n] = meio
    usa = np.unique(novo)
    V2[meio, 0] = 0
    p = Peca('rosto', V2[usa], [tuple(np.searchsorted(usa, novo[list(f)])) for f in F2], tinta=tinta_rosto, dens=np.array([ZONAS[z] for z in zona * 2]), cor=M.COR['pele'])
    # A UV corta entre as zonas.
    dono = {}
    for f, z in zip(p.F, zona * 2):
        for a, b in zip(f, f[1:] + f[:1]):
            dono.setdefault((min(a, b), max(a, b)), set()).add(z)
    p.costura = {e for e, z in dono.items() if len(z) > 1}
    return p


def nuca():
    """Miolo da cabeça atrás do rosto, um pouco menor que ele: só aparece se o cabelo abrir."""
    z = np.array([.590, .625, .680, .740, .790, .830, .858])
    A = M.anel_cranio(z, 10)
    c = np.stack([np.zeros(len(z)), (A[..., 1].min(1) + A[..., 1].max(1)) / 2, z], -1)[:, None]
    A = c + (A - c) * np.array([.88, .945, .965, .965, .965, .965, .965])[:, None, None] ** np.array([1, 1, 0])
    A[..., 1] = np.maximum(A[..., 1], np.where(z < .80, .0, -1.)[:, None])
    return loft('nuca', A, (True, True), corte=4, tinta=tinta_pele, dens=.4, cor=M.COR['pele'])


# ---------- olhos ----------
def disco(nome, n, contorno, raios, y, solto=False, **k):
    """Tampa em anéis: contorno(f) dá x e z no raio 1, y(x, z, r) a profundidade. raios: raio e recuo de cada anel. solto: o primeiro tem quina viva."""
    f = np.linspace(0, 2 * np.pi, n, endpoint=False)
    x, z = contorno(f)
    cx, cz = x.mean(), z.mean()
    V, F = [], []
    for r, i in raios:
        X, Z = cx + (x - cx) * r, cz + (z - cz) * r
        V.append(np.stack([X, y(X, Z, r) + i, Z], -1))
    for i in range(len(raios) - 1):
        if solto and i == 1:
            continue
        F += [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for j in range(n)]
    q = len(raios) * n
    V.append([[cx, float(y(np.array(cx), np.array(cz), 0.)) + raios[-1][1], cz]])
    F += [(q - n + j, q - n + (j + 1) % n, q) for j in range(n)]
    return Peca(nome, np.vstack(V), F, dens=2.2, **k)


def olho():
    return disco('olho_E', 24, lambda f: contorno_olho(f, 1.05), [(1., 0.)], lambda x, z, r: fundo_olho(x, z), tinta=tinta_branco, cor=M.COR['branco'])


def iris():
    c = lambda f: (IRIS['x'] + IRIS['rx'] * np.cos(f), IRIS['z'] + IRIS['rz'] * np.sin(f))
    # O primeiro anel é a saia, que entra no branco para não abrir fresta.
    return disco('iris_E', 24, c, [(1., .0045), (1., 0.), (1., 0.), (.62, 0.)], lambda x, z, r: fundo_olho(x, z) - .0018 - .0026 * (1 - r ** 2), solto=True, tinta=tinta_iris(1), cor=M.COR['olho'])


def ao_longo(pts, t):
    """Pontos da curva lisa nas frações t do comprimento."""
    q = trilha(pts, 200)
    s = np.linspace(0, 1, len(q))
    return np.stack([np.interp(t, s, q[:, k]) for k in range(q.shape[1])], 1)


def fita(nome, pts, t, larg, esp, sobe, **k):
    """Tira gorda deitada na pele, passando pelos pontos (x, z) vistos de frente, com um anel em cada fração t do comprimento.

    larg, esp e sobe são listas de (fração, valor): meia largura, meia espessura e distância da pele.
    """
    t = np.asarray(t, float)
    larg, esp, sobe = (curva(*zip(*q))(t)[:, None] for q in (larg, esp, sobe))
    q = ao_longo(pts, t)
    P, N = na_pele(q[:, 0], q[:, 1])
    P = P + N * sobe
    B = normaliza(np.cross(np.gradient(P, axis=0), N))
    a = np.radians([180, 240, 300, 0, 60, 120])
    A = P[:, None] + B[:, None] * (larg * np.cos(a))[..., None] + N[:, None] * (esp * np.sin(a))[..., None]
    return loft(nome, A, (True, True), corte=1, **k)


# Cílio de cima: um arco que afina nas duas pontas. Fração do canto de dentro ao de fora, meia largura e quanto cobre da borda do olho.
CILIO_ARCO = 170, -10
CILIO = np.array([(0, .0006, -.0024), (.10, .0024, .0008), (.32, .0052, .0032), (.55, .0061, .0034), (.74, .0055, .0026), (.88, .0032, .0013), (1, .0006, .0004)])
CILIO_PONTAS = [  # por onde passa cada ponta, de frente, e a meia largura: a asa grossa e o fecho do canto
    ([(.0840, .6950), (.0905, .6885), (.0975, .6835), (.1045, .6830)], [(0, .0014), (.35, .0046), (.65, .0034), (1, .0004)]),
    ([(.0895, .6880), (.0935, .6830), (.0950, .6785), (.0940, .6735)], [(0, .0012), (.40, .0032), (.72, .0020), (1, .0004)])]


def cilio():
    f = np.linspace(0, 1, 60)
    x, z = contorno_olho(np.radians(mistura(*CILIO_ARCO, f)))
    larg, cobre = np.moveaxis(curva(CILIO[:, 0], CILIO[:, 1:])(f), -1, 0)
    nx, nz = -np.gradient(z), np.gradient(x)
    d = (larg - cobre) / np.hypot(nx, nz)
    ps = [fita('arco', np.stack([x + nx * d, z + nz * d], 1), [0, .05, .12, .20, .29, .38, .47, .56, .65, .73, .81, .88, .94, 1], CILIO[:, :2], [(0, .0008), (.3, .0028), (.8, .0030), (1, .0008)], [(0, .0010), (1, .0010)])]
    for pts, w in CILIO_PONTAS:
        ps.append(fita('ponta', pts, [0, .3, .55, .78, 1], w, [(0, .0010), (.35, .0030), (1, .0006)], [(0, .0008), (1, .0034)]))
    return junta('cilio_E', ps, tinta=tinta_cilio, dens=1.4, cor=M.COR['cilio'])


def sobrancelha():
    return fita('sobrancelha_E', SOBRANCELHA, [0, .015, .05, .12, .25, .42, .60, .78, .91, 1], [(0, .0045), (.015, .0062), (.05, .0078), (.15, .0087), (.40, .0086), (.65, .0072), (.85, .0044), (1, .0006)],
                [(0, .0016), (.05, .0036), (.20, .0046), (.70, .0040), (1, .0008)], [(0, .0010), (1, .0010)], tinta=tinta_sobrancelha, dens=1.4, cor=M.COR['sobrancelha'])


# ---------- orelha ----------
# Da raiz, atrás, até o fundo da concha: raio (1 é a beira), altura para fora do plano da orelha e quanto o anel está na cavidade.
ORELHA_ANEIS = np.array([(.60, -.0300, 0), (.74, -.0125, 0), (.92, -.0060, 0), (1., .0005, 0), (.975, .0062, 0), (.86, .0080, 0), (.755, .0052, .25), (.68, -.0010, .7), (.52, -.0042, 1.), (.27, -.0050, 1.)])


def orelha():
    """Orelha de gente: um disco em concha com rebordo gordo, dobra de dentro e lóbulo, enterrado na cabeça pela frente.

    st = (dentro da cavidade, altura na orelha de -1 a 1)."""
    a0 = np.radians(ORELHA_CENTRO[0])
    raiz = pele(np.array(a0), np.array(ORELHA_CENTRO[1]))
    fora = _normal(pele, np.array([a0]), np.array([ORELHA_CENTRO[1]]))[0]
    fora = normaliza(fora * (1, 1, 0))
    tras = np.cross((0, 0, 1.), fora)
    tras = tras if tras[1] > 0 else -tras
    g, p = np.radians(ORELHA_ABRE), np.radians(ORELHA_PENDE)
    # Eixos do disco: atrás (abrindo para fora), em cima (caindo para trás) e a frente dele.
    L = tras * np.cos(g) + fora * np.sin(g)
    U = normaliza(np.array((0, 0, 1.)) * np.cos(p) + L * np.sin(p))
    L = normaliza(L - U * L.dot(U))
    N = fora * np.cos(g) - tras * np.sin(g)
    N = normaliza(N - U * N.dot(U))
    centro = raiz + fora * ORELHA_SAI + L * ORELHA_LARGO * .72
    f = np.linspace(0, 2 * np.pi, ORELHA_COLUNAS, endpoint=False)          # 0 atrás, 90 graus em cima
    c, s = np.cos(f), np.sin(f)
    u = ORELHA_LARGO * np.sign(c) * np.abs(c) ** .92 * (1 - ORELHA_LOBULO * suave(.25, -1, s)) - .0040 * suave(-.3, -1, s)
    v = ORELHA_ALTO * s
    A, st = [], []
    for r, h, cav in ORELHA_ANEIS:
        frente = suave(-.35, -.95, c)                   # na frente o rebordo some e vira a bochecha
        h = h - .0050 * frente * (h > 0) - .010 * frente * (h < -.003) * (cav == 0)
        q = centro + L * (u * r)[:, None] + U * (v * r + .0025 * cav)[:, None]
        # A dobra de dentro: uma crista em C, da frente de baixo ao alto de trás.
        dobra = .0052 * np.exp(-((r - .52) / .16) ** 2) * suave(.50, .95, np.cos(f - np.radians(-20))) * (cav > .5)
        # O trago, a aba redonda na frente da concha.
        trago = .0075 * np.exp(-((r - .60) / .20) ** 2) * suave(.72, 1., np.cos(f - np.radians(188))) * (cav > .2)
        A.append(q + N * (h + dobra + trago)[:, None])
        st.append(np.stack([np.clip(cav - 110 * (dobra + trago), 0, 1), s * r], 1))
    p = loft('orelha_E', A, (True, True), corte=ORELHA_COLUNAS // 2, tinta=tinta_orelha, dens=1.1, cor=M.COR['pele'])
    p.st = np.vstack([*st, [(0, 0), (1, 0)]])[p.L]
    n = ORELHA_COLUNAS
    p.costura |= {tuple(sorted((3 * n + j, 3 * n + (j + 1) % n))) for j in range(n)}
    return p


# ---------- pintura ----------
IRIS_COR = dict(escuro='#2A1020', meio='#3E1A2E', claro='#643450', luz='#8E5674', pupila='#210C1A')
CLARO, LINHA_PELE, ROSADO, COR_BOCA = M.COR['pele_clara'], M.COR['linha_pele'], '#BE6A55', '#7A3329'
DOBRA = curva([.038, .046, .056, .068, .080], [.6990, .7050, .7078, .7072, .7040])      # dobra da pálpebra, vista de frente
# Marcas da idade, em pintura leve: dois pontos (x, z), quanto a linha arqueia, força.
RUGAS = [((.1010, .6735), (.1090, .6755), 0, .55), ((.0995, .6675), (.1070, .6650), 0, .45), ((.0440, .6250), (.0535, .6090), .0025, .75), ((.0490, .6480), (.0650, .6465), -.0025, .30)]


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], CLARO, M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pele(c):
    return dict(cor=pele_base(c), rug=M.RUG['pele'])


def tinta_rosto(c):
    m, z, frente = np.abs(c.x), c.z, (c.y < 0).astype(float)
    corado, sombra = hexa(M.COR['corado']), hexa(M.COR['pele_sombra'])
    r = pele_base(c, sombra=.42)
    r = mistura(r, sombra, .10 * suave(.740, .770, z) + .40 * suave(-.25, -.85, c.N[:, 2]))
    r = mistura(r, corado, frente * (.80 * g(m, .080, .028) * g(z, .6330, .0195) + .55 * g(m, 0, .0150) * g(z, NARIZ_Z - .002, .0085)))
    # Sombra embaixo do nariz, com as narinas nas pontas.
    base = z - (NARIZ_Z - .0125 + 14. * np.minimum(m, .02) ** 2)
    r = mistura(r, hexa(LINHA_PELE), frente * (.42 * g(base, 0, .0022) * suave(.0165, .011, m) + .30 * g(m, .0105, .0035) * g(base, .0004, .0024)))
    # Dobra da pálpebra, um fio de sombra que some nas pontas.
    d = z - DOBRA(m)
    some = frente * suave(.036, .046, m) * suave(.084, .066, m)
    dobra = np.where(d > 0, g(d, 0, .0024), g(d, 0, .0012)) * some
    r = mistura(r, hexa(LINHA_PELE), .62 * dobra)
    # Borda do olho: sombra do cílio na parede de cima, rosado na de baixo e um fio escuro só nos cantos.
    q, f = no_olho(c.x, z)
    f = np.degrees(f)
    giro = np.where(f < -90, f + 360, f)
    cima = suave(-22, -6, f) * suave(172, 160, giro)
    r = mistura(r, hexa(ROSADO), frente * .06 * g(np.maximum(q - 1, 0), 0, .10) * (1 - cima))
    parede = frente * suave(1.040, 1.002, q)
    r = mistura(r, mistura(c.cheia('#C98A70'), hexa(M.COR['cilio']), cima), parede)
    canto = suave(-48, -26, f) * suave(5, -10, f) + .45 * suave(186, 168, giro) * suave(146, 158, giro)
    r = mistura(r, hexa(M.COR['cilio']), frente * .85 * canto * suave(1.030 + .050 * canto, 1.004 + .016 * canto, q))
    # Boca: um traço da mesma espessura até a ponta redonda, com um tom de lábio em volta.
    b = z - linha_boca(np.clip(c.x, -M.BOCA_MEIA, M.BOCA_MEIA))
    traco = np.hypot(np.maximum(m - M.BOCA_MEIA + BOCA_TRACO, 0), b) - BOCA_TRACO
    macio = suave(M.BOCA_MEIA + .002, M.BOCA_MEIA - .016, m) * frente
    r = mistura(r, hexa(M.COR['labio']), macio * (.42 * g(b, -.0046, .0036) + .30 * g(b, .0034, .0032)))
    r = mistura(r, hexa(COR_BOCA), frente * c.dentro(traco, .0007))
    alt = -.0007 * frente * suave(.0016, 0, traco)
    ruga = frente * rugas(m, z)
    r = mistura(r, hexa(LINHA_PELE), .80 * ruga)
    return dict(cor=r, rug=M.RUG['pele'], alt=alt - .0005 * ruga)


def rugas(x, z):
    """Pés de galinha, linha do canto da boca e linha sob o olho: traços que afinam nas pontas."""
    r = 0.
    for a, b, arco, forca in RUGAS:
        a, b = np.array(a), np.array(b)
        d = b - a
        l = np.hypot(*d)
        t = ((x - a[0]) * d[0] + (z - a[1]) * d[1]) / l ** 2
        n = ((z - a[1]) * d[0] - (x - a[0]) * d[1]) / l - arco * 4 * t * (1 - t)
        w = .0011 * np.clip(4 * t * (1 - t), 0, 1) ** .5 + 1e-5
        r = np.maximum(r, forca * np.exp(-(n / w) ** 2) * (t > 0) * (t < 1))
    return r


def tinta_orelha(c):
    r = pele_base(c)
    r = mistura(r, hexa(ROSADO), .62 * suave(.10, .95, c.s))
    r = mistura(r, hexa(M.COR['linha_pele']), .40 * suave(.55, 1., c.s) * suave(.55, -.35, c.t))
    r = mistura(r, hexa(M.COR['corado']), .22 * suave(-.45, -.95, c.t))
    return dict(cor=r, rug=M.RUG['pele'])


def tinta_branco(c):
    q, f = no_olho(c.x, c.z)
    alto = suave(.10, .95, q * np.sin(f))
    r = mistura(c.cheia(M.COR['branco']), hexa('#A89AA0'), .70 * alto + .22 * suave(.70, 1.05, q) * (1 - alto))
    return dict(cor=r, rug=M.RUG['olho'])


def tinta_iris(lado):
    """Castanho em dois tons, pupila legível e um brilho grande, sempre do lado +X, nos dois olhos."""
    def tinta(c):
        u, v = (c.x - lado * IRIS['x']) / IRIS['rx'], (c.z - IRIS['z']) / IRIS['rz']
        escuro = hexa(IRIS_COR['escuro'])
        r = mistura(c.cheia(IRIS_COR['meio']), hexa(IRIS_COR['claro']), suave(.25, -.85, v))
        r = mistura(r, hexa(IRIS_COR['luz']), .50 * np.exp(-(u / .52) ** 2 - ((v + .70) / .20) ** 2))
        r = mistura(r, escuro, .70 * suave(.05, .90, v))
        r = mistura(r, hexa(IRIS_COR['pupila']), suave(1.07, .93, np.hypot(u / .42, (v + .02) / .45)))
        r = mistura(r, escuro, suave(.84, .95, np.hypot(u, v)))
        r = mistura(r, hexa('#C78CA8'), .70 * c.dentro(np.hypot((u - .58) * IRIS['rx'], (v + .40) * IRIS['rz']) - .0021, .0006))
        brilho = np.hypot((u + .42) * IRIS['rx'], (v - .46) * IRIS['rz']) - .0050
        return dict(cor=mistura(r, np.ones(3), c.dentro(brilho, .0007)), rug=M.RUG['olho'])
    return tinta


def tinta_cilio(c):
    return dict(cor=pintura_base(c, M.COR['cilio'], '#54303F', '#1E0C18', luz=.45, sombra=.5), rug=.6)


def tinta_sobrancelha(c):
    return dict(cor=pintura_base(c, M.COR['sobrancelha'], M.COR['cabelo'], M.COR['cabelo_escuro'], luz=.4, sombra=.5), rug=M.RUG['cabelo'])


def construir():
    r = [rosto(), nuca()]
    for p in (olho(), iris(), cilio(), sobrancelha(), orelha()):
        r += [p, p.espelho()]
        if p.nome == 'iris_E':
            r[-1].tinta = tinta_iris(-1)
    # O que se mexe nas expressões vai num objeto só do rosto. A nuca e as orelhas ficam no corpo.
    for p in r:
        if not p.nome.startswith(('nuca', 'orelha')):
            p.objeto = 'Rosto'
    return r
