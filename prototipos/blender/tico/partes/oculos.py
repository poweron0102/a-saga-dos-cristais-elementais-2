"""Óculos redondos: aros, ponte e hastes que passam por cima da orelha. Sem lente, porque a textura não tem transparência."""
from atelie import *
import medidas as M

O = M.OCULOS
VOLTA, SECAO = 32, 6
HASTE = [(.1475, -.1330, .7080), (.1515, -.1050, .7035), (.1545, -.0620, .6995), (.1525, -.0280, .7005), (.1470, .0030, .7020), (.1400, .0270, .6995), (.1385, .0480, .6905), (.1390, .0660, .6760), (.1395, .0780, .6600)]      # a partir de y=0 mergulha entre a orelha e a cabeça


def plano():
    """Centro do aro E e as direções: para fora, para cima e para a frente."""
    g = math.radians(O['giro'])
    return np.array((O['x'], O['y'], O['z'])), np.array((math.cos(g), math.sin(g), 0)), np.array((0, 0, 1.)), np.array((math.sin(g), -math.cos(g), 0))


def aro():
    c, u, v, n = plano()
    f = np.linspace(0, 2 * np.pi, VOLTA, endpoint=False)
    s = np.linspace(0, 2 * np.pi, SECAO, endpoint=False) + np.pi / SECAO
    e = 2 / 2.6                      # seção de caixa arredondada
    raio, prof = O['esp'] * np.sign(np.cos(s)) * np.abs(np.cos(s)) ** e, .0060 * np.sign(np.sin(s)) * np.abs(np.sin(s)) ** e
    V = [c + (u * np.cos(q) + v * np.sin(q)) * (O['raio'] + raio)[:, None] + n * prof[:, None] for q in f]
    F = [(i * SECAO + j, i * SECAO + (j + 1) % SECAO, (i + 1) % VOLTA * SECAO + (j + 1) % SECAO, (i + 1) % VOLTA * SECAO + j) for i in range(VOLTA) for j in range(SECAO)]
    corte = 4                        # atrás
    cost = [(i * SECAO + corte, (i + 1) % VOLTA * SECAO + corte) for i in range(VOLTA)] + [(k * SECAO + j, k * SECAO + (j + 1) % SECAO) for k in (0, VOLTA // 2) for j in range(SECAO)]
    return Peca('aro_E', np.vstack(V), F, None, cost, tinta=tinta, objeto='Oculos', cor=M.COR['aro']).para_fora()


def ponte():
    """Arco entre os dois aros; as pontas entram neles."""
    c, u, v, n = plano()
    k = c - u * (O['raio'] - .001) + n * .0010
    pts = [(k[0], k[1], .6862), (.0090, k[1] - .0040, .6888), (0, k[1] - .0058, .6900), (-.0090, k[1] - .0040, .6888), (-k[0], k[1], .6862)]
    return mecha('ponte', pts, .0072, .0058, (0, -1, 0), n=7, volta=6, forma=2.6, ponta=(False, False), tinta=tinta, objeto='Oculos', cor=M.COR['aro'])


def dobradica():
    c, u, v, n = plano()
    k = c + u * (O['raio'] - .001) + v * .0245
    pts = [k - u * .004, k + u * .0045, (.1445, -.1420, .7125), (.1480, -.1330, .7085)]
    return mecha('dobradica_E', pts, [(0, .0125), (.5, .0130), (1, .0100)], [(0, .0052), (1, .0050)], (.35, -1, 0), n=4, volta=8, forma=3.6, ponta=(False, False), tinta=tinta, objeto='Oculos', cor=M.COR['aro'])


def haste():
    return mecha('haste_E', HASTE, [(0, .0064), (.6, .0062), (.8, .0066), (1, .0058)], [(0, .0036), (1, .0040)], (1, 0, 0), n=13, volta=6, forma=2.8, ponta=(False, False), tinta=tinta, objeto='Oculos', cor=M.COR['aro'])


def tinta(c):
    r = pintura_base(c, M.COR['aro'], M.COR['aro_claro'], M.COR['aro_escuro'], luz=.55, sombra=.5, mancha=.01)
    return dict(cor=r, rug=M.RUG['aro'])


def folga(pecas):
    """Menor distância do aro e da ponte até a pele, os cílios e as sobrancelhas: positiva quando não encostam."""
    from partes import rosto as R
    b = junta('rosto', [R.rosto(), R.cilio(), R.sobrancelha()]).bvh()
    r = []
    for q in np.vstack([p.V for p in pecas]):
        co, n, _, d = b.find_nearest(Vector(q))
        r.append(d if (Vector(q) - co).dot(n) > 0 else -d)
    i = int(np.argmin(r))
    return r[i], np.round(np.vstack([p.V for p in pecas])[i], 3).tolist()


def construir():
    a, d, h = aro(), dobradica(), haste()
    diz(f'óculos: folga até o rosto {folga([a])} no aro, {folga([ponte()])} na ponte')
    return [a, a.espelho(), ponte(), d, d.espelho(), h, h.espelho()]
