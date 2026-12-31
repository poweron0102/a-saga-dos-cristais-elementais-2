"""Cabeça do Tico: pele do rosto, nuca, olhos, cílios, sobrancelhas e orelhas redondas.

O rosto é uma grade regular em (ângulo em volta da cabeça, altura) com um bloco trocado por anéis em volta de cada olho.
Assim as linhas da malha contornam a pálpebra, e piscar vai ser só fechar esses anéis.
A nuca é outra peça, de malha grossa e pouca textura, porque some toda sob o cabelo.
"""
from atelie import *
import medidas as M

# ---------- forma da cabeça ----------
QUINA_ROSTO = 2.10                 # rosto de menino, bem redondo visto de cima
BORDA = math.radians(118), math.pi       # até onde a pele vai para trás: em cima (daí em diante é a nuca) e embaixo do queixo, onde fecha
FIOS_Z = [.5440, .5490, .5560, .5640, .5715, .5790, .5870, .5950, .6030, .6105, .6190, .6290, .6400, .6455, .6500, .6545, .6600, .6680, .6790, .6920, .7060, .7200, .7340, .7600, .8000, .8700]
MEIO_X = [0., .0040, .0080, .0125, .0185]        # colunas finas entre os olhos, para o nariz
BLOCO_X, BLOCO_Z = (.0270, .1220), (.6400, .7340)       # região dos anéis do olho
LADO = (.20, .44, .70)             # colunas entre o olho e a borda de trás
QUEIXO = (0., -.090, .5425)        # polo de baixo
PERFIL = curva([.5440, .5520, .5650, .5850, .6100, .6400], [.0060, .0050, .0040, .0030, .0015, 0])      # quanto a frente avança da boca ao queixo
ZONAS = dict(face=2.2, lado=.8, alto=.5, baixo=.8)      # ilhas da pele e quanta textura cada uma ganha: só a face tem desenho

# ---------- nariz ----------
NARIZ_Z, NARIZ_SALTA, NARIZ_LARG = M.NARIZ_Z, .0225, .0118

# ---------- olho ----------
# Distância da borda da pálpebra ao centro do olho, por ângulo: 0 no canto de fora, 90 em cima. Olho aberto e redondo, de criança animada.
OLHO_BORDA = np.array([(0, .0332), (22, .0333), (42, .0332), (62, .0329), (80, .0327), (98, .0325), (118, .0324), (138, .0325), (158, .0326), (178, .0328), (200, .0332), (222, .0336), (245, .0334), (268, .0329), (290, .0327), (315, .0328), (338, .0330)])
OLHO_FUNDO = .0036                 # quanto o branco fica atrás da borda da pálpebra
IRIS = dict(x=.0688, z=.6836, rx=.0205, rz=.0272)       # olha para a frente, um pouco para dentro
PALPEBRA = (.14, .32, .60)         # anéis de pele entre a borda do olho e o bloco
RECUO_OLHO = .0085                 # a região do olho fica mais funda que o resto, para os óculos caberem

# ---------- sobrancelha: por onde passa, de dentro para fora ----------
SOBRANCELHA = [(.0425, .7655), (.0520, .7705), (.0665, .7725), (.0820, .7700), (.0970, .7632), (.1120, .7520)]

# ---------- boca: sorriso aberto. Bordas de cima e de baixo por |x|, medidas na referência ----------
BOCA_CIMA = curva([0, .020, .040, .0535, .0600, .0645, .0668], [.6068, .6080, .6118, .6152, .6162, .6148, .6115])
BOCA_BAIXO = curva([0, .016, .032, .045, .0550, .0615, .0668], [.5712, .5722, .5762, .5825, .5910, .6000, .6115])
BOCA_LINHA = .0016                 # largura do contorno pintado
BOCA_PINTADA = os.environ.get('SEM_BOCA') != '1'      # SEM_BOCA=1 monta o rosto liso, sem tinta nem relevo da boca: é onde vivo.py põe a boca que fala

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
    """Altura do meio da boca: sorriso que sobe nos cantos."""
    m = np.minimum(np.abs(x), .0800)
    return .5890 + .0185 * (m / .0668) ** 2


def na_boca(x, z):
    """Distância até o contorno da boca, vista de frente: negativa dentro."""
    m = np.abs(x)
    q = np.minimum(m, .0667)
    h = 2e-4
    ic, ib = ((f(np.minimum(q + h, .0667)) - f(np.maximum(q - h, 0))) / (2 * h) for f in (BOCA_CIMA, BOCA_BAIXO))
    d = np.maximum((z - BOCA_CIMA(q)) / np.hypot(1, ic), (BOCA_BAIXO(q) - z) / np.hypot(1, ib))
    return np.where(m > .0667, np.hypot(m - .0667, z - .6115), d)


def pele(a, z):
    """A cabeça com bochecha, testa, nariz, boca e queixo."""
    P = _base(a, z)
    n = _normal(_base, a, z)
    x, m = P[..., 0], np.abs(P[..., 0])
    fora = .0050 * g(m, .092, .030) * g(z, .6200, .022)                 # bochecha erguida pelo sorriso
    frente = .0030 * g(z, .800, .030) * suave(.105, .02, m)            # testa
    frente -= .0065 * g(z, .690, .026) * g(m, 0, .030)                 # recuo entre os olhos, onde a ponte dos óculos assenta
    frente -= RECUO_OLHO * g(m, .078, .036) * g(z, .688, .040)          # cavidade do olho
    frente -= .0040 * g(m, .064, .030) * g(z, .634, .016)              # folga para a beira de baixo do aro
    sobe = np.where(z > NARIZ_Z, .0150, .0095)
    frente += NARIZ_SALTA * np.exp(-(np.abs(z - NARIZ_Z) / sobe) ** 1.9 - (m / NARIZ_LARG) ** 2)
    d = na_boca(x, z) if BOCA_PINTADA else np.full(np.shape(x), 1.)
    frente -= .0022 * suave(.0010, -.0040, d) * suave(-.012, -.004, d)  # sulco em volta dos dentes; no meio eles voltam a encher
    frente += .0012 * g(d, .0030, .0030)                                # beiço, de leve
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
    abre = mistura(1, (BORDA[1] - a1) / (BORDA[0] - a1), suave(.690, .646, Z))
    A = np.where(A > a1, a1 + (A - a1) * abre, A)
    x = _base(A, Z)[..., 0]
    # Perto da boca as linhas da malha sobem junto com o sorriso.
    Z = Z + (linha_boca(x) - linha_boca(0.)) * .78 * suave(.552, .580, Z) * suave(.642, .608, Z) * suave(.120, .070, np.abs(x))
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
    """Miolo da cabeça atrás do rosto, um pouco menor que ele. Some sob o cabelo."""
    z = np.array([.622, .650, .740, .830, .890, .925])
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    w, y0, y1 = np.moveaxis(_aneis(z), -1, 0)
    A = np.stack([np.c_[M.anel(w[i] * .95, y0[i] * .95, y1[i] * .96, a, 2.1), np.full(12, z[i])] for i in range(len(z))])
    A[..., 1] = np.maximum(A[..., 1], .012)          # não chega à pele do rosto
    return [loft('nuca', A, (True, True), corte=3, tinta=tinta_pele, dens=.35, cor=M.COR['pele'])]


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
    return disco('iris_E', 24, c, [(1., .0045), (1., 0.), (1., 0.), (.62, 0.)], lambda x, z, r: fundo_olho(x, z) - .0018 - .0026 * (1 - r ** 2), solto=True, tinta=tinta_iris(1), cor='#6A3319')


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
CILIO_ARCO = 164, -27
CILIO = np.array([(0, .0006, -.0010), (.08, .0026, .0008), (.25, .0041, .0026), (.50, .0047, .0030), (.72, .0053, .0026), (.86, .0044, .0018), (.95, .0022, .0010), (1, .0005, .0004)])


def cilio():
    f = np.linspace(0, 1, 60)
    x, z = contorno_olho(np.radians(mistura(*CILIO_ARCO, f)))
    larg, cobre = np.moveaxis(curva(CILIO[:, 0], CILIO[:, 1:])(f), -1, 0)
    nx, nz = -np.gradient(z), np.gradient(x)
    d = (larg - cobre) / np.hypot(nx, nz)
    return fita('cilio_E', np.stack([x + nx * d, z + nz * d], 1), [0, .04, .10, .18, .27, .36, .45, .54, .63, .72, .80, .87, .93, .97, 1], CILIO[:, :2],
                [(0, .0008), (.3, .0026), (.8, .0030), (1, .0008)], [(0, .0010), (1, .0010)], tinta=tinta_cilio, dens=1.4, cor=M.COR['cilio'])


def sobrancelha():
    return fita('sobrancelha_E', SOBRANCELHA, [0, .015, .05, .12, .25, .42, .60, .78, .91, 1], [(0, .0015), (.015, .0040), (.05, .0062), (.15, .0076), (.40, .0082), (.65, .0068), (.85, .0044), (1, .0010)],
                [(0, .0010), (.05, .0030), (.20, .0042), (.70, .0036), (1, .0008)], [(0, .0010), (1, .0010)], tinta=tinta_sobrancelha, dens=1.4, cor=M.COR['sobrancelha'])


# ---------- orelha ----------
# Uma concha redonda em anéis, da raiz dentro da cabeça ao fundo da cavidade. De cada anel: tamanho, altura para fora do plano da orelha,
# quanto o centro anda para a frente e para cima, e a marca da pintura (0 fora, 1 no fundo).
ORELHA_ANEIS = np.array([
    (.50, -.0330, -.012, .000, 0), (.56, -.0220, -.010, .000, 0), (.74, -.0150, -.005, .000, 0), (.90, -.0105, -.001, .000, 0), (.985, -.0045, 0, 0, 0), (1.0, .0010, 0, 0, 0), (.965, .0058, 0, 0, 0),
    (.885, .0082, 0, 0, .05), (.80, .0068, -.0004, 0, .30), (.735, .0020, -.0010, -.0002, .75), (.66, -.0022, -.0020, -.0008, 1), (.46, -.0040, -.0035, -.0020, 1), (.22, -.0046, -.0045, -.0030, 1)])
# Contorno: raio por ângulo, 0 atrás, 90 em cima, 180 na frente. O lóbulo é mais estreito e cai para a frente.
ORELHA_RAIO = curva([-180, -150, -115, -80, -45, 0, 45, 90, 135, 180], [(.0400, .0470), (.0400, .0470), (.0385, .0485), (.0355, .0470), (.0375, .0450), (.0395, .0470), (.0405, .0475), (.0400, .0470), (.0400, .0465), (.0400, .0470)])


def orelha():
    n, o = 18, M.ORELHA
    raiz, dorso = np.array(o['raiz']), np.array(o['dorso'])
    u, v = normaliza(dorso - raiz), np.array((0, .10, .995))       # u para trás, v para cima, de leve caída para trás
    v = normaliza(v - u * v.dot(u))
    w = np.cross(v, u)
    w = w if w[0] > 0 else -w                                       # para fora e para a frente
    c = (raiz + dorso) / 2
    f = np.linspace(-np.pi, np.pi, n, endpoint=False)
    ru, rv = ORELHA_RAIO(np.degrees(f)).T
    A, st = [], []
    for k, h, du, dv, m in ORELHA_ANEIS:
        q = np.stack([ru * np.cos(f) * k + du, rv * np.sin(f) * k + dv], 1)
        # Dentro, a parede da frente se fecha num gomo: é o que separa a concha do rosto.
        frente = suave(.2, 1., -np.cos(f)) * suave(-.9, -.1, np.sin(f)) * suave(1., -.2, np.sin(f))
        q[:, 0] += .0070 * m * frente * min(1, (k / .66) ** 2)
        A.append(c + q[:, :1] * u + q[:, 1:] * v + w * (h + .0035 * m * frente * min(1, (k / .66) ** 2))[:, None])
        st.append(np.full(n, m))
    p = loft('orelha_E', A, (True, True), corte=n // 2, tinta=tinta_orelha, cor=M.COR['pele'])
    a = np.r_[np.tile(f / (2 * np.pi) + .5, len(A)), 0, 0]
    p.st = np.stack([np.r_[np.concatenate(st), 0, 1], a], 1)[p.L]
    # A UV corta na beira de fora: a frente é uma ilha limpa.
    p.costura = {(min(a, b), max(a, b)) for i in (0, 5) for a, b in ((i * n + j, i * n + (j + 1) % n) for j in range(n))} | {(i * n, (i + 1) * n) for i in range(5)}
    return p


# ---------- pintura ----------
IRIS_COR = dict(escuro='#3A1A0E', meio='#6A3319', claro='#B4743C', luz='#C98B4E', pupila='#1C0C08')
ROSADO, LINHA_PELE = '#DB8C7A', '#BE7A62'
DOBRA = curva([.0385, .0430, .0500, .0590, .0700, .0820], [.7130, .7205, .7275, .7318, .7338, .7335])      # dobra da pálpebra, vista de frente
SARDAS = [(.000, .6635, .0020), (.0095, .6538, .0020), (-.0100, .6540, .0019), (-.0210, .6455, .0018), (.0205, .6470, .0015), (.0823, .6220, .0023), (.0955, .6166, .0024), (.1103, .6245, .0022), (.1005, .6458, .0020), (.0825, .6392, .0019), (.1140, .6400, .0016)]


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pele(c):
    return dict(cor=pele_base(c), rug=M.RUG['pele'])


def tinta_rosto(c):
    m, z, frente = np.abs(c.x), c.z, (c.y < -.03).astype(float)
    corado, sombra = hexa(M.COR['corado']), hexa(M.COR['pele_sombra'])
    r = pele_base(c, sombra=.42)
    r = mistura(r, sombra, .25 * suave(.800, .850, z) + .40 * suave(-.30, -.90, c.N[:, 2]))
    r = mistura(r, corado, frente * (.50 * g(m, .094, .024) * g(z, .6230, .0170) + .55 * g(m, 0, .0125) * g(z, M.NARIZ_Z - .0065, .0085)))
    # Dobra da pálpebra, um fio de sombra que some nas pontas.
    d = z - DOBRA(m)
    dobra = np.where(d > 0, g(d, 0, .0026), g(d, 0, .0014)) * frente * suave(.0375, .044, m) * suave(.080, .062, m)
    r = mistura(r, hexa(LINHA_PELE), .60 * dobra)
    # Borda do olho: sombra do cílio na parede de cima, rosado na de baixo e um fio escuro só nos cantos.
    q, f = no_olho(c.x, z)
    f = np.degrees(f)
    giro = np.where(f < -90, f + 360, f)
    cima = suave(-24, -8, f) * suave(172, 160, giro)
    r = mistura(r, hexa(ROSADO), frente * .10 * g(np.maximum(q - 1, 0), 0, .10) * (1 - cima))
    parede = frente * suave(1.040, 1.002, q)
    r = mistura(r, mistura(c.cheia('#E2A98E'), hexa(M.COR['cilio']), cima), parede)
    # Sardas: poucas, redondas, de tamanhos parecidos.
    for x0, z0, raio in SARDAS:
        for s in (1, -1) if x0 > .05 else (1,):
            r = mistura(r, hexa(M.COR['sarda']), .80 * frente * suave(raio + .0007, raio - .0007, np.hypot(c.x - s * x0, z - z0)))
    if not BOCA_PINTADA:
        return dict(cor=r, rug=M.RUG['pele'])
    return dict(cor=boca(c, r, frente), rug=mistura(M.RUG['pele'], M.RUG['dente'], frente * suave(.0005, -.0005, na_boca(c.x, z) + BOCA_LINHA)))


def boca(c, r, frente):
    """Contorno fino, uma faixa só de dentes que vai quase até o canto, e um triângulo escuro pequeno no fim dela."""
    x, z, m = c.x, c.z, np.abs(c.x)
    d = na_boca(x, z)
    r = mistura(r, hexa(M.COR['labio']), frente * .30 * g(np.maximum(d, 0), 0, .0038) * suave(.6200, .5900, z))
    r = mistura(r, hexa(M.COR['boca_linha']), frente * c.dentro(d, .0008))
    r = mistura(r, hexa(M.COR['boca']), frente * c.dentro(d + BOCA_LINHA, .0008))
    # Os dentes acabam num arco antes do canto.
    fim = m - (.0592 - .0014 * np.exp(-((z - .6065) / .0050) ** 2))
    dentes = smax(d + BOCA_LINHA, fim, .002)
    t = mistura(c.cheia(M.COR['dente']), hexa('#D9D3D6'), .55 * suave(.0045, .0005, -d - BOCA_LINHA) * suave(-.2, .6, (linha_boca(x) - z) / .010 * -1 + .3))
    t = mistura(t, hexa('#C9BFC6'), .35 * suave(.036, .058, m))
    return mistura(r, t, frente * c.dentro(dentes, .0008))


def tinta_orelha(c):
    r = pele_base(c)
    r = mistura(r, hexa('#D27F68'), .75 * suave(.10, .85, c.s))
    r = mistura(r, hexa(M.COR['corado']), .22 * suave(.05, 0, c.s))
    return dict(cor=r, rug=M.RUG['pele'])


def tinta_branco(c):
    q, f = no_olho(c.x, c.z)
    alto = suave(.10, .95, q * np.sin(f))
    r = mistura(c.cheia(M.COR['branco']), hexa('#B4AFBE'), .65 * alto + .20 * suave(.70, 1.05, q) * (1 - alto))
    return dict(cor=r, rug=M.RUG['olho'])


def tinta_iris(lado):
    """Castanho em três tons: anel e topo escuros, meia-lua clara embaixo, pupila e um brilho só, do mesmo lado nos dois olhos."""
    def tinta(c):
        u, v = (c.x - lado * IRIS['x']) / IRIS['rx'], (c.z - IRIS['z']) / IRIS['rz']
        escuro = hexa(IRIS_COR['escuro'])
        r = mistura(c.cheia(IRIS_COR['meio']), hexa(IRIS_COR['claro']), suave(.10, -.55, v))
        r = mistura(r, hexa(IRIS_COR['luz']), .55 * np.exp(-(u / .55) ** 2 - ((v + .68) / .20) ** 2))
        r = mistura(r, escuro, .75 * suave(.05, .80, v))
        r = mistura(r, hexa(IRIS_COR['pupila']), suave(1.08, .92, np.hypot(u / .46, (v - .02) / .50)))
        r = mistura(r, escuro, suave(.84, .95, np.hypot(u, v)))
        brilho = np.hypot((u + .40) * IRIS['rx'], (v - .44) * IRIS['rz']) - .0062
        return dict(cor=mistura(r, np.ones(3), c.dentro(brilho, .0007)), rug=M.RUG['olho'])
    return tinta


def tinta_cilio(c):
    return dict(cor=pintura_base(c, M.COR['cilio'], '#5B3A2C', '#150B09', luz=.45, sombra=.5), rug=.6)


def tinta_sobrancelha(c):
    return dict(cor=pintura_base(c, M.COR['sobrancelha'], M.COR['cabelo'], M.COR['cabelo_escuro'], luz=.6, sombra=.5), rug=M.RUG['cabelo'])


def construir():
    r = [rosto(), *nuca()]
    for p in (olho(), iris(), cilio(), sobrancelha(), orelha()):
        r += [p, p.espelho()]
        if p.nome == 'iris_E':
            r[-1].tinta = tinta_iris(-1)
    # O que se mexe nas expressões vai num objeto só do rosto. A nuca e as orelhas ficam no corpo.
    for p in r:
        if not p.nome.startswith(('nuca', 'orelha')):
            p.objeto = 'Rosto'
    return r
