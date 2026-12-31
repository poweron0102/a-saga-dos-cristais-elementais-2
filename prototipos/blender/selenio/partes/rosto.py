"""Cabeça do Selênio: pele do rosto, nuca, olhos e cílios. Adaptada da Varga; o nariz de bola veio do Nilo.

O rosto é uma grade regular em (ângulo em volta da cabeça, altura) com um bloco trocado por anéis em volta de cada olho.
Assim as linhas da malha contornam a pálpebra, e piscar vai ser só fechar esses anéis.
A nuca é outra peça, de malha grossa e pouca textura, porque some toda sob o capuz.
"""
from atelie import *
import medidas as M

# ---------- forma da cabeça ----------
QUINA_ROSTO = 2.38                 # o rosto é um pouco mais chato que o crânio (2,15), como nos protagonistas
BORDA = math.radians(120), math.pi       # até onde a pele vai para trás: em cima (daí em diante é a nuca) e embaixo do queixo, onde fecha
FIOS_Z = [.6420, .6480, .6560, .6660, .6780, .6900, .7010, .7120, .7230, .7320, .7380, .7440, .7505, .7575, .7640, .7710, .7800, .7920, .8060, .8200, .8330, .8480, .8680, .8920, .9150]
MEIO_X = [0., .0085, .0170]        # colunas finas entre os olhos, para o nariz
BLOCO_X, BLOCO_Z = (.0255, .1010), (.7710, .8330)       # região dos anéis do olho
LADO = (.20, .44, .70)             # colunas entre o olho e a borda de trás
QUEIXO = (0., -.070, .6385)        # polo de baixo
PERFIL = curva([.640, .660, .690, .740], [.004, .006, .004, 0])      # quanto a frente avança da boca ao queixo
ZONAS = dict(face=2.2, lado=.8, alto=.8, baixo=.8)      # ilhas da pele e quanta textura cada uma ganha: só a face tem desenho

# ---------- nariz ----------
NARIZ_Z = M.NARIZ_Z
NARIZ = dict(salta=.0375, larg=.0365, alto=.0290, baixo=.0225, bojo=.0050)      # a bola: quanto sai da pele, meias medidas e quanto engorda para os lados
PONTE = curva([.750, .765, .780, .795, .812, .830, .845], [.0290, .0250, .0165, .0095, .0045, .0012, 0]), .0125      # perfil da ponte, que desce da testa, e a meia largura

# ---------- olho ----------
# Distância da borda da pálpebra ao centro do olho, por ângulo: 0 no canto de fora, 90 em cima.
# A pálpebra de cima é quase reta e corta a íris: é o que deixa o olhar severo.
OLHO_BORDA = np.array([(0, .0325), (22, .0318), (45, .0268), (70, .0232), (90, .0222), (115, .0226), (135, .0248), (155, .0288), (175, .0310), (195, .0302), (215, .0268), (240, .0240), (270, .0226), (300, .0236), (320, .0272), (340, .0310)])
OLHO_FUNDO = .0040                 # quanto o branco fica atrás da borda da pálpebra
IRIS = dict(x=.0572, z=.8005, rx=.0205, rz=.0215)       # encosta na pálpebra de baixo e entra sob o cílio
PALPEBRA = (.14, .32, .60)         # anéis de pele entre a borda do olho e o bloco

# ---------- boca ----------
SORRISO = -.0034                   # o canto desce um pouco: boca séria
BOCA_TRACO = .00125                # meia espessura da linha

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
    return M.BOCA_Z + SORRISO * q ** 2


def altura_nariz(x, z):
    """A bola, somada com emenda macia à ponte, que desce da testa."""
    v = z - NARIZ_Z
    q = np.clip(np.hypot(x / NARIZ['larg'], v / np.where(v > 0, NARIZ['alto'], NARIZ['baixo'])), 0, 1)
    bola = NARIZ['salta'] * (1 - q ** 2.4) ** .54
    ponte = PONTE[0](z) * np.exp(-(x / PONTE[1]) ** 2) * suave(.742, .756, z)
    return np.maximum(-smin(-bola, -ponte, .008) - .002 * np.exp(-((bola - ponte) / .004) ** 2) - .0005, 0)


def pele(a, z):
    """A cabeça com bochecha, testa, nariz, boca e queixo."""
    P = _base(a, z)
    n = _normal(_base, a, z)
    x, m, zb = P[..., 0], np.abs(P[..., 0]), z - linha_boca(P[..., 0])
    de_frente = np.cos(a) > 0
    fora = .0055 * g(m, .080, .030) * g(z, .752, .022) * de_frente     # maçã do rosto
    frente = -.0045 * g(z, .800, .022) * g(m, .058, .034)              # a órbita afunda
    frente += .0040 * g(z, .846, .018) * g(m, .058, .046)              # osso da sobrancelha
    frente -= .0016 * g(z, .8700, .0032) * suave(.066, .020, m) + .0012 * g(z, .8815, .0030) * suave(.050, .015, m)      # duas rugas na testa
    bola = altura_nariz(x, z) * de_frente
    frente = frente + bola
    na_boca = suave(M.BOCA_MEIA + .006, M.BOCA_MEIA - .008, m)
    frente -= .0010 * g(zb, 0, .0022) * na_boca
    frente += .0008 * g(zb, -.0050, .0034) * g(m, 0, .014)             # lábio de baixo
    frente += PERFIL(z) * g(m, 0, .050) * suave(-.1, .6, np.cos(a))    # boca e queixo
    P = P + n * fora[..., None]
    P[..., 1] -= frente
    # A bola engorda para os lados e para baixo no meio da altura: é o que a separa da bochecha.
    h = np.clip(bola / NARIZ['salta'], 0, 1)
    t = np.arctan2(z - NARIZ_Z, m)
    engorda = NARIZ['bojo'] * 4 * h * (1 - h) * suave(.78, .765, z)
    P[..., 0] += engorda * np.cos(t) * np.sign(x) * suave(.004, .014, m)
    P[..., 2] += engorda * np.minimum(np.sin(t), 0)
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
    z = np.array([.660, .690, .760, .840, .900, .940])
    A = M.contorno(M.CRANIO, np.linspace(0, 2 * np.pi, 10, endpoint=False), z[:, None], 2.15)
    c = np.stack([np.zeros(len(z)), (A[..., 1].min(1) + A[..., 1].max(1)) / 2, z], -1)[:, None]
    A = c + (A - c) * (.965, .965, 1)
    A[..., 1] = np.maximum(A[..., 1], np.where(z < .885, .0, -1.)[:, None])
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
CILIO_ARCO = 156, 6
CILIO = np.array([(0, .0005, -.0030), (.10, .0024, .0010), (.32, .0036, .0028), (.55, .0042, .0031), (.74, .0045, .0024), (.88, .0040, .0008), (.96, .0026, -.0012), (1, .0004, -.0030)])

def cilio():
    f = np.linspace(0, 1, 60)
    x, z = contorno_olho(np.radians(mistura(*CILIO_ARCO, f)))
    larg, cobre = np.moveaxis(curva(CILIO[:, 0], CILIO[:, 1:])(f), -1, 0)
    nx, nz = -np.gradient(z), np.gradient(x)
    d = (larg - cobre) / np.hypot(nx, nz)
    ps = [fita('arco', np.stack([x + nx * d, z + nz * d], 1), [0, .05, .12, .20, .29, .38, .47, .56, .65, .73, .81, .88, .94, 1], CILIO[:, :2], [(0, .0008), (.3, .0028), (.8, .0030), (1, .0008)], [(0, .0010), (1, .0010)])]
    return junta('cilio_E', ps, tinta=tinta_cilio, dens=1.4, cor=M.COR['cilio'])


# ---------- pintura ----------
IRIS_COR = dict(escuro='#3C3448', meio='#7E738E', claro='#A99FB6', luz='#C9C1D4', pupila='#2A2433')
CLARO, LINHA_PELE, ROSADO, COR_BOCA = M.COR['pele_clara'], M.COR['linha_pele'], '#CF7F6C', '#7A3F37'
DOBRA = curva([.034, .046, .060, .076, .090], [.8210, .8285, .8310, .8290, .8235])      # dobra da pálpebra, vista de frente


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], CLARO, M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pele(c):
    return dict(cor=pele_base(c), rug=M.RUG['pele'])


def tinta_rosto(c):
    m, z, frente = np.abs(c.x), c.z, (c.y < 0).astype(float)
    corado, sombra = hexa(M.COR['corado']), hexa(M.COR['pele_sombra'])
    r = pele_base(c, sombra=.42)
    r = mistura(r, sombra, .22 * suave(.862, .892, z) + .40 * suave(-.25, -.85, c.N[:, 2]))
    r = mistura(r, corado, frente * (.34 * g(m, .080, .024) * g(z, .750, .016) + .78 * g(m, 0, .025) * g(z, NARIZ_Z - .002, .017)))
    # Dobra da pálpebra, um fio de sombra que some nas pontas.
    d = z - DOBRA(m)
    some = frente * suave(.032, .046, m) * suave(.092, .076, m)
    dobra = np.where(d > 0, g(d, 0, .0024), g(d, 0, .0012)) * some
    r = mistura(r, hexa(LINHA_PELE), .50 * dobra)
    # Bolsa sob o olho, um risco curto e curvo, e as rugas da testa.
    b = z - curva([.036, .050, .064, .078], [.7755, .7690, .7675, .7700])(m)
    r = mistura(r, hexa(LINHA_PELE), .42 * frente * np.where(b > 0, g(b, 0, .0014), g(b, 0, .0034)) * suave(.036, .046, m) * suave(.080, .064, m))
    r = mistura(r, sombra, .38 * frente * (g(z, .8700, .0024) * suave(.064, .020, m) + g(z, .8815, .0022) * suave(.048, .015, m)))
    # Sombra em volta da bola do nariz e embaixo dela.
    q = np.hypot(m / NARIZ['larg'], (z - NARIZ_Z) / NARIZ['baixo'])
    r = mistura(r, sombra, frente * (.50 * g(q, 1.04, .11) * suave(.772, .755, z) + .35 * suave(.748, .738, z) * suave(.034, .020, m)))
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


def tinta_branco(c):
    q, f = no_olho(c.x, c.z)
    alto = suave(.10, .95, q * np.sin(f))
    r = mistura(c.cheia(M.COR['branco']), hexa('#A9AEC2'), .70 * alto + .22 * suave(.70, 1.05, q) * (1 - alto))
    return dict(cor=r, rug=M.RUG['olho'])


def tinta_iris(lado):
    """Cinza-violeta em dois tons, pupila legível e um brilho só, sempre do lado +X, nos dois olhos."""
    def tinta(c):
        u, v = (c.x - lado * IRIS['x']) / IRIS['rx'], (c.z - IRIS['z']) / IRIS['rz']
        escuro = hexa(IRIS_COR['escuro'])
        r = mistura(c.cheia(IRIS_COR['meio']), hexa(IRIS_COR['claro']), suave(.25, -.85, v))
        r = mistura(r, hexa(IRIS_COR['luz']), .50 * np.exp(-(u / .52) ** 2 - ((v + .70) / .20) ** 2))
        r = mistura(r, escuro, .70 * suave(.05, .90, v))
        r = mistura(r, hexa(IRIS_COR['pupila']), suave(1.07, .93, np.hypot(u / .42, (v + .02) / .45)))
        r = mistura(r, escuro, suave(.84, .95, np.hypot(u, v)))
        brilho = np.hypot((u - .34) * IRIS['rx'], (v - .44) * IRIS['rz']) - .0046
        return dict(cor=mistura(r, np.ones(3), c.dentro(brilho, .0007)), rug=M.RUG['olho'])
    return tinta


def tinta_cilio(c):
    return dict(cor=pintura_base(c, M.COR['cilio'], '#5B3A33', '#120B0D', luz=.45, sombra=.5), rug=.6)


def construir():
    r = [rosto(), nuca()]
    for p in (olho(), iris(), cilio()):
        r += [p, p.espelho()]
        if p.nome == 'iris_E':
            r[-1].tinta = tinta_iris(-1)
    # O que se mexe nas expressões vai num objeto só do rosto. A nuca fica no corpo.
    for p in r:
        if not p.nome.startswith('nuca'):
            p.objeto = 'Rosto'
    return r
