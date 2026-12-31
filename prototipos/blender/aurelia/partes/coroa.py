"""Coroa: aro de ouro inclinado e cinco cristais facetados. Vai num objeto próprio, para poder cair ou se soltar."""
from atelie import *
import medidas as M
from partes.chapa import ouro

# Cristal: base (x, y, z), ponta, meia largura e meia fundura no ombro, fração em que fica o ombro, cor funda, cor viva, cor clara
CRISTAIS = [
    ('roxo', (-.1400, -.0260, .824), (-.1680, -.0170, .9300), .0260, .0225, .64, '#4A0F9E', '#7F1FDB', '#CF8CFF'),
    ('azul', (-.0820, -.1120, .836), (-.1020, -.1140, .9600), .0275, .0235, .67, '#0F3FB4', '#1273F0', '#8AD6FF'),
    ('verde', (0, -.1430, .840), (0, -.1610, 1.0000), .0330, .0250, .70, '#00752B', '#06BC41', '#9BFFAE'),
    ('amarelo', (.0820, -.1120, .836), (.1020, -.1140, .9600), .0275, .0235, .67, '#D08E00', '#FFCB12', '#FFF29A'),
    ('rosa', (.1400, -.0260, .824), (.1680, -.0170, .9300), .0260, .0225, .64, '#A80862', '#F21C8C', '#FF9FD4')]


def cristal(nome, a, b, l, f, corte, funda, viva, clara):
    """Prisma de seis lados com bico. Cada faceta tem os seus pontos, para a quina ficar viva. st: distância da quina (0 a 1) e altura."""
    a, b = np.array(a, float), np.array(b, float)
    T = normaliza(b - a)
    fora = normaliza(np.array((a[0], a[1] + .005, 0)) * (1, 1.05, 1))
    B = normaliza(np.cross(T, fora))
    N = np.cross(B, T)
    g = np.radians(np.arange(6) * 60)                    # uma quina de cada lado: a faceta larga olha para a frente
    anel = lambda c, k: c + (np.cos(g) * l * k)[:, None] * B + (np.sin(g) * f * 1.1 * k)[:, None] * N
    om = a + (b - a) * corte
    # O ombro sobe e desce um pouco de quina em quina, como no desenho.
    base, ombro = anel(a, .80), anel(om, 1.) + T * (np.array([.006, -.004, -.004, .006, -.004, -.004]))[:, None]
    facetas = []
    for i in range(6):
        j = (i + 1) % 6
        facetas += [[base[i], base[j], ombro[j], ombro[i]], [ombro[i], ombro[j], b]]
    V, F, st = [], [], []
    comp = np.linalg.norm(b - a)
    alt = lambda p: (p - a) @ T / comp
    for q in facetas:
        q = np.array(q)
        c = q.mean(0)
        n = np.cross(q[1] - q[0], q[2] - q[0])
        if n @ (c - (a + T * ((c - a) @ T))) < 0:
            q = q[::-1]
        i0, m = len(V), len(q)
        V += [*q, c]
        for k in range(m):
            F.append((i0 + k, i0 + (k + 1) % m, i0 + m))
            st += [(0, alt(q[k])), (0, alt(q[(k + 1) % m])), (1, alt(c))]
    p = Peca('cristal_' + nome, V, F, np.array(st), tinta=tinta_cristal(funda, viva, clara), dens=1.5, objeto='Coroa', cor=viva)
    return p


def tinta_cristal(funda, viva, clara):
    def tinta(c):
        t = c.t
        r = mistura(c.cheia(funda), hexa(viva), suave(.12, .52, t))
        r = mistura(r, hexa(clara), .62 * suave(.60, 1.02, t))
        # Cada faceta tem o seu tom, conforme o lado para onde olha: é o que faz ler como pedra lapidada.
        tom = c.N @ normaliza((-.55, -.45, .70))
        r = mistura(r, hexa(clara), .34 * suave(.25, .85, tom))
        r = mistura(r, hexa(funda) * .85, .42 * suave(.05, -.75, tom))
        quina = np.exp(-(c.s / .075) ** 2)
        r = mistura(r, hexa(clara), .50 * quina * suave(.15, .4, t))
        return dict(cor=r, rug=.22, emi=mistura(r, hexa(viva), .5) * (.40 + .12 * suave(.3, 1, t))[:, None])
    return tinta


PERFIL = [(-.0070, -.0175, 0), (.0000, -.0200, .1), (.0050, -.0188, .2), (.0062, -.0150, .3), (.0046, -.0122, .4), (.0050, .0122, .6), (.0062, .0150, .7), (.0050, .0188, .8), (.0000, .0200, .9), (-.0070, .0175, 1)]


def aro():
    n = 48
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + np.pi / 2
    w, f, b = M.ARO['w'] - .0062, M.ARO['f'] + .0062, M.ARO['b'] - .0062
    e = 2 / 2.08
    c, s = np.cos(a), np.sin(a)
    x, y = w * np.sign(c) * np.abs(c) ** e, (f + b) / 2 + (b - f) / 2 * np.sign(s) * np.abs(s) ** e
    N = normaliza(np.stack([x / w ** 2, (y - (f + b) / 2) / ((b - f) / 2) ** 2], -1))
    A = [np.stack([x + N[:, 0] * d, y + N[:, 1] * d, M.aro_z(y) + h], 1) for d, h, _ in PERFIL]
    A.append(A[0])                                       # a volta de dentro fecha o anel
    p = loft('coroa_aro', A, corte=0, tinta=tinta_aro, dens=1.1, objeto='Coroa', cor=M.COR['ouro'])
    m = len(PERFIL)
    p.F = [tuple(i % (m * n) for i in f) for f in p.F]
    p.V = p.V[:m * n]
    p.st = np.stack([p.st[:, 0], np.repeat([[l[2], l[2], (PERFIL + [(0, 0, 1.2)])[i + 1][2], (PERFIL + [(0, 0, 1.2)])[i + 1][2]] for i, l in enumerate(PERFIL)], n, axis=0).ravel()], 1)
    p.L = np.concatenate([np.asarray(f) for f in p.F])
    p.costura = {(min(a % (m * n), b % (m * n)), max(a % (m * n), b % (m * n))) for a, b in p.costura} | {(j, (j + 1) % n) if j < n - 1 else (0, n - 1) for j in range(n)} | {((m - 1) * n + j, (m - 1) * n + j + 1) if j < n - 1 else ((m - 1) * n, m * n - 1) for j in range(n)}
    return p if p.volume() > 0 else p.virar()


def tinta_aro(c):
    v = c.t
    claro = suave(.05, .2, v) * suave(.38, .30, v) + suave(.62, .70, v) * suave(.95, .8, v)
    r = ouro(c, claro, .45 * (np.exp(-((v - .40) / .035) ** 2) + np.exp(-((v - .60) / .035) ** 2)))
    r['cor'] = mistura(r['cor'], hexa(M.COR['ouro_escuro']) * .7, .6 * (v > 1.02))
    return r


def construir():
    return [aro()] + [cristal(*q) for q in CRISTAIS]
