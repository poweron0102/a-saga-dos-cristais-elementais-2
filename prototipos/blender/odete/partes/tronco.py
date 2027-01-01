"""Vestido até a cintura, gola redonda, pescoço, mangas bufantes e punhos de pano."""
from atelie import *
import medidas as M
from partes.placa import placa

COLUNAS = 28
PESCOCO = [(.530, .0400, -.0600, .0260), (.548, .0390, -.0600, .0240), (.565, .0390, -.0620, .0240), (.585, .0420, -.0660, .0280)]
# Manga E: contorno visto de frente (x e z de fora, x e z de dentro), y do meio, meia fundura e quanto as pregas aparecem.
MANGA = np.array([
    (.0560, .5300, .0600, .4700, .0060, .0400, 0), (.0800, .5385, .0790, .4600, .0060, .0480, .10), (.0930, .5440, .0850, .4500, .0060, .0545, .35), (.1130, .5480, .0900, .4420, .0060, .0600, .45), (.1350, .5450, .0945, .4365, .0060, .0635, .40),
    (.1560, .5340, .0985, .4325, .0060, .0645, .35), (.1720, .5160, .1025, .4300, .0060, .0630, .45), (.1795, .4980, .1070, .4280, .0060, .0595, .70), (.1795, .4850, .1120, .4270, .0060, .0530, .9), (.1725, .4760, .1200, .4320, .0060, .0430, .4)])
PREGAS, PREGA_FUNDO = 7, .0052
# Punho: distância ao longo do braço a partir do centro, e quanto sai do raio. Do avesso de cima ao avesso de baixo.
PUNHO = [(-.0125, -.0085), (-.0130, -.0010), (-.0100, .0022), (0., .0030), (.0095, .0024), (.0125, -.0004), (.0118, -.0050), (.0020, -.0080)]
# Gola: volta de fora, da frente do meio até as costas do meio.
GOLA_FORA = [(.0020, -.0800, .5170), (.0170, -.0900, .4980), (.0370, -.0920, .4910), (.0590, -.0800, .4990), (.0730, -.0520, .5170), (.0780, -.0150, .5330), (.0740, .0220, .5340), (.0550, .0480, .5240), (.0280, .0590, .5180), (0, .0610, .5160)]
GOLA_DENTRO = [(.0010, -.0665, .5310), (.0120, -.0655, .5330), (.0230, -.0610, .5390), (.0330, -.0520, .5460), (.0395, -.0380, .5520), (.0420, -.0180, .5560), (.0400, .0020, .5590), (.0310, .0170, .5610), (.0160, .0250, .5620), (0, .0270, .5620)]
GOLA_ESP = .0038


def corpo():
    a = np.linspace(0, 2 * np.pi, COLUNAS, endpoint=False) + np.pi / 2
    p = loft('vestido', [M.anel_inclinado(m, a) for m in M.TRONCO], (True, True), tinta=tinta_vestido, dens=.7, cor=M.COR['vestido'])
    return p


def pescoco():
    a = np.linspace(0, 2 * np.pi, 16, endpoint=False) + np.pi / 2
    return loft('pescoco', [np.c_[M.anel(w, f, b, a, 2.), np.full(16, z)] for z, w, f, b in PESCOCO], tinta=tinta_pescoco, dens=.6, cor=M.COR['pele'])


def eixo():
    T = normaliza(np.array(M.BRACO['pulso']) - np.array(M.BRACO['cotovelo']))
    L = np.array((0, -1., 0))
    return np.array(M.PUNHO['c']), T, L, np.cross(L, T) * np.sign(np.cross(L, T)[0])


def manga():
    n = 4 * PREGAS
    a = np.arange(n) * 2 * np.pi / n
    a = a + .09 * np.sin(2 * a + .8)
    onda = np.tile([1., .4, -1., .4], PREGAS)
    T = curva(np.arange(len(MANGA)), MANGA)(np.r_[0, 1, np.linspace(2, 9, 11)])
    fora, dentro = np.stack([T[:, 0], T[:, 4], T[:, 1]], 1), np.stack([T[:, 2], T[:, 4], T[:, 3]], 1)
    meio, meia, fund, prega = (fora + dentro) / 2, (fora - dentro) / 2, T[:, 5:6], T[:, 6:]
    sai = 1 + PREGA_FUNDO * prega * onda / fund
    A = meio[:, None] + meia[:, None] * (np.cos(a) * sai)[..., None] - (0, 1, 0) * (np.sin(a) * fund * sai)[..., None]
    c, T, L, N = eixo()
    fecho = c - T * .004 + (N * np.cos(a)[:, None] * .036 + L * np.sin(a)[:, None] * .040)
    A = np.concatenate([A, fecho[None]])
    p = loft('manga_E', A, (True, True), corte=n // 2, tinta=tinta_manga, dens=.8, cor=M.COR['vestido_claro'])
    m = np.stack([np.tile(onda, (len(A), 1)), np.repeat(np.arange(len(A))[:, None], n, 1)], -1).reshape(-1, 2)
    p.st = np.vstack([m, [(0, 0), (0, len(A) - 1)]])[p.L]
    return p


def punho():
    c, T, L, N = eixo()
    a = np.linspace(0, 2 * np.pi, 24, endpoint=False)
    rn, rl = M.PUNHO['raio']
    A = [c + T * d + N * (np.cos(a) * (rn + s))[:, None] + L * (np.sin(a) * (rl + s))[:, None] for d, s in PUNHO]
    p = loft('punho_E', A, corte=12, tinta=tinta_creme, dens=.8, cor=M.COR['creme'])
    return p if p.volume() > 0 else p.virar()


def gola(corpos):
    n = 16
    f, d = trilha(GOLA_FORA, n), trilha(GOLA_DENTRO, n)
    f, d = (np.vstack([q, q[-2::-1] * (-1, 1, 1)]) for q in (f, d))
    G = np.array([d + (f - d) * t + (0, 0, .0045 * np.sin(np.pi * t ** .8)) for t in (0, .22, .5, .78, 1.)])
    bvh = junta('b', corpos).bvh()
    # Só o afastamento do corpo é alisado: o recorte redondo da gola não encolhe.
    d = np.zeros_like(G)
    for _ in range(30):
        d = empurra((G + d).reshape(-1, 3), bvh, GOLA_ESP + .0050).reshape(G.shape) - G
        e = np.pad(d, ((1, 1), (1, 1), (0, 0)), mode='edge')
        d = .4 * d + .15 * (e[:-2, 1:-1] + e[2:, 1:-1] + e[1:-1, :-2] + e[1:-1, 2:])
        d[0] = 0
        d[:, 0, 0] = d[:, -1, 0] = 0
    for _ in range(5):
        e = np.pad(d, ((1, 1), (1, 1), (0, 0)), mode='edge')
        d[1:, 1:-1] = (.4 * d + .15 * (e[:-2, 1:-1] + e[2:, 1:-1] + e[1:-1, :-2] + e[1:-1, 2:]))[1:, 1:-1]
    G = G + d
    return placa('gola', G, GOLA_ESP, para=(0, 0, 1), tinta=tinta_creme, dens=.9, cor=M.COR['creme'])


# ---------- pintura ----------
def pano(c, clara=False, luz=.35, sombra=.65):
    k = M.COR
    return pintura_base(c, mistura(hexa(k['vestido']), hexa(k['vestido_claro']), .7 if clara else .35), k['vestido_claro'], k['vestido_escuro'], luz=luz, sombra=sombra)


def tinta_vestido(c):
    return dict(cor=pano(c), rug=M.RUG['pano'])


def tinta_manga(c):
    fim = suave(8.0, 12., c.t) + suave(2.4, .8, c.t)
    vale = suave(.2, -1., c.s) * np.clip(fim, 0, 1)
    r = mistura(pano(c, True), hexa(M.COR['vestido_escuro']), .55 * vale + .25 * suave(-.1, -.9, c.N[:, 2]))
    return dict(cor=r, rug=M.RUG['pano'])


def tinta_creme(c):
    r = pintura_base(c, M.COR['creme'], M.COR['creme_claro'], M.COR['creme_escuro'], luz=.45, sombra=.60)
    return dict(cor=r, rug=M.RUG['pano'])


def tinta_pescoco(c):
    r = pintura_base(c, M.COR['pele'], M.COR['pele_clara'], M.COR['pele_sombra'], luz=.2, sombra=.5, mancha=.012)
    return dict(cor=mistura(r, hexa(M.COR['pele_sombra']), .45), rug=M.RUG['pele'])


def construir():
    from partes import avental
    c, m, p = corpo(), manga(), punho()
    return [c, pescoco(), gola([c, avental.peitilho()]), m, p, m.espelho(), p.espelho()]
