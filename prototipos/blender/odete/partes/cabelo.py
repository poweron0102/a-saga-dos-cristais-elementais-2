"""Cabelo da Dona Odete: uma massa só, com ondas gordas que nascem perto do coque e enrolam em volta do rosto; coque e faixa.

A massa é um volume (distância com sinal). `ondas` devolve a distância de cada onda: a união macia faz o sulco, e a pintura usa a mesma conta.
"""
from atelie import *
import medidas as M

# Ondas do lado E: x, y, z e raio, do alto da cabeça até a ponta. A primeira fica no meio da testa.
ONDAS = [
    [(0, .040, .846, .034), (0, -.035, .846, .041), (0, -.092, .843, .049), (0, -.131, .823, .052), (0, -.141, .800, .044), (0, -.1400, .786, .033)],
    [(.038, .050, .842, .034), (.060, -.010, .840, .041), (.081, -.062, .831, .048), (.090, -.093, .813, .049), (.090, -.107, .797, .043), (.087, -.1120, .787, .033)],
    [(.070, .070, .822, .034), (.102, .025, .814, .040), (.125, -.018, .798, .045), (.132, -.042, .779, .044), (.129, -.058, .762, .038), (.123, -.0670, .751, .029)],
    [(.092, .100, .780, .034), (.128, .065, .765, .040), (.148, .025, .742, .043), (.1505, .000, .723, .042), (.146, -.018, .710, .037), (.139, -.0280, .700, .028)]]
LARGA = (1.05, 1., 1., 1.)                     # quanto a onda é mais larga que alta, em x
EMENDA = .0060                                # maciez do sulco entre duas ondas
# Massa de trás: centro, raios (x, y, z para cima e para baixo) e onde ela acaba na frente (y por altura): atrás da orelha, e livre lá em cima, sob as ondas.
MASSA_C, MASSA_R = np.array((0, .032, .7440)), (.1530, .1490, .1540, .1700)
FRENTE = curva([.560, .600, .640, .670, .700, .740, .780], [.004, .024, .036, .032, .010, -.060, -.120])
# Sulcos da massa. Ângulo em volta do eixo do coque (0 para a nuca, positivo para o lado E) no começo e no fim; onde começa, onde some
# (graus a partir do eixo: a faixa fica em 28, a nuca em 135); fundura e largura. Os de trás são poucos, rasos e tortos, e somem antes da barra.
# Os três últimos de cada lado vão da faixa ao vão entre duas ondas.
SULCOS = [(-13, -27, 24, 104, .0058, .0125), (24, 34, 24, 86, .0050, .0135), (-49, -58, 24, 92, .0056, .0130), (58, 63, 24, 108, .0060, .0120), (6, 2, 74, 122, .0034, .0110), (40, 45, 84, 124, .0030, .0110),
          *[(s * a, s * b, 24, 84, f, .0125) for s in (-1, 1) for a, b, f in ((160, 165, .0040), (128, 133, .0046), (92, 97, .0046))]]
# Voltas do coque: cada linha é a beira de uma volta gorda, em direções a partir do centro dele (x, y, z), lida nas três vistas.
# Depois: fundura, e de que lado a volta passa por cima (1 ou -1).
VOLTAS = [
    ([(-.44, -.86, -.30), (-.55, -.78, .20), (-.55, -.38, .74), (-.42, .25, .88), (-.12, .86, .50)], .0054, 1),            # frente, D
    ([(.40, -.88, -.30), (.53, -.82, .20), (.58, -.35, .74), (.52, .32, .80), (.22, .90, .42)], .0050, -1),                 # frente, E
    ([(-.10, .95, .32), (-.55, .78, .32), (-.90, .36, .22), (-.96, -.12, -.12), (-.80, -.25, -.55)], .0064, 1),            # lado D
    ([(.62, .74, .20), (.90, .42, .14), (.97, -.05, -.18), (.84, -.12, -.52)], .0058, -1),                                 # lado E
    ([(.62, .30, -.72), (.82, .42, -.40), (.80, .60, -.05), (.55, .82, .16), (.16, .98, .16), (-.24, .97, -.03), (-.46, .84, -.30), (-.46, .66, -.60), (-.34, .45, -.83)], .0080, -1),     # a volta de baixo, atrás
    ([(.12, .99, -.12), (.32, .90, -.32), (.36, .70, -.62), (.32, .45, -.84)], .0034, 1)]                                   # a dobra dentro dela
E1, E2 = np.array((1., 0, 0)), np.array((0, .7071, -.7071))


def no_eixo(P):
    """Altura ao longo do eixo do coque, distância dele e ângulo em volta."""
    q = P - M.FAIXA_C
    a, b = q @ E1, q @ E2
    return q @ M.EIXO, np.hypot(a, b), np.arctan2(a, b)


def do_eixo(P):
    """Graus entre o eixo do coque e o ponto, vistos do centro da cabeça: 28 na faixa, 135 na nuca."""
    return np.degrees(np.arccos(np.clip(normaliza(P - MASSA_C) @ M.EIXO, -1, 1)))


def sulcos(P):
    """Quanto a massa afunda, em alturas do modelo."""
    _, r, psi = no_eixo(P)
    g, f = np.degrees(psi), do_eixo(P)
    entra = 0.
    for a, b, ini, fim, fundo, larg in SULCOS:
        t = np.clip((f - ini) / (fim - ini), 0, 1)
        meio = a + (b - a) * t
        d = np.abs((g - meio + 180) % 360 - 180) * np.pi / 180 * r
        vivo = suave(ini - 2, ini + 14, f) * suave(fim, fim - 34, f)
        entra = np.maximum(entra, fundo * vivo * np.exp(-(d / larg) ** 1.5))
    return entra


def massa(P):
    q = (P - MASSA_C)
    q = q / np.stack([np.full(len(P), MASSA_R[0]), np.full(len(P), MASSA_R[1]), mistura(MASSA_R[3], MASSA_R[2], suave(-.05, .05, q[..., 2]))], -1)
    k = (np.abs(q) ** 2.25).sum(-1) ** (1 / 2.25)
    d = (k - 1) * .155 + sulcos(P) - .001
    return smax(d, FRENTE(P[..., 2]) - P[..., 1], .016)


def onda(P, pts, larga):
    pts, d = np.asarray(pts, float), None
    e = np.array((1 / larga, 1, 1))
    for a, b in zip(pts[:-1], pts[1:]):
        c = capsula(P * e, a[:3] * e, b[:3] * e, a[3], b[3])
        d = c if d is None else smin(d, c, .016)
    return d


def ondas(P):
    """Distância de cada onda e da massa, uma por coluna."""
    E = P * (1, 1, 1)
    E[..., 0] = np.abs(E[..., 0])
    return np.stack([onda(E, p, l) for p, l in zip(ONDAS, LARGA)] + [massa(P)], -1)


def raiz(P):
    """1 perto da faixa, onde as ondas nascem e se fundem na massa; 0 onde já se soltaram."""
    return suave(88, 50, do_eixo(P))


def forma(P):
    D, k = ondas(P), raiz(P)
    d = D[..., 0]
    for i in range(1, D.shape[-1] - 1):
        d = smin(d, D[..., i], EMENDA + .042 * k)
    # A faixa aperta: o cabelo afunda rente a ela.
    h, r, _ = no_eixo(P)
    return smin(d, D[..., -1], EMENDA + .045 * k) + .0085 * suave(.108, .080, r) * (h > -.06)


def voltas(P):
    """Sulco (0 a 1, em fundura) e degrau das voltas do coque: de um lado da beira a volta fica por cima, do outro mergulha."""
    q = normaliza((P - M.COQUE_C) / np.array(M.COQUE_R))
    fundo, degrau = np.zeros(len(P)), np.zeros(len(P))
    for pts, f, lado in VOLTAS:
        C = normaliza(trilha(normaliza(pts), 140))
        L = normaliza(np.cross(C, np.gradient(C, axis=0)))
        i = np.argmax(q @ C.T, 1)
        v = q - C[i]
        d = np.linalg.norm(v, axis=1)
        s = (v * L[i]).sum(1) * lado
        t = i / 139
        vivo = suave(0, .16, t) * suave(1, .84, t) if f < .004 else .35 + .65 * suave(0, .14, t) * suave(1, .86, t)
        fundo = np.maximum(fundo, f * vivo * (.62 * np.exp(-(d / .085) ** 1.4) + .38 * np.exp(-(d / .26) ** 2)))
        degrau += .30 * f * vivo * np.tanh(s / .05) * np.exp(-(d / .34) ** 2)
    return fundo, degrau


def forma_coque(P):
    d = elipsoide(P, M.COQUE_C, np.array(M.COQUE_R) + .0012)
    perto = np.abs(d) < .03
    f, g = np.zeros(len(P)), np.zeros(len(P))
    f[perto], g[perto] = voltas(P[perto])
    return smin(d + f - g, capsula(P, M.FAIXA_C - M.EIXO * .015, M.FAIXA_C + M.EIXO * .020, .0600, .0660), .018)


def assenta(p, f, vezes=4):
    """Depois de reduzir, leva os pontos de volta à superfície."""
    h = 3e-4
    for _ in range(vezes):
        g = np.stack([f(p.V + e) - f(p.V - e) for e in np.eye(3) * h], -1) / (2 * h)
        p.V = p.V - normaliza(g) * np.clip(f(p.V), -.002, .002)[:, None]
    return p


def corta_cabelo(a, b, n1, n2):
    m = (a + b) / 2
    return abs(a[0]) < .0025 and abs(b[0]) < .0025 and m[2] < .80


def fazer_massa():
    p = volume('cabelo', forma, (-.21, -.21, .555), (.21, .20, .925), .0042, alisa=1, tinta=tinta_cabelo, dens=1., cor=M.COR['cabelo'])
    # O que ficaria dentro da cabeça sai antes de reduzir: a abertura fica toda escondida no crânio.
    m = curva(M.CRANIO[:, 0], M.CRANIO[:, 1:])(p.V[:, 2])
    k = np.hypot(p.V[:, 0] / m[:, 0], (p.V[:, 1] - (m[:, 1] + m[:, 2]) / 2) / ((m[:, 2] - m[:, 1]) / 2))
    some = (k < .86) & (p.V[:, 2] < .865) & (p.V[:, 2] > .60)
    p = reduzir(Peca('cabelo', p.V, [f for f in p.F if not some[list(f)].all()], tinta=p.tinta, dens=p.dens, cor=p.cor).sem_soltos(), 4300)
    p = assenta(p, forma)
    # Onde o sulco da faixa encontra o vão entre duas ondas, um alisamento leve tira o vinco.
    f = do_eixo(p.V)
    p.alisar(4, .45, suave(36, 46, f) * suave(84, 68, f) * (p.V[:, 1] < .10) * (p.V[:, 2] > .76))
    # A UV abre em duas metades: frente e trás do plano das orelhas.
    lado = [p.V[list(f)].mean(0)[1] < .03 for f in p.F]
    return por_grupo(p, lado)


def por_grupo(p, grupo):
    dono = {}
    for i, f in enumerate(p.F):
        for a, b in zip(f, f[1:] + f[:1]):
            dono.setdefault((min(a, b), max(a, b)), []).append(i)
    p.costura = {e for e, d in dono.items() if len(d) == 2 and grupo[d[0]] != grupo[d[1]]}
    return p


def fazer_coque():
    p = volume('coque', forma_coque, (-.115, .045, .78), (.115, .28, 1.015), .0040, tris=1500, alisa=1, tinta=tinta_coque, dens=.9, cor=M.COR['cabelo'])
    p = assenta(p, forma_coque)
    return por_grupo(p, [no_eixo(p.V[list(f)].mean(0)[None])[0][0] < .065 for f in p.F])


def fazer_faixa():
    """Fita gorda em volta do pescoço do coque."""
    a = np.linspace(0, 2 * np.pi, 32, endpoint=False)
    roda = np.cos(a)[:, None] * E1 + np.sin(a)[:, None] * E2
    perfil = [(-.0120, -.014), (-.0115, .0010), (-.0070, .0066), (.0030, .0084), (.0130, .0066), (.0175, .0005), (.0175, -.016)]
    A = [M.FAIXA_C + roda * (M.FAIXA_R + s) + M.EIXO * h for h, s in perfil]
    p = loft('fita', A, corte=8, tinta=tinta_fita, dens=.8, cor=M.COR['fita'])
    return p if p.volume() > 0 else p.virar()


def costeleta():
    return mecha('costeleta_E', [(.1360, -.018, .692), (.1400, -.028, .672), (.1385, -.031, .657), (.1350, -.026, .645)], [(0, .013), (.5, .0105), (1, .001)], [(0, .008), (.6, .0065), (1, .001)],
                 (1., -.25, 0), n=8, volta=8, forma=2., tinta=tinta_costeleta, dens=.8, cor=M.COR['cabelo'])


# ---------- pintura ----------
def base(c, luz=.55, sombra=.55):
    return pintura_base(c, M.COR['cabelo'], M.COR['cabelo_claro'], M.COR['cabelo_escuro'], luz=luz, sombra=sombra, mancha=.012)


def tinta_cabelo(c):
    D = np.sort(ondas(c.P), -1)
    com_massa = np.sort(ondas(c.P)[:, :4], -1)[:, 1] > D[:, 1] + 1e-9
    entre = np.exp(-((D[:, 1] - D[:, 0]) / .0055) ** 2) * np.where(com_massa, (1 - raiz(c.P)) ** 2, 1 - .75 * raiz(c.P))           # sulco entre duas ondas
    atras = ondas(c.P).argmin(-1) == 4
    vinco = np.maximum(entre, atras * np.clip(sulcos(c.P) / .0058, 0, 1) ** 1.8 * .8)
    k = base(c)
    k = mistura(k, hexa(M.COR['cabelo_escuro']), np.clip(.50 * vinco + .30 * suave(-.05, -.85, c.N[:, 2]), 0, .75))
    return dict(cor=k, rug=M.RUG['cabelo'], alt=-.0016 * vinco)


def tinta_coque(c):
    h = no_eixo(c.P)[0]
    v = np.clip(voltas(c.P)[0] / .0066, 0, 1) ** 2.2
    k = mistura(base(c), hexa(M.COR['cabelo_escuro']), np.clip(.45 * v + .45 * suave(.045, .010, h) + .25 * suave(-.05, -.85, c.N[:, 2]), 0, .75))
    return dict(cor=k, rug=M.RUG['cabelo'], alt=-.0014 * v)


def tinta_costeleta(c):
    return dict(cor=mistura(base(c), hexa(M.COR['cabelo_escuro']), .25), rug=M.RUG['cabelo'])


def tinta_fita(c):
    r = pintura_base(c, M.COR['fita'], M.COR['fita_clara'], M.COR['fita_escura'], luz=.5, sombra=.6)
    beira = suave(.62, .78, np.abs(2 * c.t - 1))
    return dict(cor=mistura(r, hexa(M.COR['fita_escura']), .35 * beira), rug=M.RUG['pano'])


def construir():
    s = costeleta()
    return [fazer_massa(), fazer_coque(), fazer_faixa(), s, s.espelho()]
