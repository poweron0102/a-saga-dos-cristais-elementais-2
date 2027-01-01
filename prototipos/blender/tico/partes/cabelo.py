"""Cabelo do Tico: um volume só. Um miolo cheio e mechas grossas em chifre, que nascem dele e se fundem na raiz.

Cada mecha é uma linha de pontos com largura, medida nas três vistas. As que saem na silhueta de frente ficam perto de y=0, as da
silhueta de lado perto de x=0, e as diagonais enchem as vistas de três quartos. O volume vira malha, a malha é reduzida e cada
ponto volta à superfície exata. A UV corta no vale entre as mechas, e a pintura sabe em que mecha está cada ponto.
"""
import hashlib

from atelie import *
import medidas as M

PASSO = .0036 if '--barro' in sys.argv else .0030        # tamanho do voxel; em barro a conta é mais grossa
TRIS = 7050
EMENDA, RAIZ = .0038, .012         # quanto uma mecha se funde na outra e no miolo; atrás o vale é mais aberto: veja emenda()
CENTRO = np.array((0, .01, .765))
LIMITE = np.array((-.275, -.250, .515)), np.array((.265, .270, 1.012))
MIOLO = (0, .004, .772), (.196, .186, .176), 2.4

# Mecha: nome, pontos da raiz à ponta, meia largura em cada ponto, achatamento e para onde olha a face larga.
MECHAS = []
P = .0030                          # meia largura das pontas


def solta(nome, pts, w, vista, largo=1.5):
    """Mecha que aparece na silhueta. w é a meia largura medida nessa vista ('f' de frente, 'l' de lado); na outra ela é mais larga."""
    pts = np.array(pts, float)
    d = np.gradient(trilha(pts, 15), axis=0)
    cima = normaliza(np.cross(d, (0, 1, 0) if vista == 'f' else (1, 0, 0)))
    w = np.array(w, float)
    k = np.linspace(largo, 1.15, len(w))
    k[-1] = 1
    MECHAS.append((nome, pts, w * k, 1 / k, cima))


def deitada(nome, pts, w, chato=.45):
    """Mecha que corre rente ao miolo e levanta a ponta. Pontos: ângulo em volta (0 é o lado E, -90 a frente), altura e quanto sai do miolo."""
    pts = np.array([rente(*q) for q in pts])
    MECHAS.append((nome, pts, np.array(w, float), np.full(len(w), chato), None))


def rente(graus, z, fora):
    c, r, e = MIOLO
    k = max(1 - abs((z - c[2]) / r[2]) ** e, 1e-4) ** (1 / e)
    a = math.radians(graus)
    u = np.array((math.cos(a), math.sin(a)))
    k = k / ((abs(u[0]) / r[0]) ** e + (abs(u[1]) / r[1]) ** e) ** (1 / e)
    p = np.array((c[0] + u[0] * k, c[1] + u[1] * k, z))
    return p + normaliza(p - CENTRO) * (fora - .004)


def lista():
    MECHAS.clear()
    m = lambda nome, pts, w, chato=.5: MECHAS.append((nome, np.array(pts, float), np.array(w, float), np.full(len(w), chato), None))
    # ---------- topo ----------
    solta('topo', [(-.014, .010, .920), (-.015, -.040, .955), (-.006, -.070, .981), (.0170, -.0825, .9975)], (.030, .0215, .0130, P), 'f', 1.3)
    solta('topo_d', [(-.018, .030, .925), (-.050, .050, .957), (-.080, .066, .9690), (-.108, .082, .9665), (-.1305, .098, .9580)], (.028, .0175, .0140, .0100, P), 'f', 1.6)
    solta('topo_e', [(.004, .010, .925), (.034, -.022, .957), (.066, -.052, .9690), (.100, -.072, .9690), (.1300, -.084, .9600)], (.031, .0195, .0150, .0105, P), 'f', 1.6)
    solta('topo_tras', [(.010, .125, .905), (.034, .100, .946), (.054, .076, .972), (.0640, .0580, .9880)], (.034, .0230, .0125, P), 'l', 1.3)
    solta('topo_meio', [(-.030, .075, .920), (-.022, .035, .955), (-.012, .000, .9635), (-.002, -.0270, .9715)], (.032, .0240, .0135, P), 'l', 1.3)
    # ---------- silhueta de frente, de cima para baixo: lado D e lado E. De lado, cada uma varre a cabeça da raiz à ponta ----------
    solta('alto_d', [(-.060, -.070, .920), (-.112, -.036, .8980), (-.153, .008, .8810), (-.1810, .046, .8810), (-.2000, .078, .8960)], (.034, .0330, .0270, .0160, P), 'f', 1.7)
    solta('alto_e', [(.064, -.064, .920), (.122, -.032, .8930), (.166, .010, .8740), (.1935, .046, .8720), (.2130, .074, .8850)], (.034, .0330, .0270, .0165, P), 'f', 1.7)
    solta('ombro_e', [(.110, -.085, .895), (.154, -.070, .8700), (.187, -.045, .8570), (.2095, -.018, .8420), (.2270, .004, .8165)], (.030, .0270, .0210, .0132, P), 'f', 1.5)
    solta('meio_d', [(-.150, -.070, .835), (-.186, -.034, .8020), (-.216, .008, .7875), (-.2425, .046, .7915), (-.2580, .078, .8050)], (.034, .0300, .0225, .0125, P), 'f', 1.6)
    solta('meio_d2', [(-.140, .010, .815), (-.182, .038, .7760), (-.217, .068, .7580), (-.2390, .088, .7415), (-.2510, .100, .7190)], (.032, .0260, .0185, .0105, P), 'f', 1.5)
    solta('meio_e', [(.148, -.056, .826), (.184, -.022, .7850), (.213, .016, .7620), (.2370, .050, .7630), (.2480, .078, .7750)], (.034, .0300, .0225, .0125, P), 'f', 1.6)
    solta('meio_e2', [(.140, .020, .800), (.178, .046, .7540), (.211, .070, .7320), (.2320, .086, .7170), (.2430, .096, .6975)], (.032, .0250, .0170, .0096, P), 'f', 1.5)
    solta('baixo_d', [(-.140, .150, .740), (-.176, .126, .7050), (-.205, .102, .6915), (-.2280, .086, .6850), (-.2445, .076, .6940)], (.030, .0240, .0170, .0098, P), 'f', 1.5)
    solta('baixo_d2', [(-.120, .070, .705), (-.160, .090, .6800), (-.194, .110, .6665), (-.2120, .122, .6560), (-.2250, .130, .6525)], (.028, .0210, .0140, .0086, P), 'f', 1.5)
    solta('baixo_e', [(.130, .145, .715), (.166, .125, .6720), (.193, .106, .6560), (.2130, .094, .6505), (.2285, .086, .6580)], (.030, .0240, .0170, .0096, P), 'f', 1.5)
    solta('gancho_d', [(-.140, .080, .705), (-.1720, .098, .6700), (-.1765, .108, .6480), (-.1735, .112, .6280), (-.1665, .112, .6120)], (.028, .0180, .0135, .0092, P), 'f', 1.5)
    solta('gancho_e', [(.140, .080, .700), (.1720, .098, .6640), (.1770, .106, .6420), (.1745, .108, .6220), (.1690, .106, .6060)], (.028, .0180, .0135, .0090, P), 'f', 1.5)
    solta('nuca_d', [(-.110, .070, .640), (-.1265, .084, .5960), (-.1360, .092, .5740), (-.1530, .096, .5655)], (.030, .0165, .0095, P), 'f', 1.5)
    solta('nuca_e', [(.110, .070, .640), (.1235, .084, .5960), (.1295, .092, .5735), (.1415, .096, .5620)], (.030, .0165, .0092, P), 'f', 1.5)
    solta('nuca_d2', [(-.085, .080, .625), (-.0980, .096, .5840), (-.0990, .098, .5600), (-.0935, .092, .5420)], (.028, .0165, .0095, P), 'f', 1.4)
    solta('nuca_e2', [(.085, .080, .625), (.0970, .096, .5840), (.1045, .098, .5620), (.1165, .094, .5490)], (.028, .0165, .0095, P), 'f', 1.4)
    solta('nuca_d3', [(-.058, .090, .620), (-.0660, .108, .5790), (-.0665, .104, .5550), (-.0600, .092, .5360)], (.028, .0170, .0098, P), 'f', 1.4)
    solta('nuca_e3', [(.060, .090, .620), (.0730, .108, .5790), (.0770, .104, .5560), (.0715, .092, .5390)], (.028, .0170, .0098, P), 'f', 1.4)
    for s, k in ((1, 'e'), (-1, 'd')):
        m('nuca_f1_' + k, [(s * .096, .052, .655), (s * .1120, .040, .6060), (s * .1120, .024, .5830), (s * .1050, .006, .5700)], (.028, .0200, .0118, P), .6)
        m('nuca_f2_' + k, [(s * .080, .068, .640), (s * .0940, .062, .5880), (s * .0920, .054, .5640), (s * .0840, .044, .5490)], (.026, .0180, .0108, P), .6)
    # ---------- silhueta de lado: costas ----------
    solta('tras1', [(-.040, .050, .930), (-.030, .105, .9170), (-.010, .144, .9120), (.012, .176, .9110), (.024, .2040, .9040)], (.034, .0300, .0230, .0135, P), 'l', 1.7)
    solta('tras2', [(.050, .078, .928), (.034, .128, .9020), (-.006, .168, .8730), (-.040, .192, .8540), (-.058, .2115, .8300)], (.036, .0390, .0290, .0155, P), 'l', 1.5)
    solta('tras3', [(-.060, .150, .840), (-.030, .180, .7970), (.000, .207, .7790), (.024, .2330, .7815), (.038, .2555, .7940)], (.036, .0310, .0225, .0125, P), 'l', 1.6)
    solta('tras4', [(.034, .150, .815), (-.006, .182, .7660), (-.036, .202, .7360), (-.055, .2090, .7120), (-.064, .2085, .6845)], (.036, .0330, .0250, .0145, P), 'l', 1.8)
    solta('tras5', [(-.018, .135, .745), (.014, .165, .6920), (.040, .182, .6600), (.056, .195, .6440), (.064, .2080, .6410)], (.034, .0320, .0230, .0125, P), 'l', 1.8)
    solta('nuca1', [(.014, .085, .635), (.026, .112, .5970), (.034, .122, .5760), (.040, .1330, .5670)], (.032, .0190, .0105, P), 'l', 1.5)
    solta('nuca2', [(-.040, .080, .625), (-.036, .110, .5860), (-.032, .109, .5620), (-.026, .0970, .5440)], (.032, .0185, .0105, P), 'l', 1.4)
    solta('nuca3', [(.000, .085, .625), (.004, .108, .5800), (.003, .101, .5530), (-.002, .0840, .5330)], (.032, .0190, .0110, P), 'l', 1.4)
    # ---------- silhueta de lado: frente ----------
    m('testa_alta', [(.004, -.030, .938), (.040, -.104, .9250), (.080, -.140, .9060), (.1160, -.1480, .8840)], (.036, .0410, .0320, P), .50)
    m('testa', [(-.022, -.040, .935), (-.026, -.120, .9150), (-.012, -.180, .8760), (.010, -.2110, .8520), (.032, -.2320, .8220)], (.034, .0400, .0350, .0220, P), .55)
    # ---------- franja ----------
    m('franja1', [(-.045, -.105, .905), (-.054, -.165, .8620), (-.0515, -.1950, .8160), (-.0420, -.2030, .7810), (-.0240, -.2060, .7545)], (.040, .0280, .0185, .0105, P), .55)
    m('franja2', [(.004, -.105, .900), (.004, -.172, .8500), (.0140, -.1900, .8060), (.0205, -.1880, .7720), (.0100, -.1770, .7420)], (.040, .0310, .0220, .0135, P), .52)
    m('franja3', [(.045, -.100, .905), (.048, -.160, .8580), (.0490, -.1810, .8130), (.0445, -.1840, .7850), (.0330, -.1820, .7580)], (.040, .0290, .0225, .0125, P), .55)
    m('franja4', [(.080, -.080, .900), (.096, -.135, .8500), (.1080, -.1480, .8080), (.1140, -.1430, .7835), (.1170, -.1310, .7620)], (.040, .0280, .0180, .0108, P), .55)
    m('franja5', [(-.070, -.085, .900), (-.086, -.145, .8500), (-.1020, -.1560, .8060), (-.1100, -.1480, .7845), (-.1125, -.1340, .7640)], (.040, .0280, .0185, .0112, P), .55)
    m('franja6', [(-.110, -.060, .870), (-.135, -.095, .8280), (-.1390, -.1000, .7860), (-.1370, -.0930, .7560), (-.1330, -.0830, .7320)], (.036, .0250, .0170, .0105, P), .55)
    m('deita_d', [(-.030, -.060, .930), (-.070, -.140, .8980), (-.1000, -.1800, .8500), (-.1110, -.1920, .8020)], (.036, .0330, .0220, P), .50)
    m('deita_e', [(.030, -.060, .930), (.066, -.140, .9000), (.0860, -.1820, .8650), (.0800, -.2010, .8280)], (.036, .0310, .0210, P), .50)
    # ---------- lados ----------
    deitada('lado1', [(-58, .925, 0), (-30, .888, .002), (-4, .836, .002), (14, .792, .005), (26, .750, .018)], (.030, .040, .038, .024, P))
    deitada('lado2', [(-52, .900, 0), (-36, .858, .001), (-26, .808, .002), (-28, .764, .004), (-36, .726, .008)], (.030, .036, .032, .020, P))
    deitada('lado3', [(28, .830, 0), (14, .782, .002), (0, .742, .004), (-10, .710, .006)], (.036, .038, .030, P))
    deitada('lado4', [(12, .885, 0), (32, .832, .003), (44, .772, .005), (42, .716, .020)], (.034, .040, .030, P))
    deitada('lado1_d', [(-122, .925, 0), (-148, .883, .002), (-174, .826, .002), (-190, .786, .005), (-204, .752, .018)], (.030, .040, .038, .024, P))
    deitada('lado2_d', [(-128, .890, 0), (-144, .846, .001), (-154, .800, .002), (-152, .760, .004), (-146, .726, .008)], (.030, .036, .032, .020, P))
    deitada('lado3_d', [(150, .840, 0), (165, .790, .002), (180, .746, .004), (190, .710, .006)], (.036, .038, .030, P))
    deitada('lado4_d', [(172, .890, 0), (152, .836, .003), (138, .778, .005), (142, .722, .020)], (.034, .040, .030, P))
    # ---------- diagonais ----------
    deitada('diag_a', [(4, .940, 0), (34, .908, .003), (57, .862, .010), (70, .806, .032)], (.034, .048, .038, P))
    deitada('diag_b', [(178, .940, 0), (150, .912, .003), (128, .872, .010), (114, .822, .032)], (.034, .046, .036, P))
    deitada('diag_c', [(82, .870, 0), (66, .820, .008), (50, .782, .018), (38, .774, .042)], (.034, .038, .028, P))
    deitada('diag_d', [(98, .860, 0), (114, .808, .008), (131, .768, .018), (144, .758, .042)], (.034, .038, .028, P))
    deitada('diag_e', [(40, .815, 0), (56, .752, .006), (62, .704, .012), (56, .656, .032)], (.038, .046, .034, P))
    deitada('diag_f', [(140, .805, 0), (124, .748, .006), (117, .700, .012), (123, .652, .032)], (.038, .046, .034, P))
    m('diag_g', [(.070, .095, .690), (.104, .124, .6480), (.122, .130, .6200), (.1360, .130, .5970)], (.034, .028, .0170, P), .62)
    m('diag_h', [(-.070, .095, .680), (-.102, .124, .6400), (-.121, .128, .6160), (-.1400, .130, .6060)], (.034, .028, .0170, P), .62)
    deitada('diag_i', [(-84, .940, 0), (-64, .918, .003), (-48, .890, .009), (-36, .858, .032)], (.032, .036, .026, P))
    deitada('diag_j', [(-100, .940, 0), (-120, .912, .003), (-136, .878, .009), (-150, .842, .032)], (.032, .036, .026, P))
    # ---------- costas, mechas deitadas: a camada que cobre a nuca ----------
    m('camada1', [(.004, .130, .840), (.004, .180, .7650), (.000, .184, .6980), (-.0060, .1790, .6280)], (.050, .0520, .0390, P), .40)


def costeletas():
    """Mechas chatas na frente da orelha; a haste dos óculos passa por cima delas."""
    r = []
    for s in (1, -1):
        r.append(('costeleta', np.array([(s * .152, -.020, .765), (s * .1480, -.034, .7250), (s * .1430, -.038, .6900), (s * .1400, -.030, .6510)]), np.array((.030, .0235, .0150, .0028)), np.array((.3, .3, .35, 1)), (s, 0, 0)))
        r.append(('costeleta2', np.array([(s * .150, -.045, .760), (s * .1475, -.054, .7250), (s * .1430, -.055, .6950), (s * .1400, -.049, .6680)]), np.array((.022, .0150, .0095, .0028)), np.array((.38, .38, .45, 1)), (s, 0, 0)))
    return r


# ---------- volume ----------
CORTE = curva([.550, .580, .610, .625, .645, .690, .702, .714, .760, .800, .825, .842, .858, .875], [.034, .018, .014, .030, .062, .064, .056, -.022, -.046, -.064, -.090, -.135, -.200, -.300])      # até onde o miolo vem para a frente, por altura


def super(P, c, r, e):
    q = np.abs((P - np.asarray(c)) / np.asarray(r)) ** e
    return (q.sum(-1) ** (1 / e) - 1) * min(r)


def miolo(P):
    d = super(P, *MIOLO)
    d = smin(d, super(P, (0, .042, .640), (.128, .082, .072), 2.2), .03)
    d = smax(d, CORTE(P[:, 2]) - P[:, 1], .012)
    return smax(d, -tunel(P), .010)


def tunel(P):
    """Vazio acima e na frente da orelha, por onde passa a haste dos óculos: negativo dentro."""
    m = np.abs(P[:, 0])
    return np.maximum(np.maximum(.1470 - m, P[:, 1] - .070), np.maximum(P[:, 2] - .7075, .600 - P[:, 2]))


class Mecha:
    def __init__(self, nome, pts, w, chato, cima, n=15):
        self.nome = nome
        self.C = trilha(pts, n)
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
        self.w = curva(s / s[-1], w)(np.linspace(0, 1, n))
        self.h = np.maximum(self.w * curva(s / s[-1], chato)(np.linspace(0, 1, n)), np.minimum(self.w, .0028))
        cima = normaliza(self.C[n // 3] - CENTRO) if cima is None else np.array(cima, float)
        self.T, self.B, self.N = quadros(self.C, cima)
        e = self.w.max() + .02
        self.lo, self.hi = self.C.min(0) - e, self.C.max(0) + e

    def __call__(self, P, tudo=False):
        """Distância até a mecha; com tudo, também a fração do comprimento e a posição na largura."""
        a, d = self.C[:-1], np.diff(self.C, axis=0)
        dd = (d * d).sum(1)
        melhor, onde = np.full(len(P), 1e9), np.zeros(len(P))
        for i in range(len(a)):
            q = P - a[i]
            h = np.clip(q @ d[i] / dd[i], 0, 1)
            r = ((q - h[:, None] * d[i]) ** 2).sum(1)
            m = r < melhor
            melhor[m], onde[m] = r[m], i + h[m]
        i = np.minimum(onde.astype(int), len(a) - 1)
        f = (onde - i)[:, None]
        pega = lambda Q: Q[i] * (1 - f) + Q[i + 1] * f
        q = P - pega(self.C)
        w, h = pega(self.w[:, None])[:, 0], pega(self.h[:, None])[:, 0]
        u = np.stack([(q * pega(self.B)).sum(1) / w, (q * pega(self.N)).sum(1) / h, (q * pega(self.T)).sum(1) / h], 1)
        k0 = np.linalg.norm(u, axis=1)
        k1 = np.linalg.norm(u / np.stack([w, h, h], 1), axis=1)
        d = np.where(k1 > 1e-9, k0 * (k0 - 1) / np.maximum(k1, 1e-9), -h)
        return (d, onde / len(a), u) if tudo else d


def todas():
    lista()
    return [Mecha(*q) for q in MECHAS], [Mecha(*q) for q in costeletas()]


def emenda(P):
    """Vale entre mechas: fechado na franja, macio atrás, onde vinco fino quebra o brilho."""
    return EMENDA + .0060 * suave(-.02, .07, P[..., 1])


def soma(d, P, ms, k):
    """Junta as mechas ao campo d, com vale de tamanho k."""
    for q in ms:
        j = np.flatnonzero(((P > q.lo) & (P < q.hi)).all(1))
        if len(j):
            d[j] = smin(d[j], q(P[j]), k(P[j]) if callable(k) else k)
    return d


def fecha(d, P):
    """Põe o miolo sob as mechas e abre o túnel da haste."""
    return smax(smin(miolo(P), d, RAIZ), -tunel(P), .008)


def campo(P, soltas, coladas):
    """O volume inteiro nos pontos P: primeiro as mechas entre si, com vale fechado; depois tudo no miolo, com vale largo."""
    return soma(fecha(soma(np.full(len(P), .05), P, soltas, emenda), P), P, coladas, .006)


def malha(soltas, coladas):
    """O mesmo campo numa grade, só nos blocos perto da superfície."""
    import openvdb
    lo, hi = LIMITE
    b = 4
    n = (np.ceil((hi - lo) / PASSO / b).astype(int) + 1) * b
    g = np.stack(np.meshgrid(*[np.arange(k // b) for k in n], indexing='ij'), -1).reshape(-1, 3)
    grosso = campo(lo + (g * b + (b - 1) / 2) * PASSO, soltas, coladas)
    ativo = g[np.abs(grosso) < b * PASSO * 1.12]
    d = np.where(np.kron(grosso.reshape(n // b), np.ones((b, b, b))) > 0, 4 * PASSO, -4 * PASSO).astype(np.float32)
    passo = np.stack(np.meshgrid(*[np.arange(b)] * 3, indexing='ij'), -1).reshape(-1, 3)
    I = (ativo[:, None] * b + passo).reshape(-1, len(passo), 3)
    X = (lo + I * PASSO).astype(np.float32)
    canto = X[:, 0]
    v = np.full(X.shape[:2], .05, np.float32)

    def poe(ms, k):
        for q in ms:
            j = np.flatnonzero(((canto + b * PASSO > q.lo) & (canto < q.hi)).all(1))
            if len(j):
                v[j] = smin(v[j], q(X[j].reshape(-1, 3)).reshape(len(j), -1), k(X[j]) if callable(k) else k)
    poe(soltas, emenda)
    v = fecha(v.ravel(), X.reshape(-1, 3)).reshape(v.shape)
    poe(coladas, .006)
    d[tuple(I.reshape(-1, 3).T)] = np.clip(v.ravel(), -4 * PASSO, 4 * PASSO)
    G = openvdb.FloatGrid(float(4 * PASSO))
    G.copyFromArray(d)
    V, T, Q = G.convertToPolygons(0., 0.)
    return Peca('cabelo', lo + V * PASSO, [tuple(q) for q in Q] + [tuple(t) for t in T]).para_fora()


def dentro_do_cranio(P):
    f = curva(M.CRANIO[:, 0], M.CRANIO[:, 1:])
    w, y0, y1 = np.moveaxis(f(P[:, 2]), -1, 0)
    r = np.hypot(P[:, 0] / w, (P[:, 1] - (y0 + y1) / 2) / ((y1 - y0) / 2))
    return (r < .88) & (P[:, 2] > .60) & (P[:, 2] < .905)


def assenta(V, soltas, coladas, vezes=2):
    h = 6e-4
    for _ in range(vezes):
        g = np.stack([campo(V + e, soltas, coladas) - campo(V - e, soltas, coladas) for e in np.eye(3) * h], -1) / (2 * h)
        V = V - normaliza(g) * np.clip(campo(V, soltas, coladas), -.003, .003)[:, None]
    return V


def dono(P, ms):
    """Em que mecha está cada ponto (-1 é o miolo), a fração do comprimento, o lado (frente ou avesso) e a folga até a segunda mais perto."""
    d1, d2 = miolo(P) + .002, np.full(len(P), .05)
    qual, t, face = np.full(len(P), -1), np.zeros(len(P)), np.zeros(len(P))
    for k, q in enumerate(ms):
        j = np.flatnonzero(((P > q.lo) & (P < q.hi)).all(1))
        if not len(j):
            continue
        d, tt, u = q(P[j], True)
        ganha = d < d1[j]
        d2[j] = np.where(ganha, d1[j], np.minimum(d2[j], d))
        a = j[ganha]
        d1[a], qual[a], t[a], face[a] = d[ganha], k, tt[ganha], u[ganha, 1]
    return qual, t, face, d2 - d1


def forma(soltas, coladas):
    """Malha pronta. A conta leva uns 20 s: o resultado fica na pasta de saída e vale até as mechas ou o miolo mudarem."""
    fonte = open(__file__, encoding='utf-8').read()
    chave = hashlib.md5((fonte[:fonte.index('# ---------- pintura')] + str(PASSO) + str(M.CRANIO.tolist())).encode()).hexdigest()[:12]
    guarda = os.path.join(sys.argv[sys.argv.index('--') + 2], f'.cabelo_{chave}.npz')
    if os.path.exists(guarda):
        q = np.load(guarda)
        return Peca('cabelo', q['V'], q['F'])
    p = malha(soltas, coladas)
    p.alisar(1, .4)
    c = np.array([p.V[list(f)].mean(0) for f in p.F])
    p = Peca('cabelo', p.V, [f for f, x in zip(p.F, dentro_do_cranio(c)) if not x]).sem_soltos()
    diz('cabelo: malha fina', p.tris)
    p = reduzir(p, TRIS)
    p = Peca('cabelo', p.V, [(f[0], f[k], f[k + 1]) for f in p.F for k in range(1, len(f) - 1)])
    p.V = assenta(p.V, soltas, coladas)
    np.savez(guarda, V=p.V, F=np.array(p.F))
    return p


def construir():
    soltas, coladas = todas()
    p = forma(soltas, coladas)
    p.cor, p.dens = M.COR['cabelo'], .75
    ms = soltas + coladas
    p.tinta = lambda c: tinta(c, ms)
    costuras(p, ms)
    return [p]


def costuras(p, ms, menor=14):
    """Cada mecha é uma ilha para o direito e outra para o avesso; o miolo se divide em oito. Ilha pequena entra na vizinha."""
    F = p.F
    c = np.array([p.V[list(f)].mean(0) for f in F])
    qual, _, face, _ = dono(c, ms)
    grupo = np.where(qual >= 0, qual * 2 + (face < -.15), 1000 + (c[:, 0] > 0) * 1 + (c[:, 1] > 0) * 2 + (c[:, 2] > .80) * 4).tolist()
    viz = {}
    for i, f in enumerate(F):
        for a, b in zip(f, f[1:] + f[:1]):
            viz.setdefault((min(a, b), max(a, b)), []).append(i)
    lados = [[] for _ in F]
    for fs in viz.values():
        if len(fs) == 2:
            lados[fs[0]].append(fs[1])
            lados[fs[1]].append(fs[0])
    for _ in range(8):
        visto, mudou = [False] * len(F), False
        for i in range(len(F)):
            if visto[i]:
                continue
            ilha, fila, fora = [], [i], []
            visto[i] = True
            while fila:
                k = fila.pop()
                ilha.append(k)
                for j in lados[k]:
                    if grupo[j] != grupo[i]:
                        fora.append(grupo[j])
                    elif not visto[j]:
                        visto[j] = True
                        fila.append(j)
            if len(ilha) < menor and fora:
                g = max(set(fora), key=fora.count)
                for k in ilha:
                    grupo[k] = g
                mudou = True
        if not mudou:
            break
    p.costura = {e for e, fs in viz.items() if len(fs) == 2 and grupo[fs[0]] != grupo[fs[1]]}


# ---------- pintura ----------
def tinta(c, ms):
    k = M.COR
    escuro, claro = hexa(k['cabelo_escuro']), hexa(k['cabelo_claro'])
    qual, t, face, folga = dono(c.P, ms)
    r = pintura_base(c, k['cabelo'], claro, escuro, luz=.16, sombra=.60)
    # Cada mecha clareia um pouco no meio do caminho e escurece na raiz e no avesso; o tom varia de uma para outra.
    tem = (qual >= 0) * suave(0, .0070, folga)      # some na divisa: onde duas mechas se fundem o tom não pula
    r = mistura(r, claro, tem * (.20 + .10 * np.sin(qual * 2.4)) * suave(.20, .65, t) * suave(-.2, .5, face))
    r = mistura(r, escuro, tem * .35 * suave(.1, -.8, face))
    r = mistura(r, escuro, .50 * suave(.0072, 0, folga) * suave(.15, .45, t))      # o vale entre duas mechas; na raiz, onde elas se fundem, não
    r = mistura(r, escuro, .38 * suave(.700, .570, c.z))                # a camada da nuca é mais escura, como no desenho
    return dict(cor=r * 1.06, metal=M.CABELO_METAL, rug=M.RUG['cabelo'] + .08 * suave(.80, .92, c.z) + .12 * suave(.005, 0, folga))
