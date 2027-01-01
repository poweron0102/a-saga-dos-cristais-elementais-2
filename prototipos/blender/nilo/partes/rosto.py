"""Cabeça do Nilo: pele inteira (rosto, nuca e alto, fechada), nariz de bola, olhos de botão e orelha redonda.

A pele é uma grade regular em (ângulo em volta da cabeça, altura) com dois blocos trocados por anéis: um em volta de cada olho,
para a pálpebra fechar, e um em volta do nariz, para a bola sair redonda. Tudo o que sai da cabeça lisa está em `pele`.
"""
from atelie import *
import medidas as M

# ---------- forma da cabeça ----------
QUINA_ROSTO, QUINA_NUCA = 2.02, 2.12
FIOS_BAIXO = [.5215, .5260, .5325, .5405, .5510, .5630, .5760, .5870, .5950, .6012, .6075, .6160, .6290]
FIOS_MEIO = [.6430, .6550, .6660, .6790, .6920, .7055, .7190, .7310, .7420, .7560]
FIOS_ALTO = [.7700, .7860, .8050, .8300, .8650, .9000, .9300]
FIOS_Z = FIOS_BAIXO + FIOS_MEIO + FIOS_ALTO
MEIO_X = [0., .0095, .0200, .0320]          # colunas do bloco do nariz
BLOCO_OLHO = (.0465, .1045), (.6660, .7560)
BLOCO_NARIZ_Z = .6430, .7420
COLUNAS_OLHO = 7
LADO = (42, 52, 64, 77, 90, 104, 120, 138, 158, 180)         # colunas do olho até o meio das costas, em graus a partir da frente
QUEIXO, COCO = (0., -.0660, .5203), (0., .0100, .9560)          # polos de baixo e do alto
ZONAS = dict(face=2.0, lado=.75, alto=.30, baixo=.75)       # ilhas da pele e quanta textura cada uma ganha

# ---------- nariz ----------
NARIZ = dict(rx=.0355, baixo=.0222, alto=.0275, salta=.0350, bojo=.0074)      # meias medidas da bola na pele; quanto sai; quanto ela engorda além do contorno
PONTE = dict(z=curva([.6700, .6900, .7000, .7100, .7200, .7300, .7400], [.0170, .0140, .0095, .0050, .0020, .0006, 0.]), larg=.0230)      # sobe da bola até a testa
# Por onde passam os anéis da malha: ângulo (0 do lado, 90 em cima) e distância a partir de M.NARIZ_Z.
NARIZ_CONTORNO = curva([-90, -60, -30, 0, 25, 45, 60, 75, 90], [.0222, .0245, .0308, .0355, .0342, .0335, .0385, .0460, .0510])
NARIZ_ANEIS = (1.07, 1., .955, .87, .74, .56, .34, .14)          # raio de cada anel; o de fora é o bloco

# ---------- olho ----------
OLHO_FUNDO, OLHO_BOJO = .0016, .0072       # quanto a beira do botão fica atrás da pele e quanto o meio dele salta
PALPEBRA = (.16, .36, .64)         # anéis de pele entre a borda do olho e o bloco
BRILHO = (-.0072, .0118), (.0050, .0062)         # centro, a partir do meio do olho, e meias medidas. O mesmo lado nos dois

# ---------- boca ----------
SORRISO, BOCA_TRACO = .0085, .00165

# ---------- orelha redonda E ----------
ORELHA_CENTRO = 98., .6585        # onde ela nasce: ângulo em volta da cabeça (graus, a partir da frente) e altura
ORELHA_ALTO, ORELHA_LARGO = .0485, .0370       # meia altura e meia largura
ORELHA_ABRE = 32.                  # graus: quanto a beira de trás se afasta da cabeça
ORELHA_PENDE = 9.                  # graus: quanto o alto cai para trás
ORELHA_SAI = .0080                 # quanto a beira da frente fica acima da pele
ORELHA_LOBULO = .20                # quanto ela estreita embaixo
ORELHA_COLUNAS = 22

_aneis = curva(M.CRANIO[:, 0], M.CRANIO[:, 1:])


def g(x, centro, largura):
    return np.exp(-((x - centro) / largura) ** 2)


# ---------- superfície da pele ----------
def _base(a, z):
    """Cabeça lisa. a é o ângulo a partir da frente, positivo para o lado E."""
    w, y0, y1 = np.moveaxis(_aneis(z), -1, 0)
    e = np.where(np.cos(a) > 0, QUINA_ROSTO, QUINA_NUCA)
    r = (np.abs(np.sin(a)) ** e + np.abs(np.cos(a)) ** e) ** (-1 / e)
    return np.stack([w * r * np.sin(a), (y0 + y1) / 2 - (y1 - y0) / 2 * r * np.cos(a), np.asarray(z, float)], -1)


def _normal(f, a, z, h=.002):
    da = f(a + h * 6, z) - f(a - h * 6, z)
    dz = f(a, z + h) - f(a, z - h)
    return normaliza(np.cross(da, dz))


def linha_boca(x):
    """Altura da linha da boca: sorriso que sobe nos cantos."""
    return M.BOCA_Z + SORRISO * np.minimum(np.abs(x) / M.BOCA_MEIA, 1.3) ** 2


def no_nariz(x, z):
    """Raio (1 é o contorno) e ângulo (0 do lado, 90 graus em cima) vistos de frente."""
    u, v = np.abs(x), z - M.NARIZ_Z
    t = np.arctan2(v, u)
    return np.hypot(u, v) / NARIZ_CONTORNO(np.degrees(t)), t


def altura_nariz(x, z):
    """A bola, somada com emenda macia à ponte, que desce da testa: o perfil não tem degrau."""
    v = z - M.NARIZ_Z
    q = np.clip(np.hypot(x / NARIZ['rx'], v / np.where(v > 0, NARIZ['alto'], NARIZ['baixo'])), 0, 1)
    bola = NARIZ['salta'] * (1 - q ** 2.7) ** .42
    ponte = PONTE['z'](z) * np.exp(-(x / PONTE['larg']) ** 2) * (z > .672)
    return np.where(ponte > 1e-5, -smin(-bola, -ponte, .0080), bola)


def pele(a, z):
    """A cabeça com bochecha, testa, nariz, boca e queixo."""
    P = _base(a, z)
    n = _normal(_base, a, z)
    x, m, zb = P[..., 0], np.abs(P[..., 0]), z - linha_boca(P[..., 0])
    de_frente = np.cos(a) > 0
    fora = .0050 * g(m, .112, .034) * g(z, .655, .030) * de_frente     # bochecha
    frente = -.0030 * g(z, .727, .024) * g(m, .075, .040)              # a órbita afunda um pouco
    frente += .0030 * g(z, .775, .024) * g(m, .075, .050)              # osso da sobrancelha
    na_boca = suave(M.BOCA_MEIA + .008, M.BOCA_MEIA - .010, m)
    frente -= .0016 * g(zb, 0, .0024) * na_boca
    frente += .0022 * g(zb, -.0068, .0050) * g(m, 0, .022)             # lábio de baixo
    frente += .0030 * g(z, .563, .020) * g(m, 0, .045)                 # queixo
    bola = altura_nariz(x, z)
    P = P + n * fora[..., None]
    P[..., 1] -= (frente + bola) * de_frente
    # A bola engorda para os lados e para baixo no meio da altura: é o que a separa da bochecha.
    h = np.clip(bola / NARIZ['salta'], 0, 1)
    engorda = NARIZ['bojo'] * 4 * h * (1 - h) * de_frente
    _, t = no_nariz(x, z)
    P[..., 0] += engorda * np.cos(t) * np.sign(x) * suave(1., .70, np.sin(t))
    P[..., 2] += engorda * np.minimum(np.sin(t), 0)
    return P


def angulo(x, z):
    """Ângulo da pele lisa que fica nesse x, na frente da cabeça."""
    q = np.clip(np.abs(x) / _aneis(z)[..., 0], 0, .9999)
    return np.sign(x) * np.arctan2(q, (1 - q ** QUINA_ROSTO) ** (1 / QUINA_ROSTO))


def angulo_de_lado(y, z):
    """Ângulo da pele lisa que fica nesse y, do lado E."""
    _, y0, y1 = np.moveaxis(_aneis(z), -1, 0)
    q = np.clip(((y0 + y1) / 2 - y) / ((y1 - y0) / 2), -.9999, .9999)
    e = np.where(q > 0, QUINA_ROSTO, QUINA_NUCA)
    return np.arctan2((1 - np.abs(q) ** e) ** (1 / e), q)


def angulo_de_tras(x, z):
    """Ângulo da pele lisa que fica nesse x, na nuca."""
    q = np.clip(np.abs(x) / _aneis(z)[..., 0], 0, .9999)
    return np.pi - np.arctan2(q, (1 - q ** QUINA_NUCA) ** (1 / QUINA_NUCA))


def na_pele(x, z, folga=0.):
    """Ponto e normal da pele vistos de frente em (x, z)."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    a = angulo(x, z)
    n = _normal(pele, a, z)
    return pele(a, z) + n * folga, n


def contorno_olho(f, escala=1.):
    """Borda do olho E de frente. f é o ângulo: 0 no canto de fora, 90 graus em cima."""
    return M.OLHO['x'] + M.OLHO['rx'] * escala * np.cos(f), M.OLHO['z'] + M.OLHO['rz'] * escala * np.sin(f)


def no_olho(x, z):
    """Distância ao centro do olho E em raios do contorno (1 é a borda) e o ângulo."""
    u, v = (np.abs(x) - M.OLHO['x']) / M.OLHO['rx'], (z - M.OLHO['z']) / M.OLHO['rz']
    return np.hypot(u, v), np.arctan2(v, u)


def _beira_do_olho():
    """y da pele em volta do olho E, por ângulo: a beira do botão acompanha a curva do rosto."""
    f = np.linspace(-np.pi, np.pi, 49)
    x, z = contorno_olho(f)
    y = na_pele(x, z)[0][:, 1]
    for _ in range(3):
        y = (np.r_[y[-2], y[:-1]] + 2 * y + np.r_[y[1:], y[1]]) / 4
    return f, y


BEIRA_OLHO = _beira_do_olho()


def fundo_olho(x, z):
    """y do botão do olho E: uma lente encaixada no buraco, que chega um pouco à frente da pele."""
    r, f = no_olho(x, z)
    k = np.minimum(r, 1.05) ** 2
    return np.interp(f, *BEIRA_OLHO) * k + BEIRA_OLHO[1].mean() * (1 - k) + OLHO_FUNDO - OLHO_BOJO * (1 - k)


# ---------- malha do rosto ----------
def malha_rosto():
    """Metade E da cabeça: a grade, os anéis do olho e do nariz e os dois polos. Devolve pontos, faces, a zona de cada face e as costuras."""
    (x0, x1), (z0, z1) = BLOCO_OLHO
    ref = M.OLHO['z']
    a0, a1 = angulo(np.array([x0, x1]), np.full(2, ref))
    cols = np.r_[angulo(np.array(MEIO_X), np.full(len(MEIO_X), ref)), np.linspace(a0, a1, COLUNAS_OLHO + 1), np.radians(LADO)]
    j0, j1 = len(MEIO_X), len(MEIO_X) + COLUNAS_OLHO
    i0, i1 = FIOS_Z.index(z0), FIOS_Z.index(z1)
    n0, n1 = (FIOS_Z.index(z) for z in BLOCO_NARIZ_Z)
    A, Z = np.meshgrid(cols, FIOS_Z)
    x = _base(A, Z)[..., 0]
    # Perto da boca as linhas da malha sobem junto com o sorriso.
    Z = Z + (linha_boca(x) - M.BOCA_Z) * g(Z, M.BOCA_Z, .0075) * suave(.075, .034, np.abs(x)) * (A < 1)
    ni, nj = A.shape
    P2 = [np.stack([A, Z], -1).reshape(-1, 2)]
    F, zona = [], []
    for i in range(ni - 1):
        for j in range(nj - 1):
            if not (i0 <= i < i1 and j0 <= j < j1 or n0 <= i < n1 and j < j0):
                F.append((i * nj + j, i * nj + j + 1, (i + 1) * nj + j + 1, (i + 1) * nj + j))
                zona.append('alto' if FIOS_Z[i] >= .83 else 'lado' if j >= j1 + 1 else 'face')
    q = ni * nj

    # Anéis do olho: cada ponto do bloco vai para a borda na direção em que está.
    volta = [(i0, j) for j in range(j0, j1)] + [(i, j1) for i in range(i0, i1)] + [(i1, j) for j in range(j1, j0, -1)] + [(i, j0) for i in range(i1, i0, -1)]
    fora = np.array([(A[p], Z[p]) for p in volta])
    u = (fora[:, 0] - (a0 + a1) / 2) / ((a1 - a0) / 2)
    v = (fora[:, 1] - (z0 + z1) / 2) / ((z1 - z0) / 2)
    ang = np.unwrap(np.arctan2(v, u))
    ang = ang + .5 * (np.linspace(ang[0], ang[0] + 2 * np.pi, len(ang), endpoint=False) - ang)
    xr, zr = contorno_olho(ang)
    borda = np.stack([angulo(xr, zr), zr], -1)
    m = len(volta)
    ant = [i * nj + j for i, j in volta]
    for f in PALPEBRA[::-1] + (0.,):
        P2.append(borda + (fora - borda) * f)
        novo = list(range(q, q + m))
        F += [(ant[k], ant[(k + 1) % m], novo[(k + 1) % m], novo[k]) for k in range(m)]
        ant, q = novo, q + m
    beira_olho = ant

    # Anéis do nariz: meia volta, de baixo para cima, com as pontas no meio do rosto.
    volta = [(n0, j) for j in range(j0)] + [(i, j0) for i in range(n0, n1)] + [(n1, j) for j in range(j0, -1, -1)]
    m = len(volta)
    ant = [i * nj + j for i, j in volta]
    t = np.linspace(-np.pi / 2, np.pi / 2, m)
    for r in NARIZ_ANEIS:
        d = NARIZ_CONTORNO(np.degrees(t)) * r
        xr, zr = d * np.cos(t), M.NARIZ_Z + d * np.sin(t)
        xr[[0, -1]] = 0
        P2.append(np.stack([angulo(xr, zr), zr], -1))
        novo = list(range(q, q + m))
        F += [(ant[k], ant[k + 1], novo[k + 1], novo[k]) for k in range(m - 1)]
        ant, q = novo, q + m
    P2.append([(0., M.NARIZ_Z)])
    F += [(ant[k], ant[k + 1], q) for k in range(m - 1)]
    q += 1

    P2 = np.vstack(P2)
    V = pele(P2[:, 0], P2[:, 1])
    # Parede da pálpebra: entra reto até passar da beira do botão.
    parede = V[beira_olho].copy()
    parede[:, 1] = fundo_olho(parede[:, 0], parede[:, 2]) + .0030
    m = len(beira_olho)
    F += [(beira_olho[k], beira_olho[(k + 1) % m], q + (k + 1) % m, q + k) for k in range(m)]
    q += m
    zona += ['face'] * (len(F) - len(zona))
    # Polos: embaixo do queixo e no alto da cabeça.
    k = (ni - 1) * nj
    meio = np.array(QUEIXO) + (V[:nj] - QUEIXO) * (.5, .5, .35)
    topo = np.array(COCO) + (V[k:k + nj] - COCO) * (.5, .5, .25)
    V = np.vstack([V, parede, meio, topo, [QUEIXO, COCO]])
    a, b = q, q + nj
    pq, pc = q + 2 * nj, q + 2 * nj + 1
    F += [(a + j, a + j + 1, j + 1, j) for j in range(nj - 1)] + [(pq, a + j + 1, a + j) for j in range(nj - 1)]
    zona += ['baixo'] * (len(F) - len(zona))
    F += [(k + j, k + j + 1, b + j + 1, b + j) for j in range(nj - 1)] + [(b + j, b + j + 1, pc) for j in range(nj - 1)]
    zona += ['alto'] * (len(F) - len(zona))
    corte = [(i * nj + nj - 1, (i + 1) * nj + nj - 1) for i in range(ni - 1)]
    usa = np.unique(np.concatenate(F))
    acha = lambda f: tuple(np.searchsorted(usa, f))
    return V[usa], [acha(f) for f in F], zona, [acha(e) for e in corte]


def rosto():
    V, F, zona, corte = malha_rosto()
    n = len(V)
    F2 = F + [tuple(i + n for i in f[::-1]) for f in F]
    V2 = np.vstack([V, V * (-1, 1, 1)])
    # Solda a coluna do meio, na frente e nas costas.
    novo = np.arange(2 * n)
    meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
    novo[meio + n] = meio
    usa = np.unique(novo)
    V2[meio, 0] = 0
    acha = lambda f: tuple(np.searchsorted(usa, novo[list(f)]))
    p = Peca('rosto', V2[usa], [acha(f) for f in F2], tinta=tinta_rosto, dens=np.array([ZONAS[z] for z in zona * 2]), cor=M.COR['pele'])
    # A bola do nariz é alisada na própria malha: o brilho corre nela sem degrau.
    q, _ = no_nariz(p.V[:, 0], p.V[:, 2])
    y = p.V[:, 1].copy()
    p.alisar(4, .5, suave(1.25, .92, q) * (y < 0))
    # A UV corta entre as zonas e no meio da nuca.
    dono = {}
    for f, z in zip(p.F, zona * 2):
        for a, b in zip(f, f[1:] + f[:1]):
            dono.setdefault((min(a, b), max(a, b)), set()).add(z)
    p.costura = {e for e, z in dono.items() if len(z) > 1} | {tuple(sorted(acha(e))) for e in corte}
    return p


# ---------- olho ----------
def olho():
    """Botão oval escuro: uma lente só, sem branco nem cílio."""
    n = 28
    f = np.linspace(0, 2 * np.pi, n, endpoint=False)
    V, F = [], []
    raios = (1.05, .93, .74, .45)
    for r in raios:
        x, z = contorno_olho(f, r)
        V.append(np.stack([x, fundo_olho(x, z), z], -1))
    for i in range(len(raios) - 1):
        F += [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for j in range(n)]
    q = len(raios) * n
    V.append([[M.OLHO['x'], float(fundo_olho(np.array(M.OLHO['x']), np.array(M.OLHO['z']))), M.OLHO['z']]])
    F += [(q - n + j, q - n + (j + 1) % n, q) for j in range(n)]
    return Peca('olho_E', np.vstack(V), F, dens=2.4, tinta=tinta_olho(1), cor=M.COR['olho'])


# ---------- orelha ----------
# Da raiz, atrás, até o fundo da concha: raio (1 é a beira), altura para fora do plano da orelha e quanto o anel está na cavidade.
ORELHA_ANEIS = np.array([(.60, -.0320, 0), (.74, -.0140, 0), (.92, -.0068, 0), (1., .0002, 0), (.975, .0068, 0), (.86, .0092, 0), (.745, .0062, .25), (.66, -.0010, .7), (.50, -.0048, 1.), (.25, -.0055, 1.)])


def orelha():
    """Orelha de gente: um disco em concha com rebordo gordo, dobra de dentro e lóbulo, enterrado na cabeça pela frente.

    st = (dentro da cavidade, altura na orelha de -1 a 1)."""
    a0 = np.radians(ORELHA_CENTRO[0])
    raiz = pele(np.array(a0), np.array(ORELHA_CENTRO[1]))
    fora = _normal(pele, np.array([a0]), np.array([ORELHA_CENTRO[1]]))[0]
    fora = normaliza(fora * (1, 1, 0))
    tras = np.cross((0, 0, 1.), fora)
    tras = tras if tras[1] > 0 else -tras
    abre, p = np.radians(ORELHA_ABRE), np.radians(ORELHA_PENDE)
    # Eixos do disco: atrás (abrindo para fora), em cima (caindo para trás) e a frente dele.
    L = tras * np.cos(abre) + fora * np.sin(abre)
    U = normaliza(np.array((0, 0, 1.)) * np.cos(p) + L * np.sin(p))
    L = normaliza(L - U * L.dot(U))
    N = fora * np.cos(abre) - tras * np.sin(abre)
    N = normaliza(N - U * N.dot(U))
    centro = raiz + fora * ORELHA_SAI + L * ORELHA_LARGO * .72
    f = np.linspace(0, 2 * np.pi, ORELHA_COLUNAS, endpoint=False)          # 0 atrás, 90 graus em cima
    c, s = np.cos(f), np.sin(f)
    u = ORELHA_LARGO * np.sign(c) * np.abs(c) ** .92 * (1 - ORELHA_LOBULO * suave(.25, -1, s)) - .0040 * suave(-.3, -1, s)
    v = ORELHA_ALTO * s
    A, st = [], []
    for r, h, cav in ORELHA_ANEIS:
        frente = suave(-.35, -.95, c)                   # na frente o rebordo some e vira a bochecha
        h = h - .0055 * frente * (h > 0) - .010 * frente * (h < -.003) * (cav == 0)
        q = centro + L * (u * r)[:, None] + U * (v * r + .0025 * cav)[:, None]
        # A dobra de dentro: uma crista em C, da frente de baixo ao alto de trás.
        dobra = .0050 * np.exp(-((r - .50) / .16) ** 2) * suave(.50, .95, np.cos(f - np.radians(-20))) * (cav > .5)
        # O trago, a aba redonda na frente da concha.
        trago = .0080 * np.exp(-((r - .60) / .20) ** 2) * suave(.72, 1., np.cos(f - np.radians(188))) * (cav > .2)
        A.append(q + N * (h + dobra + trago)[:, None])
        st.append(np.stack([np.clip(cav - 110 * (dobra + trago), 0, 1), s * r], 1))
    p = loft('orelha_E', A, (True, True), corte=ORELHA_COLUNAS // 2, tinta=tinta_orelha, dens=1.1, cor=M.COR['pele'])
    p.st = np.vstack([*st, [(0, 0), (1, 0)]])[p.L]
    n = ORELHA_COLUNAS
    p.costura |= {tuple(sorted((3 * n + j, 3 * n + (j + 1) % n))) for j in range(n)}
    return p


# ---------- pintura ----------
CLARO, LINHA_PELE, ROSADO = M.COR['pele_clara'], M.COR['linha_pele'], '#B4604A'


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], CLARO, M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def risco(c, a, b, meia, macio):
    """1 em cima do segmento de a a b, visto de frente, nos dois lados do rosto."""
    a, b = np.array(a), np.array(b)
    P = np.stack([np.abs(c.x), c.z], 1)
    d = b - a
    h = np.clip((P - a) @ d / d.dot(d), 0, 1)
    return suave(meia + macio, meia, np.linalg.norm(P - a - h[:, None] * d, axis=1)) * np.sin(np.pi * np.clip(h, .12, .88))


def tinta_rosto(c):
    m, z, frente = np.abs(c.x), c.z, (c.y < 0).astype(float)
    corado, sombra = hexa(M.COR['corado']), hexa(M.COR['pele_sombra'])
    r = pele_base(c, sombra=.42)
    r = mistura(r, sombra, .22 * suave(.800, .835, z) + .42 * suave(-.20, -.85, c.N[:, 2]) * suave(.64, .57, z))
    r = mistura(r, corado, frente * .50 * g(m, .117, .030) * g(z, .662, .022))
    # Nariz: vermelho na bola, que se apaga na ponte, e sombra embaixo.
    q, t = no_nariz(c.x, z)
    bola = suave(1.02, .55, q)
    r = mistura(r, corado, frente * .55 * bola)
    r = mistura(r, hexa(M.COR['nariz']), frente * (.75 * g(m, 0, .026) * g(z, M.NARIZ_Z - .002, .013) + .30 * g(m, 0, .022) * g(z, M.NARIZ_Z + .020, .016)))
    r = mistura(r, sombra, frente * .45 * suave(1.12, 1.0, q) * suave(.82, .97, q) * suave(.55, .0, np.sin(t)))
    # Ruguinhas no canto de fora dos olhos.
    for a, b in (((.0985, .6985), (.1060, .7010)), ((.0980, .6905), (.1055, .6875))):
        r = mistura(r, hexa(LINHA_PELE), .38 * frente * risco(c, a, b, .0004, .0018))
    # Beira do olho: um filete de sombra na pele e a parede escura como o botão.
    q, f = no_olho(c.x, z)
    r = mistura(r, hexa(ROSADO), frente * .30 * g(np.maximum(q - 1, 0), 0, .10))
    r = mistura(r, hexa(M.COR['olho']), frente * suave(1.035, 1.004, q))
    # Boca: um traço só, da mesma espessura até a ponta redonda, com um tom de lábio embaixo.
    b = z - linha_boca(np.clip(c.x, -M.BOCA_MEIA, M.BOCA_MEIA))
    traco = np.hypot(np.maximum(m - M.BOCA_MEIA + BOCA_TRACO, 0), b) - BOCA_TRACO
    r = mistura(r, hexa(M.COR['labio']), frente * .42 * g(b, -.0062, .0046) * suave(.034, .012, m))
    r = mistura(r, sombra, frente * .40 * g(z, .5880, .0034) * suave(.026, .006, m))
    r = mistura(r, hexa(M.COR['boca']), frente * c.dentro(traco, .0008))
    # A sombra do bigode esfria a pele em volta dele só um pouco: o resto vem da sombra de contato.
    return dict(cor=r, rug=M.RUG['pele'] - .06 * frente * bola, alt=-.0008 * frente * suave(.0018, 0, traco))


def tinta_olho(lado):
    """Quase preto em cima, castanho-arroxeado embaixo e um brilho. O brilho cai do lado D dele nos dois olhos."""
    def tinta(c):
        u, v = c.x - lado * M.OLHO['x'], c.z - M.OLHO['z']
        q = v / M.OLHO['rz']
        r = mistura(c.cheia(M.COR['olho']), hexa(M.COR['olho_escuro']), suave(-.1, .8, q))
        r = mistura(r, hexa(M.COR['olho_claro']), .85 * suave(-.28, -.80, q) * suave(1.0, .72, no_olho(c.x, c.z)[0]))
        (bx, bz), (rx, rz) = BRILHO
        d = (np.hypot((u - bx) / rx, (v - bz) / rz) - 1) * rx
        return dict(cor=mistura(r, hexa('#FBF6F0'), c.dentro(d, .0007)), rug=M.RUG['olho'])
    return tinta


def tinta_orelha(c):
    r = pele_base(c)
    r = mistura(r, hexa(ROSADO), .60 * suave(.10, .95, c.s))
    r = mistura(r, hexa(LINHA_PELE), .35 * suave(.55, 1., c.s) * suave(.55, -.35, c.t))
    r = mistura(r, hexa(M.COR['corado']), .25 * suave(-.45, -.95, c.t))
    return dict(cor=r, rug=M.RUG['pele'])


def construir():
    o, e = olho(), orelha()
    od = o.espelho()
    od.tinta = tinta_olho(-1)
    r = [rosto(), o, od, e, e.espelho()]
    for p in r:
        if not p.nome.startswith('orelha'):
            p.objeto = 'Rosto'
    return r
