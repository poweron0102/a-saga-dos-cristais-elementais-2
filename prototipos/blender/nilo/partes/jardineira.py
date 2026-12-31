"""Jardineira por cima da camisa: o peito, o cinto com a fivela, as duas alças que cruzam em X nas costas e os botões."""
from atelie import *
import medidas as M
from partes import tronco as T
from partes.placa import placa

# ---------- peito ----------
PEITO = curva([0, .040, .058, .080, .098, .106, .114, .1300], [.4065, .4075, .4082, .4078, .4010, .3920, .3868, .3850])        # borda de cima na frente, por |x|
PEITO_TRAS = .3805
FOLGA = .0068                  # quanto o pano fica fora da camisa
# ---------- alças ----------
ALCA = dict(meia_larg=.0196, grossa=.0062, pe=.3530, tras=.3430, zc=.4500)
ALCA_FRENTE = curva([.3500, .3800, .4500, .5000, .5250], [.0762, .0768, .0812, .0842, .0850])       # x do meio da alça por altura
ALCA_TRAS = curva([.3400, .3640, .4360, .5120, .5250], [-.0900, -.0670, 0., .0800, .0850])
CRUZA = .0066                  # quanto a alça de cima levanta no cruzamento
BOTAO = dict(z=.3792, raio=.0124, alto=.0072)
# ---------- fivela ----------
FIVELA = dict(z=.3478, meio=(.0296, .0222), canto=.0085, larg=.0060, grossa=.0040, sai=.0050)


def _uz(z):
    return np.interp(z, M.CORPO[:, 0], np.arange(len(M.CORPO)))


def peito():
    meia = np.r_[-np.pi / 2, T.coluna(np.array([.0180, .0350, .0500, .0640, .0780, .0890, .0980, .1050]), 1.5), np.radians([-24, -12, 4, 22, 40, 58, 74, 90])]
    a = np.r_[meia, np.pi - meia[-2:0:-1]]
    n = len(a)
    x = np.abs(T.corpo(a, 1.5)[:, 0])
    zt = np.where(np.sin(a) < 0, PEITO(x), 0) + np.where(np.sin(a) >= 0, mistura(.3850, PEITO_TRAS, suave(0, .6, np.sin(a))), 0)
    ut = _uz(zt + .0020 * (np.sin(a) < 0))
    ub = _uz(.352)
    linhas = [(0., .0, -FOLGA * .5), (.10, .0, 0), (.45, .0, 0), (.72, 0, 0), (1., -.30, 0), (1., -.24, .0014), (1., -.05, .0014), (1., .02, .0002), (1., 0., -.0040), (1., -.25, -.0062)]
    A = [T.corpo(a, ub + (ut - ub) * t + du, FOLGA + sai) for t, du, sai in linhas]
    marca = [np.stack([a, np.full(n, float(i))], 1) for i in range(len(linhas))]
    return T.grade('jardineira', A, marca, corte=len(meia) - 1, cortes=(7,), tinta=tinta_peito, cor=M.COR['azul'])


def anel_do_cinto(a, sai, dz):
    c = M.CINTO
    s = np.sin(a)
    zl, zf, zt = c['z']
    z = zl + (np.where(s < 0, zf, zt) - zl) * s * s
    # O couro estufa um pouco na barriga: em cima e embaixo ele encosta no pano.
    return np.column_stack([M.anel(c['W'] - .0032 + sai, c['F'] + .0032 - sai, c['B'] - .0032 + sai, a), z + dz])


def cinto():
    n = 40
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    h = M.CINTO['meia_alt']
    perfil = [(-.0075, -h * .80), (-.0010, -h), (.0022, -h * .92), (.0032, -h * .62), (.0034, 0), (.0032, h * .62), (.0022, h * .92), (-.0010, h), (-.0075, h * .80)]
    A = [anel_do_cinto(a, s, dz) for s, dz in perfil]
    marca = [np.stack([a, np.full(n, dz / h)], 1) for _, dz in perfil]
    return T.grade('cinto', A, marca, tinta=tinta_cinto, cor=M.COR['cinto']).para_fora()


def aro(nome, C, N, larg, grossa, secao=8, **k):
    """Tubo fechado ao longo de uma volta C. N: para onde olha a frente. larg e grossa: meias medidas da seção."""
    m = len(C)
    T_ = normaliza(np.roll(C, -1, 0) - np.roll(C, 1, 0))
    B = normaliza(np.cross(N, T_))
    f = np.arange(secao) * 2 * np.pi / secao + np.pi / secao
    e = 2 / 2.8
    cx, cy = np.sign(np.cos(f)) * np.abs(np.cos(f)) ** e, np.sign(np.sin(f)) * np.abs(np.sin(f)) ** e
    V = C[:, None] + B[:, None] * (cx * larg)[None, :, None] + N[:, None] * (cy * grossa)[None, :, None]
    F = [(i * secao + j, i * secao + (j + 1) % secao, (i + 1) % m * secao + (j + 1) % secao, (i + 1) % m * secao + j) for i in range(m) for j in range(secao)]
    base = secao * 3 // 4
    cost = [(i * secao + base, (i + 1) % m * secao + base) for i in range(m)] + [(i * secao + j, i * secao + (j + 1) % secao) for i in (0, m // 2) for j in range(secao)]
    return Peca(nome, V.reshape(-1, 3), F, None, cost, **k).para_fora()


def fivela(b):
    """Moldura quadrada de canto redondo, pino e a ponta do cinto que passa por ela."""
    def no_couro(x, z, folga):
        h = b.ray_cast(Vector((x, -.3, z)), Vector((0, 1, 0)))
        return np.array(h[0]) + (0, -folga, 0)
    q = FIVELA
    (mx, mz), r = q['meio'], q['canto']
    pts = []
    for cx, cz, g0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for g in (0, 30, 60, 90):
            g = np.radians(g0 + g)
            pts.append((cx * (mx - r) + r * np.cos(g), q['z'] + cz * (mz - r) + r * np.sin(g)))
    pts = np.array(pts)
    # A moldura é rígida: fica num plano, encostada no ponto mais saliente do cinto.
    y = no_couro(0., q['z'], q['sai'])[1]
    C = np.column_stack([pts[:, 0], y + 1.6 * pts[:, 0] ** 2, pts[:, 1]])
    N = np.tile((0., -1., 0.), (len(C), 1))
    moldura = aro('fivela', C, N, q['larg'], q['grossa'], tinta=tinta_ouro, dens=1.2, cor=M.COR['ouro'])
    z = q['z'] - .0003
    pino = mecha('fivela_pino', [(.0030, y + .0065, z), (.0065, y + .0010, z), (.0180, y - .0022, z), (.0290, y - .0034, z), (.0335, y - .0030, z)], [(0, .0040), (.3, .0045), (.85, .0045), (1, .0030)], [(0, .0036), (.5, .0038), (1, .0028)], (0, -1, 0),
                 n=7, volta=8, forma=2.2, ponta=(False, False), tinta=tinta_ouro, dens=1.2, cor=M.COR['ouro'])
    xs = np.array([.0200, .0330, .0460, .0570, .0640, .0688, .0706])
    alto = np.array([.0172, .0174, .0174, .0170, .0146, .0098, .0045])
    G = np.array([[no_couro(x, q['z'] + .0003 + h * k, .0024) for k in (-1, -.5, 0, .5, 1)] for x, h in zip(xs, alto)])
    ponta = placa('cinto_ponta', G, .0022, para=(0, -1, 0), tinta=tinta_ponta, dens=1., cor=M.COR['cinto'])
    return [moldura, pino, ponta]


# ---------- alças ----------
def caminho_da_alca(frente, tras, sobe):
    """Linha da alça E por cima do corpo, medida com raios que saem do eixo do ombro: centro e lado em cada ponto."""
    zc, w = ALCA['zc'], ALCA['meia_larg']
    q = np.linspace(np.arctan2(ALCA['pe'] - zc, .1010), np.pi - np.arctan2(ALCA['tras'] - zc, .0880), 110)
    D = np.stack([0 * q, -np.cos(q), np.sin(q)], 1)
    na_frente = q < np.pi / 2
    desvio = np.linspace(-.85, .85, 5) * w
    R = np.full((len(q), 5), .09)
    for _ in range(5):
        z = zc + R[:, 2] * np.sin(q)
        xs = np.where(na_frente, ALCA_FRENTE(z), ALCA_TRAS(z))
        for i in range(len(q)):
            b = frente if na_frente[i] else tras
            for j, dx in enumerate(desvio):
                h = b.ray_cast(Vector((xs[i] + dx, 0, zc)) + Vector(D[i]) * .3, -Vector(D[i]))[3]
                R[i, j] = .3 - h if h is not None else R[i, 2]

    def alisa(r, vezes):
        for _ in range(vezes):
            e = np.r_[[2 * r[0] - r[1]], r, [2 * r[-1] - r[-2]]]          # as pontas seguem a inclinação que já tinham
            r = (e[:-2] + 2 * r + e[2:]) / 4
        return r
    inclina = alisa((R * desvio).sum(1) / (desvio ** 2).sum(), 40)
    cobre = (R - inclina[:, None] * desvio).max(1)
    raio = cobre
    for _ in range(6):          # alisa sem deixar o corpo atravessar
        raio = np.maximum(alisa(raio, 10), cobre)
    raio = alisa(raio, 8)
    z = zc + raio * np.sin(q)
    costas = suave(100, 125, np.degrees(q))
    raio = raio + sobe * suave(.066, .030, np.abs(xs)) * costas - .0080 * suave(.3790, .3660, z) * costas
    C = np.stack([alisa(xs, 6), 0 * q, 0 * q + zc], 1) + D * raio[:, None]
    lado = normaliza(np.array([1., 0, 0]) + D * inclina[:, None])
    return C, lado


def alca(frente, tras, sobe=0.):
    C, L = caminho_da_alca(frente, tras, sobe)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    w, h = ALCA['meia_larg'], ALCA['grossa']
    ponta = np.array([0, .07, .25, .58, 1.]) * w
    t = np.r_[ponta, np.linspace(ponta[-1], s[-1], 20)[1:]]
    pega = lambda Q, u: np.stack([np.interp(u, s, Q[:, i]) for i in range(3)], -1)
    c = pega(C, t)
    T_ = normaliza(pega(C, np.clip(t + .005, 0, s[-1])) - pega(C, np.clip(t - .005, 0, s[-1])))
    B = normaliza(pega(L, t) - T_ * (pega(L, t) * T_).sum(1, keepdims=True))
    N = np.cross(T_, B)
    N *= np.sign((N * (c - (0, 0, .43)) * (0, 1, 1)).sum(1))[:, None]
    meia = w * np.sqrt(np.clip(1 - (1 - np.minimum(t / w, 1)) ** 2, .05, 1))
    alto = h * (.60 + .40 * np.sqrt(meia / w))
    secao = np.array([(-1, -.6), (-1, .30), (-.84, .90), (0, 1.), (.84, .90), (1, .30), (1, -.6)])
    A = c[:, None] + B[:, None] * (secao[:, 0] * meia[:, None])[..., None] + N[:, None] * (secao[:, 1] * alto[:, None])[..., None]
    marca = np.stack([secao[:, 0] * meia[:, None] / w, np.tile(t[:, None] / w, (1, len(secao)))], 2)
    tira = T.grade('alca_E', A, marca, tampas=(True, True), tinta=tinta_alca, cor=M.COR['azul'])
    u = np.interp(BOTAO['z'], c[:8, 2], t[:8])
    k = np.array([np.interp(u, t, x) for x in (c + N * alto[:, None]).T])
    n, b = (normaliza(np.array([np.interp(u, t, x) for x in Q.T])) for Q in (N, B))
    return tira, botao(k, n, b)


def botao(c, n, b):
    d = np.cross(n, b)
    a = np.linspace(0, 2 * np.pi, 16, endpoint=False)
    roda = b * np.cos(a)[:, None] + d * np.sin(a)[:, None]
    A = [c + roda * BOTAO['raio'] * r + n * h * BOTAO['alto'] for r, h in ((1., -.35), (1., .25), (.88, .62), (.58, .92))]
    p = loft('botao_E', A, (False, True), tinta=tinta_ouro, dens=1.2, cor=M.COR['ouro'])
    return p if p.volume() > 0 else p.virar()


# ---------- pintura ----------
def azul(c, luz=.45, sombra=.72):
    return pintura_base(c, M.COR['azul'], M.COR['azul_claro'], M.COR['azul_escuro'], luz=luz, sombra=sombra, mancha=.025, freq=16)


def tinta_peito(c):
    r = azul(c)
    bainha = T.faixa_macia(c.t - 4.05, .30)
    r = mistura(r, hexa(M.COR['azul_claro']), .55 * suave(4.3, 4.9, c.t) * suave(7.4, 7., c.t))
    r = mistura(r, hexa(M.COR['azul_escuro']), .60 * bainha + .60 * suave(7.6, 8.6, c.t))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0008 * bainha)


def tinta_alca(c):
    r = azul(c, luz=.35)
    beira = 1 - np.maximum(np.abs(c.s), np.clip(1 - c.t, 0, 1))
    beira = np.where(c.t < 1, 1 - np.hypot(c.s, 1 - np.minimum(c.t, 1)), beira) * ALCA['meia_larg']
    costura = T.faixa_macia(beira - .0044, .0016, c.px)
    r = mistura(r, hexa(M.COR['azul_escuro']), .55 * costura)
    r = mistura(r, hexa(M.COR['azul_claro']), .35 * suave(.0036, .0016, beira))
    return dict(cor=r, rug=M.RUG['pano'], alt=-.0008 * costura)


def couro(c):
    return pintura_base(c, M.COR['cinto'], M.COR['cinto_claro'], M.COR['cinto_escuro'], luz=.45, sombra=.72, mancha=.04, freq=20)


def tinta_cinto(c):
    r = couro(c)
    beira = 1 - np.abs(c.t)
    costura = T.faixa_macia(beira - .22, .07)
    r = mistura(r, hexa(M.COR['cinto_claro']), .45 * suave(.18, .05, beira))
    r = mistura(r, hexa(M.COR['cinto_escuro']), .55 * costura)
    return dict(cor=r, rug=M.RUG['couro'], alt=-.0007 * costura)


def tinta_ponta(c):
    r = couro(c)
    frente = c.t < 5
    beira = np.minimum(1 - np.abs(2 * c.s - 1), 6 * (1 - c.t))
    r = mistura(r, hexa(M.COR['cinto_claro']), .40 * frente * suave(.24, .06, beira))
    r = mistura(r, hexa(M.COR['cinto_escuro']), .55 * frente * T.faixa_macia(beira - .30, .09) + .55 * ~frente)
    return dict(cor=r, rug=M.RUG['couro'])


def tinta_ouro(c):
    return dict(cor=pintura_base(c, M.COR['ouro'], M.COR['ouro_claro'], M.COR['ouro_escuro'], luz=.55, sombra=.75), rug=M.RUG['metal'], metal=1.)


def apoio():
    """Só para medir: continua o peito para baixo, por dentro do cinto, até onde a alça das costas acaba."""
    a = np.linspace(0, 2 * np.pi, 48, endpoint=False)
    return loft('apoio', [np.column_stack([M.anel(.1258, -.1085, .0930, a, 2.35), np.full(48, z)]) for z in (.30, .33, .36)])


def construir():
    camisa, mg = T.camisa(), T.manga()
    pt, ct = peito(), cinto()
    base = [camisa, mg, mg.espelho(), pt]
    frente, tras = junta('frente', base + [ct]).bvh(), junta('tras', base + [apoio()]).bvh()
    por_cima, bt = alca(frente, tras, CRUZA)
    por_baixo, _ = alca(frente, tras)
    return [pt, ct, *fivela(ct.bvh()), por_cima, por_baixo.espelho(), bt, bt.espelho()]
