"""Vestido branco: saia comprida de poucas pregas largas, com forro. Veio da saia da Íris, sem a faixa."""
from atelie import *
import medidas as M

BARRA_Z = .066
CINTURA_Z = .420
ESPESSURA = .0062
ONDA = .010                                 # quanto a barra sobe e desce com as pregas
ARCO = .030                                 # quanto a barra sobe dos lados do corpo
FECHA = .001                                # quanto o pano fecha junto da barra
# Cada vale entre duas pregas: ângulo na barra (-90 é a frente, 0 o lado E), quanto ele anda até a cintura (graus), profundidade na barra,
# altura em que nasce e quanto o fundo escorrega de lado, para uma prega cair sobre a outra.
VALES = np.array([
    (-146, 3, .0130, .412, .60), (-112, 2, .0150, .414, .70), (-68, -2, .0150, .414, -.70), (-34, -3, .0130, .412, -.60), (6, 3, .0130, .400, .30), (46, 0, .0150, .412, .60), (70, 2, .0130, .400, .50), (111, -2, .0150, .412, -.60), (146, 0, .0130, .400, -.50), (178, -3, .0120, .400, -.30)])
# De cada prega (do vale i ao i + 1): onde fica a crista (0 a 1) e quanto ela passa da medida.
PREGAS = np.array([(.55, .001), (.50, .003), (.45, .001), (.52, .001), (.46, .001), (.55, .001), (.50, .003), (.46, .001), (.52, .001), (.50, .001)])
COLUNAS = 72                                # colunas na barra; nas FILAS_ALTO, a metade
FILAS = (.082, .120, .165, .210)
FILAS_ALTO = (.260, .310, .355, .390, CINTURA_Z)
FILAS_FORRO = (.120, .210, .310)            # nas mesmas alturas do direito, para os dois dobrarem juntos
COSTURA = 7                                 # vale de trás
# Franzidos curtos que saem do peitoral: ponto da volta (prega + fração), altura em que somem e força.
FRANZIDOS = np.array([(.45, .30, .8), (1.22, .29, .8), (1.78, .31, .8), (2.5, .30, .9), (3.35, .31, .7), (3.7, .29, .8), (4.5, .31, .8), (5.5, .30, .8), (6.5, .31, .8), (7.5, .30, .8), (8.5, .31, .8), (9.5, .30, .8)])

_raios = curva(M.SAIA[:, 0], M.SAIA[:, 1:])
_FUNDO = VALES[:, 2].max()


def prega(q, z):
    """No ponto q (número da prega + fração) e na altura z: domo da prega (0 no vale, 1 na crista), profundidade e número do vale mais próximo."""
    i = np.floor(q).astype(int) % len(VALES)
    u, j = q - np.floor(q), (i + 1) % len(VALES)
    crista = PREGAS[i, 0]
    v = np.where(u < crista, u / crista, 1 + (u - crista) / (1 - crista))        # 1 na crista
    vale = np.where(v < 1, i, j)
    vinco, macio = np.clip(1 - np.abs(v - 1) ** 3.6, 0, 1) ** .80, .5 + .5 * np.cos(np.pi * (v - 1))
    domo = mistura(macio, vinco, suave(.008, .024, VALES[vale, 2]))      # vale fundo é dobra marcada; vale raso é onda

    def fundo(k):
        desce = np.clip((VALES[k, 3] - z) / (VALES[k, 3] - BARRA_Z), 0, 1)
        return VALES[k, 2] * (.20 * suave(0, .12, desce) + .80 * desce ** .95)
    return domo, mistura(fundo(i), fundo(j), suave(.5, 1.5, v)), vale


def onda(q, z, a):
    """Quanto o pano sobe: nos vales e dos lados do corpo. Nas cristas desce."""
    fundo = prega(q, BARRA_Z)[1]
    perto = np.abs(2 * (q - np.floor(q)) - 1)                # 1 no vale, 0 no meio da prega
    das_pregas = ONDA * (fundo / _FUNDO * suave(.25, 1, perto) - .35) * np.clip((.28 - z) / (.28 - BARRA_Z), 0, 1.06) ** 3
    return das_pregas + ARCO * np.cos(a) ** 2 * suave(.30, BARRA_Z, z)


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
    fora = fora - .0060 * suave(.352, .400, z) - dentro        # entra por baixo do corpete
    fora = fora - FECHA * np.clip((.120 - z) / (.120 - BARRA_Z), 0, 1.1) ** 2.4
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
    cor, z = M.COR, c.t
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
    r = pintura_base(c, cor['vestido'], cor['vestido_claro'], cor['vestido_escuro'], luz=.25, sombra=.55)
    r = mistura(r, hexa(cor['vestido_claro']), .60 * crista * suave(.40, .32, z))
    r = mistura(r, hexa(cor['vestido_escuro']), np.clip(.80 * vale + .45 * franzido + .40 * suave(.32, .38, z), 0, .85))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0020 * franzido)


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


def construir():
    q = espalhar(COLUNAS)
    n, corte, e = len(q), np.flatnonzero(q == COSTURA)[0] / len(q), ESPESSURA
    # Do avesso da barra, por baixo dela, e pelo direito até a cintura. Cada anel: altura, quanto entra e a altura usada na pintura.
    bainha = [(BARRA_Z + .010, e, BARRA_Z - .012), (BARRA_Z - .0010, e * .55, BARRA_Z - .005), (BARRA_Z + .0022, e * .12, BARRA_Z + .0022)]
    filas = bainha + [(z, 0., z) for z in FILAS + FILAS_ALTO]
    aneis = [superficie(q if i < len(bainha) + len(FILAS) else q[::2], z, d) for i, (z, d, _) in enumerate(filas)]
    p = casca('saia', aneis, corte, (False, False), tinta=tinta_saia, dens=.85, cor=M.COR['vestido'])
    alturas = np.array([f[2] for f in filas])
    p.st = np.stack([np.interp(p.st[:, 0] * n, np.arange(n + 1), np.r_[q, len(VALES)]), np.interp(p.st[:, 1], np.arange(len(filas)), alturas)], 1)
    # O forro começa na mesma borda da bainha e segue com metade das colunas, um pouco mais afastado.
    aneis = [superficie(q, *bainha[0][:2])] + [superficie(q[::2], z, e + .003) for z in FILAS_FORRO]
    forro = casca('saia_forro', aneis, corte, (False, True), tinta=tinta_forro, dens=.4, cor=M.COR['vestido_escuro']).virar()
    forro.para_dentro = True          # é o avesso do pano: as faces olham para as pernas
    return [p, forro]
