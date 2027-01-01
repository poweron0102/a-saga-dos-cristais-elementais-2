"""Avental amarelo: peitilho com alças que somem sob a gola, faixa da cintura, saia com bolso e laço gordo atrás."""
from atelie import *
import medidas as M
from partes.placa import placa, tira
from partes import saia as S, tronco

ESP = .0036                    # meia espessura do pano
FOLGA = .0045                  # do avesso do avental ao vestido
BARRA = .1900, .2230           # altura da barra no meio e nas pontas
MEIA = curva([.190, .223, .300, .345, .385], [.1300, .1290, .1050, .0890, .0730])
LINHAS = (0, .07, .18, .32, .48, .64, .80, .92, 1.)
COLUNAS = 17
BOLSO = dict(topo=.3220, fundo=.2330, meia=.0635)
# Peitilho, de baixo para cima: z, meia largura. O que passa de TOPO é só alça.
PEITO = np.array([(.3780, .0720), (.3900, .0760), (.4060, .0800), (.4250, .0815), (.4450, .0820), (.4660, .0815), (.4800, .0805), (.4940, .0790), (.5060, .0765), (.5160, .0735), (.5220, .0700)])
TOPO, ALCA_U = 5, .72
_tr = curva(M.TRONCO[:, 4], M.TRONCO[:, :3])


def no_tronco(x, z, sai):
    """Ponto na frente do tronco, visto de frente, afastado sai."""
    # O tronco inclina o anel em cima: a altura do lado é maior que a da frente, então a conta é repetida.
    zf = z + 0.
    for _ in range(12):
        w, f, b = np.moveaxis(_tr(zf), -1, 0)
        q = np.clip(np.abs(x) / w, 0, .97)
        s2 = 1 - np.minimum(q, 1) ** 2.2
        lado = np.interp(zf, M.TRONCO[:, 4], M.TRONCO[:, 3])
        zf = zf - (lado + (zf - lado) * s2 ** (2 / 2.2 * 1.1) - z) * .8
        zf = np.clip(zf, .365, .533)
    y = (f + b) / 2 - (b - f) / 2 * s2 ** (1 / 2.2)
    return np.stack([x, y - sai * (.6 + .4 * s2), z + 0 * x], -1)


def peitilho():
    u = np.array([-1, -.86, -ALCA_U, -.48, -.24, 0, .24, .48, ALCA_U, .86, 1])
    z, w = PEITO.T
    X = w[:, None] * u
    Z = np.broadcast_to(z[:, None], X.shape) + 0.
    Z[TOPO] -= .0060 * (1 - np.clip(np.abs(u) / ALCA_U, 0, 1) ** 2)
    G = no_tronco(X, Z, FOLGA + ESP)
    v = tronco.corpo().bvh()
    for _ in range(3):
        G = empurra(G.reshape(-1, 3), v, FOLGA + ESP + .0006).reshape(G.shape)
    usa = np.ones((len(z) - 1, len(u) - 1), bool)
    usa[TOPO:, 2:-2] = False
    return placa('avental_peito', G, ESP, para=(0, -1, 0), usa=usa, tinta=tinta_peito, dens=.9, cor=M.COR['avental'])


def na_saia(x, z, sai):
    """Ponto da frente da saia, sem as dobras, visto de frente em (x, z), afastado sai na direção da normal."""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float))
    zp = z + 0.
    a = -np.pi / 2 + 0 * x
    for _ in range(8):
        w = S._r(zp)[..., 0]
        q = np.clip(np.abs(x) / w, 0, .98) ** 1.04
        a = np.where(x >= 0, -np.arccos(q), -np.pi + np.arccos(q))
        zp = zp - (S.superficie(a, zp, lisa=True)[..., 2] - z)
    P = S.superficie(a, zp, lisa=True)
    h = 1e-3
    n = normaliza(np.cross(S.superficie(a + h, zp, lisa=True) - S.superficie(a - h, zp, lisa=True), S.superficie(a, zp + h, lisa=True) - S.superficie(a, zp - h, lisa=True)))
    return P + n * np.asarray(sai)[..., None] if np.ndim(sai) else P + n * sai


def pregas(u, t):
    """Duas pregas curtas que saem da faixa."""
    return sum(f * suave(.36, .03, t) * np.exp(-((u - c - a * t) / .10) ** 2) for c, a, f in ((-.50, -.25, .0030), (.50, .25, .0030)))


def saia():
    u, t = np.meshgrid(np.linspace(-1, 1, COLUNAS), LINHAS)
    z = mistura(.3780, BARRA[0] + (BARRA[1] - BARRA[0]) * np.abs(u) ** 2., t)
    x = MEIA(z) * u
    return placa('avental_saia', na_saia(x, z, FOLGA + ESP + .0015 * t - pregas(u, t) * .5 + .0030 * suave(0, .3, t) - .0035 * suave(.12, .02, t)), ESP, para=(0, -1, 0), tinta=tinta_saia, dens=.9, cor=M.COR['avental'])


def bolso():
    B = BOLSO
    v, u = np.meshgrid([0, .10, .30, .55, .80, 1.], np.sin(np.linspace(-1, 1, 13) * np.pi / 2), indexing='ij')
    # Embaixo o bolso é redondo: a largura fecha e os cantos sobem.
    topo = B['topo'] - .003 * (1 - u ** 2)
    fundo = B['fundo'] + .046 * (1 - (1 - np.abs(u) ** 2.5) ** (1 / 2.5))
    z = topo + (fundo - topo) * v
    x = B['meia'] * u
    solto = FOLGA + 2 * ESP + .0060 + .0032 * suave(.35, 0, v) * (1 - u ** 4)
    return placa('avental_bolso', na_saia(x, z, solto), .0034, para=(0, -1, 0), tinta=tinta_bolso, dens=1., cor=M.COR['avental'])


def faixa():
    a = np.linspace(0, 2 * np.pi, 36, endpoint=False) + np.pi / 2
    W, F, B = M.CINTO
    s = np.sin(a)
    zc = M.CINTO_Z[0] + (np.where(s < 0, *M.CINTO_Z[1:]) - M.CINTO_Z[0]) * s * s
    A = [np.c_[M.anel(W + d, F - d - (.006 if h < 0 else 0) * 0, B + d, a, 2.2), zc + h] for h, d in ((-.0105, -.012), (-.0135, .0015), (-.0105, .0060), (0, .0074), (.0100, .0060), (.0125, .0012), (.0095, -.012))]
    p = loft('avental_faixa', A, tinta=tinta_faixa, dens=.9, cor=M.COR['avental'])
    return p if p.volume() > 0 else p.virar()


# ---------- laço ----------
NO = np.array((0, .0720, .3720))


# Orelha do laço, do nó à boca e de volta por dentro: x, z do meio, y do meio, meia altura, meia fundura, fundo das pregas.
ORELHA = np.array([
    (.0060, .3735, .0790, .0125, .0100, .2), (.0190, .3745, .0820, .0175, .0145, .9), (.0350, .3755, .0865, .0270, .0195, 1.), (.0550, .3755, .0905, .0385, .0245, .7), (.0770, .3745, .0925, .0470, .0275, .3),
    (.0980, .3730, .0915, .0495, .0275, .1), (.1130, .3720, .0895, .0465, .0250, 0), (.1205, .3715, .0885, .0415, .0215, 0), (.1195, .3715, .0885, .0365, .0172, 0), (.1060, .3720, .0895, .0370, .0165, 0), (.0760, .3740, .0925, .0300, .0125, 0), (.0480, .3755, .0900, .0130, .0050, 0)])
ORELHA_N, BOCA = 18, 8          # pontos em volta; anel em que começa o avesso
INCLINA = .28                   # quanto a orelha deita para trás embaixo, para seguir a roda da saia


def atras(x, z):
    """y das costas do vestido e da saia em (x, z)."""
    r = S._r(np.clip(z, .11, .385))
    q = np.clip(np.abs(x) / r[..., 0], 0, .97)
    saia = (r[..., 1] + r[..., 2]) / 2 + (r[..., 2] - r[..., 1]) / 2 * (1 - q ** 2.08) ** (1 / 2.08)
    return np.where(z > .385, .060, saia)


def orelha():
    """Orelha do laço: gota gorda e redonda, franzida no nó, com a boca aberta para fora."""
    a = np.linspace(0, 2 * np.pi, ORELHA_N, endpoint=False)
    c, s = np.cos(a), np.sin(a)
    prega = np.exp(-((a - np.pi / 2 + .42) / .26) ** 2) + np.exp(-((a - np.pi / 2 - .46) / .26) ** 2)
    x, zc, yc, hz, hy, pr = (q[:, None] for q in ORELHA.T)
    z = zc + hz * c
    y = hy * s * (1 - .24 * pr * prega) - INCLINA * (z - zc)
    x = x * 1.045 - .22 * (hy * s) * suave(.04, .11, x)          # a boca olha para fora e um pouco para trás
    # O anel inteiro recua até sair da saia; nenhum ponto é empurrado sozinho, senão a orelha amassa.
    falta = np.max((atras(x, z) + .0045 - (yc + y))[:BOCA], 1)
    falta = np.r_[falta, [0.] * (len(ORELHA) - BOCA)]
    recuo = np.maximum(falta[:BOCA], 0)
    for _ in range(4):
        e = np.pad(recuo, 1, mode='edge')
        recuo = np.maximum((e[:-2] + 2 * recuo + e[2:]) / 4, recuo)
    # Por dentro o recuo é o do lado de fora no mesmo x.
    meio = x.mean(1)
    recuo = np.r_[recuo, np.interp(meio[BOCA:], meio[:BOCA], recuo)]
    A = np.stack([x, yc + y + recuo[:, None], z], -1)
    return loft('laco_orelha', A, (True, True), corte=ORELHA_N * 3 // 4, tinta=tinta_laco, cor=M.COR['avental'])


def ponta(lado):
    z = np.array([.3620, .3450, .3200, .2900, .2620, .2500])
    x = np.array([.0040, .0105, .0215, .0345, .0465, .0510]) + (.002 if lado < 0 else 0)
    w = np.array([.0080, .0120, .0165, .0205, .0230, .0235])
    u = np.linspace(-1, 1, 4)
    X, Z = x[:, None] + w[:, None] * u, z[:, None] + .0075 * u * np.linspace(0, 1, 6)[:, None] + (.003 if lado < 0 else 0)
    Y = atras(X, Z) + .0068 + np.array([.0070, .0045, .0015, 0, 0, 0])[:, None] + .0012 * (1 - u ** 2)
    return placa('laco_ponta', np.stack([X, Y, Z], -1) * (lado, 1, 1), .0030, para=(0, 1, .4), tinta=tinta_laco, cor=M.COR['avental'])


def laco():
    e = orelha()
    dentro = np.repeat([min(min(f) // ORELHA_N, len(ORELHA) - 1) >= BOCA - 1 for f in e.F], [len(f) for f in e.F])
    e.costura |= {((BOCA - 1) * ORELHA_N + min(j, (j + 1) % ORELHA_N), (BOCA - 1) * ORELHA_N + max(j, (j + 1) % ORELHA_N)) for j in range(ORELHA_N)}
    e.st = np.c_[e.V[e.L][:, 0] + 10 * dentro, e.V[e.L][:, 2]]
    ps = [e, e.espelho(), ponta(1), ponta(-1)]
    k = np.radians([-80, -62, -35, 0, 35, 62, 80])
    a = np.linspace(0, 2 * np.pi, 14, endpoint=False)
    ps.append(loft('no', [NO + (0, .012, 0) + np.stack([.0205 * np.cos(a) * np.cos(q) ** .45, .0180 * np.sin(a) * np.cos(q) ** .45, np.full(14, .0225 * np.sin(q))], 1) for q in k], (True, True), tinta=tinta_laco))
    for p in ps[2:]:
        # Marca para a pintura: x no laço e altura, e o avesso das pontas.
        p.st = p.V[p.L][:, [0, 2]]
    return junta('avental_laco', ps, tinta=tinta_laco, dens=.9, cor=M.COR['avental'])


# ---------- pintura ----------
def pano(c, claro=0., escuro=0.):
    k = M.COR
    r = pintura_base(c, k['avental'], k['avental_claro'], k['avental_escuro'], luz=.35, sombra=.65)
    r = mistura(r, hexa(k['avental_claro']), np.clip(claro, 0, 1))
    return mistura(r, hexa(k['avental_escuro']), .9 * np.clip(escuro, 0, 1))


def bainha(d, larg=.0085):
    """Sulco da costura a `larg` da beira."""
    return np.exp(-((d - larg) / .0011) ** 2)


def tinta_saia(c):
    avesso = c.t > 5
    u, t = 2 * c.s - 1, c.t % 10
    d = np.minimum((1 - np.abs(u)) * MEIA(c.z), (1 - t) * .175)
    b = bainha(d) * ~avesso
    return dict(cor=pano(c, 0, .40 * b + .45 * pregas(u, t) / .003 + .35 * avesso), rug=M.RUG['pano'], alt=-.0010 * b)


def tinta_peito(c):
    avesso = c.t > 5
    b = bainha((1 - np.abs(2 * c.s - 1)) * .080, .0070) * ~avesso
    return dict(cor=pano(c, 0, .35 * b + .35 * avesso + .30 * suave(.408, .392, c.z)), rug=M.RUG['pano'], alt=-.0010 * b)


def tinta_bolso(c):
    avesso = c.t > 5
    u, t = 2 * c.s - 1, c.t % 10
    b = np.maximum(bainha((1 - np.abs(u)) * BOLSO['meia'], .0060), bainha((1 - t) * .088, .0060)) * suave(.14, .18, t)
    b = np.maximum(b, bainha(t * .088, .0120)) * ~avesso
    return dict(cor=pano(c, .15, .40 * b + .55 * avesso * (c.N[:, 1] > -.2)), rug=M.RUG['pano'], alt=-.0010 * b)


def tinta_faixa(c):
    q = c.s * 2 * np.pi
    v = np.exp(-((c.z - .380 + .003 * np.sin(q * 3)) / .0016) ** 2) * suave(.1, .8, np.sin(q * 2.5 + .7))
    return dict(cor=pano(c, .15, .35 * v), rug=M.RUG['pano'], alt=-.0010 * v)


def tinta_laco(c):
    x, z = np.abs(c.s), c.t
    na_boca = x > 5
    raio = np.arctan2(z - NO[2], x)
    v = sum(np.exp(-((raio - g) / .055) ** 2) for g in (.20, -.33)) * suave(.018, .026, x) * suave(.100, .060, x) * (z > .335)
    return dict(cor=pano(c, .10, .45 * v + .60 * na_boca), rug=M.RUG['pano'], alt=-.0012 * v)


def construir():
    return [peitilho(), saia(), bolso(), faixa(), laco()]
