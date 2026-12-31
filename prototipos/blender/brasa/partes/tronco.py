"""Regata de gola alta, pescoço e braços nus."""
from atelie import *
import medidas as M

# ---------- regata ----------
# Do peito para cima o anel se inclina e faz o ombro: meia largura, y da frente, y de trás, z do lado, z da frente, z de trás.
OMBROS = np.array([
    (.0815, -.0690, .0535, .5800, .5780, .5800), (.0770, -.0600, .0505, .5935, .5905, .5960), (.0660, -.0535, .0460, .5995, .5985, .6050), (.0520, -.0495, .0415, .6040, .6040, .6120)])
GOLA = np.array([  # da base à beira, e o avesso
    (.0440, -.0485, .0390, .6085, .6080, .6170), (.0425, -.0478, .0385, .6200, .6170, .6290), (.0422, -.0472, .0380, .6300, .6205, .6370), (.0405, -.0455, .0362, .6325, .6225, .6395), (.0385, -.0430, .0340, .6300, .6200, .6370), (.0375, -.0415, .0330, .6140, .6060, .6200)])
COLUNAS = 24
PESCOCO = np.array([(.600, .0350, -.0390, .0300), (.625, .0350, -.0390, .0310), (.645, .0360, -.0400, .0330), (.668, .0390, -.0430, .0380)])      # z, meia largura, y da frente, y de trás

# ---------- braço E: centro, raio no plano da frente e raio em y. Vai do miolo do ombro até dentro da luva ----------
BRACO = np.array([
    (.0520, .0040, .5480, .0280, .0310), (.0690, .0045, .5520, .0350, .0370), (.0800, .0050, .5520, .0402, .0405), (.0900, .0050, .5480, .0408, .0412), (.1000, .0050, .5390, .0398, .0412), (.1120, .0055, .5260, .0372, .0398), (.1270, .0060, .5070, .0346, .0374),
    (.1400, .0060, .4895, .0333, .0360), (.1500, .0060, .4760, .0330, .0355), (.1590, .0060, .4640, .0336, .0355), (.1710, .0065, .4490, .0350, .0358), (.1840, .0070, .4320, .0340, .0348), (.2000, .0060, .4110, .0300, .0315)])
BRACO_LADOS = 18
BRACO_MEIOS = 1, 2, 3, 4, 5          # trechos do ombro que ganham um anel no meio, para o contorno sair redondo


def anel_inclinado(m, a, exp=2.2):
    W, F, B, lado, frente, tras = m
    e, s = 2 / exp, np.sin(a)
    x, y = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(s) * np.abs(s) ** e
    return np.stack([W * x, (F + B) / 2 + (B - F) / 2 * y, lado + (np.where(s < 0, frente, tras) - lado) * s * s], 1)


def regata():
    a = np.linspace(0, 2 * np.pi, COLUNAS, endpoint=False) + np.pi / 2
    linhas = [(w, f, b, z, z, z) for z, w, f, b in M.TRONCO]
    linhas = np.vstack([linhas, OMBROS, GOLA])
    A = np.array([anel_inclinado(m, a) for m in linhas])
    n0 = len(M.TRONCO) + len(OMBROS)
    marca = np.r_[np.linspace(0, 1, n0), 2, 2.4, 2.8, 3, 3.5, 4]
    p = loft('regata', A, (True, False), tinta=tinta_regata, dens=.85, cor=M.COR['regata'])
    p.st[:, 1] = np.r_[np.repeat(marca, COLUNAS), 0][p.L]
    i = n0 - 1
    p.costura |= {tuple(sorted((i * COLUNAS + j, i * COLUNAS + (j + 1) % COLUNAS))) for j in range(COLUNAS)}
    return p


def pescoco():
    a = np.linspace(0, 2 * np.pi, 16, endpoint=False) + np.pi / 2
    return loft('pescoco', [anel_inclinado((w, f, b, z, z, z), a, 2.) for z, w, f, b in PESCOCO], tinta=tinta_pescoco, dens=.6, cor=M.COR['pele'])


def braco():
    """Braço forte: tubo com o ombro redondo, o bíceps e o antebraço cheios. st = (volta, comprimento)."""
    i = np.arange(len(BRACO))
    i = np.sort(np.r_[i, np.array(BRACO_MEIOS) + .5])
    q = curva(np.arange(len(BRACO)), BRACO)(i)
    C = q[:, :3]
    T = normaliza(np.gradient(C, axis=0))
    F = np.array((0, -1., 0)) - T * -T[:, 1:2]
    F = normaliza(F)
    L = np.cross(F, T)                     # para fora e para cima
    a = np.linspace(0, 2 * np.pi, BRACO_LADOS, endpoint=False)
    t = i / i[-1]
    musculo = lambda c0, l0, a0: np.exp(-((t[:, None] - c0) / l0) ** 2) * np.clip(np.cos(a[None] - a0), 0, 1) ** 2
    r = 1 + .055 * musculo(.42, .12, np.radians(75)) + .05 * musculo(.24, .10, np.radians(10)) - .05 * musculo(.36, .06, 0)
    A = C[:, None] + L[:, None] * (np.cos(a) * q[:, 3:4] * r)[..., None] + F[:, None] * (np.sin(a) * q[:, 4:5] * r)[..., None]
    corte = int(np.argmin((L[-7] * np.cos(a)[:, None] + F[-7] * np.sin(a)[:, None]) @ (1., -.3, .6)))
    return loft('braco_E', A, (True, True), corte=corte, tinta=tinta_braco, dens=.9, cor=M.COR['pele'])


def vies(corpo, b):
    """Cordão da cava: corre onde o braço fura a regata. Cada coluna do braço é seguida de fora para dentro até bater no pano."""
    n = BRACO_LADOS
    m = len(BRACO) + len(BRACO_MEIOS)
    A = b.V[:m * n].reshape(m, n, 3)
    v, P = corpo.bvh(), []
    for j in range(n):
        for i in range(12, 0, -1):
            d = A[i - 1, j] - A[i, j]
            co = v.ray_cast(Vector(A[i, j]), Vector(normaliza(d)), float(np.linalg.norm(d)))[0]
            if co is not None:
                break
        P.append(np.array(co) if co is not None else np.full(3, np.nan))
    P = np.array(P)
    ok = np.isfinite(P[:, 0])
    k = np.arange(n)
    P = np.stack([np.interp(k, k[ok], P[ok, q], period=n) for q in range(3)], 1)
    for _ in range(2):
        P = (np.roll(P, 1, 0) + 2 * P + np.roll(P, -1, 0)) / 4
    T = normaliza(np.roll(P, -1, 0) - np.roll(P, 1, 0))
    c = P.mean(0)
    R = normaliza((P - c) - T * ((P - c) * T).sum(1, keepdims=True))
    N = np.cross(T, R)
    A = [P + R * (.0030 + .0040 * np.cos(q)) + N * .0046 * np.sin(q) for q in np.linspace(0, 2 * np.pi, 5, endpoint=False)]
    A = np.array(A).transpose(1, 0, 2)
    p = loft('regata_vies_E', np.concatenate([A, A[:1]]), tinta=tinta_vies, dens=.8, cor=M.COR['regata'])
    # Solda a volta: o último anel é o primeiro.
    p.V, m = p.V[:n * 5], n * 5
    p.F = [tuple(i % m for i in f) for f in p.F]
    p.L = p.L % m
    p.costura = {(min(a % m, b % m), max(a % m, b % m)) for a, b in p.costura} | {(q, (q + 1) % 5) if q < 4 else (0, 4) for q in range(5)}
    return p if p.volume() > 0 else p.virar()


# ---------- pintura ----------
def tinta_vies(c):
    r = pintura_base(c, M.COR['regata'], M.COR['regata_clara'], M.COR['regata_escura'], luz=.8, sombra=.6)
    return dict(cor=r * M.PANO_CLAREIA, rug=M.RUG['pano'], metal=M.PANO_METAL)


def tinta_regata(c):
    cor = M.COR
    r = pintura_base(c, cor['regata'], cor['regata_clara'], cor['regata_escura'], luz=.70, sombra=.75)
    r = mistura(r, hexa(cor['regata_clara']), .30 * suave(.1, 1, .7 * np.abs(c.N[:, 1]) + .4 * c.N[:, 2]))
    base = np.exp(-((c.t - 2.) / .25) ** 2)                      # costura na base da gola
    beira = np.exp(-((c.t - 2.72) / .06) ** 2)
    r = mistura(r, hexa(cor['regata_escura']), .70 * np.maximum(base, .8 * beira) + .7 * suave(3.05, 3.6, c.t))
    return dict(cor=r * M.PANO_CLAREIA, rug=M.RUG['pano'], metal=M.PANO_METAL, alt=-.0011 * np.maximum(base, beira))


def pele_base(c, luz=.35, sombra=.55):
    return pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pescoco(c):
    return dict(cor=mistura(pele_base(c), hexa(M.COR['pele_sombra']), .75), rug=M.RUG['pele'])


def tinta_braco(c):
    r = pele_base(c, sombra=.20)          # leve: a sombra do cabelo, medida por ponto, marcava as faces do ombro
    m = np.abs(c.x)
    r = mistura(r, hexa(M.COR['corado']), .30 * np.exp(-((m - .165) / .020) ** 2 - ((c.z - .478) / .020) ** 2) * suave(-.2, .7, c.N[:, 1]))       # cotovelo
    r = mistura(r, hexa(M.COR['pele_sombra']), .22 * suave(.1, -.9, c.N[:, 2]))
    return dict(cor=r, rug=M.RUG['pele'])


def construir():
    b, r = braco(), regata()
    v = vies(r, b)
    return [r, pescoco(), b, v, b.espelho(), v.espelho()]
