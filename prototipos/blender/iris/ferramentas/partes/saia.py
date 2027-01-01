"""Saia do vestido, pernas e sapatos."""
from atelie import *
import medidas as M

# ---------- saia ----------
BARRA_Z = .112
CINTURA_Z = .415
ESPESSURA = .0062
FAIXA = (.137, .158)                        # beiras da faixa clara
ONDA = .012                                 # quanto a barra sobe e desce com as pregas
ARCO = .014                                 # quanto a barra sobe dos lados do corpo
FECHA = .0095                               # quanto o pano fecha embaixo da faixa
# Cada vale entre duas pregas: ângulo na barra (-90 é a frente, 0 o lado E), quanto ele anda até a cintura (graus), profundidade na barra,
# altura em que nasce (os que nascem baixo morrem antes da cintura) e quanto o fundo escorrega de lado, para uma prega cair sobre a outra.
VALES = np.array([
    (-152, 5, .0225, .408, .40), (-116, -4, .0150, .405, .22), (-94, 3, .0100, .290, 0), (-60, 5, .0165, .402, -.22), (-27, -5, .0235, .408, -.45),
    (4, 4, .0130, .330, 0), (36, -3, .0225, .406, .45), (60, 5, .0110, .315, .20), (87, -4, .0205, .404, -.25), (139, 3, .0235, .400, -.45), (164, -2, .0125, .330, -.20)])
# De cada prega (do vale i ao i + 1): onde fica a crista (0 a 1) e quanto ela passa da medida.
PREGAS = np.array([(.42, .001), (.55, .001), (.46, .0025), (.60, .000), (.44, .002), (.56, .0015), (.40, .000), (.57, .001), (.42, .004), (.55, .000), (.50, .0015)])
COLUNAS = 76                                # colunas na barra; nas FILAS_ALTO, a metade
FILAS = (.122, *FAIXA, .200)
FILAS_ALTO = (.250, .305, .355, .390, CINTURA_Z)
FILAS_FORRO = (FAIXA[1], .200, .250)        # nas mesmas alturas do direito, para os dois dobrarem juntos
COSTURA = 8                                 # vale de trás
# Franzidos curtos que saem do corpete: ponto da volta (prega + fração), altura em que somem e força.
FRANZIDOS = np.array([
    (.22, .325, .8), (.60, .300, 1.), (1.40, .335, .7), (1.78, .310, .9), (2.30, .330, .8), (2.68, .305, 1.), (3.38, .315, .9), (3.72, .340, .7), (4.45, .310, 1.), (5.30, .325, .8), (5.66, .345, .7),
    (6.42, .315, 1.), (7.28, .335, .7), (7.62, .305, 1.), (8.24, .335, .7), (8.50, .305, 1.), (8.80, .325, .8), (9.35, .310, 1.), (9.70, .340, .7), (10.35, .320, .9), (10.72, .335, .8)])

_raios = curva(M.SAIA[:, 0], M.SAIA[:, 1:])
_FUNDO = VALES[:, 2].max()


def prega(q, z):
    """No ponto q (número da prega + fração) e na altura z: domo da prega (0 no vale, 1 na crista), profundidade e número do vale mais próximo."""
    i = np.floor(q).astype(int) % len(VALES)
    u, j = q - np.floor(q), (i + 1) % len(VALES)
    crista = PREGAS[i, 0]
    v = np.where(u < crista, u / crista, 1 + (u - crista) / (1 - crista))        # 1 na crista
    vale = np.where(v < 1, i, j)
    vinco, macio = np.clip(1 - np.abs(v - 1) ** 2.3, 0, 1) ** .66, .5 + .5 * np.cos(np.pi * (v - 1))
    domo = mistura(macio, vinco, suave(.008, .020, VALES[vale, 2]))      # vale fundo é dobra marcada; vale raso é onda

    def fundo(k):
        desce = np.clip((VALES[k, 3] - z) / (VALES[k, 3] - BARRA_Z), 0, 1)
        return VALES[k, 2] * (.20 * suave(0, .12, desce) + .80 * desce ** .95)
    return domo, mistura(fundo(i), fundo(j), suave(.5, 1.5, v)), vale


def onda(q, z, a):
    """Quanto o pano sobe: nos vales, mais na beira que na faixa, e dos lados do corpo. Nas cristas desce."""
    fundo = prega(q, BARRA_Z)[1]
    perto = np.abs(2 * (q - np.floor(q)) - 1)                # 1 no vale, 0 no meio da prega
    das_pregas = ONDA * (fundo / _FUNDO * suave(.25, 1, perto) - .35) * np.clip((.30 - z) / (.30 - BARRA_Z), 0, 1.06) ** 3
    return das_pregas + ARCO * np.cos(a) ** 2 * suave(.34, BARRA_Z, z)


def superficie(q, z, dentro=0.):
    """Pontos da saia. z é a altura no pano, antes da ondulação da barra; dentro afasta para o avesso."""
    q, z = np.broadcast_arrays(np.asarray(q, float), np.asarray(z, float))
    n = len(VALES)
    sobe = suave(BARRA_Z, CINTURA_Z, z)
    angulo = np.r_[VALES[:, 0], VALES[0, 0] + 360]
    anda = np.r_[VALES[:, 1], VALES[0, 1]]
    k = np.arange(n + 1)
    a = np.radians(np.interp(q % n, k, angulo) + np.interp(q % n, k, anda) * sobe)
    r = _raios(z)
    meio, rx, ry = (r[..., 1] + r[..., 2]) / 2, r[..., 0], (r[..., 2] - r[..., 1]) / 2
    domo, fundo, vale = prega(q, z)
    domo = domo ** (1 + 2.2 * min(dentro / ESPESSURA, 1))        # o avesso não entra na dobra, senão atravessaria o direito
    solto = 1 - sobe
    fora = PREGAS[np.floor(q).astype(int) % n, 1] * domo * solto - fundo * (1 - domo) + .22 * fundo * solto
    fora = fora - .0035 * suave(.32, .40, z) - dentro        # entra por baixo do corpete
    fora = fora - FECHA * np.clip((FAIXA[1] - z) / (FAIXA[1] - BARRA_Z), 0, 1.1) ** 2.4
    normal = normaliza(np.stack([np.cos(a) * ry, np.sin(a) * rx], -1))
    lado = VALES[vale, 4] * fundo * (1 - domo) ** 1.5
    return np.stack([rx * np.cos(a) + normal[..., 0] * fora - normal[..., 1] * lado, meio + ry * np.sin(a) + normal[..., 1] * fora + normal[..., 0] * lado, z + onda(q, z, a)], -1)


def espalhar(total):
    """Colunas da volta, mais juntas onde a barra é mais curva. Cada prega fica com um número par e começa no vale."""
    fino = np.linspace(0, 1, 201)
    pesos = []
    for i in range(len(VALES)):
        d = np.diff(superficie(i + fino * .9999, BARRA_Z), axis=0)
        passo = np.linalg.norm(d, axis=1)
        dobra = np.linalg.norm(np.diff(d / passo[:, None], axis=0), axis=1)
        pesos.append(np.r_[0, np.cumsum(np.sqrt((dobra + .002) * passo[1:]))])
    por_coluna = sum(p[-1] for p in pesos) / total
    r = []
    for i, p in enumerate(pesos):
        n = 2 * max(2, round(p[-1] / por_coluna / 2))
        r.append(i + np.interp(np.arange(n) / n, p / p[-1], fino[1:]) * (np.arange(n) > 0))
    return np.concatenate(r)


def tinta_saia(c):
    cor = M.COR
    na_faixa = c.t > 1                                       # nas faces da faixa a altura vem somada de 1
    z = c.t - na_faixa
    domo, fundo, v = prega(c.s, z)
    forca = np.clip(fundo / .016, 0, 1) ** .6
    crista = suave(.55, 1, domo) * (.35 + .65 * forca)
    # O lado que passa por baixo da prega vizinha fica numa sombra mais larga.
    u = c.s - np.floor(c.s)
    coberto = np.where(u < PREGAS[np.floor(c.s).astype(int) % len(PREGAS), 0], -1, 1) * np.sign(VALES[v, 4])
    vale = forca * np.clip((1 - domo) ** 1.5 + .45 * np.clip(coberto, 0, 1) * np.abs(2 * u - 1) ** 3, 0, 1)
    franzido, meia = np.zeros(c.n), len(VALES) / 2
    for q, fim, f in FRANZIDOS:
        f = f * suave(fim, .392, z)
        franzido += f * np.exp(-((c.s - q + meia) % (2 * meia) - meia) ** 2 / (.012 + .055 * f) ** 2)
    r = pintura_base(c, cor['vestido'], cor['vestido_claro'], cor['vestido_escuro'], luz=.3, sombra=.5)
    r = mistura(r, hexa(cor['vestido_claro']), .75 * crista * suave(.40, .32, z))
    r = mistura(r, hexa(cor['vestido_escuro']), np.clip(.85 * vale + .60 * franzido + .45 * suave(.33, .40, z), 0, .9))
    beira = np.minimum(np.abs(z - FAIXA[0]), np.abs(z - FAIXA[1]))
    r = mistura(r, hexa(cor['vestido_escuro']), .55 * suave(.0035, 0, beira))
    f = mistura(c.cheia(M.COR['faixa']), hexa('#5F7A84'), np.clip(.70 * vale + .25 * (1 - c.ao) + .35 * suave(.0035, 0, beira), 0, 1))
    return dict(cor=np.where(na_faixa[:, None], f, r * M.PANO_CLAREIA), rug=M.RUG['pano'], metal=M.PANO_METAL * ~na_faixa, alt=.0016 * suave(0, .0030, beira) * na_faixa - .0030 * franzido)


def tinta_forro(c):
    e = hexa(M.COR['vestido_escuro'])
    return dict(cor=pintura_base(c, e * .85, e, e * .45, sombra=.8), rug=.8)


def casca(nome, aneis, corte, tampas, **k):
    """Como o loft, mas um anel pode ter o dobro de pontos do vizinho. st = (volta, número do anel)."""
    F, st, costura, ini = [], [], [], np.cumsum([0] + [len(a) for a in aneis])

    def face(*cantos):
        F.append([ini[i] + j % len(aneis[i]) for i, j in cantos])
        st.extend((j / len(aneis[i]), i) for i, j in cantos)
    for i in range(len(aneis) - 1):
        n, m = len(aneis[i]), len(aneis[i + 1])
        for j in range(min(n, m)):
            if n == m:
                face((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
            elif n > m:
                a, b = 2 * j, j
                face((i, a), (i, a + 1), (i + 1, b))
                face((i, a + 1), (i + 1, b + 1), (i + 1, b))
                face((i, a + 1), (i, a + 2), (i + 1, b + 1))
            else:
                a, b = j, 2 * j
                face((i, a), (i + 1, b + 1), (i + 1, b))
                face((i, a), (i, a + 1), (i + 1, b + 1))
                face((i, a + 1), (i + 1, b + 2), (i + 1, b + 1))
        costura.append((ini[i] + round(corte * n), ini[i + 1] + round(corte * m)))
    V = list(aneis)
    for i, tem in zip((0, len(aneis) - 1), tampas):
        if not tem:
            continue
        centro, n = sum(len(v) for v in V), len(aneis[i])
        V.append(aneis[i].mean(0)[None])
        for j in range(n):
            a, b = ini[i] + j, ini[i] + (j + 1) % n
            F.append([b, a, centro] if i == 0 else [a, b, centro])
            st += [(j / n, i)] * 3
            costura.append((a, b))
    return Peca(nome, np.vstack(V), F, np.array(st, float), costura, **k)


def fazer_saia():
    q = espalhar(COLUNAS)
    n, corte, e = len(q), np.flatnonzero(q == COSTURA)[0] / len(q), ESPESSURA
    # Do avesso da barra, por baixo dela, e pelo direito até a cintura. Cada anel: altura, quanto entra e a altura usada na pintura.
    bainha = [(BARRA_Z + .010, e, .100), (BARRA_Z - .0010, e * .55, .107), (BARRA_Z + .0022, e * .12, BARRA_Z + .0022)]
    filas = bainha + [(z, 0., z) for z in FILAS + FILAS_ALTO]
    aneis = [superficie(q if i < len(bainha) + len(FILAS) else q[::2], z, d) for i, (z, d, _) in enumerate(filas)]
    p = casca('saia', aneis, corte, (False, False), tinta=tinta_saia, dens=.9, cor=M.COR['vestido'])
    ini = np.cumsum([0] + [len(a) for a in aneis])
    # Para a pintura, st vira (ponto da volta, altura no pano).
    alturas = np.array([f[2] for f in filas])
    baixo = len(bainha) + FILAS.index(FAIXA[0])              # anel de baixo da faixa
    na_faixa = np.repeat([ini[baixo] <= min(f) < ini[baixo + 1] for f in p.F], [len(f) for f in p.F])
    p.st = np.stack([np.interp(p.st[:, 0] * n, np.arange(n + 1), np.r_[q, len(VALES)]), np.interp(p.st[:, 1], np.arange(len(filas)), alturas) + na_faixa], 1)
    # A UV corta nas beiras da faixa: assim a cor troca seca, em qualquer tamanho de textura.
    for i in (baixo, baixo + 1):
        p.costura |= {(ini[i] + min(j, (j + 1) % n), ini[i] + max(j, (j + 1) % n)) for j in range(n)}

    # O forro começa na mesma borda da bainha e segue com metade das colunas, um pouco mais afastado.
    aneis = [superficie(q, *bainha[0][:2])] + [superficie(q[::2], z, e + .003) for z in FILAS_FORRO]
    forro = casca('saia_forro', aneis, corte, (False, True), tinta=tinta_forro, dens=.5, cor=M.COR['vestido_escuro']).virar()
    forro.para_dentro = True          # é o avesso do pano: as faces olham para as pernas
    return [p, forro]


# ---------- pé, sapato e perna (lado E; o eixo do pé é x=0 até `no_lugar`) ----------
PE_ABRE = 5.                                # graus para fora
PERNA_A = np.radians(np.arange(-90, 270, 22.5))                                 # onde fica cada coluna; -90 é a frente
SAPATO_A = np.radians([-90, -73, -56, -39, -20, 2, 25, 48, 69, 90, 111, 132, 155, 178, 200, 219, 236, 253])      # mais juntas no bico
BOCA_Y, BOCA_LARG = (-.0655, .0305), .0298  # abertura do sapato, vista de cima
BOCA_ALTO = curva([-.0655, -.056, -.040, -.014, .014, .031], [.0385, .0395, .0420, .0467, .0517, .0535])
# Perna: altura, x do centro, meia largura, y da frente, y de trás.
PERNA = np.array([
    (.374, .050, .030, -.031, .031), (.358, .051, .047, -.049, .049), (.310, .053, .050, -.053, .052), (.250, .0555, .0465, -.049, .048),
    (.226, .056, .0435, -.0475, .0420), (.206, .0565, .0430, -.0480, .0395), (.184, .057, .0415, -.0450, .0415), (.142, .059, .0410, -.0430, .0460),
    (.102, .060, .0335, -.0405, .0385), (.074, .0605, .0285, -.0372, .0302)])
ESCONDIDOS = 7                              # anéis de cima, sob a saia, com metade das colunas


def oval(a, y, larg, forma):
    """Contorno fechado visto de cima. larg pode variar com o ângulo."""
    e = 2 / forma
    s, c = np.sin(a), np.cos(a)
    return np.stack([larg * np.sign(c) * np.abs(c) ** e, (y[0] + y[1]) / 2 + (y[1] - y[0]) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def boca(a):
    xy = oval(a, BOCA_Y, BOCA_LARG, 2.15)
    return np.concatenate([xy, BOCA_ALTO(xy[:, 1])[:, None]], 1)


def no_lugar(V):
    g = np.radians(PE_ABRE)
    x, y = V[..., 0], V[..., 1]
    return np.stack([M.SAPATO['x'] + x * np.cos(g) - y * np.sin(g), x * np.sin(g) + y * np.cos(g), V[..., 2]], -1)


def tinta_pele(c):
    cor = M.COR
    r = pintura_base(c, cor['pele'], '#F8D9C6', cor['pele_sombra'], luz=.3, sombra=.55)
    x = np.abs(c.x)
    joelho = np.exp(-((x - .0565) / .024) ** 2 - ((c.z - .206) / .020) ** 2) * suave(.1, -.6, c.N[:, 1])
    return dict(cor=mistura(r, hexa(cor['corado']), .45 * joelho), rug=M.RUG['pele'])


CORPO = 10                                  # na pintura, a sola vai do anel 0 ao 3 e o corpo do sapato começa no 10
VIES = CORPO + 5


def tinta_sapato(c):
    cor = hexa(M.COR['sapato'])
    claro = hexa('#6E6769')
    corpo = suave(CORPO - 1, CORPO, c.t)
    r = pintura_base(c, cor, claro, cor * .4, luz=.22 * corpo, sombra=.35)
    bico = np.exp(-((np.abs(c.x) - .064) / .017) ** 2 - ((c.y + .073) / .014) ** 2 - ((c.z - .031) / .010) ** 2) * corpo
    r = mistura(r, claro, .45 * bico)
    r = mistura(r, claro, .22 * suave(VIES, VIES + .4, c.t))
    sulco = np.exp(-((c.t - VIES + .15) / .28) ** 2) + suave(CORPO + .9, CORPO, c.t) * corpo
    r = mistura(r, cor * .45, .65 * np.clip(sulco, 0, 1))
    return dict(cor=r, rug=M.RUG['sapato'] - .10 * bico)


def fazer_sapato():
    s, a, corte = M.SAPATO, SAPATO_A, len(SAPATO_A) // 2
    larg = mistura(s['meia_larg'], .0335, suave(-.45, .75, np.sin(a)))
    fora = oval(a, s['y'], larg, 2.3)
    fora[:, 0] -= .0035 * suave(-.045, -.087, fora[:, 1])                       # bico puxado para o lado de dentro
    para_fora = normaliza(fora - (0, -.024))

    def anel(sai, z):
        return np.concatenate([fora + para_fora * sai, np.full((len(a), 1), z)], 1)
    alto, b = s['sola'], boca(a)
    sola = [anel(-.0050, 0.), anel(-.0018, .0016), anel(-.0010, alto - .0016), anel(-.0040, alto + .0004)]
    pe = anel(-.0034, alto - .0008)
    corpo = []
    for t in (0, .16, .40, .64, .88):
        g = t * np.pi / 2
        q = pe + (b - pe) * np.stack([1 - np.cos(g) ** 1.1] * 2 + [np.sin(g)], -1)
        q[:, :2] += para_fora * .0042 * np.sin(np.pi * t ** .6)          # mais cheio perto da sola
        corpo.append(q)
    dentro = normaliza(b[:, :2] - (0, np.mean(BOCA_Y)))
    vies = [(.0022, .0002), (.0020, .0032), (-.0012, .0044), (-.0046, -.0030)]  # quanto sai e quanto sobe
    corpo += [b + np.concatenate([dentro * x, np.full((len(a), 1), z)], 1) for x, z in vies]
    sola = casca('sola', [no_lugar(r) for r in sola], .5, (True, False))
    corpo = casca('corpo', [no_lugar(r) for r in corpo], .5, (False, False))
    corpo.st[:, 1] += CORPO
    return junta('sapato_E', [sola, corpo], tinta=tinta_sapato, cor=M.COR['sapato'])


def fazer_perna():
    a, aneis = PERNA_A, []
    for z, x, w, yf, yb in PERNA:
        xy = oval(a, (yf, yb), w, 2.05)
        aneis.append(np.stack([xy[:, 0] + x, xy[:, 1], np.full(len(a), z)], -1))
    b, tornozelo = boca(a), aneis[-1]
    # O peito do pé desce do tornozelo até a boca do sapato e some por dentro do viés.
    b[:, :2] *= .955
    pe = no_lugar(b - (0, 0, .001))
    aneis += [tornozelo + (pe - tornozelo) * (g, g, h) for g, h in ((.16, .42), (.52, .74))]
    aneis += [pe, no_lugar(np.concatenate([b[:, :2] * .93, b[:, 2:] - .014], 1))]
    aneis = [r[::2] if i < ESCONDIDOS else r for i, r in enumerate(aneis)]
    return casca('perna_E', aneis[::-1], .5, (True, True), tinta=tinta_pele, cor=M.COR['pele'])


def construir():
    r = fazer_saia()
    for p in (fazer_perna(), fazer_sapato()):
        r += [p, p.espelho()]
    return r
