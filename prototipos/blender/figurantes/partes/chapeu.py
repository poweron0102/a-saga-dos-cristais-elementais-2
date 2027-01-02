"""O que vai na cabeça. A casca fica CHAPEU_ESP acima do crânio, por fora de todo cabelo que o combos.json deixa usar embaixo."""
from atelie import *
import medidas as M
from partes.cranio import *
from partes.rosto import tinta

ESP = M.CHAPEU_ESP


def aro(nome, borda, sobe, alto, fundo, cols=24, **k):
    """Rolo em volta da cabeça, com o meio `sobe` acima do crânio. alto e fundo: meias medidas."""
    a = np.linspace(0, 360, cols, endpoint=False)
    b = borda(a)
    C = no_cranio(a, b, sobe)
    d = direcao(a, b)
    T = normaliza(np.roll(C, -1, 0) - np.roll(C, 1, 0))
    U = normaliza(np.cross(d, T))
    U = U * np.sign(U[:, 2:])
    f = np.radians(np.arange(4) * 90 + 45)
    A = np.stack([C + d * (fundo * np.cos(q)) + U * (alto * np.sin(q)) for q in f], 0)
    A = np.concatenate([A, A[:1]])
    p = loft(nome, A, corte=cols // 2, **k)
    n = len(A) - 1
    # A última fileira é a primeira: o rolo fecha.
    p.F = [tuple(i - n * cols if i >= n * cols else i for i in q) for q in p.F]
    p.V = p.V[:n * cols]
    p.L = np.concatenate([np.asarray(q) for q in p.F])
    p.costura = {tuple(sorted(i - n * cols if i >= n * cols else i for i in e)) for e in p.costura} | {(j, (j + 1) % cols) if j < (j + 1) % cols else ((j + 1) % cols, j) for j in range(cols)}
    return p if p.volume() > 0 else p.virar()


def canelado(n, forca=.5):
    return lambda c: forca * (np.sin(np.arctan2(c.x, -(c.y - .004)) * n) * .5 + .5) ** 2


def gorro():
    """Gorro de lã com barra dobrada e pompom."""
    b = volta([(0, 29), (60, 20), (97, 13), (140, 10), (180, 9)])
    casco = calota('gorro', b, lambda a, t: ESP + .004 + .008 * suave(.3, 1, t), (0, .2, .42, .64, .85), entra=-.006, tinta=tinta('pano2', .6, canelado(18, .35)))
    barra = aro('barra', lambda a: b(a) + 4, ESP + .007, .0235, .0100, tinta=tinta('pano1', .6, canelado(24, .65)))
    return por('pano2', [casco]) + por('pano1', [barra, bola('pompom', (0, .012, 1.018), .032, 9, 5, .22)])


def boina():
    """Boina larga, caída para o lado E."""
    b = volta([(0, 32), (60, 21), (97, 13), (140, 9), (180, 8)])
    a = np.linspace(0, 360, 24, endpoint=False)
    B = no_cranio(a, b(a) + 3, ESP - .004)
    cx = B.mean(0)
    A = [no_cranio(a, b(a), -.0), no_cranio(a, b(a) - 1, ESP * .8), B]
    raio = (B - cx) * (1, 1, 0)
    for r, z, dx in ((1.30, .026, .010), (1.40, .070, .018), (1.18, .120, .020), (.76, .153, .016), (.32, .164, .014)):
        q = cx + raio * r + (dx, 0, z)
        q = q + (B - cx) * (0, 0, 1) * max(0, 1 - z / .09)
        q[:, 2] -= (q[:, 0] - cx[0]) * .26 * suave(0, .04, z)
        A.append(q)
    p = loft('boina', np.array(A), (False, True), corte=12, tinta=tinta('pano2', .6)).para_fora()
    cabo = mecha('cabo', [p.V[-1] - (0, 0, .006), p.V[-1] + (.002, 0, .012), p.V[-1] + (.010, 0, .020)], .0055, .0055, (0, 1, 0), n=4, volta=6, forma=2., ponta=(False, False), tinta=tinta('pano2', .4))
    return por('pano2', [p, cabo])


def casco_aberto(nome, aneis, fundo, cols=24, **k):
    """Capuz: anéis ovais da beira do rosto até atrás. Cada um: y em cima, dos lados e embaixo; meia largura; z do meio; raio para cima e para baixo."""
    f = np.linspace(0, 2 * np.pi, cols, endpoint=False) - np.pi / 2
    s, c = np.sin(f), np.cos(f)
    A = []
    for yt, yl, yb, rx, zc, rt, rb in aneis:
        y = yl + np.where(s > 0, yt - yl, yb - yl) * np.abs(s) ** 1.6
        A.append(np.stack([rx * np.sign(c) * np.abs(c) ** .92, y, zc + np.where(s > 0, rt, rb) * s], 1))
    A = np.array(A)
    # Fora das duas fileiras da beira, a casca nunca chega mais perto do crânio que o cabelo.
    q = A[2:] - M.CENTRO
    a, e = np.degrees(np.arctan2(q[..., 0], -q[..., 1])), np.degrees(np.arctan2(q[..., 2], np.hypot(q[..., 0], q[..., 1])))
    minimo = no_cranio(a, e, ESP + .007)
    perto = (np.linalg.norm(q, axis=-1) < np.linalg.norm(minimo - M.CENTRO, axis=-1)) & (A[2:, :, 2] > .68)
    A[2:][perto] = minimo[perto]
    p = loft(nome, A, (False, True), **k).para_fora()
    p.V[-1] = fundo
    return p


def tubo_na_beira(nome, P, r, **k):
    """Rolo fino ao longo de um anel fechado de pontos."""
    n = len(P)
    T = normaliza(np.roll(P, -1, 0) - np.roll(P, 1, 0))
    C = P.mean(0)
    N = normaliza((P - C) - T * ((P - C) * T).sum(1, keepdims=True))
    B = np.cross(T, N)
    A = [P + N * r * np.cos(q) + B * r * np.sin(q) for q in np.radians((45, 135, 225, 315, 45))]
    p = loft(nome, np.array(A), **k)
    p.F = [tuple(i - 4 * n if i >= 4 * n else i for i in q) for q in p.F]
    p.V = p.V[:4 * n]
    p.L = np.concatenate([np.asarray(q) for q in p.F])
    p.costura = {tuple(sorted(i - 4 * n if i >= 4 * n else i for i in e)) for e in p.costura} | {tuple(sorted((j, (j + 1) % n))) for j in range(n)}
    return p if p.volume() > 0 else p.virar()


def lenco():
    """Lenço amarrado embaixo do queixo."""
    p = casco_aberto('lenco', [(-.110, -.046, -.092, .146, .775, .124, .158), (-.120, -.050, -.104, .157, .775, .136, .170), (-.108, -.030, -.088, .172, .778, .166, .172), (-.070, .000, -.056, .182, .780, .190, .170), (.000, .050, .000, .184, .780, .204, .165), (.080, .110, .050, .162, .775, .186, .152), (.145, .152, .095, .108, .765, .135, .125)],
                     (0, .184, .760), tinta=tinta('pano2', .7, lambda c: .30 * (np.sin(np.arctan2(c.x, c.z - .78) * 9 + c.y * 30) * .5 + .5) ** 4))
    no = bola('no', (0, -.112, .604), (.019, .015, .015), 8, 4, tinta=tinta('pano2'))
    ponta = mecha('ponta_E', [(.006, -.113, .603), (.026, -.118, .590), (.038, -.116, .562)], [(0, .007), (.5, .017), (1, .004)], [(0, .006), (.5, .006), (1, .002)], (0, -1, .2), n=5, volta=6, tinta=tinta('pano2'))
    return por('pano2', [p, no, *pares([ponta])])


MANTO = np.array([  # gola do capuz e do xale sobre os ombros: z, meia largura, frente, costas
    (.512, .1700, -.1160, .1020), (.530, .1640, -.1120, .0980), (.552, .1460, -.1010, .0900), (.572, .1180, -.0880, .0760), (.592, .0900, -.0740, .0600), (.612, .0700, -.0620, .0480)])


def capuz():
    """Capuz do Conclave com a beira dourada e a gola sobre os ombros."""
    R0 = (-.100, -.072, -.088, .153, .780, .134, .166)
    aneis = [R0, (-.112, -.080, -.100, .166, .780, .150, .176), (-.100, -.058, -.086, .180, .782, .176, .178), (-.058, -.025, -.055, .191, .785, .200, .178), (.010, .030, .000, .200, .790, .214, .176), (.090, .095, .050, .190, .785, .206, .168), (.165, .150, .100, .146, .775, .165, .145), (.212, .190, .140, .076, .765, .095, .080)]
    p = casco_aberto('capuz', aneis, (0, .222, .760), tinta=tinta('pano1', .75))
    n = 24
    beira = tubo_na_beira('beira', p.V[n:2 * n], .0085, tinta=tinta('pano2', .4))
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    A = [M.casca(MANTO, a, z, .0070 + .0130 * np.abs(np.cos(a)) * suave(.612, .565, z)) for z in (.612, .592, .572, .552, .530, .514)]
    A.append(A[-1] * (.95, .95, 1) + (0, 0, .006))
    gola = loft('capuz_gola', np.array(A), tinta=tinta('pano1', .75))
    gola = gola if gola.volume() > 0 else gola.virar()
    gola.mat = lambda q, st: 'pano2' if q[2] < .5301 else 'pano1'
    r = por('pano1', [p]) + por('pano2', [beira])
    gola.dens = .6
    return r + [gola]


def elmo():
    """Elmo aberto de guarda: cocar liso, aba na testa, nuca e faces protegidas."""
    b = volta([(0, 21), (36, 17), (50, 8), (60, -28), (76, -40), (100, -44), (140, -46), (180, -47)])
    casco = calota('elmo', b, lambda a, t: ESP + .012 + .006 * suave(.35, 1, t) + .012 * suave(.30, 0, t) * suave(50, 80, np.abs((a + 180) % 360 - 180)), (0, .12, .28, .46, .66, .85), cols=24, entra=-.010, tinta=tinta('metal', .7))
    faixa = aro('faixa', volta([(0, 24), (60, 17), (97, 9), (180, 4)]), ESP + .014, .0125, .0065, tinta=tinta('metal', .3))
    crista = mecha_deitada('crista', [(0, 22, ESP + .017), (0, 50, ESP + .021), (0, 80, ESP + .024), (180, 60, ESP + .021), (180, 22, ESP + .017), (180, -14, ESP + .017)], [(0, .010), (.5, .010), (1, .008)], [(0, .008), (.5, .012), (1, .006)], n=11, lados=6, forma=3., tinta=tinta('metal', .4))
    nariz = mecha_deitada('nasal', [(0, 24, ESP + .010), (0, 12, ESP + .009), (0, 1, ESP + .007)], [(0, .011), (.6, .009), (1, .006)], .0045, n=4, lados=6, forma=3., ponta=(False, False), tinta=tinta('metal', .4))
    return por('metal', [casco, faixa, crista, nariz])


def oculos():
    """Óculos de artífice erguidos na testa."""
    tira = aro('tira', volta([(0, 31), (60, 24), (97, 14), (180, 2)]), ESP - .004, .0100, .0060, cols=18, tinta=tinta('couro', .5))
    r = [tira]
    c, d = no_cranio(19., 31., ESP + .004), direcao(19., 31.)
    u = normaliza(np.cross(d, (0, 0, 1.)))
    v = np.cross(u, d)
    f = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    roda = lambda raio, sai: c + d * sai + (u * np.cos(f)[:, None] + v * np.sin(f)[:, None]) * raio
    anel = loft('copo_E', np.array([roda(.034, -.014), roda(.036, .006), roda(.0375, .012), roda(.035, .0185), roda(.0265, .0185), roda(.0255, .012)]), corte=6, tinta=tinta('metal', .5)).para_fora()

    def vidro(t):
        w = ((t.P * (np.sign(t.x[:1]).item(), 1, 1)) - c) @ v / .026
        k = mistura(t.cheia('#23383A'), hexa('#6E9A93'), suave(-.9, .8, w))
        return dict(cor=mistura(k, hexa('#E6F4EE'), .8 * suave(.10, .0, np.abs(w - .35 + .0)) * 1.))
    lente = loft('lente_E', np.array([roda(.0262, .0135), roda(.014, .0155)]), (False, True), tinta=vidro).para_fora()
    ponte = mecha('ponte', [no_cranio(-6., 31., ESP + .012), no_cranio(6., 31., ESP + .012)], .006, .005, (0, -1, .4), n=3, volta=6, ponta=(False, False), tinta=tinta('metal'))
    return por('couro', r) + por('metal', [*pares([anel]), ponte]) + por('fixo', pares([lente]))


def construir():
    return {'chapeu__' + f.__name__: f() for f in (gorro, boina, lenco, capuz, elmo, oculos)}
