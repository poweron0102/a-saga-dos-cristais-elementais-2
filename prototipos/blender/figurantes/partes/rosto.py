"""Cabeças dos figurantes, com boca de verdade e as formas do rosto. Mesma construção do rosto da Odete, com menos malha.

A pele é uma grade em (ângulo em volta da cabeça, altura), com um bloco trocado por anéis em volta de cada olho e uma fenda na linha da boca.
Um rosto novo é mais uma entrada em ROSTOS.
"""
from atelie import *
import medidas as M

QUINA = 2.38                      # a frente é mais chata que o crânio
FIOS_Z = (.6245, .6320, .6420, .6520, .6610, None, .6780, .6850, .6915, .6980, .7050, .7145, .7265, .7475, .7685, .7900, .8200, .8600, .9000, .9260, .9450, .9590)      # None: a linha da boca
BLOCO_X, BLOCO_Z = (.0360, .1180), (.7050, .7900)
PALPEBRA = (.16, .36, .66)
OLHO_BORDA = np.array([(0, .0300), (19, .0288), (35, .0268), (50, .0252), (70, .0235), (90, .0230), (112, .0238), (135, .0258), (155, .0268), (175, .0272), (195, .0268), (215, .0254), (235, .0240), (258, .0226), (280, .0226), (302, .0240), (325, .0268), (342, .0290)])
OLHO_FUNDO = .0030
BOCA_DENTRO = .0015, .0060, .0260  # quanto entram o lábio, o dente e o fundo da boca
ORELHA_ANEIS = np.array([(.70, -.0160, 0), (1., -.0010, 0), (.90, .0080, 0), (.70, .0010, .6), (.35, -.0040, 1.)])

P = dict(queixo=(.030, .066, .082, .096, .106, .113, .121, .127, .132), olho=(1., 1.), iris=('#3B2A22', '#5B4030', '#8A684C'), iris_r=.0186, cilio=1., asa=.5, palpebra_cai=0., nariz=(.702, .0250, .0160), boca=(.6705, .029, .0015),
         sobr=[(.0400, .7935), (.0580, .7990), (.0780, .7985), (.0960, .7925), (.1080, .7840)], sobr_larg=.0062, bochecha=(.0045, .690), corado=.35, rugas=(), cansaco=.0, labio=.20, orelha=1.)
ROSTOS = {
    'moca': {**P, 'queixo': (.024, .050, .067, .081, .0935, .104, .1150, .1230, .1300), 'olho': (1.03, 1.14), 'iris': ('#3A2018', '#6B3D24', '#A86A3E'), 'iris_r': .0200, 'cilio': 1.25, 'asa': 1., 'nariz': (.703, .0185, .0130), 'boca': (.6690, .0245, .0030),
             'sobr': [(.0420, .7960), (.0580, .8015), (.0770, .8015), (.0950, .7955), (.1060, .7880)], 'sobr_larg': .0046, 'bochecha': (.0055, .688), 'corado': .75, 'labio': .55, 'orelha': .9},
    'moco': {**P, 'olho': (.98, .94), 'iris': ('#2B221D', '#54402F', '#93775A'), 'cilio': .85, 'asa': .25, 'nariz': (.702, .0270, .0165), 'boca': (.6690, .0290, .0005), 'sobr_larg': .0078, 'sobr': [(.0370, .7880), (.0560, .7940), (.0780, .7955), (.0980, .7905), (.1100, .7810)]},
    'velho': {**P, 'queixo': (.034, .072, .089, .103, .113, .120, .127, .132, .1345), 'olho': (.86, .78), 'iris': ('#262E36', '#4B5965', '#8C9CA8'), 'iris_r': .0160, 'cilio': .7, 'asa': .0, 'nariz': (.700, .0390, .0235), 'boca': (.6650, .0300, -.0010),
              'sobr': [(.0360, .7860), (.0540, .7960), (.0760, .7970), (.0990, .7880), (.1130, .7720)], 'sobr_larg': .0098, 'bochecha': (.0050, .684), 'corado': .70, 'orelha': 1.15, 'cansaco': .55,
              'rugas': [((.1080, .7420), (.1190, .7460), 0, .55), ((.1075, .7350), (.1170, .7310), 0, .45), ((.0400, .6960), (.0500, .6720), .0030, .55), ((.0100, .8200), (.0560, .8230), .0035, .35), ((.0100, .8330), (.0480, .8350), .0030, .28)]},
    'velha': {**P, 'queixo': (.028, .062, .080, .096, .108, .117, .126, .1315, .1345), 'olho': (.94, .86), 'iris': ('#22352C', '#3F5B4B', '#83A08C'), 'iris_r': .0172, 'cilio': .95, 'asa': .5, 'nariz': (.701, .0255, .0180), 'boca': (.6680, .0280, .0050),
              'sobr': [(.0400, .7955), (.0570, .8000), (.0770, .7980), (.0950, .7890), (.1060, .7790)], 'sobr_larg': .0056, 'bochecha': (.0075, .683), 'corado': .85, 'labio': .40, 'cansaco': .40,
              'rugas': [((.1080, .7430), (.1180, .7470), 0, .55), ((.1075, .7360), (.1165, .7320), 0, .45), ((.0380, .6950), (.0480, .6780), .0028, .60), ((.0520, .7160), (.0760, .7130), -.0030, .35)]},
}
FORMAS = ['piscar_E', 'piscar_D', 'olhos_riso', 'olhos_susto', 'sobr_alta', 'sobr_triste', 'boca_sorriso', 'boca_riso', 'boca_triste', 'fala_A']
# boca: largura, quanto sobe o canto, lábio de cima, lábio de baixo, queixo
BOCAS = dict(boca_sorriso=(1.18, .0085, 0, 0, 0), boca_riso=(1.20, .0085, .0030, -.0150, .0040), boca_triste=(.90, -.0060, .0005, 0, 0), fala_A=(.92, .0005, .0050, -.0135, .0050))


def g(x, c, l):
    return np.exp(-((x - c) / l) ** 2)


def fita(nome, P_, N, larg, esp, lados=4, **k):
    """Tira gorda deitada na pele, com larg e esp (meias medidas) por ponto."""
    B = normaliza(np.cross(np.gradient(P_, axis=0), N))
    a = np.radians({4: [180, 270, 0, 90], 6: [180, 240, 300, 0, 60, 120]}[lados])
    A = P_[:, None] + B[:, None] * (larg[:, None] * np.cos(a))[..., None] + N[:, None] * (esp[:, None] * np.sin(a))[..., None]
    return loft(nome, A, (True, True), corte=1, **k)


class Rosto:
    def __init__(s, nome):
        s.nome, s.c = nome, ROSTOS[nome]
        cr = np.array([(z, w, *y) for z, w, y in zip(M.QUEIXO_Z, s.c['queixo'], M.QUEIXO_Y)] + M.CRANIO_ALTO)
        s.aneis = curva(cr[:, 0], cr[:, 1:])
        s.bz, s.bm, s.bs = s.c['boca']
        b = OLHO_BORDA
        s._borda = curva(np.r_[b[:, 0] - 360, b[:, 0], b[:, 0] + 360], np.tile(b[:, 1], 3))
        f = np.radians([0, 90, 180, 270])
        x, z = s.contorno(f)
        y = s.na_pele(x, z)[0][:, 1]
        sx, sz = (y[0] - y[2]) / (x[0] - x[2]), (y[1] - y[3]) / (z[1] - z[3])
        s.plano = max(y[0] - sx * (x[0] - M.OLHO_X), y[2] - sx * (x[2] - M.OLHO_X)), sx, sz
        # Borda de cima e de baixo do olho, em função de x.
        t = np.linspace(0, 2 * np.pi, 1441)
        x, z = s.contorno(t)
        i0, i1 = x.argmin(), x.argmax()
        s.X = np.linspace(x[i0], x[i1], 200)
        cima = z > np.interp(x, [x[i0], x[i1]], [z[i0], z[i1]])
        ordena = lambda m: np.interp(s.X, x[m][np.argsort(x[m])], z[m][np.argsort(x[m])])
        s.U, s.L = ordena(cima), ordena(~cima)
        s.L = np.minimum(s.L, s.U)
        s.alto = (s.U - s.L).max()

    # ---------- superfície ----------
    def base(s, a, z):
        w, y0, y1 = np.moveaxis(s.aneis(z), -1, 0)
        e = np.where(np.cos(a) > 0, QUINA, 2.15)
        r = (np.abs(np.sin(a)) ** e + np.abs(np.cos(a)) ** e) ** (-1 / e)
        return np.stack([w * r * np.sin(a), (y0 + y1) / 2 - (y1 - y0) / 2 * r * np.cos(a), np.asarray(z, float)], -1)

    def normal(s, f, a, z, h=.002):
        return normaliza(np.cross(f(a + h * 6, z) - f(a - h * 6, z), f(a, z + h) - f(a, z - h)))

    def linha_boca(s, x):
        q = np.minimum(np.abs(x) / s.bm, 1.3)
        return s.bz - s.bs * .3 + s.bs * q ** 2

    def pele(s, a, z):
        q = s.base(a, z)
        n = s.normal(s.base, a, z)
        m, frente_ = np.abs(q[..., 0]), suave(0, .3, np.cos(a))
        zb = z - s.linha_boca(q[..., 0])
        nz, salta, larg = s.c['nariz']
        sai, alt = s.c['bochecha']
        fora = sai * g(m, .084, .034) * g(z, alt, .024) * frente_
        frente = .0025 * g(z, .815, .030) * suave(.105, .02, m) - .0028 * g(z, .745, .020) * g(m, 0, .028)
        frente = frente + salta * np.exp(-(np.abs(z - nz) / np.where(z > nz, .0200, .0125)) ** 2 - (m / larg) ** 2)
        frente = frente + .0020 * g(zb, -.0050, .0045) * g(m, 0, .020) + .0012 * g(zb, .0045, .004) * g(m, 0, .020) + .0060 * g(z, .642, .016) * g(m, 0, .034)
        q = q + n * fora[..., None]
        q[..., 1] -= frente * frente_
        return q

    def angulo(s, x, z):
        q = np.clip(np.abs(x) / s.aneis(z)[..., 0], 0, .9999)
        return np.sign(x) * np.arctan2(q, (1 - q ** QUINA) ** (1 / QUINA))

    def y(s, x, z):
        return s.pele(s.angulo(x, z), z)[..., 1]

    def na_pele(s, x, z):
        x, z = np.asarray(x, float), np.asarray(z, float)
        a = s.angulo(x, z)
        return s.pele(a, z), s.normal(s.pele, a, z)

    def raio(s, f):
        return s._borda(np.degrees(f) % 360)

    def contorno(s, f, k=1.):
        r = s.raio(f) * k
        ex, ez = s.c['olho']
        return M.OLHO_X + r * np.cos(f) * ex, M.OLHO_Z + r * np.sin(f) * ez

    def no_olho(s, x, z):
        ex, ez = s.c['olho']
        u, v = (np.abs(x) - M.OLHO_X) / ex, (z - M.OLHO_Z) / ez
        f = np.arctan2(v, u)
        return np.hypot(u, v) / s.raio(f), f

    def fundo(s, x, z):
        y0, sx, sz = s.plano
        return y0 + sx * (x - M.OLHO_X) + sz * (z - M.OLHO_Z) + OLHO_FUNDO + .0018 * (1 - np.minimum(s.no_olho(x, z)[0], 1) ** 2)

    # ---------- malha ----------
    def malha(s):
        """Metade E. Devolve pontos, faces, zona de cada face e o papel de cada ponto: 1 lábio de cima, -1 lábio de baixo, 2 parede do olho."""
        z0 = np.full(99, M.OLHO_Z)
        col = lambda x: s.angulo(np.asarray(x, float), z0[:len(x)])
        meio = np.array((0, .31, .66, 1.)) * s.bm
        a0, a1 = col(BLOCO_X)
        cols = np.r_[col(meio), np.linspace(a0, a1, 7), a1 + (np.pi - a1) * np.array((.2, .45, .72, 1.))]
        j0, j1, nj = 4, 10, len(cols)
        fios = [s.bz if z is None else z for z in FIOS_Z]
        ib, i0, i1, ni = FIOS_Z.index(None), FIOS_Z.index(BLOCO_Z[0]), FIOS_Z.index(BLOCO_Z[1]), len(fios)
        A, Z = np.meshgrid(cols, fios)
        x = s.base(A, Z)[..., 0]
        # Perto da boca a coluna fica na mesma distância do meio, e a linha acompanha a curva da boca.
        perto = suave(.022, .004, np.abs(Z - s.bz))
        for j in range(4):
            A[:, j] = mistura(A[:, j], s.angulo(np.full(ni, meio[j]), Z[:, j]), suave(.72, .70, Z[:, j]) * (Z[:, j] > .64))
            A[:, j] = np.minimum(A[:, j], a0 * (0, .33, .68, .975)[j])
        x = s.base(A, Z)[..., 0]
        Z = Z + (s.linha_boca(x) - s.bz) * perto * suave(.085, .036, np.abs(x)) * (A < 1.2)
        P2, papel = [np.stack([A, Z], -1).reshape(-1, 2)], [0] * (ni * nj)
        q = ni * nj
        baixo = {ib * nj + j: q + j for j in range(3)}              # lábio de baixo: cópia da linha da boca, menos o canto
        P2.append(P2[0][[ib * nj + j for j in range(3)]])
        for j in range(3):
            papel[ib * nj + j] = 1
        papel += [-1] * 3
        q += 3
        F, zona = [], []
        for i in range(ni - 1):
            for j in range(nj - 1):
                if not (i0 <= i < i1 and j0 <= j < j1):
                    f = (i * nj + j, i * nj + j + 1, (i + 1) * nj + j + 1, (i + 1) * nj + j)
                    F.append(tuple(baixo.get(v, v) for v in f) if i == ib - 1 else f)
                    zona.append('fundo' if i < 2 and j >= 4 or i == 0 else 'alto' if i >= ni - 3 else 'lado' if j >= j1 else 'face')
        volta = [(i0, j) for j in range(j0, j1)] + [(i, j1) for i in range(i0, i1)] + [(i1, j) for j in range(j1, j0, -1)] + [(i, j0) for i in range(i1, i0, -1)]
        fora = np.array([(A[p], Z[p]) for p in volta])
        u, v = (fora[:, 0] - (a0 + a1) / 2) / ((a1 - a0) / 2), (fora[:, 1] - sum(BLOCO_Z) / 2) / ((BLOCO_Z[1] - BLOCO_Z[0]) / 2)
        ang = np.unwrap(np.arctan2(v, u))
        ang = ang + .5 * (np.linspace(ang[0], ang[0] + 2 * np.pi, len(ang), endpoint=False) - ang)
        xr, zr = s.contorno(ang)
        borda = np.stack([s.angulo(xr, zr), zr], -1)
        m, ant = len(volta), [i * nj + j for i, j in volta]
        for f in PALPEBRA[::-1] + (0.,):
            P2.append(borda + (fora - borda) * f)
            papel += [0] * m
            novo = list(range(q, q + m))
            F += [(ant[k], ant[(k + 1) % m], novo[(k + 1) % m], novo[k]) for k in range(m)]
            ant, q = novo, q + m
        P2 = np.vstack(P2)
        V = s.pele(P2[:, 0], P2[:, 1])
        V[np.abs(P2[:, 0]) < 1e-9, 0] = 0
        V[np.abs(P2[:, 0] - np.pi) < 1e-9, 0] = 0
        parede = V[ant].copy()
        parede[:, 1] = s.fundo(xr, zr) + .003
        V = np.vstack([V, parede])
        papel += [2] * m
        F += [(ant[k], ant[(k + 1) % m], q + (k + 1) % m, q + k) for k in range(m)]
        q += m
        zona += ['face'] * (len(F) - len(zona))
        V = np.vstack([V, [(0, -.066, .6185)], [(0, .010, .9690)]])
        papel += [0, 0]
        F += [(q, j + 1, j) for j in range(nj - 1)] + [((ni - 1) * nj + j, (ni - 1) * nj + j + 1, q + 1) for j in range(nj - 1)]
        zona += ['fundo'] * (nj - 1) + ['alto'] * (nj - 1)
        usa = np.unique(np.concatenate(F))
        return V[usa], [tuple(np.searchsorted(usa, f)) for f in F], zona, np.array(papel)[usa]

    def cabeca(s):
        V, F, zona, papel = s.malha()
        n = len(V)
        novo = np.arange(2 * n)
        meio = np.flatnonzero(np.abs(V[:, 0]) < 1e-7)
        novo[meio + n] = meio
        usa = np.unique(novo)
        acha = np.searchsorted(usa, novo)
        V2, F2 = np.vstack([V, V * (-1, 1, 1)]), F + [tuple(i + n for i in f[::-1]) for f in F]
        dens = dict(face=2.0, lado=.7, alto=.6, fundo=.5)
        p = Peca('cabeca', V2[usa], [tuple(acha[list(f)]) for f in F2], dens=np.array([dens[z] for z in zona * 2]), tinta=s.tinta_pele_rosto)
        p.papel = np.tile(papel, 2)[usa]
        dono = {}
        for f, z in zip(p.F, zona * 2):
            for a, b in zip(f, f[1:] + f[:1]):
                dono.setdefault((min(a, b), max(a, b)), set()).add(z)
        p.costura = {e for e, z in dono.items() if len(z) > 1}
        # Atrás, no meio, a pele se abre.
        p.costura |= {e for e in dono if all(abs(p.V[i, 0]) < 1e-7 and p.V[i, 1] > .0 for i in e)}
        return p

    def boca(s):
        """O que se vê com a boca aberta: dentes de cima, fundo escuro e língua. Fechada, fica toda dobrada atrás do lábio."""
        x = np.linspace(-1, 1, 9) * s.bm * .97
        z = s.linha_boca(x)
        y = s.y(x, z)
        a, b, c = BOCA_DENTRO
        arco = 1 - np.linspace(-1, 1, 9) ** 2
        A = [np.stack([x * k, y + d * np.maximum(arco, .15), z], 1) for d, k in ((a, 1), (b, .98), (c, .8), (b, .98), (a, 1))]
        p = loft('boca', A, fecha=False, tinta=s.tinta_boca, dens=1.2)
        p.linha = np.repeat(np.arange(5), 9)
        return p

    def olhos(s):
        def disco(nome, n, contorno, raios, y, solto, **k):
            f = np.linspace(0, 2 * np.pi, n, endpoint=False)
            x, z = contorno(f)
            cx, cz = x.mean(), z.mean()
            V, F = [], []
            for r, i in raios:
                X, Z = cx + (x - cx) * r, cz + (z - cz) * r
                V.append(np.stack([X, y(X, Z, r) + i, Z], -1))
            for i in range(len(raios) - 1):
                if not (solto and i == 1):
                    F += [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for j in range(n)]
            q = len(raios) * n
            V.append([[cx, float(y(np.array(cx), np.array(cz), 0.)) + raios[-1][1], cz]])
            F += [(q - n + j, q - n + (j + 1) % n, q) for j in range(n)]
            return Peca(nome, np.vstack(V), F, **k)
        r, ex, ez = s.c['iris_r'], *s.c['olho']
        ix, iz = M.OLHO_X - .0050 * ex, M.OLHO_Z + .0006
        s.iris = ix, iz, r
        olho = disco('olho_E', 16, lambda f: s.contorno(f, 1.05), [(1., 0.)], lambda x, z, r_: s.fundo(x, z), False, tinta=s.tinta_branco, dens=1.3)
        iris = disco('iris_E', 16, lambda f: (ix + r * np.cos(f), iz + r * 1.10 * np.sin(f)), [(1., .0045), (1., 0.), (1., 0.), (.62, 0.)], lambda x, z, r_: s.fundo(x, z) - .0018 - .0024 * (1 - r_ ** 2), True, tinta=s.tinta_iris(1), dens=3.2)
        D = iris.espelho()
        D.tinta = s.tinta_iris(-1)
        D.unica = True                          # o brilho fica do mesmo lado nos dois olhos: não divide a textura
        return [olho, olho.espelho(), iris, D]

    def cilio(s):
        k, asa = s.c['cilio'], s.c['asa']
        f = np.linspace(0, 1, 11)
        x, z = s.contorno(np.radians(172 + (-6 - 172) * f))
        larg = curva([0, .12, .35, .6, .85, 1], np.array([.0010, .0032, .0054, .0060, .0046, .0024]) * k)(f)
        nx, nz = -np.gradient(z), np.gradient(x)
        d = larg * .55 / np.hypot(nx, nz)
        x, z = x + nx * d, z + nz * d
        if asa:
            x, z, larg = np.r_[x, x[-1] + .0062 * asa], np.r_[z, z[-1] + .0008], np.r_[larg, .0006]
        q, n = s.na_pele(x, z)
        return fita('cilio_E', q + n * .0010, n, larg, np.full(len(x), .0026), tinta=s.tinta_cilio, dens=.8)

    def sobrancelha(s):
        q = trilha(s.c['sobr'], 8)
        k = s.c['sobr_larg']
        larg = curva([0, .08, .3, .7, 1], np.array([.45, .85, 1, .8, .12]) * k)(np.linspace(0, 1, 8))
        P_, n = s.na_pele(q[:, 0], q[:, 1])
        return fita('sobrancelha_E', P_ + n * .0012, n, larg, np.full(8, .0030 + k * .22), tinta=tinta('cabelo'), dens=.6)

    def orelha(s):
        a0, zc, k = np.radians(97), .7220, s.c['orelha'] * .86
        raiz = s.pele(np.array(a0), np.array(zc))
        fora = normaliza(s.normal(s.pele, np.array([a0]), np.array([zc]))[0] * (1, 1, 0))
        tras = np.cross((0, 0, 1.), fora)
        tras = tras if tras[1] > 0 else -tras
        q, p = np.radians(32), np.radians(8)
        L = tras * np.cos(q) + fora * np.sin(q)
        U = normaliza(np.array((0, 0, 1.)) * np.cos(p) + L * np.sin(p))
        L = normaliza(L - U * L.dot(U))
        N = fora * np.cos(q) - tras * np.sin(q)
        N = normaliza(N - U * N.dot(U))
        centro = raiz + fora * .0090 + L * .0215 * k
        f = np.linspace(0, 2 * np.pi, 12, endpoint=False)
        c, sn = np.cos(f), np.sin(f)
        u, v = .0300 * k * c * (1 - .10 * suave(.25, -1, sn)), .0390 * k * sn
        A, st = [], []
        for r, h, cav in ORELHA_ANEIS:
            frente = suave(-.35, -.95, c)
            h = h - .005 * frente * (h > 0) - .010 * frente * (h < -.003) * (cav == 0)
            A.append(centro + L * (u * r)[:, None] + U * (v * r)[:, None] + N * np.broadcast_to(h, 12)[:, None])
            st.append(np.stack([np.full(12, cav), sn * r], 1))
        p = loft('orelha_E', A, (False, True), corte=6, tinta=tinta_orelha, dens=.9)
        if p.volume() < 0:
            p.virar()
        p.st = np.vstack([*st, [(1, 0)]])[p.L]
        return p

    # ---------- formas ----------
    def tampa(s, x, z):
        """y da pálpebra: a pele fora do olho; dentro da abertura, uma ponte com bojo por cima da íris."""
        xb = np.clip(x, s.X[0], s.X[-1])
        u, l = np.interp(xb, s.X, s.U), np.interp(xb, s.X, s.L)
        v = np.maximum(u - l, 1e-5)
        t = np.clip((u - z) / v, 0, 1)
        dentro = s.y(xb, u) + (s.y(xb, l) - s.y(xb, u)) * t - .0046 * np.sin(np.pi * t) ** .8 * np.clip(v / s.alto * 1.4, 0, 1)
        return np.where((z < u) & (z > l) & (x > s.X[0]) & (x < s.X[-1]), dentro, s.y(x, z))

    def olho_forma(s, p, cima, baixo, lado, recua=0.):
        """Deslocamento de uma peça quando as bordas do olho vão para as alturas cima(X) e baixo(X)."""
        d = np.zeros_like(p.V)
        base = p.nome.split('_')[0]
        x, z = np.abs(p.V[:, 0]), p.V[:, 2]
        vale = (p.V[:, 0] * lado > 0) if lado else np.ones(len(x), bool)
        if base in ('olho', 'iris'):
            d[vale, 1] = recua
            return d
        xb = np.clip(x, s.X[0], s.X[-1])
        u, l, nu, nl = (np.interp(xb, s.X, q) for q in (s.U, s.L, cima, baixo))
        if base == 'cilio':
            vale &= True
            d[vale, 2] = (nu - u)[vale]
            d[vale, 1] = (s.tampa(xb, nu) - s.tampa(xb, u))[vale] - .0008 * min(1, recua * 1e3)
            return d
        if base != 'cabeca':
            return d
        parede = p.papel == 2
        vale &= (p.V[:, 1] < -.05) & (x > BLOCO_X[0] - .001) & (x < BLOCO_X[1] + .003) & (z > BLOCO_Z[0] - .001) & (z < BLOCO_Z[1] + .001)
        fora = np.clip(np.maximum(s.X[0] - x, x - s.X[-1]) / .012, 0, 1)
        sobe = z >= (u + l) / 2
        w = np.where(sobe, np.clip((BLOCO_Z[1] - z) / np.maximum(BLOCO_Z[1] - u, 1e-4), 0, 1), np.clip((z - BLOCO_Z[0]) / np.maximum(l - BLOCO_Z[0], 1e-4), 0, 1)) ** 1.25
        dz = np.where(sobe, nu - u, nl - l) * w * (1 - fora)
        d[vale, 2] = dz[vale]
        d[vale, 1] = ((s.tampa(x, z + dz) - s.y(x, z)) * np.clip(np.abs(dz) / .002, 0, 1))[vale]
        q = vale & parede
        d[q, 1] = (s.tampa(x, z + dz) - s.y(x, z))[q]
        return d

    def boca_forma(s, p, larg, canto, cima, baixo, queda):
        d = np.zeros_like(p.V)
        base = p.nome.split('_')[0]
        if base not in ('cabeca', 'boca') and not p.nome.startswith('barba'):
            return d
        x, y, z = p.V.T
        m = np.abs(x) / s.bm
        zb = z - s.linha_boca(x)
        arco = np.sqrt(np.clip(1 - m ** 2, 0, 1))
        sobe_canto = canto * np.minimum(m, 1.25) ** 2 - canto * .25
        if base == 'boca':
            r = p.linha
            a = np.select([r == 0, r == 1, r == 2, r == 3], [cima * arco, (cima - max(cima - baixo, 0) * .36) * arco, (cima + baixo) / 2 * arco, (baixo * .55) * arco], baixo * arco)
            nx, nz = x * larg, z + sobe_canto + a
            d[:, 0], d[:, 2] = nx - x, nz - z
            d[:, 1] = s.y(nx, np.clip(nz, .63, None)) - s.y(x, z)
            return d
        quem = (y < -.06) & (z < .705) if base == 'cabeca' else np.ones(len(x), bool)
        lab = p.papel if base == 'cabeca' else np.zeros(len(x))
        acima = np.where(lab == 0, zb > 1e-5, lab > 0)
        lado = suave(1.9, 1.0, m)
        cai = np.where(acima, suave(.026, .0, np.abs(zb)), suave(.040, .004, np.abs(zb)))
        w = cai * lado
        nx = x * (1 + (larg - 1) * w)
        # Perto do canto o lábio abre pouco: o arco vale só dentro da boca.
        dz = sobe_canto * w * suave(2.1, 1., m) + np.where(acima, cima, baixo) * np.where(m < 1, arco, 0) * np.where(acima, suave(.016, 0, np.abs(zb)), suave(.030, .002, np.abs(zb)))
        dz = dz - queda * np.where(acima, 0, suave(0, .020, -zb)) * suave(.080, .030, np.abs(x)) * suave(-.02, -.07, y)
        dz = np.where(quem, dz, 0)
        nx = np.where(quem, nx, x)
        d[:, 0], d[:, 2] = nx - x, dz
        if base == 'cabeca':
            mexe = quem & (z > .628)
            d[mexe, 1] = (s.y(nx, z + dz) - s.y(x, z))[mexe]
        else:
            d[:, 0] = 0
        return d

    def sobr_forma(s, p, dentro, fora, arco=0.):
        d = np.zeros_like(p.V)
        if not p.nome.startswith('sobrancelha'):
            return d
        x, z = np.abs(p.V[:, 0]), p.V[:, 2]
        t = (x - x.min()) / np.ptp(x)
        dz = dentro * (1 - t) + fora * t + arco * np.sin(np.pi * t)
        d[:, 2], d[:, 1] = dz, s.y(x, z + dz) - s.y(x, z)
        return d

    def formas(s, p):
        """{nome: deslocamento de cada ponto}"""
        X, U, L = s.X, s.U, s.L
        t = (X - X[0]) / (X[-1] - X[0])
        arco = np.clip(1 - (2 * t - 1) ** 2, 0, 1)
        fecha = np.clip(L + (U - L) * .16, L, U)
        riso = np.clip(U[0] + (U[-1] - U[0]) * t + s.alto * .30 * arco, L, U)
        r = dict(piscar_E=s.olho_forma(p, fecha, fecha, 1, .0024), piscar_D=s.olho_forma(p, fecha, fecha, -1, .0024), olhos_riso=s.olho_forma(p, riso, riso, 0, .0024),
                 olhos_susto=s.olho_forma(p, U + .0040 * np.clip(arco * 2, 0, 1), L - .0022 * np.clip(arco * 2, 0, 1), 0),
                 sobr_alta=s.sobr_forma(p, .0085, .0065, .0020), sobr_triste=s.sobr_forma(p, .0100, -.0070))
        for n, v in BOCAS.items():
            r[n] = s.boca_forma(p, *v)
        return {n: d for n, d in r.items() if np.abs(d).max() > 1e-5}

    # ---------- pintura ----------
    def tinta_pele_rosto(s, c):
        m, z, frente = np.abs(c.x), c.z, suave(-.03, -.06, c.y)
        nz, salta, larg = s.c['nariz']
        r = pele_base(c, .35)
        r = mistura(r, hexa('#CDA79C'), .38 * suave(-.25, -.85, c.N[:, 2]))
        cor, k = hexa('#EE9788'), s.c['corado']
        r = mistura(r, cor, frente * (k * .62 * g(m, .088, .026) * g(z, .6960, .018) + (.25 + .35 * k) * g(m, 0, larg * .9) * g(z, nz, .010)))
        base = z - (nz - .0125 + 10. * np.minimum(m, .02) ** 2)
        r = mistura(r, hexa('#A06A5E'), frente * .50 * g(base, 0, .0026) * suave(larg * 1.05, larg * .6, m))
        # Dobra da pálpebra, olheira e borda do olho.
        q, f = s.no_olho(c.x, z)
        f = np.degrees(f)
        cima = suave(-20, -4, f) * suave(178, 164, np.where(f < -90, f + 360, f))
        r = mistura(r, hexa('#A06A5E'), frente * .50 * g(q, 1.36, .060) * suave(20, 60, f) * suave(165, 120, f))
        r = mistura(r, hexa('#B98C86'), frente * s.c['cansaco'] * g(q, 1.32, .10) * suave(-25, -60, f) * suave(-165, -125, f))
        parede = frente * suave(1.05, 1.004, q)
        r = mistura(r, mistura(c.cheia('#C08A7E'), hexa('#3A2320'), cima), parede)
        # Boca: o traço fica nos dois lábios, encostado na fenda.
        b = z - s.linha_boca(np.clip(c.x, -s.bm, s.bm))
        traco = np.hypot(np.maximum(m - s.bm + .001, 0), b) - .00135
        dentro = suave(s.bm + .004, s.bm - .010, m) * frente
        r = mistura(r, hexa('#CF7A70'), dentro * s.c['labio'] * (g(b, -.0042, .0036) + .7 * g(b, .0032, .0030)))
        r = mistura(r, hexa('#5E2F2A'), frente * c.dentro(traco, .0009))
        for a, b_, arco, forca in s.c['rugas']:
            a, b_ = np.array(a), np.array(b_)
            d = b_ - a
            l = np.hypot(*d)
            t = ((m - a[0]) * d[0] + (z - a[1]) * d[1]) / l ** 2
            n = ((z - a[1]) * d[0] - (m - a[0]) * d[1]) / l - arco * 4 * t * (1 - t)
            w = .0014 * np.clip(4 * t * (1 - t), 0, 1) ** .5 + 1e-5
            r = mistura(r, hexa('#A06A5E'), frente * forca * np.exp(-(n / w) ** 2) * (t > 0) * (t < 1))
        return dict(cor=r)

    def tinta_boca(s, c):
        t = c.t * 4                             # 0 lábio de cima, 1 beira do dente, 2 fundo, 3 língua, 4 lábio de baixo
        r = mistura(c.cheia('#F6F0E8'), hexa('#4A1518'), suave(.92, 1.02, t))
        r = mistura(r, hexa('#C2585C'), suave(2.5, 3.0, t))
        return dict(cor=mistura(r, hexa('#4A1518'), suave(3.85, 3.95, t) + suave(.12, .02, t)))

    def tinta_branco(s, c):
        q, f = s.no_olho(c.x, c.z)
        return dict(cor=mistura(c.cheia('#F7F2EC'), hexa('#9C909A'), .65 * suave(.15, .95, q * np.sin(f))))

    def tinta_iris(s, lado):
        escuro, meio, claro = (hexa(q) for q in s.c['iris'])

        def t(c):
            ix, iz, r0 = s.iris
            u, v = (c.x - lado * ix) / r0, (c.z - iz) / (r0 * 1.1)
            r = mistura(np.tile(meio, (c.n, 1)), claro, .85 * suave(.20, -.85, v))
            r = mistura(r, escuro, .75 * suave(.05, .85, v))
            r = mistura(r, escuro * .45, suave(1.10, .92, np.hypot(u / .44, (v + .02) / .46)))
            r = mistura(r, escuro * .7, suave(.84, .96, np.hypot(u, v)))
            r = mistura(r, np.ones(3), c.dentro(np.hypot((u + .40) * r0, (v - .44) * r0) - .0050, .0008))
            return dict(cor=mistura(r, np.ones(3), .55 * c.dentro(np.hypot((u - .50) * r0, (v + .45) * r0) - .0022, .0008)))
        return t

    def tinta_cilio(s, c):
        return dict(cor=c.cheia('#33211F'))

    def construir(s):
        r = [s.cabeca()]
        for p in (s.cilio(), s.sobrancelha(), s.orelha()):
            r += [p, p.espelho()]
        r += s.olhos() + [s.boca()]
        mats = dict(cabeca='pele', orelha='pele', sobrancelha='cabelo')
        for p in r:
            p.mat = mats.get(p.nome.split('_')[0], 'fixo')
            p.formas = s.formas(p)
        a = np.linspace(0, 2 * np.pi, 12, endpoint=False) + np.pi / 2
        n = loft('pescoco', [np.c_[M.anel(w, f, b, a, 2.), np.full(12, z)] for z, w, f, b in ((.555, .0420, -.0480, .0300), (.585, .0385, -.0450, .0280), (.612, .0390, -.0480, .0290), (.645, .0450, -.0560, .0340))], tinta=tinta_pescoco, dens=.4)
        n.mat = 'pele'
        return r + [n if n.volume() > 0 else n.virar()]


# ---------- tintas comuns: quase brancas, porque a cor vem do jogo ----------
def pele_base(c, sombra=.5):
    return pintura_base(c, '#F3EFEC', '#FFFFFF', '#B98F84', luz=.5, sombra=sombra, mancha=0)


def tinta_pescoco(c):
    return dict(cor=mistura(pele_base(c), hexa('#C79F94'), .55 * suave(.575, .615, c.z)))


def tinta_orelha(c):
    r = mistura(pele_base(c), hexa('#DE9486'), .60 * suave(.10, .95, c.s))
    return dict(cor=r)


TONS = dict(pele=('#F3EFEC', '#FFFFFF', '#B98F84'), cabelo=('#DEDADC', '#FFFFFF', '#7A707C'), pano1=('#E6E3E3', '#FFFFFF', '#857C88'), pano2=('#E6E3E3', '#FFFFFF', '#857C88'), couro=('#E2DEDB', '#FFFFFF', '#7C7068'), metal=('#E4E4E8', '#FFFFFF', '#6E7080'))


def tinta(regiao, sombra=.75, escurece=None):
    """Quase branca, clara em cima, sombra nas dobras. escurece(c) -> de 0 a 1 por texel, para sulco, prega ou costura grossa."""
    def t(c):
        cor, claro, escuro = TONS[regiao]
        r = pintura_base(c, cor, claro, escuro, luz=.55, sombra=sombra, mancha=0)
        if escurece:
            r = mistura(r, hexa(escuro), np.clip(escurece(c), 0, 1))
        return dict(cor=r)
    return t


def construir():
    return {'rosto__' + n: Rosto(n).construir() for n in ROSTOS}
