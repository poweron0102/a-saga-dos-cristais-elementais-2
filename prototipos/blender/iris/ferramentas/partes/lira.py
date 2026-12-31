"""Lira de barda e o cinto em diagonal que a prende na cintura.

A lira nasce deitada num plano (u para o lado E, v para cima, w para fora do corpo) e só depois vai para o quadril:
gira, inclina e recua até encostar no cinto e na saia.
"""
import importlib
import traceback

from atelie import *
import medidas as M

# ---------- cores ----------
MADEIRA, MADEIRA_CLARA, MADEIRA_ESCURA = '#764C28', '#AC7A40', '#3E2616'      # a escura é a dos lados da tábua. A luz do jogo puxa tudo para o laranja
COR_CINTO, COR_CINTO_CLARA = '#1F4F60', '#3A7384'

# ---------- lira, no plano dela: v=0 é o meio da altura ----------
ARCO = np.array([  # lado E, do fundo ao pescoço: u, v, meia largura, meia espessura
    (0, -.0615, .0125, .0130), (.0215, -.0575, .0125, .0130), (.0375, -.0430, .0122, .0128), (.0430, -.0215, .0112, .0122), (.0385, .0010, .0102, .0114), (.0305, .0215, .0095, .0108), (.0270, .0400, .0092, .0106)])
VOLUTA = np.array([  # graus de volta, distância do olho, meia largura, meia espessura. Entre uma volta e a outra sobra um vão, que desenha a espiral
    (0, .0140, .0082, .0106), (90, .0120, .0068, .0104), (180, .0094, .0056, .0100), (270, .0058, .0045, .0094), (360, .0014, .0030, .0088)])
SECAO = np.array([(.70, 1), (1, .66), (.96, -1), (-.96, -1), (-1, .66), (-.70, 1)])     # tábua de quinas chanfradas: frente chata, lados retos, costas simples
ERRO = .0007
OLHO = dict(centro=(.0410, .0520), raio=.0036, alto=.0106)
CAIXA = dict(topo=-.0165, meia_esp=.0112, bojo=.0030)
FOLHAS = [  # do entalhe: linha do meio e meia largura. Nascem por baixo do arco
    ([(0, -.0570, .0112), (0, -.0350, .0142), (0, -.0200, .0118)], .0080),
    ([(.0078, -.0565, .0106), (.0195, -.0405, .0130), (.0272, -.0255, .0112)], .0070), ([(-.0078, -.0565, .0106), (-.0195, -.0405, .0130), (-.0272, -.0255, .0112)], .0070)]
TRAVESSA = dict(v=.0390, raio=.0058, anel=.0074)
CORDA = dict(quantas=4, raio=.0022, em_cima=.0125, embaixo=.0205)

# ---------- lira no corpo ----------
VIRA = 33.                                  # graus que ela vira para o lado, com a curva do quadril
TOMBA = 13.                                 # graus que o alto pende para o meio do corpo, como no desenho
APERTA = .0025                              # quanto ela afunda no cinto e no pano, para não abrir fresta

# ---------- cinto ----------
CINTO = dict(meia_larg=.0105, grossa=.0050, z_meio=.4215, desce=.165)            # desce: quanto baixa por x andado para o lado E
FIVELA = dict(x=-.036, meia=(.0145, .0138), canto=.0036, fio=.0042)
ALCA = dict(meia_larg=.0052, meia_esp=.0021)


# ---------- lira ----------
def linha_do_arco():
    """O arco inteiro, de uma voluta à outra, bem fino: colunas u, v, meia largura, meia espessura."""
    a = np.linspace(0, 360, 13)
    r, w, h = curva(VOLUTA[:, 0], VOLUTA[:, 1:])(a).T
    g = np.radians(a)
    volta = np.stack([OLHO['centro'][0] - r * np.cos(g), OLHO['centro'][1] + r * np.sin(g), w, h], 1)
    lado = np.vstack([ARCO, volta])
    return trilha(np.vstack([lado[:0:-1] * (-1, 1, 1, 1), lado]), 1601)


def arco(L):
    P = L[:, :2]
    T = normaliza(np.gradient(P, axis=0))
    passo = np.linalg.norm(np.diff(P, axis=0), axis=1)
    curva_se = np.arccos(np.clip((T[1:] * T[:-1]).sum(1), -1, 1))
    # Anéis espaçados para a borda de fora nunca sair mais que ERRO da curva lisa.
    fora = passo + L[1:, 2] * curva_se
    q = np.r_[0, np.cumsum(np.sqrt(fora * curva_se / (8 * ERRO)))]
    i = np.searchsorted(q, np.linspace(0, q[-1], round(q[-1]) + 1)).clip(0, len(P) - 1)
    lado = np.stack([-T[:, 1], T[:, 0]], 1)[i]
    cx, cy = SECAO.T
    w = np.multiply.outer(L[i, 3], cy)
    uv = P[i][:, None] + lado[:, None] * (np.multiply.outer(L[i, 2], cx))[..., None]
    return loft('lira_arco', np.concatenate([uv, w[..., None]], 2), (True, True), corte=2, tinta=tinta_arco, cor=MADEIRA)


def olho(sinal):
    """Botão de madeira no meio da espiral."""
    c, r, h = np.array(OLHO['centro']) * (sinal, 1), OLHO['raio'], OLHO['alto']
    a = 2 * np.pi * np.arange(8) / 8
    roda = np.stack([np.cos(a), np.sin(a), 0 * a], 1)
    p = loft('lira_olho', [np.r_[c, w] + roda * k for w, k in ((h - .0060, r), (h - .0010, r), (h, r * .6))], (False, True), tinta=tinta_entalhe, cor=MADEIRA_CLARA)
    p.V[-1, 2] += .0006
    return p


def caixa(L):
    """Tampo que fecha o fundo do arco. A borda de baixo morre dentro dele."""
    meio = len(L) // 2
    fim = meio + np.argmax(L[meio:, 1] > CAIXA['topo'])
    k = np.linspace(meio, fim, 6).astype(int)
    direita = L[k, :2]
    borda = np.vstack([direita, [(0, CAIXA['topo'] + .0016)], direita[:0:-1] * (-1, 1)])
    centro = np.array((0, -.036))
    e = CAIXA['meia_esp']
    A = [np.concatenate([centro + (borda - centro) * k, np.full((len(borda), 1), w)], 1) for k, w in ((1, -e * .8), (1, e * .62), (.88, e))]
    p = loft('lira_caixa', A, (True, True), tinta=tinta_caixa, cor=MADEIRA)
    p.V[-1, 2] += CAIXA['bojo']
    p.st = p.V[p.L][:, :2]
    return p


def entalhe():
    """Broto de três folhas gordas em relevo no tampo. O avesso é aberto e fica dentro da madeira."""
    secao = np.array([(-1, -.7), (-.62, .8), (0, .30), (.62, .8), (1, -.7)])
    folhas = []
    for pts, larg in FOLHAS:
        n = 7
        C = trilha(pts, n)
        t = np.linspace(0, 1, n)
        T, B, N = quadros(C, (0, 0, 1))
        w = curva([0, .15, .5, .8, 1], np.array([.40, .74, 1, .78, .02]) * larg)(t)
        h = curva([0, .5, 1], [.0022, .0034, .0014])(t)
        A = C[:, None] + B[:, None] * (w[:, None] * secao[:, 0])[..., None] + N[:, None] * (h[:, None] * secao[:, 1])[..., None]
        folhas.append(loft('folha', A, fecha=False, tinta=tinta_entalhe, cor=MADEIRA_CLARA))
    return junta('lira_entalhe', folhas)


def travessa():
    v, r, g = TRAVESSA['v'], TRAVESSA['raio'], TRAVESSA['anel']
    meia = np.array([(.0270, g), (.0158, g), (.0148, r * .96), (0, r)])
    perfil = np.vstack([meia * (-1, 1), meia[-2::-1]])
    a = 2 * np.pi * np.arange(8) / 8
    A = [np.stack([np.full(8, u), v + k * np.cos(a), k * np.sin(a)], 1) for u, k in perfil]
    p = loft('lira_travessa', A, (True, True), corte=6, tinta=tinta_travessa, cor=MADEIRA_CLARA)
    p.st[:, 1] = np.abs(p.V[p.L, 0])
    return p


def cordas():
    r = []
    a = 2 * np.pi * np.arange(5) / 5
    roda = np.stack([np.cos(a), 0 * a, np.sin(a)], 1) * CORDA['raio']
    for k in np.linspace(-1, 1, CORDA['quantas']):
        pontas = (k * CORDA['embaixo'], CAIXA['topo'] - .004, .0030), (k * CORDA['em_cima'], TRAVESSA['v'], .0008)
        r.append(loft('corda', [np.array(p) + roda for p in pontas], tinta=tinta_corda, cor=M.COR['corda']))
    return junta('lira_cordas', r).virar()


# ---------- corpo onde ela encosta ----------
def corpo_vestido():
    """Corpete e saia de verdade. Se um deles não montar, valem os anéis de medidas.py."""
    achadas = {}
    for parte in ('tronco', 'saia'):
        try:
            achadas |= {p.nome: p for p in importlib.import_module('partes.' + parte).construir()}
        except Exception:
            diz(f'AVISO: a lira não achou {parte} e usou as medidas')
            traceback.print_exc()
    z = np.linspace(.390, .530, 12)
    A = M.anel_tronco(z)
    A[..., :2] += normaliza(A[..., :2]) * M.FOLGA_CORPETE
    return [achadas.get('corpete') or loft('corpete', A), achadas.get('saia') or loft('saia', M.anel_saia(np.linspace(.12, .41, 14)))]


def raio_do_corpo(bvh, a, z):
    """Distância do eixo até a superfície, vindo de fora."""
    r = []
    for ai, zi in zip(a, z):
        d = Vector((np.cos(ai), np.sin(ai), 0))
        h = bvh.ray_cast(Vector((0, 0, zi)) + d * .4, -d)[3]
        r.append(.4 - h)
    return np.array(r)


def esticada(Q, a):
    """Distância do centro, em cada ângulo, de uma correia esticada em volta dos pontos Q. Ela não entra nos vãos."""
    D = np.stack([np.cos(a), np.sin(a)], 1)
    apoio, cos = (Q @ D.T).max(0), D @ D.T
    return np.where(cos > .15, apoio[:, None] / np.maximum(cos, .15), 9).min(0)


class Volta:
    """O caminho do cinto em volta do corpo, por comprimento andado."""

    def __init__(self, bvh, n=160):
        a = np.linspace(0, 2 * np.pi, n, endpoint=False)
        altura = lambda r: CINTO['z_meio'] - CINTO['desce'] * r * np.cos(a)
        r = np.full(n, .09)
        for _ in range(3):
            r = raio_do_corpo(bvh, a, altura(r))
        o = np.linspace(-1, 1, 5) * CINTO['meia_larg']
        R = np.stack([raio_do_corpo(bvh, a, altura(r) + k) for k in o], 1)
        inclina = (R * o).sum(1) / (o ** 2).sum()
        for _ in range(12):
            inclina = (np.roll(inclina, 1) + 2 * inclina + np.roll(inclina, -1)) / 4
        # Uma saliência estreita, como a borda do corpete, entra um pouco no avesso do cinto em vez de afastá-lo.
        pontos = np.sort(R - inclina[:, None] * o, 1)
        cobre = np.maximum(pontos[:, -2], pontos[:, -1] - .7 * CINTO['grossa'])
        fora = np.stack([np.cos(a), np.sin(a), 0 * a], 1)
        r = esticada(fora[:, :2] * cobre[:, None], a)
        self.C = fora * r[:, None] + np.stack([0 * a, 0 * a, altura(r)], 1)
        self.T = normaliza(np.roll(self.C, -1, 0) - np.roll(self.C, 1, 0))
        B = fora * inclina[:, None] + (0, 0, 1)
        self.B = normaliza(B - self.T * (B * self.T).sum(1, keepdims=True))
        self.N = np.cross(self.T, self.B)
        self.s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([self.C, self.C[:1]]), axis=0), axis=1))]

    def em(self, s):
        """Centro, tangente, largura e normal no comprimento s."""
        pega = lambda Q: np.stack([np.interp(s, self.s, np.r_[Q[:, i], Q[0, i]]) for i in range(3)], -1)
        return pega(self.C), *(normaliza(pega(Q)) for Q in (self.T, self.B, self.N))

    def onde(self, f):
        """Comprimento do ponto em que f(C) é menor."""
        return self.s[np.argmin(f(self.C))]


# ---------- cinto ----------
def anel_fechado(nome, A, cortes=(0,), **k):
    """loft em que o último anel se liga ao primeiro. cortes: anéis onde a UV abre."""
    m, n = A.shape[:2]
    p = loft(nome, np.vstack([A, A[:1]]), **k)
    junto = lambda i: i % (m * n)
    costura = [(junto(a), junto(b)) for a, b in p.costura] + [(i * n + j, i * n + (j + 1) % n) for i in cortes for j in range(n)]
    return Peca(nome, p.V[:m * n], [tuple(map(junto, f)) for f in p.F], p.st, costura, p.tinta, p.dens, p.objeto, p.cor).para_fora()


def cinto(volta):
    n = 28
    c, _, B, N = volta.em(np.arange(n) / n * volta.s[-1])
    secao = np.array([(-1, -1.5), (-.97, .52), (-.76, 1), (.76, 1), (.97, .52), (1, -1.5)])
    A = c[:, None] + B[:, None] * secao[:, :1] * CINTO['meia_larg'] + N[:, None] * secao[:, 1:] * CINTO['grossa']
    # O avesso é aberto, mas os lados entram fundo no corpo: onde a correia passa por cima de um vão, não se vê nada.
    return anel_fechado('tira_cinto', A, (0, n // 2), fecha=False, tinta=tinta_cinto, cor=COR_CINTO)


def fivela(volta):
    c, T, B, N = volta.em(volta.onde(lambda C: np.abs(C[:, 0] - FIVELA['x']) + (C[:, 1] > 0)))
    a, b = FIVELA['meia']
    f = FIVELA['fio']
    k = FIVELA['canto']
    canto = np.array([(a, b - k), (a - k, b), (-a + k, b), (-a, b - k), (-a, -b + k), (-a + k, -b), (a - k, -b), (a, -b + k)])
    fora = normaliza(canto / (a, b))
    g = 2 * np.pi * np.arange(5) / 5 + np.pi / 2
    A = canto[:, None, :] + fora[:, None, :] * (np.cos(g) * f)[None, :, None]
    w = np.sin(g) * f + CINTO['grossa'] + .0006
    A = c + A[..., :1] * T + A[..., 1:] * B + w[None, :, None] * N
    quadro = anel_fechado('quadro', A, (0, 4), tinta=tinta_metal, cor=M.COR['metal'])
    y = CINTO['grossa']
    pino = mecha('pino', [c - T * a + N * (y + .0036), c + N * (y + .0032), c + T * a + N * (y + .0044)], .0025, .0025, N, n=3, volta=5, forma=2, ponta=(False, False), tinta=tinta_metal, cor=M.COR['metal'])
    return junta('tira_fivela', [quadro, pino])


def alca(volta, eixo, lado):
    """Laço de couro que abraça o cinto e a travessa. eixo: meio da travessa; lado: direção dela."""
    c, _, B, N = volta.em(volta.onde(lambda C: np.abs((C - eixo) @ lado) + (C[:, 1] > 0)))
    cima = normaliza(c - eixo - lado * ((c - eixo) @ lado))
    frente = np.cross(lado, cima)
    e = ALCA['meia_esp']
    g = np.linspace(0, 2 * np.pi, 24, endpoint=False)
    pts = [eixo + (np.cos(x) * cima + np.sin(x) * frente) * (TRAVESSA['raio'] + e * .8) for x in g]
    m, h = CINTO['meia_larg'] + e * .6, CINTO['grossa']
    pts += [c + B * x * m + N * y for x in (-.8, .8) for y in (-e, h + e * .8)] + [c + B * x * m + N * h * .4 for x in (-1, 1)]
    Q = np.array([((p - eixo) @ cima, (p - eixo) @ frente) for p in pts])
    meio = Q.mean(0)
    x = np.linspace(0, 2 * np.pi, 120, endpoint=False)
    P = meio + np.stack([np.cos(x), np.sin(x)], 1) * esticada(Q - meio, x)[:, None]
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([P, P[:1]]), axis=0), axis=1))]
    n = 12
    u = np.arange(n) / n * s[-1]
    P = np.stack([np.interp(u, s, np.r_[P[:, i], P[0, i]]) for i in (0, 1)], 1)
    T = normaliza(np.roll(P, -1, 0) - np.roll(P, 1, 0))
    fora = np.stack([T[:, 1], -T[:, 0]], 1)
    secao = np.array([(-1, -1), (-.82, 1), (.82, 1), (1, -1)])
    q = P[:, None] + fora[:, None] * secao[:, 1:] * e
    A = eixo + q[..., :1] * cima + q[..., 1:] * frente + secao[:, :1] * ALCA['meia_larg'] * lado
    return anel_fechado('tira_alca', A, (int(np.argmin(P[:, 1])),), tinta=tinta_alca, cor=M.COR['couro'])


# ---------- pôr no lugar ----------
def pose(pende):
    """Direções u, v, w no mundo. pende: graus que o alto recua para o corpo."""
    a, t, p = np.radians([VIRA, TOMBA, pende])
    fora, lado, cima = np.array((np.sin(a), -np.cos(a), 0)), np.array((np.cos(a), np.sin(a), 0)), np.array((0, 0, 1.))
    v, w = cima * np.cos(p) - fora * np.sin(p), fora * np.cos(p) + cima * np.sin(p)
    return np.stack([lado * np.cos(t) + v * np.sin(t), v * np.cos(t) - lado * np.sin(t), w])


def encosta(pecas, bvh):
    """Leva a lira ao quadril: acha a inclinação em que ela toca em cima e embaixo ao mesmo tempo."""
    V = np.vstack([p.V for p in pecas])
    V = V[V[:, 2] < 0]
    centro = np.array(M.LIRA['centro'])

    def folga(pende):
        R = pose(pende)
        achado = [bvh.ray_cast(Vector(q + R[2] * .2), Vector(-R[2]))[3] for q in V @ R + centro]
        vao = np.array([9 if h is None else h - .2 for h in achado])
        return R, vao[V[:, 1] > .02].min(), vao[V[:, 1] < -.02].min()
    lo, hi = 0., 40.
    for _ in range(12):
        meio = (lo + hi) / 2
        R, alto, baixo = folga(meio)
        lo, hi = (meio, hi) if alto > baixo else (lo, meio)
    centro = centro - (0, (min(alto, baixo) + APERTA) / R[2, 1], 0)
    for p in pecas:
        p.V = p.V @ R + centro
    return R, centro


# ---------- pintura ----------
def madeira(c, veio, quina=0., cor=MADEIRA):
    r = pintura_base(c, cor, MADEIRA_CLARA, MADEIRA_ESCURA, luz=.30, sombra=.70, mancha=.02)
    r = r * (1 + .06 * ruido(veio, 1))[:, None]
    return mistura(r, hexa(MADEIRA_CLARA) * 1.05, quina)


def tinta_arco(c):
    # s dá a volta na seção a partir das costas, um lado por sexto: costas, lado de fora do U, quina, frente, quina, lado de dentro.
    lado, ao_longo = 6 * c.s, c.t * 26
    quina = np.exp(-((np.abs(lado - 3.5) - .95) / .35) ** 2)
    r = madeira(c, np.stack([ao_longo, 1.5 * lado, 0 * lado], 1), .50 * quina)
    return dict(cor=mistura(r, hexa(MADEIRA_ESCURA), .92 * suave(1.35, 1.85, np.abs(lado - 3.5))), rug=.46)


def tinta_caixa(c):
    quina = suave(CAIXA['topo'] - .0045, CAIXA['topo'], c.t)
    return dict(cor=madeira(c, np.stack([c.s * 40, c.t * 190, 0 * c.s], 1), .45 * quina), rug=.48)


def tinta_entalhe(c):
    return dict(cor=madeira(c, c.P * 60, .35, MADEIRA_CLARA), rug=.44)


def tinta_travessa(c):
    m = c.dentro(.0152 - c.t)
    metal = tinta_metal(c)
    return dict(cor=mistura(madeira(c, c.P * 60, .3), metal['cor'], m), rug=mistura(.46, metal['rug'], m), metal=m)


def tinta_metal(c):
    return dict(cor=pintura_base(c, M.COR['metal'], '#E2BE82', '#6E4D22'), rug=M.RUG['metal'], metal=1.)


def tinta_corda(c):
    return dict(cor=pintura_base(c, M.COR['corda'], '#FFFBF0', '#B9A98A', luz=.8, sombra=.30), rug=.40)


def tinta_cinto(c):
    """Couro tingido da cor do vestido, com as duas quinas gastas."""
    r = pintura_base(c, COR_CINTO, COR_CINTO_CLARA, M.COR['vestido_escuro'], luz=.40, sombra=.70, mancha=.03, freq=22)
    return dict(cor=mistura(r, hexa(COR_CINTO_CLARA), .75 * np.exp(-((np.abs(c.s - .5) - .16) / .06) ** 2)), rug=M.RUG['couro'])


def tinta_alca(c):
    r = pintura_base(c, M.COR['couro'], M.COR['couro_claro'], M.COR['couro_escuro'], luz=.40, sombra=.70, mancha=.03, freq=22)
    return dict(cor=mistura(r, hexa(M.COR['couro_claro']), .35), rug=M.RUG['couro'])


def construir():
    L = linha_do_arco()
    lira = [arco(L), caixa(L), entalhe(), travessa(), cordas(), junta('lira_olhos', [olho(-1), olho(1)])]
    corpo = corpo_vestido()
    volta = Volta(junta('corpo', corpo).bvh())
    tira = [cinto(volta), fivela(volta)]
    R, centro = encosta(lira, junta('corpo', corpo + tira[:1]).bvh())
    tira.append(alca(volta, np.array((0, TRAVESSA['v'], 0)) @ R + centro, R[0]))
    # O cinto fica com o corpo, para dobrar com ele. A lira e o laço vão juntos para a mão, ou somem.
    for p in lira + tira[2:]:
        p.objeto = 'IrisLira'
    for p in lira + tira:
        p.dens = 1.2
    return lira + tira
