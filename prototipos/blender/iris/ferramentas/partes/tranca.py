"""Trança grossa por cima do ombro direito dela (-X), com amarra de couro e tufo na ponta.

São três mechas de verdade, cada uma num oito achatado (senoide na largura, senoide dobrada na profundidade).
O passo da trança é contado em gomos: em 0, 1, 2... um gomo passa pela frente, um de cada lado, e cada mecha volta à frente a cada três.
"""
from atelie import *
import medidas as M

# ---------- eixo da trança ----------
EIXO = np.array([  # z, x, y
    (.430, -.1000, -.066), (.505, -.1000, -.066), (.530, -.1025, -.064), (.555, -.1035, -.058), (.580, -.1040, -.050), (.600, -.1035, -.042), (.620, -.1080, -.033), (.640, -.119, -.022), (.660, -.132, -.012)])
FRENTE = (-.46, -1., 0)   # a trança olha um pouco para fora: encaixa no vão entre o peito e o braço
GOMO_Z = ((-1, 0, 1, 2, 3, 4, 5, 6), (.644, .621, .598, .575, .552, .531, .513, .497))    # altura do meio de cada gomo
FIM = 5.4                # onde as mechas somem dentro da amarra, em gomos
# Em gomos: afastamento do eixo na largura e na profundidade; meia largura e meia espessura da mecha.
PASSO = (-1, 1, 2, 3, 4, 5, 5.4)
AFASTA_LADO = curva(PASSO, (.0290, .0285, .0275, .0250, .0190, .0100, .0040))
AFASTA_FRENTE = curva(PASSO, (.0085, .0085, .0085, .0080, .0070, .0045, .0025))
MEIA_LARG = curva(PASSO, (.0250, .0245, .0240, .0220, .0185, .0130, .0095))
MEIA_ESP = curva(PASSO, (.0140, .0140, .0135, .0130, .0120, .0100, .0085))
SOBE = .006              # os gomos do lado do pescoço sobem isto, para formar o V com os de fora
# Mecha: gomo em que ela passa na frente pela primeira vez, onde a trança começa a mandar nela, e a raiz, que nasce rente ao cabelo.
# Raiz: x, y, z, meia largura, meia espessura, para onde a face larga olha (x, y, z), fase.
MECHAS = (
    (0, .40, ((-.166, .022, .750, .022, .006, -.6, -.8, 0, -.32), (-.167, .013, .700, .034, .010, -.7, -.7, 0, -.24), (-.157, -.003, .660, .036, .013, -.7, -.7, .1, -.13), (-.135, -.030, .625, .029, .014, -.6, -.8, .1, .0))),
    (1, .55, ((-.092, .022, .655, .012, .010, .1, -1, .6, -.5), (-.082, .002, .640, .018, .012, .1, -1, .6, -.35), (-.074, -.018, .624, .022, .014, .1, -1, .4, -.18))),
    (2, 1.45, ((-.136, .045, .655, .010, .006, -1, -.1, .2, -.40), (-.144, .022, .628, .017, .010, -1, -.3, .2, -.34), (-.145, -.004, .606, .022, .012, -.9, -.5, .2, -.26))),
)
ANEIS = 22
SECAO = np.radians((0, 36, 72, 108, 180, 252, 288, 324))      # a frente da mecha leva mais pontos que o lado escondido

# ---------- amarra e tufo ----------
AMARRA_Z = .5015
AMARRA_PERFIL = ((-.0090, .0135), (-.0083, .0168), (-.0047, .0187), (-.0013, .0170), (0, .0150), (.0013, .0170), (.0047, .0187), (.0083, .0168), (.0090, .0135))    # ao longo do eixo; raio
AMARRA_CHATA, AMARRA_TORTA = .94, .0022      # espessura sobre a largura; quanto as voltas de couro sobem de um lado
# Tufo: pontos a partir do centro da amarra (lado, frente, altura), meia largura, meia espessura, para onde a face larga olha.
TUFO = (
    ((-.004, .000, .002), (-.0150, .000, -.026), (-.0185, .002, -.056), .0120, .0135, (-1, -.3)),
    ((.004, .000, .002), (.0140, .000, -.024), (.0170, .001, -.048), .0115, .0135, (1, -.3)),
    ((0, -.004, .002), (-.0015, -.0095, -.028), (.0095, -.008, -.071), .0170, .0115, (0, -1)),
    ((0, .004, .002), (.001, .0095, -.028), (-.0045, .006, -.060), .0160, .0105, (0, 1)),
)


def fios(c, meio, escuro, risco):
    """Tinta de cabelo: meio clareia de leve o centro da mecha, escuro vai de 0 a 1, risco é o sulco raso ao longo dela."""
    r = pintura_base(c, M.COR['cabelo'], M.COR['cabelo_claro'], M.COR['cabelo_escuro'], luz=.10, sombra=.70)
    r = mistura(r, hexa(M.COR['cabelo_claro']), .16 * meio)
    r = mistura(r, hexa(M.COR['cabelo_escuro']), np.clip(.55 * escuro + .22 * risco, 0, 1))
    return dict(cor=r, rug=M.RUG['cabelo'] + .20, alt=-.0009 * risco)


def riscos(s, *onde):
    return sum(np.exp(-((s - x) / .014) ** 2) for x in onde)


def tinta_trancada(c):
    s = c.s + .02 * ruido(c.P, 40)
    d = c.t - np.round(c.t)
    meio = np.exp(-((s - .5) / .17) ** 2)
    escuro = np.maximum(suave(.03, .24, d), suave(-.32, -.50, d))
    # Cada gomo tem um risco comprido de um lado e um curto do outro, que somem antes do cruzamento.
    risco = (riscos(s, .40) * suave(.24, .10, d) + riscos(s, .585) * suave(.12, .0, d)) * suave(-.34, -.20, d)
    return fios(c, meio * suave(.24, 0, np.abs(d)), np.maximum(escuro, suave(.12, .28, np.abs(s - .5)) * .8), risco)


def tinta_ponta(c):
    s = c.s + .012 * ruido(c.P, 40)
    return fios(c, np.exp(-((s - .5) / .17) ** 2) * suave(.3, 0, np.abs(c.t - .42)), np.maximum(suave(.24, .06, c.t), .4 * suave(.17, .30, np.abs(s - .5))), riscos(s, .42, .60) * suave(.02, .15, c.t) * suave(.8, .5, c.t))


def tinta_amarra(c):
    volta = np.abs(np.sin(c.t * 2 * np.pi))
    r = pintura_base(c, M.COR['couro'], M.COR['couro_claro'], M.COR['couro_escuro'], luz=.5, sombra=.6, mancha=.05, freq=60)
    r = mistura(r, hexa(M.COR['couro_claro']), .35 * volta ** 2)
    r = mistura(r, hexa(M.COR['couro_escuro']), .75 * suave(.55, .1, volta))
    return dict(cor=r, rug=M.RUG['couro'])


def eixo(z):
    """Centro da trança na altura dada, com a direção do lado (+X) e a da frente."""
    zs = np.linspace(.42, .665, 160)
    c = np.column_stack([curva(EIXO[:, 0], EIXO[:, 1:])(zs), zs])
    t = normaliza(np.gradient(c, axis=0))
    n = normaliza(np.array(FRENTE) - t * (t @ np.array(FRENTE))[:, None])
    b = np.cross(t, n)
    v = lambda q: np.stack([np.interp(z, zs, q[:, k]) for k in range(3)], -1)
    return v(c), v(b), v(n)


def mecha_trancada(i, primeiro, comeca, raiz):
    passo = np.arange(comeca, FIM + .01, .25)
    # 315 graus é o meio do gomo da esquerda da foto (-X) e 135 o do outro lado.
    ang = np.radians((315 if primeiro % 2 == 0 else 135) + 60 * (passo - primeiro))
    c, b, n = eixo(curva(*GOMO_Z)(passo))
    pos = c + b * (AFASTA_LADO(passo) * np.sin(ang))[:, None] - n * (AFASTA_FRENTE(passo) * np.sin(2 * ang))[:, None]
    pos[:, 2] += SOBE * np.sin(ang)
    cima = normaliza(n + b * (.5 * np.sin(ang))[:, None])
    # Gorda na borda de fora, fina onde mergulha no cruzamento: é o que dá o gomo em gota.
    gota = np.cos(ang - np.radians(116)) ** 2
    tr = np.column_stack([pos, MEIA_LARG(passo) * (.68 + .32 * gota), MEIA_ESP(passo) * (.72 + .28 * gota), cima * .01, np.where(passo < 4.8, 1 + 2.2 * gota, 1) * .001, (passo - primeiro) / 3 * .001])
    # Direção, peso e fase entram pequenos, para não contarem como distância na trilha.
    r = np.array(raiz) * (1, 1, 1, 1, 1, .01, .01, .01, .001)
    fino = trilha(np.vstack([np.insert(r, 8, .0009, axis=1), tr]), 400)
    # Mais anéis onde a mecha dobra na borda, que é o que aparece na silhueta.
    peso = np.cumsum(fino[:, 8])
    fino = fino[np.interp(np.linspace(peso[0], peso[-1], ANEIS), peso, np.arange(400)).round().astype(int)]
    C = fino[:, :3]
    _, B, N = quadros(C, normaliza(fino[:, 5:8]))
    A = C[:, None] + B[:, None] * (np.sin(SECAO)[None] * fino[:, 3:4])[..., None] + N[:, None] * (np.cos(SECAO)[None] * fino[:, 4:5])[..., None]
    p = loft(f'mecha{i}', A, (True, True), corte=len(SECAO) // 2)
    # A tinta recebe a fase no lugar do comprimento: inteiro é o meio do gomo, e a frente da mecha fica em s = 0,5.
    q = np.r_[np.repeat(fino[:, 9] * 1000, len(SECAO)), fino[0, 9] * 1000, fino[-1, 9] * 1000]
    p.st[:, 1] = q[p.L]
    return p


def amarra():
    c, b, n = eixo(np.array([AMARRA_Z]))
    t = np.cross(b, n)
    a = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    A = [c + b * (r * np.cos(a))[:, None] + n * (r * AMARRA_CHATA * np.sin(a))[:, None] + t * (s + AMARRA_TORTA * np.cos(a))[:, None] for s, r in AMARRA_PERFIL]
    return loft('tranca_amarra', A, (True, True), tinta=tinta_amarra, dens=1.2, cor=M.COR['couro'])


def tufo():
    c = eixo(np.array([AMARRA_Z]))[0][0]
    ms = []
    for i, (p0, p1, p2, w, h, olha) in enumerate(TUFO):
        ms.append(mecha(f'ponta{i}', [c + p0, c + p1, c + p2], [(0, w * .4), (.18, w * .58), (.46, w), (.76, w * .70), (1, .002)], [(0, h * .4), (.18, h * .58), (.46, h), (.76, h * .74), (1, .002)], (*olha, 0), n=6, volta=7, forma=1.9))
    return junta('tranca_ponta', ms, tinta=tinta_ponta, dens=1.2, cor=M.COR['cabelo'])


def construir():
    ms = [mecha_trancada(i, *m) for i, m in enumerate(MECHAS)]
    return [junta('tranca', ms, tinta=tinta_trancada, dens=1.2, cor=M.COR['cabelo']), amarra(), tufo()]
