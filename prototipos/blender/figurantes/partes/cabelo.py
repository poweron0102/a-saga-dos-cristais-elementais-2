"""Cabelos. Todos nascem da mesma calota; muda a linha da testa, a espessura e as mechas grandes. Um novo é mais uma função em construir()."""
from atelie import *
import medidas as M
from partes.cranio import *
from partes.rosto import tinta

NUCA = [(97, -11), (118, -30), (150, -46), (180, -48)]
TESTA = volta([(0, 27), (35, 23), (55, 13), (68, -12), (80, -15), *NUCA])


def fios(passo=9., forca=.80, eixo=0., coroa=0.):
    """Sulcos largos e rasos que descem do topo. coroa: escurece o alto, onde o sol bate de frente e a calota lisa ficaria clara."""
    def e(c):
        a = np.degrees(np.arctan2(c.x, -(c.y - .004)))
        q = np.sin(np.radians(a * 360 / passo / 10 + 25 * np.sin(np.radians(a * 3)) + 40 * (c.z - .8))) * .5 + .5
        return np.maximum(forca * q ** 5 * suave(.965, .90, c.z), coroa * suave(.900, .955, c.z))
    return tinta('cabelo', .6, e)


def raspado():
    return por('cabelo', [calota('calota', TESTA, .0115, (0, .2, .42, .62, .82), tinta=tinta('cabelo', .5))], .4)


def curto():
    """Repartido do lado, franja jogada para o lado E."""
    r = [calota('calota', volta([(0, 31), (35, 25), (55, 13), (68, -12), (80, -15), *NUCA]), lambda a, t: .015 + .006 * np.sin(np.pi * np.clip(t, 0, 1)), tinta=fios(coroa=.30))]
    for i, (pts, l, e) in enumerate([
            ([(-24, 58, .012), (4, 41, .024), (30, 24, .022), (46, 10, .010)], .030, .014), ([(-22, 52, .014), (-6, 36, .022), (8, 22, .020), (20, 12, .008)], .027, .012),
            ([(-20, 64, .014), (30, 56, .026), (58, 34, .022), (74, 14, .010)], .034, .014), ([(-26, 56, .010), (-36, 34, .020), (-50, 16, .016), (-60, 2, .006)], .026, .011),
            ([(-20, 72, .012), (70, 72, .024), (104, 48, .020), (118, 24, .012)], .038, .014), ([(-60, 72, .014), (-120, 62, .020), (-136, 34, .014), (-140, 8, .006)], .040, .012)]):
        r.append(mecha_deitada(f'mecha{i}', pts, [(0, l * .5), (.35, l), (.75, l * .7), (1, l * .1)], [(0, e * .6), (.4, e), (1, e * .3)], n=6, lados=5, tinta=tinta('cabelo', .7)))
    return por('cabelo', r)


def _calota_repartida(**k):
    borda = volta([(0, 36), (14, 30), (34, 16), (52, -2), (66, -18), (84, -22), (100, -18), (118, -32), (150, -46), (180, -48)])
    racha = lambda a, t: .017 + .005 * np.sin(np.pi * np.clip(t * .8 + .15, 0, 1)) - .009 * np.exp(-((((a + 180) % 360 - 180) / 9) ** 2)) * (t > 0)
    return calota('calota', borda, racha, cols=28, **k)


def coque():
    """Repartido no meio, preso num coque baixo na nuca."""
    r = [_calota_repartida(tinta=fios(11.))]
    c = np.array((0, .172, .706))
    r.append(bola('coque', c, (.060, .046, .052), 12, 6, tinta=tinta('cabelo', .7, lambda c_: .6 * (np.sin(np.arctan2(c_.z - c[2], c_.x) * 2 + np.hypot(c_.x, c_.z - c[2]) * 190) * .5 + .5) ** 4)))
    return por('cabelo', r)


def repartido():
    """O mesmo, sem o coque: serve embaixo de capuz, lenço e gorro."""
    return por('cabelo', [_calota_repartida(tinta=fios(11.))])


def _franja(baixa, dentes, fundo):
    return lambda a: baixa(a) + fundo * np.abs(np.sin(np.radians(((a + 180) % 360 - 180) * dentes))) * suave(64, 50, np.abs((a + 180) % 360 - 180))


def chanel():
    """Reto na altura do queixo, com franja cheia."""
    baixa = volta([(0, 8), (30, 8), (48, 5), (60, -6), (80, -14), *NUCA])
    r = [calota('calota', _franja(baixa, 4.5, 3.5), lambda a, t: .019 + .003 * np.sin(np.pi * np.clip(t, 0, 1)), cols=32, tinta=fios(9., .5))]
    ang = np.r_[54, 62, np.linspace(75, 285, 15), 298, 306]
    bico = lambda a: suave(66, 54, np.abs((a + 180) % 360 - 180))

    def fora(a):
        k, atras = float(bico(a)), float(suave(90, 180, abs((a + 180) % 360 - 180)))
        b = .012 * atras
        return [(.153 + b - .020 * k, .842), (.166 + b - .022 * k, .800), (.177 + b - .028 * k, .740), (.186 + b - .032 * k, .690), (.184 + b - .034 * k, .645), (.170 + b - .026 * k, .626 - .004 * k)]

    def dentro(a):
        k, atras = float(bico(a)), float(suave(90, 180, abs((a + 180) % 360 - 180)))
        return [(.128 + .012 * atras, .830), (.140 + .012 * atras, .760), (.142 + .012 * atras, .690), (.150 + .010 * atras - .010 * k, .632)]
    r.append(cortina('cortina', ang, fora, dentro, tinta=fios(9., .5)))
    return por('cabelo', r)


def rabo():
    """Puxado para trás, com rabo de cavalo e duas mechas soltas na frente."""
    puxa = volta([(0, 30), (30, 25), (52, 12), (66, -12), (84, -16), (100, -10), (118, -24), (150, -36), (180, -38)])
    r = [calota('calota', puxa, lambda a, t: .015 + .004 * np.sin(np.pi * np.clip(t, 0, 1)), tinta=fios(8.))]
    for i, pts in enumerate([[(-10, 32, .012), (-34, 20, .020), (-52, 4, .020), (-60, -14, .014)], [(8, 32, .012), (28, 22, .020), (46, 8, .019), (55, -6, .013)]]):
        r.append(mecha_deitada(f'mecha{i}', pts, [(0, .010), (.4, .019), (1, .002)], [(0, .006), (.4, .010), (1, .003)], tinta=tinta('cabelo', .7)))
    r.append(mecha('rabo', [(0, .152, .842), (0, .192, .836), (0, .214, .780), (0, .208, .700), (0, .190, .622), (0, .196, .575)], [(0, .020), (.2, .034), (.5, .044), (.8, .034), (1, .004)], [(0, .020), (.2, .030), (.5, .034), (.8, .024), (1, .004)], (0, 1, .2), n=10, volta=8, forma=2., tinta=tinta('cabelo', .7)))
    laco = mecha('laco', [(0, .160, .846), (0, .184, .842)], .027, .027, (0, 0, 1), n=3, volta=8, forma=2., ponta=(False, False), tinta=tinta('couro'))
    return por('cabelo', r) + por('couro', [laco], .4)


def calvo():
    """Careca em cima, tufos fofos dos lados e atrás."""
    ang = np.r_[70, 76, np.linspace(86, 274, 15), 284, 290]

    def raio(a, z):
        d = direcao(a, 0.)
        e = np.degrees(np.arctan2(z - .8, .14))
        return float(np.linalg.norm((no_cranio(a, e) - M.CENTRO)[:2])) if d is not None else 0

    def grossa(a):
        q = abs((a + 180) % 360 - 180)
        return (.020 + .005 * np.sin(np.radians(a * 7))) * float(suave(64, 100, q)) + .004

    def fora(a):
        g, q = grossa(a), abs((a + 180) % 360 - 180)
        zb = .742 - .060 * float(suave(104, 130, q)) + .024 * float(suave(78, 92, q) * suave(112, 100, q))
        zt = .838 + .004 * np.sin(np.radians(a * 5))
        m = float(suave(66, 98, q))                     # na frente o tufo acaba numa ponta, como costeleta
        zb, zt = .772 + (zb - .772) * m, .800 + (zt - .800) * m
        return [(raio(a, zt) + .002, zt), (raio(a, zt - .015) + g, zt - .016), (raio(a, .80) + g * 1.25, (zt + zb) / 2 + .01), (raio(a, zb + .02) + g * 1.1, zb + .018), (raio(a, zb) + g * .4, zb)]
    dentro = lambda a: [(raio(a, .81) - .006, .815), (raio(a, .75) - .006, .76)]
    return por('cabelo', [cortina('tufo', ang, fora, dentro, tinta=tinta('cabelo', .8))])


def cacheado():
    """Cachos curtos e cheios: uma massa só, com gomos meio enterrados."""
    rng = np.random.default_rng(4)
    bolas = []
    for e, n, r in ((84, 1, .046), (58, 7, .047), (30, 11, .046), (4, 9, .043), (-24, 7, .040)):
        for i in range(n):
            a = 360 * (i + .5 * (e in (30, -24))) / n + rng.uniform(-6, 6)
            q = abs((a + 180) % 360 - 180)
            if e == 30 and q < 20 or e <= 4 and q < 62 or e < 0 and q < 105:
                continue
            bolas.append((no_cranio(a, e, .012), r * rng.uniform(.92, 1.08)))
    bolas += [(no_cranio(a, e, .010), r) for a, e, r in ((-9, 36, .036), (16, 34, .034), (-32, 27, .032), (38, 24, .031), (-53, 12, .028), (55, 10, .028))]

    def f(P):
        d = None
        for c, r in bolas:
            k = np.linalg.norm(P - c, axis=-1) - r
            d = k if d is None else smin(d, k, .010)
        return d
    p = volume('cachos', f, (-.235, -.205, .62), (.235, .235, 1.03), .0095, tris=1000, alisa=1, costuras=lambda a, b, n, m: abs(a[0] + b[0]) < .008 and a[1] + b[1] > .05)
    cs = np.array([c for c, _ in bolas])
    rs = np.array([r for _, r in bolas])

    def vale(c):
        d = np.linalg.norm(c.P[:, None] - cs[None], axis=2) - rs
        d.sort(axis=1)
        return .8 * suave(.008, .0, d[:, 1] - d[:, 0])
    p.tinta = tinta('cabelo', .7, vale)
    return por('cabelo', [p, calota('calota', TESTA, .014, (0, .25, .5, .8), cols=20, tinta=tinta('cabelo', .9, lambda c: .5))])


def ondulado():
    """Meio comprido, em ondas até a nuca, repartido do lado."""
    r = [calota('calota', volta([(0, 29), (35, 24), (54, 10), (66, -8), (80, -14), *NUCA]), lambda a, t: .018 + .005 * np.sin(np.pi * np.clip(t, 0, 1)), tinta=fios(12.))]
    ang = np.r_[60, 68, np.linspace(80, 280, 17), 292, 300]
    onda = lambda a, z: .007 * np.sin(np.radians(a * 9) + (z - .7) * 70)

    def fora(a):
        q = abs((a + 180) % 360 - 180)
        k, b = float(suave(74, 58, q)), .010 * float(suave(90, 180, q))
        zb = .668 - .020 * float(suave(90, 150, q)) + .006 * np.sin(np.radians(a * 11))
        return [(.152 + b - .016 * k, .842), (.168 + b + onda(a, .79) - .018 * k, .795), (.178 + b + onda(a, .74) - .022 * k, .742), (.183 + b + onda(a, .69) - .026 * k, .700), (.168 + b - .020 * k, zb)]
    dentro = lambda a: [(.128, .830), (.142, .760), (.146 + .008 * float(suave(90, 180, abs((a + 180) % 360 - 180))), .690)]
    r.append(cortina('cortina', ang, fora, dentro, tinta=fios(12., .6)))
    for i, (pts, l, e) in enumerate([([(18, 60, .012), (-8, 42, .024), (-34, 26, .024), (-52, 8, .016), (-58, -8, .008)], .032, .014), ([(20, 56, .012), (34, 38, .022), (50, 20, .020), (60, 2, .010)], .028, .012)]):
        r.append(mecha_deitada(f'mecha{i}', pts, [(0, l * .5), (.35, l), (.75, l * .75), (1, l * .1)], [(0, e * .6), (.4, e), (1, e * .3)], tinta=tinta('cabelo', .7)))
    return por('cabelo', r)


def construir():
    return {'cabelo__' + f.__name__: f() for f in (raspado, curto, coque, repartido, chanel, rabo, calvo, cacheado, ondulado)}
