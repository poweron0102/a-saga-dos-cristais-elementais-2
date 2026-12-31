"""Avental de couro: peitilho, faixa da cintura, saia solta à frente das pernas, alças que cruzam nas costas, botões e laço."""
from atelie import *
import medidas as M
from partes.placa import placa, tira
from partes import tronco

ESP = .0042                    # meia espessura do couro
COLUNAS = 13
# Peitilho: z, meia largura, y do meio, y mínimo da beira.
PEITILHO = np.array([(.5560, .0680, -.0880, -.052), (.5450, .0705, -.0945, -.055), (.5250, .0740, -.1015, -.058), (.5050, .0765, -.1040, -.060), (.4800, .0800, -.1015, -.058), (.4550, .0840, -.0960, -.054), (.4280, .0870, -.0930, -.050)])
FOLGA = .0075                  # do meio do couro até a regata ou a calça
# Faixa: contorno (meia largura, frente, costas) e perfil (z, quanto sai).
FAIXA = (.0945, -.1015, .0590)
FAIXA_PERFIL = [(.4110, -.0100), (.4075, -.0025), (.4110, .0020), (.4230, .0034), (.4350, .0020), (.4385, -.0025), (.4350, -.0100)]
BARRA_CENTRO, BARRA_LADO = .2240, .2380      # altura da barra no meio e nas pontas
LINHAS = (0, .07, .20, .36, .54, .72, .88, 1.)       # da cintura à barra
# Pregas que saem da faixa: coluna (-1 a 1), quanto anda para o meio até sumir, onde some (fração) e profundidade.
PREGAS = [(-.78, .10, .42, .0042), (-.52, .22, .55, .0036), (-.12, .05, .30, .0022), (.50, -.20, .50, .0038), (.80, -.12, .46, .0042)]
# Alça E: x na ponta da frente, no ombro, no cruzamento e na ponta de trás, e o ângulo (graus em volta do eixo x, de trás do peitilho até a cintura).
ALCA = dict(x=(.0560, .0580, .0600, .0000, -.0720), graus=(-36, 0, 88, 164, 246), meia_larg=.0125, meia_esp=.0030, centro_z=.500, frente=.032)
BOTAO = dict(raio=.0078, alto=.0046, da_ponta=.0145)
LACO = (0., .0690, .4235)      # centro do nó


def _elipse(W, F, B, a, exp):
    e = 2 / exp
    c, s = np.cos(a), np.sin(a)
    return np.stack([W * np.sign(c) * np.abs(c) ** e, (F + B) / 2 + (B - F) / 2 * np.sign(s) * np.abs(s) ** e], -1)


def _frente_do_corpo(tab, exp, x, z):
    """y da frente de um corpo da tabela (z, meia largura, frente, costas) em x."""
    w, f, b = np.moveaxis(curva(tab[:, 0], tab[:, 1:])(z), -1, 0)
    q = np.clip(np.abs(x) / w, 0, .995)
    return (f + b) / 2 - (b - f) / 2 * (1 - q ** exp) ** (1 / exp)


def _frente_da_perna(x, z):
    x0, x1, f, b = np.moveaxis(curva(M.CANELA[:, 0], M.CANELA[:, 1:])(z), -1, 0)
    q = np.clip(np.abs((np.abs(x) - (x0 + x1) / 2) / ((x1 - x0) / 2)), 0, .995)
    return (f + b) / 2 - (b - f) / 2 * (1 - q ** 2.35) ** (1 / 2.35)


def peitilho():
    u = np.linspace(-1, 1, COLUNAS)
    z, W, F, E = (q[:, None] for q in PEITILHO.T)
    x = W * u
    zz = np.broadcast_to(z + .002 * u ** 2 * (z > .55), x.shape)
    y = F + (E - F) * np.abs(u) ** 2.6
    y = np.minimum(y, _frente_do_corpo(M.TRONCO, 2.2, x, np.minimum(zz, .559)) - FOLGA)
    return placa('avental_peito', np.stack([x, y, zz], -1), ESP, para=(0, -1, 0), tinta=tinta_couro((.0, .0)), dens=.9, cor=M.COR['avental'])


def faixa():
    a = np.linspace(0, 2 * np.pi, 32, endpoint=False) + np.pi / 2
    A = []
    for z, s in FAIXA_PERFIL:
        xy = _elipse(FAIXA[0] + s, FAIXA[1] - s, FAIXA[2] + s, a, 2.3)
        A.append(np.concatenate([xy, np.full((32, 1), z)], 1))
    p = loft('avental_faixa', A, tinta=tinta_faixa, dens=.9, cor=M.COR['avental'])
    return p


def pregas(u, t):
    f = 0.
    for c, anda, fim, prof in PREGAS:
        d = (u - c - anda * t / fim) / (.075 + .06 * t / fim)
        f = f + prof * suave(fim, .02, t) * (np.exp(-d ** 2) - .5 * np.exp(-((np.abs(d) - 1.8) / .8) ** 2))
    return f


def saia():
    u, t = np.meshgrid(np.linspace(-1, 1, COLUNAS + 4), LINHAS)
    z = mistura(.4240, BARRA_CENTRO + (BARRA_LADO - BARRA_CENTRO) * np.abs(u) ** 1.7, t)
    W, F, E = np.moveaxis(curva(M.AVENTAL_SAIA[:, 0], M.AVENTAL_SAIA[:, 1:])(z), -1, 0)
    x = W * u
    y = F + ESP + (E - F) * np.abs(u) ** 2.5 + .0075 * suave(.12, 0, t)             # entra por baixo da faixa
    # À frente do quadril e, mais embaixo, da coxa. Da cintura para baixo o pano só pode ir para a frente, senão a beira faria um degrau.
    quadril = _frente_do_corpo(M.CALCA, 2.3, x, np.clip(z, .284, .425))
    limite = np.minimum.accumulate(np.minimum(quadril, np.where(z < .275, _frente_da_perna(x, np.clip(z, .20, .262)), 1.)) - FOLGA, axis=0)
    for _ in range(3):
        limite[1:-1] = np.minimum(limite[1:-1], (limite[:-2] + limite[2:]) / 2)
    y = np.minimum(y, limite)
    y = y + pregas(u, t) + .0022 * np.sin(u * 7.5 + .6) * t ** 2          # a barra ondula de leve
    return placa('avental_saia', np.stack([x, y, z], -1), ESP, para=(0, -1, 0), tinta=tinta_couro((1., 1.)), dens=.9, cor=M.COR['avental'])


# ---------- alças ----------
def alca(corpo, lado, sobe):
    """Tira que assenta no corpo, medida com raios em volta do eixo x. sobe: quanto passa por cima da outra no cruzamento."""
    A = ALCA
    g = np.radians(np.linspace(A['graus'][0], A['graus'][-1], 80))
    ini = np.arctan2(A['frente'], .095)                 # a ponta da frente fica nesta altura acima do centro
    g = np.linspace(ini, np.radians(A['graus'][-1]), 80)
    xs = curva(np.radians([np.degrees(ini), 55, 90, 163, A['graus'][-1]]), A['x'])(g)
    O = np.stack([xs, 0 * g, np.full(80, A['centro_z'])], 1)
    D = np.stack([0 * g, -np.cos(g), np.sin(g)], 1)
    desvio = np.linspace(-.85, .85, 5) * A['meia_larg']
    R = np.array([[.3 - corpo.ray_cast(Vector(O[i] + (d, 0, 0) + D[i] * .3), Vector(-D[i]))[3] for d in desvio] for i in range(80)])

    def alisa(r, vezes):
        for _ in range(vezes):
            e = np.pad(r, 1, mode='edge')
            r = (e[:-2] + 2 * r + e[2:]) / 4
        return r
    inclina = alisa((R * desvio).sum(1) / (desvio ** 2).sum(), 30)
    cobre = (R - inclina[:, None] * desvio).max(1)
    raio = cobre
    for _ in range(6):
        raio = np.maximum(alisa(raio, 10), cobre)
    raio = alisa(raio, 6) + A['meia_esp'] * .75 + sobe * np.exp(-((g - np.radians(163)) / .28) ** 2)
    C = O + D * raio[:, None]
    L = normaliza(np.array([1., 0, 0]) + D * inclina[:, None])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    q = np.r_[0, .004, np.linspace(.018, s[-1], 11)]
    pega = lambda Q: np.stack([np.interp(q, s, Q[:, k]) for k in range(3)], 1)
    c, T = pega(C), pega(normaliza(np.gradient(C, axis=0)))
    B = pega(L)
    B = normaliza(B - T * (B * T).sum(1, keepdims=True))
    w = A['meia_larg'] * np.r_[.90, 1., np.ones(11)]
    G = c[:, None] + B[:, None] * (w[:, None] * np.array([-1, 0, 1.]))[..., None]
    N = np.cross(B, T)
    N *= np.sign((N * (c - (0, 0, .5))).sum(1))[:, None]
    p = placa('alca', G * (lado, 1, 1), A['meia_esp'], para=None, tinta=tinta_alca, cor=M.COR['avental'])
    k = np.array([np.interp(BOTAO['da_ponta'], q, v) for v in c.T])
    n, b = (normaliza(np.array([np.interp(BOTAO['da_ponta'], q, v) for v in Q.T])) for Q in (N, B))
    return p, botao(k + n * A['meia_esp'], n, b, lado)


def botao(c, n, b, lado):
    d = np.cross(n, b)
    a = np.linspace(0, 2 * np.pi, 14, endpoint=False)
    roda = b * np.cos(a)[:, None] + d * np.sin(a)[:, None]
    h = BOTAO['alto']
    A = [c + roda * BOTAO['raio'] * r + n * z for r, z in ((1., -.002), (1., h * .55), (.88, h), (.70, h), (.60, h * .62))]
    return loft('botao', np.array(A) * (lado, 1, 1), (True, True), tinta=tinta_botao, dens=1.4, cor=M.COR['botao'])


# ---------- laço ----------
def laco():
    c = np.array(LACO)
    ps = []
    for lado in (1, -1):
        cai = .003 * (lado < 0)
        pts = np.array([(.004, .000, .003), (.026, .008, .0035 - cai), (.050, .010, -.008 - cai), (.056, .008, -.023 - cai), (.044, .006, -.034 - cai), (.024, .007, -.024 - cai), (.004, .001, -.005)])
        meio = np.array((.036, 0, -.015 - cai))
        fora = normaliza((pts - meio) * (1, 0, 1)) + (0, .42, 0)
        G = tira(c + pts * (lado, 1, 1), [(0, .0045), (.25, .0085), (.55, .0098), (.8, .0082), (1, .0045)], normaliza(fora) * (lado, 1, 1), 13, 3, .0012)
        ps.append(placa('alca_do_laco', G, .0024, tinta=tinta_tira, cor=M.COR['avental']))
        pts = [(.003, .001, -.004), (.010, .013, -.030), (.0195, .0195, -.060), (.024 - 2 * cai, .0200, -.084 - 2 * cai)]
        G = tira(c + np.array(pts) * (lado, 1, 1), [(0, .0055), (.3, .0095), (1, .0112)], (0, 1, .1), 7, 3, .0012)
        ps.append(placa('ponta_do_laco', G, .0024, para=(0, 1, 0), tinta=tinta_tira, cor=M.COR['avental']))
    k = np.radians(np.linspace(-75, 75, 6))
    a = np.linspace(0, 2 * np.pi, 10, endpoint=False)
    A = [c + (0, .006, 0) + np.stack([.0125 * np.cos(a) * np.cos(q) ** .6, .0085 * np.sin(a) * np.cos(q) ** .6, np.full(10, .0140 * np.sin(q))], 1) for q in k]
    ps.append(loft('no', A, (True, True)))
    return junta('avental_laco', ps, tinta=tinta_tira, dens=1., cor=M.COR['avental'])


# ---------- pintura ----------
def couro(c, claro=0., escuro=0.):
    r = pintura_base(c, M.COR['avental'], M.COR['avental_claro'], M.COR['avental_escuro'], luz=.40, sombra=.70, mancha=.035, freq=20)
    r = mistura(r, hexa(M.COR['avental_claro']), .55 * np.clip(claro, 0, 1))
    return mistura(r, hexa(M.COR['avental_escuro']), .85 * np.clip(escuro, 0, 1))


def tinta_couro(tipo):
    def tinta(c):
        avesso = c.t > 5
        u, t = 2 * c.s - 1, c.t % 10
        # Pesponto: um sulco fino rente à beira.
        larg, alto = (.100, .200) if tipo[0] else (.078, .130)
        lados = (1 - np.abs(u)) * larg
        fim = (1 - t) * alto if tipo[0] else t * alto
        d = np.minimum(lados, fim) - .0085
        pesponto = suave(.0014, .0003, np.abs(d)) * ~avesso
        f = pregas(u, t) if tipo[0] else 0 * u
        esc = np.maximum.reduce([.75 * pesponto, 1.0 * np.clip(f / .0060, 0, 1), .5 * suave(.10, .0, t) if tipo[0] else .45 * suave(.80, 1., t), .8 * avesso])
        cla = np.maximum(np.clip(-f / .0018, 0, 1) * .6, .5 * suave(.0045, .0010, np.minimum(lados, fim)))
        if not tipo[0]:
            cla = np.maximum(cla, .5 * np.exp(-((t - .38) / .16) ** 2 - (u / .8) ** 4))
        # Uso: marcas claras e fuligem leve no colo do avental.
        suja = suave(.25, .75, ruido(c.P, 26, 4)) * (.14 if tipo[0] else .08) * ~avesso
        return dict(cor=mistura(couro(c, cla, esc), hexa(M.COR['avental_escuro']), suja), rug=M.RUG['couro'] + .08, alt=-.0009 * pesponto)
    return tinta


def tinta_faixa(c):
    a = c.s * 2 * np.pi
    onda = np.sin((c.z - .423) * 420 + 1.4 * np.sin(a * 3) + 2.) ** 6 * suave(.2, .7, np.abs(np.sin(a * 2.5 + .4)))
    return dict(cor=couro(c, .30, .60 * onda), rug=M.RUG['couro'] + .08, alt=-.0009 * onda)


def tinta_alca(c):
    beira = 1 - np.abs(2 * c.s - 1)
    risco = np.exp(-((beira - .26) / .07) ** 2) * (c.t < 5)
    return dict(cor=couro(c, .35 * suave(.5, 1, beira), .55 * risco + .6 * (c.t > 5)), rug=M.RUG['couro'] + .08, alt=-.0008 * risco)


def tinta_tira(c):
    return dict(cor=couro(c, .30, .45 * (c.t > 5)), rug=M.RUG['couro'] + .08)


def tinta_botao(c):
    r = pintura_base(c, M.COR['botao'], '#DDBE7E', '#5E4622', sombra=.7)
    return dict(cor=mistura(r, hexa('#5E4622'), .5 * np.exp(-((c.t - .72) / .07) ** 2)), rug=M.RUG['metal'], metal=1.)


def construir():
    peito = peitilho()
    corpo = junta('corpo', [tronco.regata(), peito]).bvh()
    pe, be = alca(corpo, 1, 0.)
    pd, bd = alca(corpo, -1, .0085)
    for p, n in ((pe, 'avental_alca_E'), (pd, 'avental_alca_D'), (be, 'botao_E'), (bd, 'botao_D')):
        p.nome = n
    return [peito, saia(), faixa(), pe, pd, be, bd, laco()]
