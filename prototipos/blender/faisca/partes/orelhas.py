"""Orelhas da Faísca: uma concha grande com a cavidade branca de verdade, e o tufo de três pontas dentro dela."""
from atelie import *
import medidas as M
from partes.util import *
from partes import cabeca as K

# Da base (dentro da cabeça) à ponta: fração, borda de dentro (x, z), borda de fora (x, z), y da frente e y de trás.
ORELHA = np.array([
    (0, .066, .765, .212, .582, -.203, -.045), (.08, .070, .792, .262, .616, -.207, -.022), (.18, .086, .822, .299, .660, -.208, -.010), (.30, .108, .853, .3165, .705, -.206, -.008),
    (.45, .1350, .889, .3245, .775, -.197, -.020), (.62, .1730, .923, .3170, .850, -.183, -.045), (.78, .2080, .957, .3010, .918, -.167, -.075), (.90, .2380, .982, .2840, .966, -.151, -.103), (1, .2600, .9985, .2660, .9965, -.138, -.130)])
# Volta da seção: de lado a lado (0 dentro, 1 fora), da frente (0) para trás (1), quanto é cavidade e quanto a raiz se abre na pele.
VOLTA = np.array([(1., .40, 0, 1.2), (.975, .60, 0, 1.1), (.89, .79, 0, 1), (.76, .925, 0, 1), (.60, .99, 0, 1), (.43, .985, 0, 1), (.27, .90, 0, 1), (.13, .75, 0, 1), (.02, .52, 0, 1), (.02, .30, 0, 1), (.11, .11, 0, 1), (.24, .01, 0, 1), (.36, .02, 0, .85),
                  (.430, .12, .5, .3), (.485, .33, 1, 0), (.60, .58, 1, 0), (.78, .64, 1, 0), (.91, .46, 1, 0), (.955, .345, .5, .9), (.985, .325, 0, 1.2)])
# A raiz: altura sobre a pele em que a emenda começa, quanto a aba se espalha, anéis da emenda e fração do resto do comprimento em cada anel.
EMENDA, ABA, CURVA = .034, .036, (0, .10, .26, .46, .70)
BORDA = .036          # quanto mais alto começa a emenda da borda de fora
PE_BORDA = {18: (0, -.5, -.85), 19: (0, -.42, -.90), 0: (0, -.12, -.99), 1: (0, .25, -.97), 2: (.0, .60, -.80)}          # e o leque por onde corre o pé dela
RESTO = (0, .075, .16, .26, .37, .49, .61, .72, .82, .90, .96, 1)
_forma = curva(ORELHA[:, 0], ORELHA[:, 1:])


def concha(t):
    """Os pontos de uma volta; t tem uma fração do comprimento por coluna."""
    xi, zi, xo, zo, y0, y1 = np.moveaxis(_forma(t), -1, 0)
    u, v = VOLTA[:, 0], VOLTA[:, 1]
    v = np.where(VOLTA[:, 2] > 0, mistura(.16, v, suave(.93, .60, t)), v)          # perto da ponta a cavidade fica rasa
    return np.stack([xi + (xo - xi) * u, y0 + (y1 - y0) * v, zi + (zo - zi) * u], -1)


def _altura(h):
    """Em cada coluna, descendo da ponta, a fração do comprimento em que ela chega à altura h da pele."""
    ts = np.linspace(1, 0, 241)
    d = np.array([K.sdf(concha(np.full(len(VOLTA), t))) for t in ts])          # h pode ter um valor por coluna
    k = np.argmax(d < h, 0)
    return np.where((d < h).any(0), ts[k], 0.)


def orelha():
    """A raiz é uma curva macia entre a pele da cabeça e a concha: nasce rente à pele e só então sobe. A cavidade desce reto e some na cabeça."""
    n, cava = len(VOLTA), VOLTA[:, 2] > 0
    abre = VOLTA[:, 3]
    # Na borda de fora a emenda começa mais alto e o pé se abre em leque: ela some na cabeça em vez de terminar em bico.
    borda = np.zeros(n)
    borda[[17, 18, 19, 0, 1, 2]] = .5, 1, 1, 1, .7, .3
    t1, t0 = _altura(EMENDA + BORDA * borda), _altura(-.010)
    alto, canto = concha(t1), K.assenta(concha(_altura(.001)))
    N = K.normal(canto)
    fora = canto - canto[~cava].mean(0)
    fora = normaliza(fora)
    for j, v in PE_BORDA.items():
        fora[j] = v
    fora = normaliza(fora - N * (fora * N).sum(1, keepdims=True))
    pe = K.assenta(canto + fora * (ABA * abre)[:, None], -.0008)
    A, tt = [], []
    for f in CURVA:
        q = pe * (1 - f) ** 2 + canto * 2 * f * (1 - f) + alto * f ** 2
        t = t0 + (t1 - t0) * f
        A.append(np.where((abre < .1)[:, None], concha(t), q))
        tt.append(t)
    for f in RESTO:
        t = t1 + (1 - t1) * f
        A.append(concha(t))
        tt.append(t)
    m = len(A)
    p = loft('orelha_E', np.array(A), (False, True), corte=6, tinta=tinta_orelha, dens=1.1, cor=M.COR['pelo'])
    if p.volume() < 0:
        p.virar()
    p.st = np.stack([np.r_[np.tile(VOLTA[:, 2], m), 0], np.r_[np.concatenate(tt), 1]], 1)[p.L]
    # A UV separa a cavidade da casca.
    p.costura |= {(i * n + j, (i + 1) * n + j) for i in range(m - 1) for j in (13, 18)}
    return p


# Pontas do tufo: por onde passa cada uma e os raios. A raiz fica escondida atrás da borda de dentro.
TUFO = [([(.165, -.130, .700), (.190, -.145, .765), (.213, -.160, .812), (.2290, -.172, .846)], [.036, .037, .028, .0070]),
        ([(.180, -.130, .690), (.213, -.146, .732), (.243, -.160, .762), (.2670, -.172, .783)], [.036, .035, .026, .0070]),
        ([(.190, -.130, .670), (.220, -.146, .690), (.245, -.158, .701), (.2650, -.168, .7055)], [.034, .030, .023, .0070])]


def tufos():
    frente = normaliza((.25, -1, .05))

    def forma(P):
        d = np.full(len(P), 9.)
        for pts, r in TUFO:
            d = soma(d, P, pts, r, .005, .88, frente)
        return d
    p = guarda(__file__, 'orelha_tufo_E', lambda: volume('orelha_tufo_E', forma, (.11, -.25, .62), (.30, -.06, .87), .0042, tris=420, alisa=2))
    p.tinta, p.dens, p.cor = tinta_tufo, .9, M.COR['branco']
    return rotula(p, lambda c, n: n @ frente > 0)


def tinta_orelha(c):
    # Rente à pele a sombra de contato some, para a cor ser a mesma dos dois lados da emenda.
    c.ao = mistura(c.ao, K.AO_EMENDA, suave(.045, .012, K.sdf(np.abs(c.P) * (1, 0, 1) + c.P * (0, 1, 0))) * suave(.4, .1, c.s))
    r = pelo(c, sombra=.40)
    # O branco começa logo depois da borda, com um fim em ponta no alto.
    dentro = suave(.46, .54, c.s) * suave(.905, .890, c.t)
    b = pintura_base(c, '#C9DEDF', M.COR['branco'], '#7FA3B4', luz=.3, sombra=.65, mancha=.006)
    return dict(cor=mistura(r, b, dentro), rug=mistura(M.RUG['pelo'], M.RUG['branco'], dentro))


def tinta_tufo(c):
    return dict(cor=branco(c, sombra=.5), rug=M.RUG['branco'])


def construir():
    r = []
    for p in (orelha(), tufos()):
        r += [p, p.espelho()]
    return r
