"""Prepara o Rudeus para o esqueleto: boca de verdade, olhos e sobrancelhas que se mexem e palma para a coxa.

Entrada: rudeus_corrigido.glb e uma pasta com o pecas.json. Saída: modelo_pronto.glb e .blend.
A malha parada é a boca fechada. O sorriso aprovado volta, ponto a ponto, na forma `boca_sorrisao`.
"""
import os
import sys
RAIZ = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../..'))
sys.path.insert(0, os.path.join(RAIZ, '.claude/skills/criar-tripo/scripts'))
from uvlib import *

cfg = ler_config()
ob = carregar(MODELO, cfg)
m = Malha(ob)
me, P0 = ob.data, m.P.copy()
nomes, lab, _ = separar_pecas(m, cfg)
if np.abs(np.array(ob.matrix_world) - np.eye(4)).max() > 1e-4:
    sys.exit('Esperava o modelo com altura 1, pé em zero e centrado.')


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


# ---------- leitura da boca ----------
def base(q):
    x, z = q[:, 0], q[:, 2] - .63
    return np.stack([np.ones(len(q)), x ** 2, z, z ** 2, x ** 4, x ** 2 * z], 1)


na_boca = (np.abs(P0[:, 0]) < .045) & (P0[:, 2] > .609) & (P0[:, 2] < .6425) & (P0[:, 1] < -.12)
volta = (P0[:, 1] < -.11) & (np.abs(P0[:, 0]) < .06) & (P0[:, 2] > .600) & (P0[:, 2] < .665) & ~na_boca & ~((np.abs(P0[:, 0]) < .012) & (P0[:, 2] > .645))
K = np.linalg.lstsq(base(P0[volta]), P0[volta][:, 1], rcond=None)[0]
pele_y = lambda q: base(q) @ K                       # superfície do rosto como se não houvesse boca
fundo = np.where(na_boca, P0[:, 1] - pele_y(P0), 0)   # quanto cada ponto está para dentro dela
viz = [set() for _ in P0]
for a, b in m.dono:
    viz[a].add(b)
    viz[b].add(a)
dente_velho = fundo > .014
quina = np.array([fundo[i] < .003 and any(.003 <= fundo[j] < .008 for j in viz[i]) and na_boca[i] for i in range(len(P0))])
aba = na_boca & (fundo >= .003) & ~dente_velho
E = np.flatnonzero(quina)
CANTO = np.abs(P0[E][:, 0]).max()
canto_z = P0[E][np.abs(P0[E][:, 0]) > CANTO - .001][:, 2].mean()
if '-v' in sys.argv:
    for i in sorted(np.flatnonzero((quina | aba) & (P0[:, 0] > -.001)), key=lambda i: math.atan2(P0[i][2] - .628, P0[i][0])):
        print(i, 'quina' if quina[i] else 'aba  ', P0[i].round(4), round(fundo[i], 4))
diz(f'boca: {len(E)} pontos na quina, {aba.sum()} na aba, {dente_velho.sum()} de dente pintado; canto em x={CANTO:.4f} z={canto_z:.4f}')

# ---------- malha nova: tira a bandeja, põe cavidade, dentes e língua ----------
cam_uv = me.uv_layers[-1].name
tuv_antes = {}
bm = bmesh.new()
bm.from_mesh(me)
bm.verts.ensure_lookup_table()
UV = bm.loops.layers.uv[cam_uv]
orig = bm.verts.layers.int.new('orig')
PARTE = bm.verts.layers.int.new('parte')     # 1 cavidade, 2 dentes de cima, 3 dentes de baixo, 4 língua
PROF = bm.verts.layers.float.new('prof')
bm.verts.ensure_lookup_table()
for v in bm.verts:
    v[orig] = v.index
tray = [f for f in bm.faces if any(dente_velho[v.index] for v in f.verts)]
q = np.array([l[UV].uv[:] for f in tray for l in f.loops])
lo, hi = q.min(0), q.max(0)
c, r = (lo + hi) / 2, (hi - lo) * np.array((.36, .24))      # miolo livre da bandeja velha na textura
# Lascas brancas soltas no canto de dentro dos olhos: furariam a pálpebra.
lasca = []
for g in m.soltos():
    p = P0[np.unique(m.T[g])]
    if len(g) <= 2 and .03 < abs(p[:, 0]).min() and abs(p[:, 0]).max() < .042 and .70 < p[:, 2].min() and p[:, 2].max() < .712:
        lasca += g
bm.faces.ensure_lookup_table()
bmesh.ops.delete(bm, geom=[bm.faces[i] for i in lasca], context='FACES')      # só as faces: há pontos divididos com a pele
bmesh.ops.delete(bm, geom=[v for v in bm.verts if dente_velho[v.index]], context='VERTS')
bm.edges.ensure_lookup_table()
borda = [e for e in bm.edges if e.is_boundary and all(aba[v[orig]] or quina[v[orig]] for v in e.verts)]
prox = {}
for e in borda:
    for a, b in (tuple(e.verts), tuple(e.verts)[::-1]):
        prox.setdefault(a, []).append(b)
if any(len(x) != 2 for x in prox.values()):
    sys.exit(f'A borda da boca não é um anel simples: {[(tuple(k.co), len(x)) for k, x in prox.items() if len(x) != 2]}')
ini = max(prox, key=lambda v: v.co.x)
anel, ant = [ini], None
while True:
    a, b = prox[anel[-1]]
    n = b if a is ant else a
    if ant is None:
        n = a if a.co.z > b.co.z else b
    ant = anel[-1]
    if n is ini:
        break
    anel.append(n)
if len(anel) != len(prox):
    sys.exit('A borda da boca tem mais de um anel.')
B = np.array([v.co[:] for v in anel])
zc = np.interp(np.abs(B[:, 0]), [0, .02, .03, CANTO], [.627, .628, .631, canto_z])
alto = np.clip((B[:, 2] - zc) / .0075, -1, 1)       # 1 no lábio de cima, -1 no de baixo, 0 no canto


def regiao(i):
    """Quatro tiras na textura: dentes de cima, de baixo, cavidade e língua."""
    y0 = c[1] - r[1] + i * r[1] / 2
    return np.array((c[0] - r[0], y0 + r[1] * .09)), np.array((c[0] + r[0], y0 + r[1] * .41))


def face(vs, uvs, dentro):
    """Cria a face virada para `dentro` (ponto que a enxerga)."""
    co = [v.co for v in vs]
    n = (co[1] - co[0]).cross(co[2] - co[0])
    if n.dot(Vector(dentro) - sum(co, Vector()) / len(co)) < 0:
        vs, uvs = vs[::-1], uvs[::-1]
    f = bm.faces.new(vs)
    f.smooth = True
    for l, u in zip(f.loops, uvs):
        l[UV].uv = u
    return f


a0, a1 = regiao(2)
na_cav = lambda k, s: tuple(a0 + (a1 - a0) * (k, s))
aneis, passos = [anel], [(.004, .0085, 1.), (.022, .0125, .96), (.046, .0085, .74)]
for y, z, x in passos:
    novo = []
    for p, h in zip(B, alto):
        y0 = B[:, 1].max() if y > .01 else p[1]
        v = bm.verts.new((p[0] * x, y0 + y, p[2] + z * h))
        v[orig], v[PARTE], v[PROF] = -1, 1, y / .06
        novo.append(v)
    aneis.append(novo)
fim = bm.verts.new((0, B[:, 1].max() + .054, .630))
fim[orig], fim[PARTE], fim[PROF] = -1, 1, 1
olho = (0, -.10, .628)
n = len(anel)
for k in range(len(aneis) - 1):
    pa, pb = [0, .15, .5, .8][k], [0, .15, .5, .8][k + 1]
    for i in range(n):
        j = (i + 1) % n
        ui, uj = i / n, (i + 1) / n
        face([aneis[k][i], aneis[k][j], aneis[k + 1][j], aneis[k + 1][i]], [na_cav(ui, pa), na_cav(uj, pa), na_cav(uj, pb), na_cav(ui, pb)], (0, -.128 if k == 0 else -.10, .628))
for i in range(n):
    face([aneis[-1][i], aneis[-1][(i + 1) % n], fim], [na_cav(i / n, .8), na_cav((i + 1) / n, .8), na_cav((i + .5) / n, .93)], (0, -.2, .628))

# Dentes: duas lâminas curvas que seguem a bandeja antiga e se encontram em z=ENCONTRO.
v = P0[dente_velho & (np.abs(P0[:, 2] - .627) < .006)]
kd = np.linalg.lstsq(np.stack([np.ones(len(v)), v[:, 0] ** 2], 1), v[:, 1], rcond=None)[0]
ENCONTRO, RAIZ_BAIXO, LARG = .6262, .6125, .0362


def lamina(parte, z_borda, z_raiz, tira):
    a0, a1 = regiao(tira)
    xs = np.linspace(-1, 1, 13)
    linhas = []
    for y, z, s in ((.0, z_raiz, 0), (.0, z_borda + (z_raiz - z_borda) * .12, .85), (.0008, z_borda, 1), (.0032, z_borda, 1), (.0036, z_raiz, .9)):
        l = []
        for t in xs:
            x = t * LARG
            p = bm.verts.new((x, kd[0] + .0012 + kd[1] * x * x + .0008 * abs(t) ** 4 + y, z))
            p[orig], p[PARTE], p[PROF] = -1, parte, 0
            l.append((p, tuple(a0 + (a1 - a0) * ((t + 1) / 2, s))))
        linhas.append(l)
    for k, (la, lb) in enumerate(zip(linhas, linhas[1:])):
        for i in range(len(xs) - 1):
            qd = [la[i], la[i + 1], lb[i + 1], lb[i]]
            meio = sum((p.co for p, _ in qd), Vector()) / 4
            alvo = meio + Vector((0, -1, 0) if k < 1 else (0, -1, .6 * np.sign(z_borda - z_raiz)) if k == 1 else (0, 0, np.sign(z_borda - z_raiz)) if k == 2 else (0, 1, 0))
            face([p for p, _ in qd], [u for _, u in qd], alvo)


lamina(2, ENCONTRO, .6440, 0)
lamina(3, ENCONTRO, RAIZ_BAIXO, 1)

# Língua: um montinho baixo atrás dos dentes de baixo.
a0, a1 = regiao(3)
grade = []
for i, s in enumerate(np.linspace(0, 1, 6)):
    linha = []
    for t in np.linspace(-1, 1, 7):
        larg = .017 * math.sqrt(max(1 - (1 - min(s / .45, 1)) ** 2 * .75, 0)) 
        x = t * larg
        z = .6165 - .0065 * abs(t) ** 2.6 - .006 * (1 - min(s / .3, 1)) ** 2 - .0010 * (1 - abs(t)) ** 2
        p = bm.verts.new((x, -.1255 + .036 * s, z))
        p[orig], p[PARTE], p[PROF] = -1, 4, s
        linha.append((p, tuple(a0 + (a1 - a0) * ((t + 1) / 2, s))))
    grade.append(linha)
for la, lb in zip(grade, grade[1:]):
    for i in range(6):
        qd = [la[i], la[i + 1], lb[i + 1], lb[i]]
        face([p for p, _ in qd], [u for _, u in qd], (0, -.16, .70))

# ---------- mãos ----------
nl = nomes.index('luva')
luva = np.zeros(len(P0), bool)
luva[np.unique(m.T[lab == nl])] = True
outras = np.zeros(len(P0), bool)
outras[np.unique(m.T[lab != nl])] = True
rot = np.eye(3)
bm.faces.ensure_lookup_table()
idx_face = {tuple(sorted(t)): lab[i] for i, t in enumerate(m.T.tolist())}
# A manga da luva é soldada no braço lá dentro. Separa ali, para o braço não torcer.
corte = [e for e in bm.edges if len(e.link_faces) == 2 and all(v[orig] >= 0 for f in e.link_faces for v in f.verts)
         and len({idx_face[tuple(sorted(v[orig] for v in f.verts))] == nl for f in e.link_faces}) == 2]
bmesh.ops.split_edges(bm, edges=corte)
eh_luva = lambda v: any(v[orig] >= 0 and all(w[orig] >= 0 for w in f.verts) and idx_face.get(tuple(sorted(w[orig] for w in f.verts))) == nl for f in v.link_faces)
da_luva = [v for v in bm.verts if v[orig] >= 0 and luva[v[orig]] and eh_luva(v)]
giros = {}
for lado in (1, -1):
    vs = [v for v in da_luva if v.co.x * lado > 0]
    p = np.array([v.co[:] for v in vs]) * (lado, 1, 1)
    junta = P0[luva & outras & (P0[:, 0] * lado > 0)] * (lado, 1, 1)
    J = junta.mean(0)
    # Palma: faces da mão, sem o cano da luva nem o polegar, que mais somam área para um lado.
    fs = np.flatnonzero((lab == nl) & (m.cen[:, 0] * lado > 0))
    cen, nor, ar = m.cen[fs] * (lado, 1, 1), m.nor[fs] * (lado, 1, 1), m.area[fs]
    mao = (cen[:, 2] < .315) & (cen[:, 0] < .285)
    eixo = np.average(cen[mao], 0, ar[mao]) - J
    eixo /= np.linalg.norm(eixo)
    w = cen[mao] - np.average(cen[mao], 0, ar[mao])
    palma = np.linalg.svd(w * np.sqrt(ar[mao])[:, None], full_matrices=False)[2][2]
    palma *= -np.sign(palma[1])                       # hoje ela olha para a frente (-Y)
    tira = lambda u: (lambda s: s / np.linalg.norm(s))(np.asarray(u, float) - eixo * (np.asarray(u, float) @ eixo))
    a, b = tira(palma), tira((-1, -.12, 0))           # alvo: a coxa, um pouco para a frente
    ang = math.atan2(np.cross(a, b) @ eixo, a @ b)
    giros[lado] = math.degrees(ang)
    R3 = np.array(Matrix.Rotation(ang, 3, Vector(eixo)))
    p = (p - J) @ R3.T + J
    for v, k in zip(vs, p):
        v.co = Vector(k * (lado, 1, 1))
    diz(f'mão {"E" if lado > 0 else "D"}: eixo {eixo.round(2)}, palma {palma.round(2)}, giro {giros[lado]:.0f} graus, {len(vs)} pontos, {len(junta)} na junta')
    # O fim do braço entra um pouco mais na luva e esconde a emenda.
    for v in bm.verts:
        if v[orig] >= 0 and luva[v[orig]] and outras[v[orig]] and v.co.x * lado > 0 and not eh_luva(v):
            v.co += Vector(eixo * (lado, 1, 1)) * .012

bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
bm.verts.index_update()
de = np.array([v[orig] for v in bm.verts])
parte = np.array([v[PARTE] for v in bm.verts])
prof = np.array([v[PROF] for v in bm.verts])
ab = {v.index: i for i, v in enumerate(anel)}
raio = {}
for k, l in enumerate(aneis):
    for i, v in enumerate(l):
        raio[v.index] = (k, i)
sorriso = np.array([v.co[:] for v in bm.verts])
bm.to_mesh(me)
bm.free()
if 'custom_normal' in me.attributes:                  # eram iguais às lisas (diferença máxima de 0,4 grau)
    me.attributes.remove(me.attributes['custom_normal'])
me.shade_smooth()

# ---------- deformação ----------
Q = sorriso
eh_pele = (de >= 0)
fd = np.where(eh_pele, fundo[de], 0)
pq = P0[E]
rosto_v = np.zeros(len(P0), bool)
rosto_v[np.unique(m.T[lab == nomes.index('rosto')])] = True
perto = eh_pele & rosto_v[de] & (Q[:, 1] < -.085) & (np.abs(Q[:, 0]) < .095) & (Q[:, 2] > .575) & (Q[:, 2] < .665)
interno = (eh_pele & aba[de]) | (parte == 1)
dif = Q[:, None, [0, 2]] - pq[None][:, :, [0, 2]]
dist2 = (dif ** 2).sum(2)
W4 = 1 / (dist2 + 1e-10) ** 2
W4 /= W4.sum(1, keepdims=True)
prx = dist2.argmin(1)
dx, dz = dif[np.arange(len(Q)), prx].T
Rz = np.where(dz > 0, .0135, .027)
peso = np.where(perto, 1 - suave(np.sqrt((dx / .040) ** 2 + (dz / Rz) ** 2)), 0)
peso[eh_pele & quina[de]] = 1
peso[interno] = 1
queixo = np.where(perto & ~interno, suave((.066 - np.abs(Q[:, 0])) / .05) * suave((-.075 - Q[:, 1]) / .05) * suave((.640 - Q[:, 2]) / .02), 0)


def boca(larg, z_canto, cima, baixo, queda=0., bico=0., dc=None, db=None, lingua=None, redonda=.5, torto=0.):
    """Curvas novas dos lábios. `cima` e `baixo` são a altura de cada um no meio da boca."""
    t = np.clip(np.abs(pq[:, 0]) / CANTO, 0, 1)
    arco = np.power(np.clip(1 - t ** 2, 0, 1), redonda)
    alvo = pq.copy()
    alvo[:, 0] = pq[:, 0] / CANTO * larg
    # Quem está em cima ou embaixo: a quina do meio para o canto.
    alvo[:, 2] = z_canto + np.where(EM_CIMA, cima - z_canto, baixo - z_canto) * arco
    alvo[:, 2] += torto * np.clip(pq[:, 0] / CANTO * .6 + .4, 0, 1) ** 1.8
    alvo[:, 1] = pele_y(alvo) + (pq[:, 1] - pele_y(pq)) * .5 - bico - np.where(EM_CIMA, .0004, 0)
    D = alvo - pq
    J = np.array((0, 0, -queda))
    campo = W4 @ D
    d = campo * peso[:, None]
    baixa = queixo * (1 - peso)
    d += J * baixa[:, None]
    d[:, 1] += baixa * queda * .35
    # A pele em volta acompanha a curva do rosto.
    s = perto & ~interno & ~(eh_pele & quina[de])
    novo = Q + d
    d[s, 1] = (pele_y(novo) - pele_y(Q))[s] * np.where(peso > 0, 1, 0)[s] - (bico * peso)[s] + (baixa * queda * .35)[s]
    # A cavidade segue menos quanto mais funda.
    s = parte == 1
    d[s] *= (1 - .75 * prof[s])[:, None]
    dc = max(0, cima - .0062 - ENCONTRO) if dc is None else dc
    db = min(0, baixo + .0032 - ENCONTRO) if db is None else db
    d[parte == 2] = (0, 0, dc)
    # Os de baixo descem com o queixo e encurtam, para não sair por baixo dele.
    s = parte == 3
    raiz = RAIZ_BAIXO - queda * .5
    d[s] = np.stack([Q[s, 0] * 0, Q[s, 0] * 0, raiz + (Q[s, 2] - RAIZ_BAIXO) * max(ENCONTRO + db - raiz, .001) / (ENCONTRO - RAIZ_BAIXO) - Q[s, 2]], 1)
    d[parte == 4] = (0, 0, min(0, baixo + .0100 - .6165) if lingua is None else lingua)
    return Q + d


# Em cima ou embaixo: percorre a quina pela altura em relação ao meio da boca naquele x.
meio_z = np.interp(np.abs(pq[:, 0]), [0, .02, .03, CANTO], [.6255, .627, .630, canto_z])
EM_CIMA = pq[:, 2] > meio_z
FORMAS = {
    'fala_A': boca(.0230, .6290, .6365, .6070, .006),
    'fala_E': boca(.0275, .6310, .6360, .6150, .003),
    'fala_I': boca(.0305, .6325, .6350, .6200, .001, dc=0, db=0),
    'fala_O': boca(.0145, .6260, .6370, .6120, .005, .0025, dc=.012),
    'fala_U': boca(.0085, .6265, .6315, .6205, .002, .0040, dc=.012),
    'boca_sorrisao': Q,
    'boca_sorriso': boca(.0310, .6365, .6285, .6285, redonda=1),
    'boca_riso': boca(.0350, .6380, .6385, .6045, .006, redonda=.62),
    'boca_triste': boca(.0225, .6235, .6305, .6305, redonda=1),
    'boca_grito': boca(.0280, .6260, .6385, .6010, .010),
    'boca_dentes': boca(.0330, .6290, .6385, .6180, .001, dc=0, db=0, redonda=.4),
    'boca_bico': boca(.0120, .6275, .6300, .6300, bico=.0030, redonda=1),
    'boca_torta': boca(.0280, .6275, .6245, .6245, redonda=1, torto=.0105),
}

# ---------- olhos ----------
# Curvas lidas da malha, em |x|: borda de baixo do cílio, borda da pálpebra de baixo e o y de cada uma.
CIL = np.array([(.0335, -.1380, .7060), (.0383, -.1356, .7098), (.0423, -.1356, .7142), (.0476, -.1351, .7191), (.0540, -.1346, .7220), (.0608, -.1326, .7240),
                (.0686, -.1302, .7245), (.0755, -.1268, .7225), (.0823, -.1229, .7191), (.0872, -.1190, .7152), (.0916, -.1150, .7103), (.0945, -.1121, .7045), (.1020, -.1110, .7030)])
PAL = np.array([(.0335, -.1370, .7025), (.0354, -.1341, .6908), (.0364, -.1336, .6844), (.0388, -.1331, .6790), (.0427, -.1326, .6747), (.0476, -.1321, .6717),
                (.0550, -.1307, .6698), (.0628, -.1282, .6698), (.0711, -.1248, .6712), (.0784, -.1204, .6742), (.0843, -.1160, .6781), (.0887, -.1126, .6825),
                (.0936, -.1102, .6932), (.0950, -.1110, .7010), (.1020, -.1110, .7030)])
ax, lado_v = np.abs(Q[:, 0]), np.sign(Q[:, 0])
em = lambda c, k, x=None: np.interp(ax if x is None else x, c[:, 0], c[:, k])
uy, uz, ly, lz = em(CIL, 1), em(CIL, 2), em(PAL, 1), em(PAL, 2)
ilha_v = np.zeros(len(P0), int)
SOBR, IRIS_ = [], []
for k, g in enumerate(m.soltos()):
    p = P0[np.unique(m.T[g])]
    ilha_v[np.unique(m.T[g])] = k
    c_ = np.abs(p.mean(0))
    if len(g) == 58 and abs(c_[2] - .746) < .01:
        SOBR.append(k)
    if len(g) == 27 and abs(c_[2] - .697) < .01:
        IRIS_.append(k)
if len(SOBR) != 2 or len(IRIS_) != 2:
    sys.exit(f'Esperava 2 sobrancelhas e 2 íris, vieram {len(SOBR)} e {len(IRIS_)}.')
ilha_q = np.where(eh_pele, ilha_v[de], -1)
sobr, iris = np.isin(ilha_q, SOBR), np.isin(ilha_q, IRIS_)
regiao_o = eh_pele & rosto_v[de] & ~sobr & ~iris & (ax > .031) & (ax < .1065) & (Q[:, 1] < -.095) & (Q[:, 1] > -.150)
du, dl = Q[:, 2] - uz, Q[:, 2] - lz
nor_v = np.array([v.normal[:] for v in me.vertices])
vao = np.maximum(uz - lz, 1e-4)
# Piso da órbita: fica parado.
piso = regiao_o & (ax < .0935) & (ax > .045) & (dl > .008) & (du < -.004) & (nor_v[:, 2] > -.5) & (Q[:, 1] > uy + .001)
cilio = regiao_o & ~piso & (du > -.0045) & (du < np.where(ax > .088, .0125, .0095)) & (ax < .1055)
baixo_o = regiao_o & ~piso & ~cilio & (np.abs(dl) < .0045)
acima = regiao_o & ~cilio & (du > .009) & (du < .035)
abaixo = regiao_o & ~baixo_o & ~piso & (dl < -.004) & (dl > -.030)
some = suave((.1060 - ax) / .014)                      # a ponta do cílio, no canto de fora, quase não anda
diz(f'olhos: {cilio.sum()} pontos no cílio, {baixo_o.sum()} na pálpebra de baixo, {piso.sum()} no piso, {iris.sum()} nas íris')


def palpebra(cima=None, baixo=None, fino=1., lados=(1, -1), puxa=.16):
    """`cima` e `baixo` recebem |x| e devolvem a nova altura da borda. Sem valor, a borda não anda."""
    x = np.clip(ax, .0335, .1020)
    nu = uz if cima is None else cima(x)
    nl = lz if baixo is None else baixo(x)
    nu = uz + (nu - uz) * some
    if cima is not None and baixo is not None:          # fechando: a de baixo sobe até encostar, inclusive nos cantos
        fecha = suave((baixo(x) - cima(x) + .004) / .003)
    else:
        fecha = 0
    nl = np.minimum(lz + (nl - lz) * some, nu)
    nl = nl + (nu - nl) * fecha
    d = np.zeros_like(Q)
    vale = np.isin(lado_v, lados)
    plano = lambda z: uy + (ly - uy) * np.clip((uz - z) / vao, 0, 1) - .0016 * np.sin(np.pi * np.clip((uz - z) / vao, 0, 1)) * np.clip(vao / .04, 0, 1)
    s = cilio & vale
    d[s, 2] = (nu + du * fino - Q[:, 2])[s]
    d[s, 1] = (plano(nu) - uy)[s]
    s = baixo_o & vale
    d[s, 2] = (nl - lz)[s]
    d[s, 1] = (plano(nl) - ly)[s]
    s = acima & vale
    d[s, 2] = ((nu - uz) * puxa * (1 - suave((du - .009) / .026)))[s]
    s = abaixo & vale
    d[s, 2] = ((nl - lz) * .45 * (1 - suave((-dl - .003) / .026)))[s]
    return fechada + d


def olhar(dx=0., dz=0., escala=1.):
    d = np.zeros_like(Q)
    for k in IRIS_:
        s = ilha_q == k
        c_ = Q[s].mean(0)
        d[s] = (Q[s] - c_) * (escala - 1)
        d[s, 1] *= .4
        d[s, 0] += dx
        d[s, 1] += dx * np.sign(c_[0]) * .38
        d[s, 2] += dz
    return fechada + d


_t = m.T[(lab == nomes.index('rosto')) & ~np.isin(ilha_v[m.T[:, 0]], SOBR + IRIS_) & (m.nor[:, 1] < -.2)]
TESTA = BVHTree.FromPolygons(P0.tolist(), _t.tolist())


def pele_em(x, z):
    a_ = TESTA.ray_cast(Vector((x, -1, z)), Vector((0, 1, 0)))[0]
    return a_.y if a_ else None


def sobrancelha(dentro, fora, arco=0., lados=(1, -1), grossa=1.):
    d = np.zeros_like(Q)
    for i in np.flatnonzero(sobr & np.isin(lado_v, lados)):
        t = np.clip((ax[i] - .025) / .058, 0, 1)
        meio = np.interp(ax[i], [.025, .045, .065, .083], [.7345, .7455, .7520, .7560])
        nz = Q[i, 2] + dentro * (1 - t) + fora * t + arco * math.sin(math.pi * t) + (Q[i, 2] - meio) * (grossa - 1)
        a_, b_ = pele_em(Q[i, 0], Q[i, 2]), pele_em(Q[i, 0], nz)
        d[i, 2] = nz - Q[i, 2]
        d[i, 1] = (b_ - a_ if a_ is not None and b_ is not None else 0) - .0025
    return fechada + d


fechada = boca(.0225, .6310, .6278, .6278, redonda=1, dc=0, db=0, lingua=0)
zu = lambda x: np.interp(x, CIL[:, 0], CIL[:, 2])
zl = lambda x: np.interp(x, PAL[:, 0], PAL[:, 2])
tt = lambda x: np.clip((x - .036) / .055, 0, 1)
linha = lambda x: zl(x) + (zu(x) - zl(x)) * .20
curva = lambda x: np.maximum(.6845 + .0215 * np.clip(1 - ((x - .0645) / .0330) ** 2, 0, 1), np.minimum(zl(x) + .001, .70))
FORMAS.update({
    'piscar_E': palpebra(linha, linha, .62, (1,)),
    'piscar_D': palpebra(linha, linha, .62, (-1,)),
    'olhos_riso': palpebra(curva, curva, .62),
    'olhos_susto': palpebra(lambda x: zu(x) + .0045, lambda x: zl(x) - .0025, puxa=.8),
    'olhos_tedio': palpebra(lambda x: np.minimum(zu(x), .7085), fino=.85),
    'olhos_brava': palpebra(lambda x: zu(x) - .0165 * (1 - tt(x)) ** 1.2, lambda x: zl(x) + .0030),
    'olhos_triste': palpebra(lambda x: zu(x) - .0125 * tt(x), lambda x: zl(x) + .0020, .9),
    'olhar_E': olhar(.0095),
    'olhar_D': olhar(-.0095),
    'olhar_cima': olhar(0, .0080),
    'olhar_baixo': olhar(0, -.0075),
    'iris_pequena': olhar(escala=.68),
    'sobr_brava': sobrancelha(-.0085, .0040, grossa=1.4),
    'sobr_triste': sobrancelha(.0175, -.0110, grossa=1.3),
    'sobr_alta': sobrancelha(.0095, .0070, arco=.0025, grossa=1.2),
    'sobr_torta': sobrancelha(.0110, .0090, arco=.002, lados=(1,), grossa=1.3) + sobrancelha(-.0070, -.0010, lados=(-1,), grossa=1.3) - fechada,
})
me.vertices.foreach_set('co', fechada.ravel())
ob.shape_key_add(name='Base')
for nome, p in FORMAS.items():
    kb = ob.shape_key_add(name=nome)
    kb.data.foreach_set('co', p.ravel())
    kb.value = 0
me.shape_keys.key_blocks['boca_sorrisao'].value = 1    # abre com a cara aprovada
diz(f'formas: {len(FORMAS)}; maior mudança do sorrisão contra o original fora das mãos: {np.abs(Q[eh_pele & ~luva[de] & ~outras[de]] - P0[de[eh_pele & ~luva[de] & ~outras[de]]]).max() if (eh_pele & ~luva[de] & ~outras[de]).any() else 0:.1e}')

# ---------- pintura ----------
nos = {}
for no in me.materials[0].node_tree.nodes:
    if no.type == 'TEX_IMAGE' and no.image:
        nos[next(k for k in ('basecolor', 'normal', 'rm') if k in no.image.name)] = no
tela = {k: ler_pixels(no.image).copy() for k, no in nos.items()}
N = tela['basecolor'].shape[0]
me.calc_loop_triangles()
uvs = np.empty(len(me.loops) * 2)
me.uv_layers[cam_uv].data.foreach_get('uv', uvs)
uvs = uvs.reshape(-1, 2)
tri_l = np.array([t.loops[:] for t in me.loop_triangles])
tri_v = np.array([t.vertices[:] for t in me.loop_triangles])
hexa = lambda h: np.array((h >> 16 & 255, h >> 8 & 255, h & 255), np.float32) / 255
# h: distância até a quina; positiva na pele, negativa para dentro da boca.
h = np.sqrt(((Q[:, None] - pq[None]) ** 2).sum(2)).min(1)
h[interno] *= -1
h[eh_pele & quina[de]] = 0
h[parte >= 2] = -.02
cima_v = suave((Q[:, 2] - np.interp(np.abs(Q[:, 0]), [0, .02, .03, CANTO], [.6255, .627, .630, canto_z - .002])) / .008 + .5)
le = lambda u: tela['basecolor'][np.clip((u[:, 1] * N).astype(int), 0, N - 1), np.clip((u[:, 0] * N).astype(int), 0, N - 1)]
cor_v = np.zeros((len(Q), 3))
cor_v[tri_v.ravel()] = le(uvs[tri_l.ravel()])
limpo = np.flatnonzero(perto & ~interno & (h > .0045) & (h < .016) & (Q[:, 2] < .652))
w = 1 / (((Q[:, None] - Q[limpo][None]) ** 2).sum(2) + 1e-8) ** 1.5
pele_c = (w @ cor_v[limpo]) / w.sum(1, keepdims=True)
rug = np.array((1., .85, 0.))       # áspero e sem metal: a boca não brilha

# Fundo do miolo antigo: cor de dentro da boca, para nada claro vazar na redução.
a, b = np.floor((c - r * 1.12) * N).astype(int), np.ceil((c + r * 1.12) * N).astype(int)
tela['basecolor'][a[1]:b[1], a[0]:b[0]] = hexa(0x6d262d)
mexe = np.zeros((N, N), bool)
for t in np.flatnonzero((h[tri_v] < .0065).all(1) & (perto | interno | (parte > 0))[tri_v].all(1)):
    vs, q = tri_v[t], uvs[tri_l[t]] * N - .5
    novo = parte[vs].max() > 0 and not (parte[vs] == 0).any()
    fg = 2.5
    lo_, hi_ = np.floor(q.min(0) - fg).astype(int), np.ceil(q.max(0) + fg).astype(int)
    gx, gy = np.meshgrid(np.arange(lo_[0], hi_[0] + 1), np.arange(lo_[1], hi_[1] + 1))
    (xa, ya), (xb, yb), (xc, yc) = q
    det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
    if abs(det) < 1e-9:
        continue
    u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
    v_ = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
    s_ = 1 - u - v_
    alt = abs(det) / np.maximum([np.hypot(xb - xc, yb - yc), np.hypot(xc - xa, yc - ya), np.hypot(xa - xb, ya - yb)], 1e-9)
    tol = fg if (h[vs] <= 0).any() else 0.
    ok = (u * alt[0] >= -tol) & (v_ * alt[1] >= -tol) & (s_ * alt[2] >= -tol)
    dentro = (u >= -1e-6) & (v_ >= -1e-6) & (s_ >= -1e-6)
    ok &= dentro | ~mexe[gy, gx]
    k = np.clip(np.stack([u, v_, s_], -1)[ok], 0, 1)
    k /= k.sum(1, keepdims=True)
    iy, ix = gy[ok], gx[ok]
    pt = parte[vs].max()
    if pt == 0 or (parte[vs] == 0).any():
        hh, cc = k @ h[vs], (k @ cima_v[vs])
        atual = tela['basecolor'][iy, ix]
        troca = suave((.0058 - hh) / .002)[:, None]
        cor = atual * (1 - troca) + (k @ pele_c[vs]) * troca
        # Em cima o traço fica na quina. Embaixo a pele dobra para dentro e o traço
        # fica encostado nos dentes, como no desenho aprovado.
        onde = -.0062 + .0066 * cc
        lin = np.clip((onde - hh) / .0004 + .5, 0, 1)[:, None]
        cor = cor * (1 - lin) + hexa(0x5a2a1c) * lin
        den = suave((onde - .0014 - hh) / .002)[:, None]
        cor = cor * (1 - den) + hexa(0x7a3036) * den
        plano = suave((.003 - hh) / .002)[:, None]
    else:
        f = (k @ prof[vs])[:, None]
        if pt == 1:
            cor = hexa(0x8a3a3e) * (1 - suave(f * 2.4)) + hexa(0x3a1019) * suave(f * 2.4)
        elif pt in (2, 3):
            z = (k @ Q[vs][:, 2])
            som = suave(1 - np.abs(z - ENCONTRO) / .0011)[:, None] * .06
            cor = hexa(0xf6efe8) * (1 - som)
        else:
            cor = hexa(0xdd7b80) * (1 - .35 * f)
        plano = 1.
    tela['basecolor'][iy, ix] = cor
    for nome, val in (('normal', np.array((.5, .5, 1.))), ('rm', rug)):
        tela[nome][iy, ix] = tela[nome][iy, ix] * (1 - plano) + val * plano
    mexe[gy[dentro & ok], gx[dentro & ok]] = True


def pintar(quais, cor, folga=2.):
    """Repinta triângulos inteiros. `cor(pos, atual)` recebe a posição 3D de cada pixel."""
    for t in np.flatnonzero(quais):
        vs, q = tri_v[t], uvs[tri_l[t]] * N - .5
        lo_, hi_ = np.floor(q.min(0) - folga).astype(int), np.ceil(q.max(0) + folga).astype(int)
        gx, gy = np.meshgrid(np.arange(lo_[0], hi_[0] + 1), np.arange(lo_[1], hi_[1] + 1))
        (xa, ya), (xb, yb), (xc, yc) = q
        det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
        if abs(det) < 1e-9:
            continue
        u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
        v_ = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
        alt = abs(det) / np.maximum([np.hypot(xb - xc, yb - yc), np.hypot(xc - xa, yc - ya), np.hypot(xa - xb, ya - yb)], 1e-9)
        ok = (u * alt[0] >= -folga) & (v_ * alt[1] >= -folga) & ((1 - u - v_) * alt[2] >= -folga)
        ok &= ~feito[gy, gx]
        if not ok.any():
            continue
        k = np.clip(np.stack([u, v_, 1 - u - v_], -1)[ok], 0, 1)
        k /= k.sum(1, keepdims=True)
        iy, ix = gy[ok], gx[ok]
        tela['basecolor'][iy, ix] = cor(k @ Q[vs], tela['basecolor'][iy, ix])
        tela['normal'][iy, ix] = (.5, .5, 1.)


feito = np.zeros((N, N), bool)
# O branco do olho tinha uma íris pintada, que ficaria para trás quando a de verdade se mexe.
osso = [cilio | baixo_o | piso]
dentro_o = osso[0][tri_v].all(1) & piso[tri_v].any(1)


def branco(p, a):
    x = np.abs(p[:, 0])
    if x.mean() > .0885:                              # beirada do canto de fora: some atrás do cílio
        return np.tile(hexa(0x4a1f0e), (len(p), 1))
    k = suave((p[:, 2] - np.interp(x, CIL[:, 0], CIL[:, 2]) + .010) / .010)[:, None]
    c_ = hexa(0xf5f1ec) * (1 - k) + hexa(0xcbb9b4) * k
    k = suave((x - .0365) / .0030)[:, None]           # canto de dentro termina em pele
    return c_ * k + hexa(0xd39a78) * (1 - k)


pintar(dentro_o, branco)
# Cílio com borda limpa: a tinta borrada para cima viraria pelos quando a pálpebra desce.
MARROM = hexa(0x4a1f0e)
nt = np.cross(Q[tri_v[:, 1]] - Q[tri_v[:, 0]], Q[tri_v[:, 2]] - Q[tri_v[:, 0]])
nt /= np.maximum(np.linalg.norm(nt, axis=1, keepdims=True), 1e-12)
no_rosto = (regiao_o & ~piso)[tri_v].all(1) & ~dentro_o
ponta = no_rosto & (ax[tri_v].min(1) > .0925) & (Q[tri_v][:, :, 2].min(1) > .688) & (Q[tri_v][:, :, 2].max(1) < .716)


def tinta_cilio(p, a):
    x = np.abs(p[:, 0])
    alt = p[:, 2] - np.interp(x, CIL[:, 0], CIL[:, 2])
    ate = np.interp(x, [.033, .038, .045, .078, .088, .094], [.0015, .0030, .0052, .0052, .0062, .0085])
    k = np.clip((ate - alt) / .0005 + .5, 0, 1)[:, None]
    w = 1 / (((p[:, None] - Q[bons_o][None]) ** 2).sum(2) + 1e-7)
    return ((w @ cor_v[bons_o]) / w.sum(1, keepdims=True)) * (1 - k) + MARROM * k


pele_boa = np.abs(cor_v - np.array((238, 187, 144)) / 255).max(1) < .045
bons_o = np.flatnonzero(regiao_o & ~cilio & ~baixo_o & ~piso & pele_boa & (Q[:, 1] < -.105))
frente = nt[:, 1] < -.15
lash = no_rosto & (ax[tri_v].min(1) > .0360) & (cilio | acima)[tri_v].all(1) & cilio[tri_v].any(1) & ~ponta & (ax[tri_v].max(1) < .0965)
pintar(lash & frente, tinta_cilio)
pintar(lash & ~frente, lambda p, a: np.tile(MARROM, (len(p), 1)))
pintar(ponta & ~frente, lambda p, a: np.tile(MARROM, (len(p), 1)), .3)
# Canto de dentro: a moldura branca vira pele, senão aparece com o olho fechado.
canto_o = no_rosto & (ax[tri_v].max(1) < .0400) & (Q[tri_v][:, :, 2].max(1) < .7135) & (Q[tri_v][:, :, 2].min(1) > .682)
pintar(canto_o, lambda p, a: a + (hexa(0xe3aa86) - a) * suave((a.mean(1) - .40) / .15)[:, None])
# Quina da pálpebra de baixo: pele em sombra, sem o serrilhado branco e preto.
quina_o = no_rosto & baixo_o[tri_v].all(1) & (ax[tri_v].max(1) < .092)
pintar(quina_o, lambda p, a: np.tile(hexa(0xdba07c), (len(p), 1)))
# O branco do olho tinha vazado para a pele em volta: não se nota aberto, vira fresta quando fecha.
em_volta = (eh_pele & rosto_v[de] & ~sobr & ~iris & ~piso & (ax > .018) & (ax < .108) & (Q[:, 2] > .655) & (Q[:, 2] < .7135) & (Q[:, 1] < -.10))[tri_v].all(1) & ~dentro_o


def sem_branco(p, a):
    w = 1 / (((p[:, None] - Q[bons_o][None]) ** 2).sum(2) + 1e-7)
    c = (w @ cor_v[bons_o]) / w.sum(1, keepdims=True)
    k = suave((a[:, 2] / np.maximum(a[:, 0], .05) - .68) / .10) * suave((a.mean(1) - .55) / .15)
    return a + (c - a) * k[:, None]


pintar(em_volta, sem_branco, 1.)
# Sobrancelha inteira na mesma tinta: a ponta estava com cor de pele.
ouro = cor_v[sobr]
fio = np.median(ouro[ouro[:, 0] - ouro[:, 2] > .42], 0) * .90
pintar(sobr[tri_v].all(1), lambda p, a: np.tile(fio, (len(p), 1)))
# A testa tinha uma cópia da sobrancelha, com borrões em volta.
dist_s = np.array([np.sqrt(((Q[sobr] - p) ** 2).sum(1)).min() if perto_ else 9 for p, perto_ in zip(Q, regiao_o | (eh_pele & rosto_v[de] & (Q[:, 2] > .72) & (Q[:, 2] < .775) & (ax < .1)))])
pele_t = eh_pele & rosto_v[de] & ~sobr & ~iris & ~cilio & (Q[:, 1] < -.10) & (nor_v[:, 1] < -.3)
alvo_t = pele_t[tri_v].all(1) & (dist_s[tri_v].min(1) < .012)
bons = np.flatnonzero(pele_t & (Q[:, 2] > .725) & (Q[:, 2] < .765) & (np.abs(cor_v - np.array((235, 184, 142)) / 255).max(1) < .05))


def sem_copia(p, a):
    w = 1 / (((p[:, None] - Q[bons][None]) ** 2).sum(2) + 1e-7)
    c = (w @ cor_v[bons]) / w.sum(1, keepdims=True)
    k = suave((np.abs(a - c).max(1) - .02) / .04)[:, None]
    return a * (1 - k) + c * k


diz(f'pintura dos olhos: {dentro_o.sum()} triângulos de branco, {alvo_t.sum()} na testa, {len(bons)} amostras de pele')
pintar(alvo_t, sem_copia)
for nome, no in nos.items():
    velha = no.image
    jpg = nome != 'rm'
    img = bpy.data.images.new('rudeus_' + nome, N, N, alpha=False)
    img.colorspace_settings.name = velha.colorspace_settings.name
    z = np.ones((N, N, 4), np.float32)
    z[:, :, :3] = np.clip(tela[nome], 0, 1)
    img.pixels.foreach_set(z.ravel())
    img.file_format = 'JPEG' if jpg else 'PNG'
    cam = arq('rudeus_' + nome + ('.jpg' if jpg else '.png'))
    img.save(filepath=cam, quality=97)
    bpy.data.images.remove(img)
    no.image = bpy.data.images.load(cam)
    no.image.colorspace_settings.name = velha.colorspace_settings.name
    no.image.pack()
    bpy.data.images.remove(velha)

# De que peça é cada ponto, para o esqueleto. Os pontos novos são do rosto.
peca_v = np.full(len(P0), nomes.index('rosto'))
peca_v[m.T.ravel()] = np.repeat(lab, 3)
at = me.attributes.new('peca', 'INT', 'POINT')
at.data.foreach_set('value', np.where(de >= 0, peca_v[de], nomes.index('rosto')).astype(np.int32))
ob['pecas'] = nomes
for nome in ('orig', 'prof'):
    if nome in me.attributes:
        me.attributes.remove(me.attributes[nome])
del ob['uv_base']
ob.name = me.name = 'Rudeus'
bpy.ops.wm.save_as_mainfile(filepath=arq('modelo_pronto.blend'), compress=True)
# Para o jogo: PNG, porque o Bevy daqui não lê JPEG, e o mesmo tamanho da Mine. Os 4K ficam no .blend.
for nome, no in nos.items():
    k = N // (1024 if nome == 'rm' else 2048)
    a = np.ones((N // k, N // k, 4), np.float32)
    a[:, :, :3] = np.clip(tela[nome], 0, 1).reshape(N // k, k, N // k, k, 3).mean((1, 3))
    img = bpy.data.images.new('rudeus_' + nome + '_jogo', N // k, N // k, alpha=False)
    img.colorspace_settings.name = no.image.colorspace_settings.name
    img.pixels.foreach_set(a.ravel())
    img.file_format = 'PNG'
    img.pack()
    no.image = img
bpy.ops.export_scene.gltf(filepath=arq('modelo_pronto.glb'), export_format='GLB', export_morph=True, export_morph_normal=True, export_image_format='AUTO', export_try_sparse_sk=False)


def acertar_luz(caminho):
    """A pálpebra que desce fica quase plana e inclinada para baixo, e escurecia. Aponta a normal para fora do rosto."""
    import struct
    with open(caminho, 'rb') as f_:
        d_ = f_.read()
    n_ = struct.unpack('<I', d_[12:16])[0]
    j, b = json.loads(d_[20:20 + n_]), bytearray(d_[28 + n_:])

    def ve(i):
        a = j['accessors'][i]
        v = j['bufferViews'][a['bufferView']]
        return np.frombuffer(b, np.float32, a['count'] * 3, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, 3)
    pr = j['meshes'][0]['primitives'][0]
    pos, nor = ve(pr['attributes']['POSITION']), ve(pr['attributes']['NORMAL'])
    q = np.column_stack([pos[:, 0], -pos[:, 2], pos[:, 1]])
    kd_ = KDTree(len(fechada))
    for i, p in enumerate(fechada):
        kd_.insert(p, i)
    kd_.balance()
    de_ = np.array([kd_.find(x)[1] for x in q])
    pode = (cilio & (du > .001) | acima)[de_]
    for nome, alvo in zip(j['meshes'][0]['extras']['targetNames'], pr['targets']):
        if not nome.startswith(('piscar', 'olhos')):
            continue
        dp, dn = ve(alvo['POSITION']), ve(alvo['NORMAL'])
        dn.flags.writeable or sys.exit('GLB só de leitura')
        anda = np.clip(-dp[:, 1] / .020, 0, 1) * pode
        s_ = np.flatnonzero(anda > 0)
        # glTF: x, altura, frente. Mantém o lado e zera a inclinação.
        quer = np.column_stack([nor[s_, 0], np.full(len(s_), .06), np.maximum(nor[s_, 2], .5)])
        quer /= np.linalg.norm(quer, axis=1, keepdims=True)
        w = anda[s_, None]
        dn[s_] = dn[s_] * (1 - w) + (quer - nor[s_]) * w
    J = json.dumps(j, separators=(',', ':')).encode()
    J += b' ' * (-len(J) % 4)
    with open(caminho, 'wb') as f_:
        f_.write(struct.pack('<4sII', b'glTF', 2, 28 + len(J) + len(b)) + struct.pack('<I4s', len(J), b'JSON') + J + struct.pack('<I4s', len(b), b'BIN\0') + b)


acertar_luz(arq('modelo_pronto.glb'))
diz('pronto:', len(me.polygons), 'triângulos,', len(me.vertices), 'pontos')
