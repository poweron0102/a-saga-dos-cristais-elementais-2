"""Tronco: vestido até a cintura, gola, mangas bufantes, corpete de couro, alças e manguitos.

Quase tudo é grade: linhas ao longo da peça por colunas em volta. No corpo, a coluna é o ângulo (0 é +X, -90° é a frente).
"""
from atelie import *
import medidas as M

# ---------- vestido ----------
VESTIDO = np.array([  # meia largura, y da frente, y de trás, z do lado, z da frente, z de trás. Nasce dentro do corpete; para cima o anel se inclina e faz o ombro
    (.0890, -.0705, .0610, .492, .492, .492), (.0920, -.0655, .0615, .538, .530, .528), (.0850, -.0600, .0590, .560, .5450, .546),
    (.0745, -.0535, .0535, .5725, .5585, .562), (.0640, -.0485, .0475, .5790, .5690, .5730), (.0530, -.0440, .0420, .5815, .5765, .5790)])
GOLA = dict(meia_alt=.0062, meia_esp=.0024)          # raios da seção: uma fita larga e chata
COLO = np.array([  # pele da gola ao pescoço, na mesma ordem do VESTIDO; cobre o pescoço da cabeça para não haver emenda
    (.0500, -.0410, .0390, .5790, .5740, .5765), (.0428, -.0385, .0375, .5865, .5830, .5865), (.0381, -.0364, .0368, .5985, .5950, .6010), (.0370, -.0358, .0368, .6360, .6260, .6460)])
SOMBRA_QUEIXO = '#C58B76'

# ---------- mangas ----------
MANGA = np.array([  # contorno visto de frente: x e z do lado de fora, x e z do lado de dentro; y do meio, meia fundura, quanto as pregas aparecem
    (.0540, .5790, .0500, .5180, .0000, .0300, 0), (.0990, .5870, .0830, .5230, .0010, .0355, 0), (.1060, .5830, .0860, .5215, .0015, .0350, 0), (.1140, .5815, .0885, .5160, .0020, .0375, 0),
    (.1240, .5735, .0895, .5085, .0025, .0388, 0), (.1390, .5540, .0908, .4960, .0030, .0400, 0), (.1560, .5300, .0928, .4790, .0030, .0418, 0), (.1720, .5125, .0955, .4640, .0025, .0445, .10),
    (.1875, .4995, .0995, .4530, .0020, .0485, .30), (.1985, .4895, .1035, .4425, .0010, .0515, .55), (.2032, .4805, .1080, .4315, .0000, .0520, .80), (.2048, .4735, .1145, .4225, -.0015, .0500, 1.),
    (.2050, .4675, .1230, .4165, -.0030, .0460, 1.)])
FECHO_MANGA = (-.0022, .0385, .20), (.0060, .0325, 0)       # os dois últimos anéis entram retos no couro: distância da boca do manguito, raio, pregas
CAVA = 2                                      # anel da costura que separa a manga do ombro
PREGAS, FUNDO_PREGA = 6, .0050

# ---------- corpete ----------
CORPETE = np.array([  # z, meia largura, y da frente, y de trás da parede de fora
    (.370, .1080, -.1010, .0800), (.385, .1050, -.0945, .0755), (.405, .0995, -.0850, .0700), (.418, .0940, -.0810, .0660), (.430, .0880, -.0780, .0635), (.445, .0845, -.0755, .0620), (.470, .0875, -.0765, .0640),
    (.490, .0950, -.0800, .0675), (.510, .0980, -.0805, .0675), (.530, .0960, -.0750, .0655), (.552, .0920, -.0655, .0640)])
CORPETE_PEITO = .0985, -.0805, .0690          # o contorno na altura do busto, que dá o x de cada coluna
RECORTE_X, BICO_X = .056, .026                # costura de cada lado; ponta de cada painel da frente
# Alturas das bordas por x (na frente; o último valor é o do lado). Em cima e no recorte, as costas repetem o do lado: borda reta.
BORDA_CIMA = curva([0, .022, .056, .078, .0985], [M.CORPETE['topo_bico'], .5365, M.CORPETE['topo_seio'], .5410, .5165])
RECORTE_BUSTO = curva([0, .020, .055, .0985], [.4790, .4755, .4665, .4670])
BORDA_BAIXO = curva([0, BICO_X, .060, .0985], [.4010, M.CORPETE['base_bico'], .3930, M.CORPETE['base_lado']])
BORDA_BAIXO_TRAS = curva([0, .0985], [.4000, M.CORPETE['base_lado']])
BUSTO = dict(x=.043, z=.510, largo=.027, alto=.021, salta=.0085)
VIES = dict(alto=.0100, salta=.0038)          # das bordas
VIES_BUSTO = dict(alto=.0095, salta=.0030)
VIES_CENTRO = dict(x=(.0024, .0082, .0104), salta=.0026, fresta=.0020)      # um de cada lado do meio: onde sobe, onde desce e onde acaba
COR_VIES = '#8E6448'

# ---------- alças, botões e manguitos ----------
ALCA = dict(x=(.0690, .0710, .0640), meia_larg=.0125, grossa=.0050, frente=.525, tras=.495)     # x na frente, no ombro e nas costas; z das pontas
FOLGA_TRANCA = .006                           # quanto a frente da alça D anda para o meio, para a trança ter folga
BOTAO = dict(raio=.0068, alto=.0040, da_ponta=.0130)
MANGUITO_VIES = .0034


# ---------- malha ----------
def elipse(W, F, B, a, exp=2.2):
    """(x, y) do contorno em cada ângulo. W, F e B podem ter um valor por ângulo."""
    e = 2 / exp
    cx, cy = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e
    return W * cx, (F + B) / 2 + (B - F) / 2 * cy


def anel_inclinado(m, a):
    W, F, B, lado, frente, tras = m
    s = np.sin(a)
    return np.stack([*elipse(W, F, B, a), lado + (np.where(s < 0, frente, tras) - lado) * s * s], 1)


def grade(nome, A, marca, cortes=(), **k):
    """loft com a marca (dois números por ponto) no lugar do st. cortes: linhas onde a UV abre."""
    A, marca = np.asarray(A, float), np.asarray(marca, float)
    m, n = A.shape[:2]
    p = loft(nome, A, **k)
    p.st = np.vstack([marca.reshape(-1, 2), np.zeros((len(p.V) - m * n, 2))])[p.L]
    p.costura |= {tuple(sorted((i * n + j, i * n + (j + 1) % n))) for i in cortes for j in range(n)}
    return p


# ---------- vestido, gola e colo ----------
def vestido():
    n = 28
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    A = np.array([anel_inclinado(m, a) for m in VESTIDO])
    corpo = loft('vestido_corpo', A, tinta=tinta_pano, cor=M.COR['vestido'])
    borda = A[-1]
    ao_longo = normaliza(np.roll(borda, -1, 0) - np.roll(borda, 1, 0))
    sobe = normaliza(A[-1] - A[-2])
    fora = normaliza(np.cross(ao_longo, sobe))
    sobe = np.cross(fora, ao_longo)
    k = np.arange(-1, 4) * .4 * np.pi + .1 * np.pi          # aberta embaixo, onde ela entra no vestido
    G = [borda + sobe * GOLA['meia_alt'] * np.sin(q) + fora * (.0008 + GOLA['meia_esp'] * np.cos(q)) for q in k]
    faixa = grade('vestido_gola', G, np.zeros((5, n, 2)), tinta=tinta_faixa, cor=M.COR['faixa'])
    b = np.linspace(0, 2 * np.pi, 20, endpoint=False) + np.pi / 2
    colo = loft('vestido_colo', [anel_inclinado(m, b) for m in COLO], tinta=tinta_colo, cor=M.COR['pele'])
    return [corpo, faixa, colo]


# ---------- mangas ----------
def manga():
    n = 4 * PREGAS
    fora, dentro = (np.stack([MANGA[:, i], MANGA[:, 4], MANGA[:, i + 1]], 1) for i in (0, 2))
    meio, meia, fundura, prega = (fora + dentro) / 2, (fora - dentro) / 2, MANGA[:, 5:6], MANGA[:, 6:]
    # Quatro colunas por prega: crista, meio, vale, meio. O vale é mais estreito que a crista, e as pregas têm larguras diferentes.
    a = np.arange(n) * 2 * np.pi / n
    a = a + .11 * np.sin(2 * a + .8)
    onda = np.tile([1., .45, -1., .45], PREGAS)
    sai = lambda prega, raio: 1 + FUNDO_PREGA * prega * onda * (1 + .25 * np.sin(a + 1.)) / raio
    A = meio[:, None] + meia[:, None] * (np.cos(a) * sai(prega, fundura))[..., None] - (0, 1, 0) * (np.sin(a) * fundura * sai(prega, fundura))[..., None]
    ini, T, _, B, N = eixo_do_manguito()
    fecho = [ini + T * d + (N * np.sin(a)[:, None] - B * np.cos(a)[:, None]) * (r * sai(q, r))[:, None] for d, r, q in FECHO_MANGA]
    prega = np.vstack([prega, [(q,) for _, _, q in FECHO_MANGA]])
    marca = np.stack([np.tile(onda, (len(prega), 1)), np.tile(prega, (1, n))], 2)
    return grade('manga_E', np.vstack([A, fecho]), marca, corte=n // 2, tinta=tinta_manga, cor=M.COR['vestido'])


# ---------- corpete ----------
def angulo(x):
    """Ângulo da coluna que passa em x na altura do busto, na frente."""
    return -np.arccos((x / CORPETE_PEITO[0]) ** 1.1)


def bordas_corpete(a):
    """z da borda de baixo, do recorte sob o busto e da borda de cima, em cada coluna."""
    x, frente = np.abs(elipse(*CORPETE_PEITO, a)[0]), np.sin(a) < 0
    return (np.where(frente, BORDA_BAIXO(x), BORDA_BAIXO_TRAS(x)), np.where(frente, RECORTE_BUSTO(x), RECORTE_BUSTO(1.)), np.where(frente, BORDA_CIMA(x), BORDA_CIMA(1.)))


def corpete():
    c = VIES_CENTRO
    meia = np.r_[-np.pi / 2, angulo(np.array([*c['x'], BICO_X, .042, RECORTE_X, .076])), np.radians([-30, -11, 11, 37, 63, 90])]
    a = np.r_[meia, np.pi - meia[-2:0:-1]]
    f = curva(CORPETE[:, 0], CORPETE[:, 1:])
    zb, zs, zt = bordas_corpete(a)
    h, e = VIES['alto'], VIES['salta']
    do_centro = np.minimum(np.abs(a - a[0]), 2 * np.pi - np.abs(a - a[0]))
    k = np.r_[np.arange(len(meia)), np.arange(len(meia) - 2, 0, -1)]            # coluna contada a partir do meio da frente
    meio = np.select([k == 0, k <= 2], [-c['fresta'], c['salta']], 0.)
    peito = suave(.35, -.35, np.sin(a))          # o viés sob o busto some nas costas
    m, b = VIES_BUSTO['alto'] / 2, VIES_BUSTO['salta'] * peito
    q = lambda t: zb + (zs - zb) * t
    p = lambda t: zs + (zt - zs) * t
    linhas = [  # z, quanto sai da parede, quanto o viés do meio aparece, marca: 0 a 1 viés de baixo, 1 a 2 cintura, 2 a 3 viés do busto, 3 a 4 busto, 4 a 5 viés de cima
        (zb + .010, -.0140, 0, -.2), (zb - .0002, -.0028, 0, 0), (zb + h * .20, e * .85, 0, .20), (zb + h * .74, e, 0, .74), (zb + h, -.0002, .8, 1.),
        (zb + h + .0045, 0, 1, 1.12), (q(.60), 0, 1, 1.6), (zs - m - .0012, 0, 1, 2.), (zs - m * .72, b, 0, 2.2), (zs + m * .62, b, 0, 2.8), (zs + m, .0002, 0, 3.),
        (p(.32), .0006 * peito, 0, 3.3), (p(.50), 0, 0, 3.5), (p(.68), 0, 0, 3.75),
        (zt - h, -.0002, 0, 4.), (zt - h * .74, e, 0, 4.26), (zt - h * .20, e * .85, 0, 4.80), (zt + .0002, -.0028, 0, 5.), (zt - .008, -.0170, 0, 5.2)]
    A, marca = [], []
    for z, sai, no_meio, v in linhas:
        W, F, B = f(z).T
        d = sai + meio * no_meio
        x, y = elipse(W + d, F - d, B + d, a)
        seio = BUSTO['salta'] * sum(np.exp(-((x - s * BUSTO['x']) / BUSTO['largo']) ** 2 - ((z - BUSTO['z']) / BUSTO['alto']) ** 2) for s in (-1, 1)) * (np.sin(a) < 0) * (z > zs)
        A.append(np.stack([x + .35 * seio * np.sign(x) * suave(0, .05, np.abs(x)), y - seio, z], 1))
        marca.append(np.stack([do_centro, np.full(len(a), v)], 1))
    return grade('corpete', A, marca, corte=len(meia) - 1, cortes=(1, len(linhas) - 2), tinta=tinta_corpete, dens=1.2, cor=M.COR['couro'])


# ---------- alças e botões ----------
def caminho_da_alca(corpo, recuo):
    """Linha da alça por cima do corpo, medida com raios: centro e lado em cada ponto."""
    x0, zc = np.array(ALCA['x']) - (recuo, 0, 0), .500
    q = np.linspace(np.arctan2(ALCA['frente'] - zc, .080), np.pi - np.arctan2(ALCA['tras'] - zc, .070), 70)
    xs = curva([q[0], np.pi / 2, q[-1]], x0)(q)
    D = np.stack([0 * q, -np.cos(q), np.sin(q)], 1)
    desvio = np.linspace(-.8, .8, 5) * ALCA['meia_larg']
    R = np.zeros((len(q), len(desvio)))
    for i in range(len(q)):
        for j, dx in enumerate(desvio):
            R[i, j] = .3 - corpo.ray_cast(Vector((xs[i] + dx, 0, zc)) + Vector(D[i]) * .3, -Vector(D[i]))[3]
    def alisa(r, vezes):
        for _ in range(vezes):
            e = np.pad(r, [(1, 1)] + [(0, 0)] * (r.ndim - 1), mode='edge')
            r = (e[:-2] + 2 * r + e[2:]) / 4
        return r
    inclina = alisa((R * desvio).sum(1) / (desvio ** 2).sum(), 30)
    cobre = (R - inclina[:, None] * desvio).max(1)
    raio = cobre
    for _ in range(6):          # alisa sem deixar o corpo atravessar
        raio = np.maximum(alisa(raio, 12), cobre)
    raio = alisa(raio, 8)
    C = np.stack([xs, 0 * q, 0 * q + zc], 1) + D * raio[:, None]
    lado = normaliza(np.array([1., 0, 0]) + D * inclina[:, None])
    return C, lado


def alca(corpo, recuo=0.):
    C, L = caminho_da_alca(corpo, recuo)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    w, h = ALCA['meia_larg'], ALCA['grossa']
    ponta = np.array([0, .10, .40, 1.]) * w
    t = np.r_[ponta, np.linspace(ponta[-1], s[-1] - ponta[-1], 9)[1:-1], s[-1] - ponta[::-1]]
    pega = lambda Q, u: np.stack([np.interp(u, s, Q[:, i]) for i in range(3)], -1)
    c = pega(C, t)
    T = normaliza(pega(C, np.clip(t + .004, 0, s[-1])) - pega(C, np.clip(t - .004, 0, s[-1])))
    B = normaliza(pega(L, t) - T * (pega(L, t) * T).sum(1, keepdims=True))
    N = np.cross(T, B)
    N *= np.sign((N * (c - (.07, 0, .5))).sum(1))[:, None]
    da_ponta = np.minimum(t, s[-1] - t)
    meia = w * np.sqrt(np.clip(1 - (1 - np.minimum(da_ponta / w, 1)) ** 2, .05, 1))
    alto = h * (.55 + .45 * np.sqrt(meia / w))
    secao = np.array([(-1, -.6), (-1, .25), (-.80, .88), (0, 1.), (.80, .88), (1, .25), (1, -.6)])
    A = c[:, None] + B[:, None] * (secao[:, 0] * meia[:, None])[..., None] + N[:, None] * (secao[:, 1] * alto[:, None])[..., None]
    marca = np.stack([secao[:, 0] * meia[:, None] / w, np.tile(da_ponta[:, None] / w, (1, len(secao)))], 2)
    tira = grade('alca_E', A, marca, tampas=(True, True), tinta=tinta_alca, cor=M.COR['couro'])
    botoes = []
    for i, u in enumerate((BOTAO['da_ponta'], s[-1] - BOTAO['da_ponta'])):
        k = np.array([np.interp(u, t, x) for x in (c + N * alto[:, None]).T])
        n, b = (normaliza(np.array([np.interp(u, t, x) for x in Q.T])) for Q in (N, B))
        botoes.append(botao(f"botao_{('frente', 'tras')[i]}_E", k, n, b))
    return [tira] + botoes


def botao(nome, c, n, b):
    d = np.cross(n, b)
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    roda = b * np.cos(a)[:, None] + d * np.sin(a)[:, None]
    A = [c + roda * BOTAO['raio'] * r + n * h for r, h in ((1., -.0015), (.93, BOTAO['alto'] * .55), (.60, BOTAO['alto'] * .95))]
    return loft(nome, A, (False, True), tinta=tinta_botao, cor=M.COR['metal'])


# ---------- manguitos ----------
def eixo_do_manguito():
    """Centro da boca de cima, direção até o pulso, comprimento, e as direções para dentro e para a frente."""
    cot, pul = np.array(M.BRACO['cotovelo']), np.array(M.BRACO['pulso'])
    antes, depois = np.linalg.norm(cot - M.BRACO['ombro']), np.linalg.norm(pul - cot)
    comp = (1 - M.MANGUITO['comeca']) * (antes + depois)
    eixo = (pul - cot) / depois
    frente = normaliza(np.array((0, -1, 0)) + eixo * eixo[1])
    return pul - eixo * comp, eixo, comp, np.cross(eixo, frente), frente


def manguito():
    ini, T, comp, B, N = eixo_do_manguito()
    r0, r1 = M.MANGUITO['raio']
    esp, v = M.MANGUITO['esp'], MANGUITO_VIES
    perfil = np.array([  # distância da boca de cima, quanto sai da parede, 1 onde é o lado de dentro
        (.0080, -esp - .001, 1), (-.0008, 0, 0), (.0012, v, 0), (.0066, v, 0), (.0096, 0, 0),
        (comp - .0096, 0, 0), (comp - .0066, v, 0), (comp - .0012, v, 0), (comp + .0008, 0, 0), (comp, -esp, .6), (comp - .0220, -esp - .001, 1)])
    n = 16
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    roda = B * np.cos(a)[:, None] + N * np.sin(a)[:, None]
    A = [ini + T * d + roda * (r0 + (r1 - r0) * np.clip(d / comp, 0, 1) + s) for d, s, _ in perfil]
    marca = np.stack([np.tile(perfil[:, 2:3], (1, n)), np.tile(perfil[:, :1] / comp, (1, n))], 2)
    corte = int(np.argmin((roda @ (1., 0, .7))))
    return grade('manguito_E', A, marca, cortes=(1, len(perfil) - 2), corte=corte, tinta=tinta_manguito, cor=M.COR['couro']).para_fora()


# ---------- pintura ----------
def faixa_macia(d, meia, px=0.):
    """1 no meio de um sulco, 0 a partir de `meia` de distância. px alarga o que a textura não daria conta de mostrar: linha mais fina que isso sai picotada."""
    return suave(max(meia, 2.4 * px), 0, np.abs(d))


def pano(c):
    r = pintura_base(c, M.COR['vestido'], M.COR['vestido_claro'], M.COR['vestido_escuro'], luz=.7, sombra=.75)
    return mistura(r, hexa(M.COR['vestido_claro']), .4 * suave(.1, 1, .75 * np.abs(c.N[:, 1]) + .4 * c.N[:, 2]))


def tinta_pano(c):
    return dict(cor=pano(c) * M.PANO_CLAREIA, rug=M.RUG['pano'], metal=M.PANO_METAL)


def tinta_manga(c):
    onda, forca = c.s, c.t
    r = mistura(pano(c), hexa(M.COR['vestido_escuro']), .7 * suave(0, .7, forca) * suave(-.1, -1, onda))
    r = mistura(r, hexa(M.COR['vestido_claro']), .5 * suave(0, .6, forca) * suave(.4, 1, onda))
    (xf, zf, xd, zd), ao_lado = MANGA[CAVA, :4], np.abs(c.x)
    cava = faixa_macia(((ao_lado - xd) * (zf - zd) - (c.z - zd) * (xf - xd)) / np.hypot(xf - xd, zf - zd), .0030, c.px)
    return dict(cor=mistura(r, hexa(M.COR['vestido_escuro']), .85 * cava) * M.PANO_CLAREIA, rug=M.RUG['pano'], metal=M.PANO_METAL, alt=-.0013 * forca * suave(-.3, -1, onda) - .0012 * cava)


def tinta_faixa(c):
    return dict(cor=pintura_base(c, M.COR['faixa'], '#B4C8CC', '#64808A'), rug=M.RUG['pano'])


def tinta_colo(c):
    """A sombra do queixo cobre quase o pescoço todo; só um filete junto da gola fica claro."""
    r = pintura_base(c, M.COR['pele'], '#FBDCC8', M.COR['pele_sombra'], sombra=.55, mancha=.012)
    return dict(cor=mistura(r, hexa(SOMBRA_QUEIXO), .85 * suave(.583, .596, c.z)), rug=M.RUG['pele'])


def couro(c, sulco, claro, vies=0.):
    """Couro liso: base, realce onde o volume salta, fundo escuro nos sulcos e viés mais claro. Tudo de 0 a 1."""
    r = pintura_base(c, M.COR['couro'], M.COR['couro_claro'], M.COR['couro_escuro'], luz=.45, sombra=.75, mancha=.03, freq=22)
    r = mistura(r, hexa(M.COR['couro_claro']) * 1.10, .75 * np.clip(claro, 0, 1))
    r = mistura(r, hexa(COR_VIES) * (.72 + .28 * c.ao)[:, None], .9 * np.clip(vies, 0, 1))
    r = mistura(r, hexa(M.COR['couro_escuro']) * .80, .85 * np.clip(sulco, 0, 1))
    return dict(cor=r, rug=M.RUG['couro'] - .08 * np.clip(claro, 0, 1) + .12 * np.clip(sulco, 0, 1), alt=-.0011 * np.clip(sulco, 0, 1))


def tinta_corpete(c):
    lado, v = c.s, c.t
    frente = suave(.010, -.015, c.y)
    centro, lateral = lado * .095, np.abs(lado - angulo(RECORTE_X) - np.pi / 2) * .095
    cintura = suave(.98, 1.04, v) * suave(2.06, 1.98, v)
    no_meio = VIES_CENTRO['x'][2] * .95
    costuras = [cintura * faixa_macia(centro, .0016, c.px), .75 * cintura * faixa_macia(centro - no_meio, .0014, c.px),         # os dois lados do viés do meio
                .60 * faixa_macia(lateral, .0014, c.px) * frente * (cintura + suave(3., 3.06, v) * suave(4., 3.95, v))]         # recortes de cada lado
    beiras = [suave(k + d, k, v) * suave(k - .06, k, v) for k, d in ((1., .10), (3., .12))] + [suave(k - d, k, v) * suave(k + .06, k, v) for k, d in ((2., .10), (4., .12))]
    beiras = [b * (frente if k in (1, 2) else 1) for k, b in enumerate(beiras)]
    vies = np.maximum.reduce([suave(1., .92, v), suave(4., 4.08, v), suave(2., 2.1, v) * suave(3., 2.9, v) * frente, cintura * suave(no_meio, no_meio - .0012, centro) * frente])
    seio = np.exp(-((np.abs(c.x) - .040) / .020) ** 2 - ((c.z - .522) / .014) ** 2) * frente
    painel = np.exp(-((np.abs(c.x) - .034) / .015) ** 2 - ((c.z - .438) / .018) ** 2) * frente
    return couro(c, np.maximum.reduce(costuras + [.7 * b for b in beiras]), .75 * seio + .45 * painel, vies)


def tinta_alca(c):
    ao_lado, da_ponta = c.s, c.t
    da_beira = (1 - np.hypot(ao_lado, np.clip(1 - da_ponta, 0, 1))) * ALCA['meia_larg']
    return couro(c, .8 * faixa_macia(da_beira - .0038, .0018, c.px), .5 * suave(.0026, .0010, da_beira) + .3 * faixa_macia(ao_lado, .5))


def tinta_manguito(c):
    dentro, ao_longo = c.s, c.t
    da_boca = np.minimum(ao_longo, 1 - ao_longo) * .075
    r = couro(c, .8 * faixa_macia(da_boca - .0100, .0020, c.px), .35 * faixa_macia(ao_longo - .45, .38) * suave(-.2, .8, c.N[:, 2]), suave(.0094, .0082, da_boca))
    r['cor'] = mistura(r['cor'], hexa(M.COR['couro_escuro']) * .45, suave(.3, .9, dentro))
    return r


def tinta_botao(c):
    return dict(cor=pintura_base(c, M.COR['metal'], '#E2BE82', '#6E4D22'), rug=M.RUG['metal'], metal=1.)


def construir():
    base = vestido() + [manga(), corpete()]
    corpo = junta('corpo', [base[0], base[3], base[4]]).bvh()
    couros = manguito()
    tira, _, atras = alca(corpo, FOLGA_TRANCA)          # o botão da frente do lado D ficaria debaixo da trança
    return base[:3] + [base[4]] + [base[3], *alca(corpo), couros] + [p.espelho() for p in (base[3], tira, atras, couros)]
