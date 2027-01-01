"""Dá vida ao rosto da Faísca: pálpebras, olhar, sobrancelhas e uma boca de bicho que abre.

rosto_faisca.py -- <pasta> [formas ...]    lê ../faisca.blend e grava <pasta>/rosto.blend e as folhas rosto_N.png

A malha parada é a aprovada. A boca é um corte na linha do "w" pintado: o focinho de cima fica, a mandíbula desce,
e atrás há um saco escuro com a língua. Nomes das formas iguais aos dos outros personagens.
"""
import os
import sys
PASTA, *SO = sys.argv[sys.argv.index('--') + 1:]
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(AQUI, '../comum')]
from atelie import *
from mathutils.geometry import delaunay_2d_cdt
import medidas as M
from partes import cabeca as K
O = M.OLHO

bpy.ops.wm.open_mainfile(filepath=os.path.join(AQUI, 'faisca.blend'))
ob = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
me = ob.data
NOMES = list(ob['pecas'])
CAB = NOMES.index('cabeca')


def mapa_da_pele(passo=.0016):
    """y da pele de frente numa grade fina, lida depois por interpolação: medir ponto a ponto levava 18 s."""
    xs, zs = np.arange(0, .345, passo), np.arange(.300, .680, passo)
    g = K.de_frente(*np.meshgrid(xs, zs))[..., 1]

    def f(x, z):
        x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float))
        u, v = np.clip(np.abs(x) / passo, 0, len(xs) - 1.001), np.clip((z - zs[0]) / passo, 0, len(zs) - 1.001)
        i, j = u.astype(int), v.astype(int)
        u, v = u - i, v - j
        return np.stack([x, (g[j, i] * (1 - u) + g[j, i + 1] * u) * (1 - v) + (g[j + 1, i] * (1 - u) + g[j + 1, i + 1] * u) * v, z], -1)
    return f


na_frente = mapa_da_pele()

# ---------- boca: recorte ----------
MEIA = M.BOCA['meia']
FUNDO = .052                       # quanto o saco entra
linha = lambda x: K.linha_boca(np.minimum(np.abs(x), MEIA))
# O que é cada ponto novo: 0 pele de cima e o resto, 1 pele de baixo, 2 a 5 as fileiras do saco (de cima para baixo), 6 língua.


def lugar_da_tinta(uv_faces, tam, lado=56, folga=10):
    """Canto livre da textura, longe de tudo o que está pintado, para o escuro da boca e a língua."""
    cheio = np.zeros((tam, tam), bool)
    for t in uv_faces:
        a, b = np.floor(t.min(0) * tam).astype(int) - folga, np.ceil(t.max(0) * tam).astype(int) + folga
        cheio[max(a[1], 0):b[1], max(a[0], 0):b[0]] = True
    s = np.pad(cheio.cumsum(0).cumsum(1), ((1, 0), (1, 0)))
    soma = s[lado:, lado:] - s[:-lado, lado:] - s[lado:, :-lado] + s[:-lado, :-lado]
    ys, xs = np.nonzero(soma == 0)
    if not len(ys):
        sys.exit('não sobrou lugar na textura para a boca')
    return xs[0], ys[0], lado


def recortar():
    P = np.array([v.co[:] for v in me.vertices])
    pc = np.array([d.value for d in me.attributes['peca'].data])
    uvl = me.uv_layers[0].data
    todas = [np.array([uvl[i].uv[:] for i in f.loop_indices]) for f in me.polygons]
    u0, v0, lado = lugar_da_tinta(todas, 2048)
    a, e = K.angulos(P)
    ok = (pc == CAB) & (np.abs(a) < 19.6) & (e > -41) & (e < -15.5) & ~((np.abs(a) > 14.8) & (e > -20.7))
    sai = [f.index for f in me.polygons if ok[list(f.vertices)].all()]
    # Contorno do buraco, em ordem.
    dono = {}
    for i in sai:
        vs = list(me.polygons[i].vertices)
        for p, q in zip(vs, vs[1:] + vs[:1]):
            dono[(p, q)] = i
    prox = {p: q for p, q in dono if (q, p) not in dono}
    volta = [next(iter(prox))]
    while prox[volta[-1]] != volta[0]:
        volta.append(prox[volta[-1]])
    diz(f'boca: {len(sai)} faces saem, contorno de {len(volta)} pontos')
    # Pontos novos em (azimute, elevação).
    n = 25
    t = np.linspace(-1, 1, n)
    xs = np.sign(t) * np.abs(t) ** .9 * MEIA
    corte = K.de_frente(xs, linha(xs))
    ang = lambda Q: np.stack(K.angulos(Q), 1)
    ext = []
    for dz, m, larg in ((.0055, 17, 1.03), (-.0055, 17, 1.03), (.014, 13, .98), (-.0140, 13, 1.03), (-.026, 9, 1.0)):
        x = np.linspace(-1, 1, m) * MEIA * larg
        ext.append(ang(K.de_frente(x, linha(x) + dz)))
    ext = np.vstack(ext)
    loop = np.stack([a[volta], e[volta]], 1)
    dentro = K.poligono(loop, ext[:, 0], ext[:, 1]) < -1.1
    pts = np.vstack([loop, ang(corte), ext[dentro]])
    nl = len(loop)
    ar = [(i, (i + 1) % nl) for i in range(nl)] + [(nl + i, nl + i + 1) for i in range(n - 1)]
    V, _, F, ov, _, _ = delaunay_2d_cdt([Vector(p) for p in pts], ar, [], 0, 1e-6)
    V = np.array([v[:] for v in V])
    de = np.array([o[0] if o else -1 for o in ov])
    assert (de >= 0).all() and len(V) == len(pts), 'a triangulação criou pontos'
    F = np.array(F)
    c = V[F].mean(1)
    F = F[K.poligono(loop, c[:, 0], c[:, 1]) < 0]
    area = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    F[area < 0] = F[area < 0][:, ::-1]
    F = F[np.abs(area) > 1e-7]
    # UV de cada ponto, lida nas faces que saem.
    U = np.full((len(V), 2), np.nan)
    melhor = np.full(len(V), 1e9)
    for i in sai:
        f = me.polygons[i]
        vs, uv = list(f.vertices), todas[i]
        for k in range(1, len(vs) - 1):
            t3 = [0, k, k + 1]
            A = np.stack([a[[vs[j] for j in t3]], e[[vs[j] for j in t3]], np.ones(3)])
            w = np.linalg.solve(A, np.stack([V[:, 0], V[:, 1], np.ones(len(V))]))
            fora = np.maximum(-w.min(0), 0)
            m = fora < melhor
            U[m], melhor[m] = (w.T @ uv[t3])[m], fora[m]
    pos = K.raio(V[:, 0], V[:, 1])
    lin = np.stack([V[de.argsort()][nl:nl + n]])[0]              # a linha do corte, em ordem
    ordem = de.argsort()
    iloop, icorte = ordem[:nl], ordem[nl:nl + n]
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.verts.ensure_lookup_table()
    bm.faces.ensure_lookup_table()
    lp, lu = bm.verts.layers.int['peca'], bm.loops.layers.uv.active
    lt = bm.verts.layers.int.new('tipo')
    lx = bm.verts.layers.float_vector.new('lugar')
    velhos = {int(i): bm.verts[volta[int(de[i])]] for i in iloop}
    bmesh.ops.delete(bm, geom=[bm.faces[i] for i in sai], context='FACES')
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces and v[lp] == CAB], context='VERTS')

    def ponto(p, tipo, peca, lugar=None):
        v = bm.verts.new(p)
        v[lp], v[lt], v[lx] = peca, tipo, lugar if lugar is not None else p
        return v
    ey = np.interp(V[:, 0], lin[:, 0], lin[:, 1])
    no_corte = set(icorte.tolist())
    pontas = {int(icorte[0]), int(icorte[-1])}
    cima, baixo = dict(velhos), dict(velhos)
    for i in range(len(V)):
        if i in velhos:
            continue
        if i in no_corte and i not in pontas:
            cima[i], baixo[i] = ponto(pos[i], 0, CAB), ponto(pos[i], 1, CAB)
        else:
            cima[i] = baixo[i] = ponto(pos[i], 0 if i in pontas or V[i, 1] > ey[i] else 1, CAB)
    for v in bm.verts:                                      # o resto da pele de baixo
        if v[lp] == CAB and v[lt] == 0 and v not in cima.values() and v.co.z < float(linha(v.co.x)) and v.co.y < -.05:
            v[lt] = 1
    for i, v in velhos.items():
        v[lt] = 0 if V[i, 1] > np.interp(V[i, 0], lin[:, 0], lin[:, 1]) else 1

    def face(vs, uvs, liso=True):
        f = bm.faces.new(vs)
        f.smooth = liso
        for l, u in zip(f.loops, uvs):
            l[lu].uv = u
    for f in F:
        q = cima if V[f, 1].mean() > np.interp(V[f, 0].mean(), lin[:, 0], lin[:, 1]) else baixo
        face([q[int(i)] for i in f], [U[i] for i in f])
    # Saco: em cada coluna do corte, quatro pontos da borda de cima ao fundo e de volta à de baixo.
    NOMES.append('boca')
    uvb = lambda p, meio: ((u0 + lado * (.25 + meio) + p[0] * 60) / 2048, (v0 + lado / 2 + (p[2] - .41) * 60 + (p[1] + .4) * 60) / 2048)
    q = K.de_frente(xs, linha(xs))
    meio_z = .4120
    col = []
    for i in range(n):
        lo = q[i]
        b = np.array((lo[0] * .80, -.408 + FUNDO + .30 * lo[0] ** 2 / MEIA, meio_z + (lo[2] - meio_z) * .3))
        col.append([ponto(p, tp, len(NOMES) - 1, lo) for p, tp in ((lo + (0, .0005, 0), 2), (b + (0, 0, .0004), 3), (b - (0, 0, .0004), 4), (lo + (0, .0005, 0), 5))])
    for i in range(n - 1):
        for k in range(3):
            vs = [col[i][k], col[i][k + 1], col[i + 1][k + 1], col[i + 1][k]]
            face(vs, [uvb(v.co, 0) for v in vs])
    # Língua: uma almofada chata.
    NOMES.append('lingua')
    A = []
    for th in np.linspace(-1.25, 1.25, 6):
        f = np.linspace(0, 2 * np.pi, 10, endpoint=False)
        A.append(np.stack([.0260 * np.cos(f) * np.cos(th), -.358 + .030 * np.sin(f) * np.cos(th), np.full(10, .3985 + .0075 * np.sin(th))], 1))
    lg = loft('lingua', np.array(A), (True, True))
    vs = [ponto(p, 6, len(NOMES) - 1) for p in lg.V]
    for f in lg.F:
        face([vs[i] for i in f], [uvb((lg.V[i][0] * .4, -.4, .41 + (lg.V[i][1] + .358) * .4), .5) for i in f])
    bm.to_mesh(me)
    bm.free()
    ob['pecas'] = NOMES
    return u0, v0, lado


def pintar(u0, v0, lado):
    for no in me.materials[0].node_tree.nodes:
        if no.type != 'TEX_IMAGE' or not no.image:
            continue
        im = no.image
        fim = im.name.split('.')[0].rsplit('_', 1)[-1]
        N = im.size[0]
        a = np.empty(N * N * 4, np.float32)
        im.pixels.foreach_get(a)
        a = a.reshape(N, N, 4)
        k = N / 2048
        y0, y1, x0, xm, x1 = (int(round(q * k)) for q in (v0, v0 + lado, u0, u0 + lado / 2, u0 + lado))
        grad = np.linspace(1.15, .85, y1 - y0)[:, None, None]
        for (p, q), cores in (((x0, xm), dict(cor=hexa('#2A0D14'), metal=(1, .85, .9), relevo=(.5, .5, 1), brilho=(0, 0, 0))),
                              ((xm, x1), dict(cor=hexa('#B0424E') * grad, metal=(1, .62, 0), relevo=(.5, .5, 1), brilho=(0, 0, 0)))):
            a[y0:y1, p:q, :3] = cores[fim]
        im.pixels.foreach_set(a.ravel())
        im.update()
        im.pack()


pintar(*recortar())
P = np.array([v.co[:] for v in me.vertices])
PC = np.array([d.value for d in me.attributes['peca'].data])
TIPO = np.array([d.value for d in me.attributes['tipo'].data])
LUGAR = np.array([d.vector[:] for d in me.attributes['lugar'].data])
da = lambda n: PC == NOMES.index(n)
LADO = np.where(P[:, 0] >= 0, 1, -1)
Q = P * 1.
Q[:, 0] = np.abs(P[:, 0])


# ---------- boca: formas ----------
def boca(x0=.04, desce=0., cima=0., canto=(0., 0.), meio=0., lingua=1., torto=0.):
    """Deslocamentos. x0: meia largura da abertura; desce: mandíbula; cima: beiço de cima; canto: (para fora, para cima); meio: o centro da linha."""
    d = np.zeros_like(P)
    pele = da('cabeca') | da('boca')
    X = np.where(da('boca'), LUGAR[:, 0], P[:, 0])
    Z = np.where(da('boca'), LUGAR[:, 2], P[:, 2])
    ax = np.abs(X)
    zl = linha(X)
    perfil = np.sqrt(np.clip(1 - (ax / x0) ** 2, 0, 1)) * suave(1., .93, ax / x0) if x0 else 0 * ax
    frente = suave(-.20, -.30, P[:, 1])
    # Mandíbula: na borda segue o perfil da abertura; longe dela desce inteira, cada vez menos.
    h = np.maximum(zl - Z, 0)
    f = suave(0, .050, h)
    largo = np.exp(-(ax / .075) ** 2) * .62
    baixo = np.isin(TIPO, (1, 5)) & pele
    # Aberta, a borda de baixo vira um arco liso em vez do "w".
    liso = (zl - (M.BOCA['canto'] - .0125 * (1 - np.minimum(ax / MEIA, 1) ** 2))) * min(1, desce / .014) * (perfil > 0)
    cai = (desce * (perfil * (1 - f) + largo * f) + liso * (1 - f)) * np.where(da('boca'), 1, frente)
    # O corte tem canto: o que está ao lado dele acompanha pouco.
    d[baixo, 2] -= cai[baixo]
    d[baixo, 1] += (cai * .16 + cai ** 2 * 2.)[baixo]
    alto = np.isin(TIPO, (0, 2)) & pele
    sobe = cima * perfil * suave(.030, 0, np.abs(Z - zl))
    d[alto, 2] += sobe[alto] * np.where(da('boca'), 1, frente)[alto]
    # Fundo do saco.
    d[da('boca') & (TIPO == 3), 2] += (cima * .6 * perfil)[da('boca') & (TIPO == 3)]
    d[da('boca') & (TIPO == 4), 2] -= (desce * .70 * perfil)[da('boca') & (TIPO == 4)]
    # Cantos e meio da linha, em toda a pele em volta e nas bordas do saco.
    g = np.exp(-(((ax - MEIA) / .026) ** 2 + ((Z - M.BOCA['canto']) / .024) ** 2)) * np.where(da('boca'), 1, frente) * pele
    g = np.where(np.isin(TIPO, (3, 4)), 0, g)
    lado = np.sign(X)
    lig = 1 + torto * lado
    d[:, 0] += g * canto[0] * lado * lig
    d[:, 2] += g * canto[1] * lig
    m = np.exp(-((X / .024) ** 2 + ((Z - M.BOCA['meio']) / .016) ** 2)) * pele * ~np.isin(TIPO, (3, 4))
    d[:, 2] += m * meio
    # Quem só escorrega na pele continua rente a ela.
    s = da('cabeca') & (np.abs(d).max(1) > 1e-6) & (P[:, 1] < -.25)
    esc = d[s] - np.stack([np.zeros(s.sum()), d[s, 1], np.where(baixo[s], -cai[s], 0)], 1)
    alvo = P[s] + esc
    d[s, 1] += na_frente(alvo[:, 0], alvo[:, 2])[:, 1] - na_frente(P[s, 0], P[s, 2])[:, 1]
    b = da('boca') & np.isin(TIPO, (2, 5))
    esc = np.stack([d[b, 0], d[b, 2] + np.where(TIPO[b] == 5, cai[b], 0)], 1)
    L = LUGAR[b]
    d[b, 1] += na_frente(L[:, 0] + esc[:, 0], L[:, 2] + esc[:, 1])[:, 1] - na_frente(L[:, 0], L[:, 2])[:, 1]
    lg = da('lingua')
    ab = np.clip(desce / .035, 0, 1.4) * lingua
    d[lg, 2] -= .52 * desce + .002 * ab
    d[lg, 1] -= .022 * ab
    d[lg, 0] += P[lg, 0] * (min(1., x0 / .040) * .95 - 1) * min(1, desce / .01 if desce else 0)
    return d


BOCAS = dict(
    fala_A=boca(.043, .034, .003), fala_E=boca(.047, .021, .002, (.002, .002)), fala_I=boca(.050, .012, .001, (.003, .003)), fala_O=boca(.024, .028, .004, (-.006, -.001), lingua=.3), fala_U=boca(.016, .015, .003, (-.009, -.001), lingua=0),
    boca_sorriso=boca(0, 0, 0, (.004, .0095)), boca_sorrisao=boca(.050, .022, .001, (.005, .010)), boca_riso=boca(.050, .040, .003, (.005, .011)),
    boca_triste=boca(0, 0, 0, (-.002, -.0120), .0055), boca_grito=boca(.045, .054, .008, (-.003, .002)),
    boca_bico=boca(0, 0, 0, (-.0125, -.001)), boca_torta=boca(0, 0, 0, (.003, .0055), torto=1.))

# ---------- olhos ----------
n_ = 361
fa = np.linspace(np.pi, 0, n_)
XU, ZU = K.oval(fa)
XL, ZL = K.oval(-fa)
X = np.linspace(max(XU[0], XL[0]) + 1e-6, min(XU[-1], XL[-1]) - 1e-6, 400)
U, L = np.interp(X, XU, ZU), np.interp(X, XL, ZL)
ALTO, LARG = float((U - L).max()), float(X[-1] - X[0])
u_, v_ = Q[:, 0] - O['x'], Q[:, 2] - O['z']
F_ = np.arctan2(v_ / O['rz'], u_ / O['rx'])
bx, bz = K.oval(F_)
R_ = np.hypot(u_, v_) / np.maximum(np.hypot(bx - O['x'], bz - O['z']), 1e-9)
# Pele do bloco do olho: as quatro voltas e a parede, que entra atrás da borda.
az, el = K.angulos(Q)
bloco = da('cabeca') & (az > 14.4) & (az < 52.1) & (el > -21.1) & (el < 19.1)
ARO = np.zeros(len(P))
ex = np.maximum(R_ - 1, 0)
# Fração do caminho da borda até a beira do bloco, na direção do ponto (em ângulo).
aa, ee = K.angulos(na_frente(bx[bloco], bz[bloco]))
da_, de_ = az[bloco] - aa, el[bloco] - ee
dist = np.hypot(da_, de_)
dirx, dirz = np.where(dist > .3, da_, np.cos(F_[bloco])), np.where(dist > .3, de_, np.sin(F_[bloco]))
with np.errstate(divide='ignore', invalid='ignore'):
    tx = np.where(dirx > 0, (52 - aa) / dirx, (14.5 - aa) / dirx)
    tz = np.where(dirz > 0, (19 - ee) / dirz, (-21 - ee) / dirz)
fr = np.clip(1 / np.minimum(np.where(np.isfinite(tx), tx, 1e9), np.where(np.isfinite(tz), tz, 1e9)), 0, 1)
fr = np.where(dist > .3, fr, 0)
ARO[bloco] = np.interp(fr, [0, .16, .36, .66, 1], [1, .66, .38, .14, 0])
CIMA = v_ >= 0
BOJO = .0052


def tampa(x, z, forca=1.):
    """y da pálpebra: a pele, com um bojo por cima do botão do olho."""
    y = na_frente(x, z)[:, 1]
    r = np.hypot((x - O['x']) / O['rx'], (z - O['z']) / O['rz'])
    return y - BOJO * forca * np.sqrt(np.clip(1 - r ** 2, 0, 1))


def palpebra(nu=None, nl=None, lados=(1, -1), recua=0., sob=0.):
    """nu e nl: altura nova das duas bordas. sob: quanto a de baixo passa por trás da de cima, para o traço dela sumir."""
    d = np.zeros_like(P)
    nu = U if nu is None else nu
    nl = np.minimum(L if nl is None else nl, nu) + sob * np.clip((nu - L) / .004, 0, 1)
    s = bloco & (ARO > 0) & np.isin(LADO, lados)
    x = np.clip(bx[s], X[0], X[-1])
    para = np.where(CIMA[s], np.interp(x, X, nu), np.interp(x, X, nl))
    velho = np.where(CIMA[s], np.interp(x, X, U), np.interp(x, X, L))
    sobe = (para - velho) * ARO[s]
    z = Q[s, 2] + sobe
    k = np.clip(np.abs(sobe) / .003, 0, 1)
    parede = Q[s, 1] - na_frente(Q[s, 0], Q[s, 2])[:, 1]         # quem está atrás da borda continua atrás
    d[s, 2] = sobe
    d[s, 1] = (tampa(Q[s, 0], z) + parede + (.0022 * ~CIMA[s] * (ARO[s] > .9) if sob else 0) - Q[s, 1]) * k
    o = (da('olho_E') | da('olho_D')) & np.isin(LADO, lados)
    d[o, 1] += recua
    return d


def abre(sx, sz):
    """Olho arregalado: a borda cresce e o botão cresce com ela."""
    d = np.zeros_like(P)
    for s, w in ((bloco & (ARO > 0), ARO), (da('olho_E') | da('olho_D'), np.ones(len(P)))):
        x, z = O['x'] + u_[s] * (1 + (sx - 1) * w[s]), O['z'] + v_[s] * (1 + (sz - 1) * w[s])
        d[s, 0], d[s, 2] = (x - Q[s, 0]) * LADO[s], z - Q[s, 2]
        d[s, 1] = na_frente(x, z)[:, 1] - na_frente(Q[s, 0], Q[s, 2])[:, 1]
    return d


def olhar(dx=0., dz=0., escala=1.):
    """O brilho e o claro de baixo andam dentro do botão; a beira dele não sai do lugar."""
    d = np.zeros_like(P)
    s = da('olho_E') | da('olho_D')
    w = suave(1., .72, R_[s])
    x = O['x'] + u_[s] * (1 + (escala - 1) * w) + dx * w * LADO[s]
    z = O['z'] + v_[s] * (1 + (escala - 1) * w) + dz * w
    d[s, 0], d[s, 2] = (x - Q[s, 0]) * LADO[s], z - Q[s, 2]
    d[s, 1] = na_frente(x, z)[:, 1] - na_frente(Q[s, 0], Q[s, 2])[:, 1]
    return d


def sobr(dentro, fora, arco=0., lados=(1, -1), grossa=1.):
    d = np.zeros_like(P)
    S = K.SOBR
    for lado, n in ((1, 'sobrancelha_E'), (-1, 'sobrancelha_D')):
        if lado not in lados:
            continue
        s = da(n)
        t = np.clip((Q[s, 0] - S['x']) / (2 * S['rx']) + .5, 0, 1)
        meio = S['z'] + (Q[s, 0] - S['x']) * math.tan(S['giro'])
        z = Q[s, 2] + dentro * (1 - t) + fora * t + arco * np.sin(np.pi * t) + (Q[s, 2] - meio) * (grossa - 1)
        d[s, 2] = z - Q[s, 2]
        d[s, 1] = na_frente(Q[s, 0], z)[:, 1] - na_frente(Q[s, 0], Q[s, 2])[:, 1]
    return d


tt = (X - X[0]) / (X[-1] - X[0])
ARCO = np.clip(1 - (2 * tt - 1) ** 2, 0, 1)
base = O['z']
fecha = np.clip(base - .008 - .019 * ARCO, L, U)
riso = np.clip(base - .012 + .026 * ARCO, L, U)
FORMAS = dict(
    piscar_E=palpebra(fecha, fecha, (1,), .0060), piscar_D=palpebra(fecha, fecha, (-1,), .0060), olhos_riso=palpebra(riso, riso, recua=.0040, sob=.0075),
    olhos_susto=abre(1.07, 1.12), olhos_tedio=palpebra(U - (U - L) * .40, recua=.0010),
    olhos_brava=palpebra(U - np.minimum(.036 * (1 - tt) ** .9, (U - L) * .62), L + .003 * ARCO, recua=.0010), olhos_triste=palpebra(U - np.minimum(.032 * tt ** .9, (U - L) * .60), L + .002 * ARCO, recua=.0010),
    olhar_E=olhar(.0085), olhar_D=olhar(-.0085), olhar_cima=olhar(0, .0095), olhar_baixo=olhar(0, -.0095), iris_pequena=olhar(escala=.62),
    sobr_brava=sobr(-.0100, .0060, grossa=1.05), sobr_triste=sobr(.0130, -.0080), sobr_alta=sobr(.0100, .0095, .002), sobr_torta=sobr(.0110, .0110, lados=(1,)) + sobr(-.0070, .0010, lados=(-1,)),
    **BOCAS)

for n in ('tipo', 'lugar'):
    me.attributes.remove(me.attributes[n])
ob.shape_key_add(name='Base')
for n, d in FORMAS.items():
    kb = ob.shape_key_add(name=n)
    kb.data.foreach_set('co', (P + d).ravel())
    kb.value = 0
me.update()


def conferir():
    me.calc_loop_triangles()
    tri = np.array([t.vertices[:] for t in me.loop_triangles])
    pele = tri[da('cabeca')[tri].all(1)]
    e = np.array([x.vertices[:] for x in me.edges])
    c0 = np.linalg.norm(P[e[:, 0]] - P[e[:, 1]], axis=1)
    for n, d in FORMAS.items():
        p = P + d
        r = np.linalg.norm(p[e[:, 0]] - p[e[:, 1]], axis=1)[c0 > .003] / c0[c0 > .003]
        arv = BVHTree.FromPolygons(p.tolist(), pele.tolist())
        # Botão do olho na frente da pálpebra fechada; língua e saco na frente da pele com a boca parada.
        quem = np.flatnonzero(da('olho_E') if n == 'piscar_E' else da('olho_D') if n == 'piscar_D' else da('olho_E') | da('olho_D') if n == 'olhos_riso' else np.zeros(len(P), bool))
        if 'boca_sorriso' == n or n in ('boca_triste', 'boca_torta'):
            quem = np.flatnonzero(da('lingua') | da('boca'))
        fura = 0
        for i in quem:
            h = arv.ray_cast(Vector((p[i, 0], -1, p[i, 2])), Vector((0, 1, 0)))[0]
            if h is not None:
                fura = max(fura, h.y - p[i, 1])
        diz(f'{n:14s} estica {r.max():.1f}' + (f', fura {fura:.4f}' if len(quem) else '') + ('  <- FURA' if fura > .0003 else ''))


conferir()
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(PASTA, 'rosto.blend'), compress=True)
diz(f'rosto.blend: {len(P)} pontos, {sum(len(f.vertices) - 2 for f in me.polygons)} triângulos, {len(FORMAS)} formas')


def folhas():
    sc = bpy.context.scene
    for o in list(bpy.data.objects):
        if o.type in ('CAMERA', 'LIGHT'):
            bpy.data.objects.remove(o)
    sc.render.engine = 'BLENDER_WORKBENCH'
    sc.display.shading.light, sc.display.shading.color_type = 'STUDIO', 'TEXTURE'
    sc.view_settings.view_transform = 'Standard'
    T = 250 if not SO else 460
    sc.render.resolution_x = sc.render.resolution_y = T
    for no in me.materials[0].node_tree.nodes:
        if no.type == 'TEX_IMAGE' and no.image and no.image.name.split('.')[0].endswith('_cor'):
            me.materials[0].node_tree.nodes.active = no
    sc.world = sc.world or bpy.data.worlds.new('w')
    sc.world.color = (.75, .75, .75)
    cam = cena_foto('BLENDER_WORKBENCH')
    sc.render.resolution_percentage = 100
    kb = me.shape_keys.key_blocks
    casos = [('parada', {}), ('piscar', dict(piscar_E=1, piscar_D=1))] + [(n, {n: 1}) for n in FORMAS if not n.startswith('piscar')]
    casos = [c for c in casos if not SO or c[0] in SO or c[0].split('_')[0] in SO]
    arq, linhas = os.path.join(PASTA, '_f.png'), []
    for n, v in casos:
        q = []
        for forca, az, el in ((.5, 0, 0), (1, 0, 0), (1, 45, 8), (1, 15, 35)):
            cx, cz = {45: (-.20, .47), 15: (-.08, .33)}.get(az, (0, .49))
            for x in kb:
                x.value = v.get(x.name, 0) * forca
            foto(cam, arq, (az, el, cx, cz, .40, (T, T)))
            q.append(ler_png(arq))
        linhas.append(np.concatenate(q, 1))
    os.remove(arq)
    por = 6
    for i in range(0, len(linhas), por * 2):
        g = linhas[i:i + por * 2]
        g += [np.ones_like(g[0]) * .75] * (-len(g) % (2 * por) if len(g) > por else 0)
        a = np.concatenate([np.concatenate(g[j:j + por]) for j in range(0, len(g), por)], 1)
        salvar_png(os.path.join(PASTA, f'rosto_{i // (por * 2) + 1}.png'), a)
        diz(f'folha rosto_{i // (por * 2) + 1}.png:', [c[0] for c in casos[i:i + por * 2]])


folhas()
