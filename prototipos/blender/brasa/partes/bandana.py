"""Bandana: pano grosso do alto da testa à nuca, com nó e duas pontas.

O pano é uma grade: colunas da coroa à barra, em volta da cabeça, por linhas ao longo delas. A barra vira para dentro e sobe pelo avesso.
"""
from atelie import *
import medidas as M
from partes.placa import placa, tira
from partes import rosto as R

# Metade E, da frente (0) às costas (180): ângulo da coluna e os pontos por onde ela passa, da coroa à barra.
COLUNAS = [
    (0, (0, .020, .9985), (0, -.046, .989), (0, -.104, .961), (0, -.140, .938), (0, -.146, .915)),
    (20, (0, .020, .9985), (.018, -.041, .989), (.040, -.092, .963), (.052, -.128, .936), (.053, -.134, .910)),
    (42, (0, .020, .9985), (.040, -.030, .989), (.080, -.070, .960), (.096, -.096, .926), (.094, -.100, .889)),
    (64, (0, .020, .9985), (.056, -.012, .988), (.110, -.036, .950), (.132, -.052, .902), (.127, -.052, .856)),
    (84, (0, .020, .9985), (.066, .005, .987), (.129, -.004, .940), (.155, -.010, .872), (.147, -.008, .808)),
    (100, (0, .020, .9985), (.070, .022, .987), (.139, .022, .942), (.168, .024, .862), (.156, .028, .7680)),
    (112, (0, .020, .9985), (.070, .034, .987), (.142, .050, .943), (.182, .062, .862), (.172, .068, .782)),
    (126, (0, .020, .9985), (.066, .048, .986), (.140, .080, .944), (.186, .102, .868), (.199, .116, .828)),
    (143, (0, .020, .9985), (.050, .068, .986), (.110, .118, .945), (.152, .168, .866), (.172, .192, .803)),
    (161, (0, .020, .9985), (.030, .080, .985), (.068, .146, .944), (.097, .210, .862), (.106, .238, .764)),
    (172, (0, .020, .9985), (.013, .088, .985), (.029, .158, .943), (.040, .228, .858), (.040, .2510, .730)),
    (180, (0, .020, .9985), (0, .090, .985), (0, .160, .943), (0, .231, .858), (0, .2520, .724))]
ANGULOS = [0, 12, 26, 40, 54, 68, 80, 91, 100, 108, 117, 126, 136, 148, 160, 169, 175, 180]       # colunas da malha
LINHAS = [.10, .24, .38, .52, .65, .77, .87, .94, 1.]      # fração do comprimento, da coroa à barra
ESP = .0050                    # espessura do pano
FOLGA = .0095                  # quanto a frente fica acima da pele, com o cabelo no meio
VIRA = .130, .0030             # a dobra da frente: fração do comprimento que ela ocupa e quanto salta
# Pregas: ângulo na barra, ângulo em cima, onde nasce (fração), profundidade e largura em graus.
PREGAS = [(171, 146, .42, .0110, 5.5), (163, 128, .55, .0075, 6.5), (176, 166, .50, .0085, 3.5), (108, 122, .40, .0100, 6.0), (97, 104, .46, .0070, 5.0), (86, 78, .62, .0045, 5.0), (118, 135, .62, .0060, 5.)]
NO = (.0, .2580, .7130)        # centro do nó
PONTA_ANEIS = 17
PONTAS = [  # do nó à ponta, lado E: pontos, meia largura
    [(.010, .256, .710), (.038, .275, .692), (.070, .276, .660), (.094, .254, .630), (.115, .228, .600)],
    [(0, .008), (.22, .0175), (.50, .0260), (.75, .0195), (1, .0012)]]


def coluna(a, n=60):
    """Linha lisa da coroa à barra no ângulo a."""
    ang = [c[0] for c in COLUNAS]
    pts = curva(ang, np.array([c[1:] for c in COLUNAS]).reshape(len(COLUNAS), -1))(np.array([a]))[0].reshape(-1, 3)
    return trilha(pts, n)


def pregas(a, t):
    """Quanto o pano afunda (positivo) ou estufa ao lado da prega."""
    f = 0.
    for a1, a0, t0, prof, larg in PREGAS:
        meio = a0 + (a1 - a0) * suave(t0 - .2, 1., t)
        d = (np.abs(a) - meio) / larg
        f = f + prof * suave(t0, .97, t) * (np.exp(-d ** 2) - .45 * np.exp(-((np.abs(d) - 1.9) / .9) ** 2))
    return f


def pano():
    ang = np.array(ANGULOS, float)
    ang = np.r_[ang, -ang[-2:0:-1]]
    v = np.radians(np.arange(0, 360, 9.))
    pele = loft('cabeca', [np.stack([*R.pele(v, np.full(40, z)).T[:2], np.full(40, z)], 1) for z in (.72, .75, .78, .81, .84, .86, .88, .90, .915, .93, .945, .957, .966)], (True, True)).bvh()
    t = np.array(LINHAS)
    G = np.zeros((len(t), len(ang), 3))
    for j, a in enumerate(ang):
        c = coluna(abs(a))
        s = np.linspace(0, 1, len(c))
        G[:, j] = np.stack([np.interp(t, s, c[:, k]) for k in range(3)], 1) * (np.sign(a) if a else 1, 1, 1)
    na_frente = np.abs(ang) < 104
    for j in np.flatnonzero(na_frente):
        G[4:, j] = empurra(G[4:, j], pele, FOLGA)
    # Fora: direção que sai do pano.
    fecha = np.concatenate([G[:, -1:], G, G[:, :1]], 1)
    N = normaliza(np.cross(np.gradient(G, axis=0), np.gradient(fecha, axis=1)[:, 1:-1]))
    N *= np.sign((N * (G - (0, .04, .78))).sum(-1))[..., None]
    A, T = np.meshgrid(ang, t)
    frente = suave(98, 74, np.abs(A))
    dobra = VIRA[1] * frente * suave(1 - VIRA[0] * 1.5, 1 - VIRA[0] * .8, T)
    G = G + N * (dobra - pregas(A, T))[..., None]
    # A barra vira e sobe pelo avesso.
    desce = normaliza(G[-1] - G[-2])
    n = N[-1]
    barra = [G[-1] + desce * ESP * .42 - n * ESP * .45, G[-1] - n * ESP]
    sobe = [G[k] - N[k] * ESP * e for k, e in ((-3, 1.5), (-5, 2.))]
    P = np.concatenate([G, np.array(barra), np.array(sobe)])
    m, nc = P.shape[:2]
    V = np.vstack([P.reshape(-1, 3), [(0, .020, .9985)]])
    F, st = [], []
    marca = np.r_[t, 1.02, 2., 2.1, 2.3]
    q = lambda i, j: i * nc + j % nc
    for i in range(m - 1):
        for j in range(nc):
            F.append((q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j)))
            st += [(_volta(ang, j), marca[i]), (_volta(ang, j + 1), marca[i]), (_volta(ang, j + 1), marca[i + 1]), (_volta(ang, j), marca[i + 1])]
    for j in range(nc):
        F.append((q(0, j + 1), q(0, j), len(V) - 1))
        st += [(_volta(ang, j + 1), marca[0]), (_volta(ang, j), marca[0]), (_volta(ang, j + .5), 0)]
    tras = ANGULOS.index(180)
    cost = [(q(i, tras), q(i + 1, tras)) for i in range(4, m - 1)] + [(q(len(t), j), q(len(t), j + 1)) for j in range(nc)]
    p = Peca('bandana', V, F, np.array(st), cost, tinta=tinta_pano, dens=.95, cor=M.COR['bandana'])
    c = V[list(p.F[0])]
    if np.cross(c[1] - c[0], c[2] - c[0]) @ (c.mean(0) - (0, .04, .78)) < 0:
        p.virar()
    return p


def _volta(ang, j):
    """Ângulo da coluna j, contínuo de 0 a 360."""
    v = np.r_[np.where(ang < 0, ang + 360, ang), 360.]
    return float(np.interp(j, np.arange(len(v)), v))


def no():
    """O nó: uma bola achatada com uma volta de pano por cima."""
    k = np.radians(np.linspace(-78, 78, 7))
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    A = [np.stack([.0200 * np.cos(a) * np.cos(q) ** .7 * (1 + .10 * np.sin(q)), .0130 * np.sin(a) * np.cos(q) ** .7, np.full(12, .0195 * np.sin(q))], 1) for q in k]
    bola = loft('bola', np.array(A) + NO, (True, True))
    c = np.array(NO)
    volta = placa('volta', tira([c + (-.010, .004, .0195), c + (-.004, .0125, .012), c + (.003, .0150, -.002), c + (.006, .0110, -.0150), c + (.006, .002, -.021)], [(0, .007), (.5, .0100), (1, .007)], np.array([(0, .2, 1.), (0, 1, .4), (0, 1, 0), (0, 1, -.5), (0, 0, -1)]), 7, 4, .002), .0022, para=(0, 1, 0))
    return junta('bandana_no', [bola, volta], tinta=tinta_no, cor=M.COR['bandana'])


def ponta(lado):
    pts, larg = PONTAS
    pts = np.array(pts) * (lado, 1, 1)
    if lado < 0:
        pts = pts + np.linspace(0, 1, len(pts))[:, None] * (.004, .001, .006)          # as duas não são iguais
    G = tira(pts, larg, (0, 1, .35), PONTA_ANEIS, 5, 0.)
    # Dobra ao comprido, funda perto do nó.
    n = normaliza(np.cross(np.gradient(G, axis=0), np.gradient(G, axis=1)))
    n *= np.sign(n[..., 1:2].mean())
    t = np.linspace(0, 1, PONTA_ANEIS)[:, None]
    G = G + n * (np.array([.002, .006, -.004, .006, .002]) * suave(1.05, .2, t) * suave(0, .12, t))[..., None]
    p = placa('bandana_ponta_' + ('E' if lado > 0 else 'D'), G, np.interp(t[:, 0], [0, .85, 1], [.0034, .0030, .0014]), para=(0, 1, 0), tinta=tinta_ponta, cor=M.COR['bandana'])
    return p


# ---------- pintura ----------
def pano_base(c, luz=.40, sombra=.60):
    return pintura_base(c, M.COR['bandana'], M.COR['bandana_clara'], M.COR['bandana_escura'], luz=luz, sombra=sombra, mancha=.012)


def tinta_pano(c):
    a = np.where(c.s > 180, 360 - c.s, c.s)
    r = pano_base(c)
    f = pregas(a, c.t)
    escuro = hexa(M.COR['bandana_escura'])
    r = mistura(r, escuro, .75 * np.clip(f / .0075, 0, 1))
    r = mistura(r, hexa(M.COR['bandana_clara']), .5 * np.clip(-f / .004, 0, 1))
    frente = suave(98, 78, a)
    vinco = 1 - VIRA[0] * 1.25
    r = mistura(r, escuro, .60 * frente * np.exp(-((c.t - vinco) / .016) ** 2))
    r = mistura(r, escuro, .55 * suave(.955, 1.01, c.t) * (c.t < 1.5) + .75 * (c.t > 1.5))
    return dict(cor=r, rug=.72, alt=-.0012 * frente * np.exp(-((c.t - vinco) / .014) ** 2))


def tinta_no(c):
    return dict(cor=pano_base(c, .45, .85), rug=.72)


def tinta_ponta(c):
    t = c.t % 10
    r = pano_base(c)
    r = mistura(r, hexa(M.COR['bandana_escura']), .70 * np.exp(-((c.s - .5) / .10) ** 2) * suave(.75, .25, t) + .45 * suave(.16, .0, t) + .45 * (c.t > 5))
    return dict(cor=r, rug=.72)


def construir():
    return [pano(), no(), ponta(1), ponta(-1)]
