"""Cabeça da Íris: pele do rosto, nuca, pescoço, olhos, cílios, sobrancelhas e orelhas.

O rosto é uma grade regular em (ângulo em volta da cabeça, altura) com um bloco trocado por anéis em volta de cada olho.
Assim as linhas da malha contornam a pálpebra, e piscar vai ser só fechar esses anéis.
A nuca é outra peça, de malha grossa e pouca textura, porque some toda sob o cabelo.
"""
from atelie import *
import medidas as M

# ---------- forma da cabeça ----------
QUINA_ROSTO = 2.38                 # o rosto é um pouco mais chato que o crânio (2,15), como nos protagonistas
BORDA = math.radians(120), math.pi       # até onde a pele vai para trás: em cima (daí em diante é a nuca) e embaixo do queixo, onde fecha
FIOS_Z = [.6215, .6275, .6345, .6430, .6520, .6590, .6645, .6705, .6800, .6880, .6925, .6975, .7035, .7115, .7220, .7340, .7470, .7600, .7730, .7850, .8050, .8300, .8950]
MEIO_X = [0., .0055, .0140]        # colunas finas entre os olhos, para o nariz
BLOCO_X, BLOCO_Z = (.0245, .1200), (.6880, .7850)       # região dos anéis do olho
LADO = (.20, .44, .70)             # colunas entre o olho e a borda de trás
QUEIXO = (0., -.060, .6180)        # polo de baixo
PERFIL = curva([.6192, .6280, .6400, .6600, .6800, .7000], [.0180, .0125, .0082, .0048, .0038, 0])      # quanto a frente avança da boca ao queixo
ZONAS = dict(face=2.2, lado=.8, alto=.8, baixo=.8)      # ilhas da pele e quanta textura cada uma ganha: só a face tem desenho

# ---------- nariz ----------
NARIZ_Z, NARIZ_SALTA, NARIZ_LARG = .6925, .0118, .0062

# ---------- olho ----------
# Distância da borda da pálpebra ao centro do olho, por ângulo: 0 no canto de fora, 90 em cima.
# O alto é chato e o canto de fora fica um pouco abaixo do de dentro: é o que deixa o olhar calmo.
OLHO_BORDA = np.array([(0, .0352), (20, .0350), (38, .0342), (57, .0324), (75, .0309), (92, .0303), (112, .0304), (132, .0305), (152, .0302), (172, .0298), (192, .0300), (212, .0312), (236, .0326), (262, .0322), (290, .0327), (315, .0343), (338, .0353)])
OLHO_FUNDO = .0036                 # quanto o branco fica atrás da borda da pálpebra
IRIS = dict(x=.0685, z=.7352, rx=.0262, rz=.0320)       # encosta na pálpebra de baixo e entra sob o cílio
PALPEBRA = (.14, .32, .60)         # anéis de pele entre a borda do olho e o bloco

# ---------- sobrancelha: por onde passa, de dentro para fora ----------
SOBRANCELHA = [(.0405, .7990), (.050, .8050), (.065, .8080), (.082, .8065), (.098, .8015), (.1135, .7935)]

# ---------- boca ----------
SORRISO = .0085                    # quanto o canto sobe
BOCA_TRACO = .00125                # meia espessura da linha

# ---------- orelha E: borda de cima e de baixo, da raiz (rente à cabeça) à ponta ----------
ORELHA_CIMA = [(.133, -.046, .7625), (.152, -.042, .7685), (.183, -.0245, .7770), (.213, .003, .7835), (.2325, .0265, .7845)]
ORELHA_BAIXO = [(.1260, -.0425, .7030), (.1340, -.0350, .6920), (.1455, -.0245, .6880), (.160, -.0155, .6950), (.181, -.001, .7125), (.208, .0165, .7400), (.2345, .0300, .7745)]
ORELHA_ABA = .0100, .0080, .0100, .0030      # a raiz se abre na pele: quanto cresce na altura e na largura, quanto o pé recua com o lóbulo e quanto entra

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
    fora = .0055 * g(m, .080, .034) * g(z, .688, .021)                 # bochecha
    frente = .0045 * g(z, .800, .030) * suave(.105, .02, m)            # testa
    frente -= .0022 * g(z, .738, .020) * g(m, 0, .026)                 # recuo entre os olhos
    sobe = np.where(z > NARIZ_Z, .0125, .0075)
    frente += NARIZ_SALTA * np.exp(-(np.abs(z - NARIZ_Z) / sobe) ** 1.6 - (m / NARIZ_LARG) ** 2)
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
    abre = mistura(1, (BORDA[1] - a1) / (BORDA[0] - a1), suave(.690, .646, Z))
    A = np.where(A > a1, a1 + (A - a1) * abre, A)
    x = _base(A, Z)[..., 0]
    # Perto da boca as linhas da malha sobem junto com o sorriso.
    Z = Z + (linha_boca(x) - M.BOCA_Z) * g(Z, M.BOCA_Z, .0075) * suave(.075, .030, np.abs(x))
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
    z = np.array([.672, .695, .760, .840, .900, .945])
    A = M.anel_cranio(z, 10)
    c = np.stack([np.zeros(len(z)), (A[..., 1].min(1) + A[..., 1].max(1)) / 2, z], -1)[:, None]
    A = c + (A - c) * (.965, .965, 1)
    A[..., 1] = np.maximum(A[..., 1], np.where(z < .87, .0, -1.)[:, None])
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
CILIO_ARCO = 160, -24
CILIO = np.array([(0, .0005, -.0030), (.10, .0026, .0010), (.32, .0043, .0034), (.55, .0050, .0036), (.74, .0048, .0024), (.88, .0032, .0012), (1, .0005, .0004)])
CILIO_PONTAS = [  # por onde passa cada ponta, de frente, e a meia largura: a asa comprida e a ponta curta acima dela
    ([(.0985, .7597), (.1065, .7545), (.1145, .7515), (.1225, .7532)], [(0, .0016), (.35, .0066), (.62, .0044), (1, .0004)]),
    ([(.0890, .7655), (.0990, .7648), (.1065, .7655), (.1125, .7692)], [(0, .0014), (.45, .0046), (.72, .0030), (1, .0004)])]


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
    return fita('sobrancelha_E', SOBRANCELHA, [0, .015, .05, .12, .25, .42, .60, .78, .91, 1], [(0, .0011), (.015, .0027), (.05, .0041), (.15, .0050), (.40, .0054), (.65, .0044), (.85, .0027), (1, .0006)],
                [(0, .0010), (.05, .0026), (.20, .0036), (.70, .0032), (1, .0008)], [(0, .0010), (1, .0010)], tinta=tinta_sobrancelha, dens=1.4, cor=M.COR['sobrancelha'])


# ---------- orelha ----------
# Volta da seção: posição de lado a lado (0 embaixo, 1 em cima) e altura para a frente, em rebordo e em cavidade.
_FRENTE = np.array([(.00, 0., 0), (.05, .80, 0), (.125, 1., 0), (.21, .84, .06), (.31, .42, .45), (.43, .08, .92), (.57, 0., 1.), (.69, .15, .80), (.78, .75, .15), (.87, 1., 0), (.955, .80, 0), (1., 0., 0)])
_COSTAS = np.array([.88, .65, .35, .12])


def orelha():
    """Seções de lado a lado entre as duas bordas, da cabeça à ponta. st é (dentro da cavidade, comprimento)."""
    n = 12
    t = np.linspace(0, 1, n) ** 1.3           # mais anéis perto da raiz, onde o lóbulo faz a curva
    C, B = (ao_longo(q, t) for q in (ORELHA_CIMA, ORELHA_BAIXO))
    lado = C - B
    larg = np.linalg.norm(lado, axis=1)
    eixo = normaliza(np.gradient((C + B) / 2, axis=0))
    frente = normaliza(np.cross(eixo, lado))
    rebordo = curva([0, .5, .85, 1], [.0080, .0076, .0060, .0042])(t)
    bojo = curva([0, .4, .8, 1], [.0130, .0135, .0085, .0045])(t)
    fundo = suave(-.06, .26, t) * suave(.97, .60, t)
    cava = curva([0, .30, .55, 1], [.0100, .0095, .0055, .0050])(t)      # rasa onde o cabelo passa por trás
    meio = .47
    A, cav = [], []
    for i in range(n):
        # A cavidade estreita e fica rasa nas duas pontas, como uma folha.
        c = fundo[i]
        sf = _FRENTE[:, 0]
        dentro = suave(.10, .30, sf) * suave(.90, .70, sf)
        sf = mistura(sf, meio + (sf - meio) * mistura(.45, 1, c), dentro)
        cheio = np.maximum(4 * sf * (1 - sf), 0) ** .4
        h = rebordo[i] * mistura(cheio, _FRENTE[:, 1], c) - cava[i] * c * _FRENTE[:, 2]
        tras = -bojo[i] * (1 - (2 * _COSTAS - 1) ** 2) ** .6
        A.append(B[i] + lado[i] * np.r_[sf, _COSTAS][:, None] + frente[i] * np.r_[h, tras][:, None])
        cav.append(np.r_[_FRENTE[:, 2] * c, 0 * _COSTAS])
    ponta = A[-1].mean(0)
    A.append(ponta + eixo[-1] * larg[-1] * .42 + (A[-1] - ponta) * .45)
    # A aba: três anéis em quarto de círculo entre uma elipse deitada na pele e a raiz, para a orelha nascer da cabeça sem degrau.
    alto, largo, recua, funda = ORELHA_ABA
    raiz = A[0]
    eixos = np.stack([normaliza(lado[0]), frente[0]])
    q = (raiz - raiz[0]) @ eixos.T
    c, meia = (q.max(0) + q.min(0)) / 2, (q.max(0) - q.min(0)) / 2
    volta = normaliza((q - c) / meia)
    elipse = c + volta * (meia + (alto, largo))
    elipse[:, 1] -= recua * np.maximum(-volta[:, 0], 0) ** 2
    elipse = raiz[0] + elipse @ eixos
    for k, f in enumerate(np.radians([0, 30, 60])):
        q = mistura(elipse, raiz, np.sin(f))
        w, y0, y1 = np.moveaxis(_aneis(q[:, 2]), -1, 0)
        a = np.arctan2(q[:, 0] / w, -(q[:, 1] - (y0 + y1) / 2) / ((y1 - y0) / 2))
        pe = pele(a, q[:, 2]) - _normal(pele, a, q[:, 2]) * funda * np.cos(f)
        A.insert(k, pe + (q - pe) * (1 - np.cos(f)))
    p = loft('orelha_E', A, (True, True), corte=14, tinta=tinta_orelha, cor=M.COR['pele'])
    nv = len(A[0])
    cav = np.r_[np.zeros(3 * nv), np.concatenate(cav), np.zeros(nv + 2)]
    p.st = np.stack([cav, np.r_[np.repeat(np.r_[0, 0, 0, t, 1], nv), 0, 1]], 1)[p.L]
    return p


# ---------- pintura ----------
IRIS_COR = dict(escuro='#0F1E2A', meio='#1B394E', claro='#42708C', luz='#7299B0', pupila='#070D13')
CLARO, LINHA_PELE, ROSADO, COR_BOCA = '#F9DCC8', '#BC7763', '#DB8C7A', '#7A3F37'
DOBRA = curva([.038, .050, .066, .082, .098], [.7680, .7765, .7808, .7792, .7715])      # dobra da pálpebra, vista de frente


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], CLARO, M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pele(c):
    return dict(cor=pele_base(c), rug=M.RUG['pele'])


def tinta_rosto(c):
    m, z, frente = np.abs(c.x), c.z, (c.y < 0).astype(float)
    corado, sombra = hexa(M.COR['corado']), hexa(M.COR['pele_sombra'])
    r = pele_base(c, sombra=.42)
    r = mistura(r, sombra, .22 * suave(.800, .850, z) + .40 * suave(-.25, -.85, c.N[:, 2]))
    r = mistura(r, corado, frente * (.55 * g(m, .083, .026) * g(z, .6920, .0150) + .30 * g(m, 0, .010) * g(z, NARIZ_Z - .001, .008)))
    # Dobra da pálpebra, um fio de sombra que some nas pontas.
    d = z - DOBRA(m)
    some = frente * suave(.038, .052, m) * suave(.100, .082, m)
    dobra = np.where(d > 0, g(d, 0, .0024), g(d, 0, .0012)) * some
    r = mistura(r, hexa(LINHA_PELE), .50 * dobra)
    # Borda do olho: sombra do cílio na parede de cima, rosado na de baixo e um fio escuro só nos cantos.
    q, f = no_olho(c.x, z)
    f = np.degrees(f)
    giro = np.where(f < -90, f + 360, f)
    cima = suave(-22, -6, f) * suave(172, 160, giro)
    r = mistura(r, hexa(ROSADO), frente * .06 * g(np.maximum(q - 1, 0), 0, .10) * (1 - cima))
    parede = frente * suave(1.040, 1.002, q)
    r = mistura(r, mistura(c.cheia('#E8B8A0'), hexa(M.COR['cilio']), cima), parede)
    canto = suave(-48, -26, f) * suave(5, -10, f) + .45 * suave(186, 168, giro) * suave(146, 158, giro)
    r = mistura(r, hexa(M.COR['cilio']), frente * .85 * canto * suave(1.030 + .050 * canto, 1.004 + .016 * canto, q))
    # Boca: um traço da mesma espessura até a ponta redonda, com um tom de lábio em volta.
    b = z - linha_boca(np.clip(c.x, -M.BOCA_MEIA, M.BOCA_MEIA))
    traco = np.hypot(np.maximum(m - M.BOCA_MEIA + BOCA_TRACO, 0), b) - BOCA_TRACO
    macio = suave(M.BOCA_MEIA + .002, M.BOCA_MEIA - .016, m) * frente
    r = mistura(r, hexa(M.COR['labio']), macio * (.36 * g(b, -.0042, .0036) + .16 * g(b, .0030, .0028)))
    r = mistura(r, hexa(COR_BOCA), frente * c.dentro(traco, .0007))
    alt = -.0007 * frente * suave(.0016, 0, traco)
    return dict(cor=r, rug=M.RUG['pele'], alt=alt)


def tinta_orelha(c):
    r = pele_base(c)
    r = mistura(r, hexa(ROSADO), .55 * suave(.05, .95, c.s))
    r = mistura(r, hexa(M.COR['labio']), .38 * suave(.45, 1., c.s) * suave(.75, .15, c.t))
    r = mistura(r, hexa(M.COR['corado']), .38 * suave(.55, 1., c.t))
    return dict(cor=r, rug=M.RUG['pele'])


def tinta_branco(c):
    q, f = no_olho(c.x, c.z)
    alto = suave(.10, .95, q * np.sin(f))
    r = mistura(c.cheia(M.COR['branco']), hexa('#A9AEC2'), .70 * alto + .22 * suave(.70, 1.05, q) * (1 - alto))
    return dict(cor=r, rug=M.RUG['olho'])


def tinta_iris(lado):
    """Azul-ardósia em dois tons, pupila legível e um brilho só, sempre do lado +X, nos dois olhos."""
    def tinta(c):
        u, v = (c.x - lado * IRIS['x']) / IRIS['rx'], (c.z - IRIS['z']) / IRIS['rz']
        escuro = hexa(IRIS_COR['escuro'])
        r = mistura(c.cheia(IRIS_COR['meio']), hexa(IRIS_COR['claro']), suave(.25, -.85, v))
        r = mistura(r, hexa(IRIS_COR['luz']), .50 * np.exp(-(u / .52) ** 2 - ((v + .70) / .20) ** 2))
        r = mistura(r, escuro, .70 * suave(.05, .90, v))
        r = mistura(r, hexa(IRIS_COR['pupila']), suave(1.07, .93, np.hypot(u / .42, (v + .02) / .45)))
        r = mistura(r, escuro, suave(.84, .95, np.hypot(u, v)))
        brilho = np.hypot((u - .34) * IRIS['rx'], (v - .44) * IRIS['rz']) - .0066
        return dict(cor=mistura(r, np.ones(3), c.dentro(brilho, .0007)), rug=M.RUG['olho'])
    return tinta


def tinta_cilio(c):
    return dict(cor=pintura_base(c, M.COR['cilio'], '#5B3A33', '#120B0D', luz=.45, sombra=.5), rug=.6)


def tinta_sobrancelha(c):
    return dict(cor=pintura_base(c, M.COR['sobrancelha'], M.COR['cabelo'], M.COR['cabelo_escuro'], luz=.8, sombra=.6), rug=M.RUG['cabelo'])


def construir():
    r = [rosto(), nuca()]
    for p in (olho(), iris(), cilio(), sobrancelha(), orelha()):
        r += [p, p.espelho()]
        if p.nome == 'iris_E':
            r[-1].tinta = tinta_iris(-1)
    # O que se mexe nas expressões vai num objeto só do rosto. A nuca e as orelhas ficam no corpo.
    for p in r:
        if not p.nome.startswith(('nuca', 'orelha')):
            p.objeto = 'IrisRosto'
    return r
