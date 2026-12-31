"""Peitoral de ouro com bico e espiral, gola alta, pescoço e o pano do colo."""
from atelie import *
import medidas as M
from partes.chapa import ouro, pano, sem_tampa_solta

BAIXO = curva([0, .012, .040, .070, .095], [.3500, .3560, .3760, .3950, .4030])          # borda de baixo, por x, na frente
ALTO = curva([0, .012, .030, .050, .080], [.5300, .5345, .5420, .5490, .5560])          # decote
SOB_BUSTO = curva([0, .012, .040, .070, .095], [.4560, .4510, .4400, .4480, .4600])
BUSTO = dict(x=.044, z=.4830, largo=.034, alto=.030, salta=.0100)


def colunas():
    x = np.array([0, .0045, .014, .026, .040, .054, .067, .078])
    a = np.r_[-np.arccos((x / .0885) ** 1.1), np.radians([-20, 0, 25, 55, 90])]
    return np.r_[a, np.pi - a[-2:0:-1]]


def superficie_peito(a, z, sai=0.):
    P = M.contorno(M.PEITO, a, z)
    x, y = P[..., 0], P[..., 1]
    zs = SOB_BUSTO(np.abs(x))
    frente = suave(.15, -.35, np.sin(a))
    d2 = lambda s: ((x - s * BUSTO['x']) / BUSTO['largo']) ** 2 + ((z - BUSTO['z']) / BUSTO['alto']) ** 2
    seio = BUSTO['salta'] * (np.exp(-d2(1)) + np.exp(-d2(-1))) * frente * suave(zs - .012, zs + .012, z)
    quina = .0045 * np.exp(-(np.abs(x) / .009)) * frente * suave(.452, .425, z)
    N = normaliza((P - (0, -.028, 0)) * (1, 1, 0))
    P = P + N * np.broadcast_to(sai, x.shape)[..., None]
    P[..., 1] -= seio + quina
    P[..., 0] += np.sign(x) * .25 * seio * suave(0, .05, np.abs(x))
    return P


def no_peito(x, z, sai=0.):
    """Ponto do peitoral visto de frente em (x, z)."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    W = curva(M.PEITO[:, 0], M.PEITO[:, 1])(z)
    a = -np.arccos(np.clip(x / W, -.999, .999) * np.abs(np.clip(x / W, -.999, .999)) ** .1)
    return superficie_peito(a, z, sai)


def peitoral():
    a = colunas()
    x = np.abs(M.contorno(M.PEITO, a, .47)[:, 0])
    frente = suave(.25, -.25, np.sin(a))
    zb = mistura(.4060, BAIXO(x), frente)
    zs = mistura(.4500, SOB_BUSTO(x), frente)
    zt = mistura(.5520, ALTO(x), frente)
    p, q = (lambda t: zb + .016 + (zs - zb - .016) * t), (lambda t: zs + (zt - .012 - zs) * t)
    # A aba de baixo sai do corpo: é ela que assenta em cima do vestido.
    linhas = [(zb + .018, -.010, -1), (zb + .0005, -.0010, -.3), (zb + .0008, .0072, .2), (zb + .0060, .0084, .5), (zb + .0120, .0064, .85), (zb + .0150, .0012, 1), (p(.25), 0, 1.25), (p(.55), 0, 1.55), (p(.82), 0, 1.82), (zs, 0, 2.),
              (q(.14), .0004, 2.15), (q(.30), .0004, 2.3), (q(.48), .0004, 2.5), (q(.66), 0, 2.65), (q(.84), 0, 2.85), (zt - .0120, 0, 3.), (zt - .0090, .0036, 3.15), (zt - .0030, .0040, 3.6), (zt, .0014, 3.9), (zt - .0010, -.0070, 4.4)]
    A = [superficie_peito(a, z, s) for z, s, _ in linhas]
    n = len(a)
    r = loft('peitoral', A, corte=int(np.argmax(np.sin(a))), tinta=tinta_peitoral, dens=1.1, cor=M.COR['ouro'])
    r.st = np.stack([np.zeros(len(linhas) * n), np.repeat([l[2] for l in linhas], n)], 1)[r.L]
    r.costura |= {tuple(sorted((n + j, n + (j + 1) % n))) for j in range(n)}
    return r


def espiral():
    """O arabesco: um cordão em relevo que nasce na lateral, passa por baixo do seio e se enrola."""
    pts = [(.0815, .4600), (.0700, .4455), (.0520, .4375), (.0320, .4395), (.0150, .4530), (.0085, .4730), (.0140, .4930), (.0290, .5065), (.0470, .5080), (.0610, .4970), (.0650, .4800), (.0570, .4655), (.0430, .4615), (.0315, .4700), (.0310, .4835), (.0400, .4905), (.0470, .4865)]
    n = 44
    q = trilha(pts, n)
    P, P2 = no_peito(q[:, 0], q[:, 1], .0008), no_peito(q[:, 0], q[:, 1], .0108)
    N = normaliza(P2 - P)
    p = mecha('peitoral_espiral', P, [(0, .0012), (.10, .0042), (.45, .0060), (.75, .0052), (.95, .0056), (1, .0040)], [(0, .0012), (.10, .0030), (.45, .0046), (.9, .0044), (1, .0030)], N, n=n, volta=8, forma=2.2, ponta=(True, False), tinta=tinta_espiral, cor=M.COR['ouro'])
    return sem_tampa_solta(p, 8)


def sulco_busto():
    """Traço curto sob o seio D, a contraparte da espiral no desenho."""
    pts = trilha([(-.0790, .4570), (-.0620, .4465), (-.0420, .4435), (-.0240, .4480), (-.0120, .4585)], 14)
    P, P2 = no_peito(pts[:, 0], pts[:, 1], .0002), no_peito(pts[:, 0], pts[:, 1], .0102)
    return mecha('peitoral_traco', P, [(0, .0060), (.3, .0042), (.7, .0040), (1, .0060)], [(0, .0060), (.3, .0030), (.7, .0028), (1, .0060)], normaliza(P2 - P), n=14, volta=8, forma=2.2, ponta=(True, True), tinta=tinta_espiral, cor=M.COR['ouro'])


def colo():
    """Pano entre o peitoral e a gola."""
    a = np.linspace(0, 2 * np.pi, 22, endpoint=False) + np.pi / 2
    A = []
    for z, w, yf, yb, sobe in ((.500, .080, -.106, .050, 0), (.530, .077, -.0965, .050, .002), (.548, .070, -.0870, .048, .006), (.560, .0585, -.0770, .045, .010), (.566, .046, -.0670, .038, .014)):
        s = np.sin(a)
        A.append(np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * s, z + sobe * (s + 1) / 2 - .010 * np.maximum(-s, 0) * (z > .54)], 1))
    p = loft('colo', A, tinta=lambda c: pano(c, 'gola', .35, 0, escuro=False), dens=.6, cor=M.COR['gola'])
    return p


def pescoco():
    A = []
    for z, w, yf, yb in ((.545, .042, -.058, .032), (.570, .0365, -.053, .030), (.590, .0345, -.051, .030), (.607, .0345, -.053, .032), (.635, .0370, -.050, .038)):
        a = np.linspace(0, 2 * np.pi, 18, endpoint=False) + np.pi / 2
        A.append(np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * np.sin(a), np.full(18, z)], 1))
    return loft('pescoco', A, tinta=tinta_pescoco, cor=M.COR['pele'])


def gola():
    """Gola alta, aberta em V na frente. Cada anel é a seção dela; os anéis dão a volta no pescoço."""
    n = 25
    t = np.linspace(-1, 1, n)
    t = np.sign(t) * np.abs(t) ** .85
    baixo, cima = np.pi / 2 + t * np.radians(177.5), np.pi / 2 + t * np.radians(138)

    def anel(a, w, yf, yb, zf, zb):
        s = np.sin(a)
        return np.stack([w * np.cos(a), (yf + yb) / 2 + (yb - yf) / 2 * s, zf + (zb - zf) * (s + 1) / 2], 1)
    B, C = anel(baixo, .0530, -.0790, .0420, .5510, .5680), anel(cima, .0500, -.0780, .0420, .5930, .6100)
    perfil = [(0, .0030), (.45, .0030), (.80, .0040), (.95, .0036), (1.0, .0010), (.99, -.0024), (.88, -.0040), (0, -.0040)]
    eixo = np.array((0, -.018, 0))
    A = []
    for i in range(n):
        N = normaliza(((B[i] + C[i]) / 2 - eixo) * (1, 1, 0))
        A.append([B[i] + (C[i] - B[i]) * k + N * s for k, s in perfil])
    p = loft('gola', A, (True, True), corte=7, tinta=tinta_gola, cor=M.COR['gola']).para_fora()
    alt = np.array([k for k, _ in perfil])
    d = np.linalg.norm(np.diff(C, axis=0), axis=1)
    s = np.r_[0, np.cumsum(d)]
    da_ponta = np.minimum(s, s[-1] - s) * 1000
    p.st = np.vstack([np.stack([np.repeat(da_ponta, 8), np.tile(alt, n) + np.tile([0, 0, 0, 0, 0, 2, 2, 2], n)], 1), [(0, 0), (0, 0)]])[p.L]
    return sem_tampa_solta(p, 8)


# ---------- pintura ----------
def tinta_peitoral(c):
    v = c.t
    frente = suave(.02, -.02, c.y)
    friso = suave(.05, .25, v) * suave(.98, .85, v) + suave(3.02, 3.2, v) * suave(3.95, 3.7, v)
    sulco = np.maximum.reduce([np.exp(-((v - 1.04) / .06) ** 2), np.exp(-((v - 2.98) / .05) ** 2), .35 * np.exp(-(c.x / .0016) ** 2) * suave(1.9, 1.7, v) * suave(1.0, 1.1, v) * frente])
    r = ouro(c, friso + .22 * np.exp(-((v - 2.5) / .25) ** 2) * frente, sulco)
    r['cor'] = mistura(r['cor'], hexa(M.COR['ouro_escuro']) * .5, .8 * np.maximum(suave(0, -.3, v), suave(4., 4.3, v)))
    return r


def tinta_espiral(c):
    return ouro(c, .55 * suave(.0, .8, -c.N[:, 1]), .9 * suave(.75, .45, c.ao))


def tinta_pescoco(c):
    r = pintura_base(c, M.COR['pele'], '#FBE6DD', M.COR['pele_sombra'], sombra=.55, mancha=.012)
    return dict(cor=mistura(r, hexa('#CF9284'), .70 * suave(.570, .592, c.z)), rug=M.RUG['pele'])


def tinta_gola(c):
    v = c.t % 2
    linha = (c.t < 1.5) * np.exp(-((np.minimum((1 - v) * 42, c.s) - 6.) / 1.1) ** 2)
    r = pano(c, 'gola', .15, .55 * linha + .45 * (c.t > 1.5), escuro=False)
    r['alt'] = -.0007 * linha
    return r


def construir():
    return [peitoral(), espiral(), sulco_busto(), colo(), pescoco(), gola()]
