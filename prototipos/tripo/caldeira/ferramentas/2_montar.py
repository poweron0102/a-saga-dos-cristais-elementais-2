"""Etapa 2 (Blender). Reduz, faz o que faltava da folha aprovada (mãos, canudos, mandíbula, placa, olho), abre a UV, põe os ossos e mede a sombra.
Uso: -- pasta   (lê pecas.npz; grava montado.blend, malha.npz e sombra.png)"""
import math, os, sys
import bpy, bmesh, numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from medidas import *

pasta = sys.argv[sys.argv.index('--') + 1]
ALVO = dict(corpo=12500, tampa=2100, ombro=620, braco=260, antebraco=1500)
# O que cada face é, para a pintura. As da Tripo (0) são reconhecidas pelo lugar.
TRIPO, COBRE, LATAO, FERRO, ESCURO, EIXO, GLOBO, LISO, DENTE, BRASA = range(10)
bpy.ops.wm.read_factory_settings(use_empty=True)
cena = bpy.context.scene; Z = np.load(f'{pasta}/pecas.npz'); PARTES = {}


class Peca:
    """Malha de uma parte, juntando pedaços. Cada pedaço sabe o osso e o material."""
    def __init__(s, nome): s.nome, s.bm = nome, bmesh.new(); s.mat = s.bm.faces.layers.int.new('mat'); s.osso = s.bm.verts.layers.int.new('osso'); s.duro = s.bm.faces.layers.int.new('duro'); PARTES[nome] = s
    def poe(s, bm, osso, mat=None, duro=0, M=None):
        if M: bm.transform(M)
        v = {}
        for a in bm.verts: v[a] = s.bm.verts.new(a.co); v[a][s.osso] = NOMES.index(osso)
        m = bm.faces.layers.int.get('mat')
        for f in bm.faces:
            try: g = s.bm.faces.new([v[a] for a in f.verts])
            except ValueError: continue
            g[s.mat] = f[m] if mat is None and m else (mat or 0); g[s.duro] = duro; g.smooth = True
        bm.free()


NOMES = list(ossos()); LUGAR = {n: Vector(p) for n, (_, p) in ossos().items()}
T, R = Matrix.Translation, Matrix.Rotation


def torno(perfil, lados=18, mats=None, eixo='Z'):
    """Perfil (raio, altura) girado. Raio zero fecha a ponta. `mats` dá o material de cada trecho."""
    bm = bmesh.new(); m = bm.faces.layers.int.new('mat'); voltas = []
    for r, z in perfil:
        voltas.append([bm.verts.new((0, 0, z))] if r < 1e-6 else [bm.verts.new((r * math.cos(a), r * math.sin(a), z)) for a in (2 * math.pi * i / lados for i in range(lados))])
    for k, (a, b) in enumerate(zip(voltas, voltas[1:])):
        for i in range(lados):
            j = (i + 1) % lados
            q = [a[0], b[j], b[i]] if len(a) == 1 else [a[i], a[j], b[0]] if len(b) == 1 else [a[i], a[j], b[j], b[i]]
            if len(a) == 1 and len(b) == 1: continue
            bm.faces.new(q)[m] = mats[k] if mats else 0
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if eixo == 'X': bm.transform(R(math.pi / 2, 4, 'Y'))
    if eixo == 'Y': bm.transform(R(-math.pi / 2, 4, 'X'))
    return bm


def caixa(c, t, chanfro=.006, afina=(1, 1), giro=None):
    """Caixa chanfrada. `afina` encolhe a ponta de baixo em x e y."""
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        k = afina if v.co.z < 0 else (1, 1); v.co = Vector((v.co.x * t[0] * k[0], v.co.y * t[1] * k[1], v.co.z * t[2]))
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=chanfro, segments=1, affect='EDGES', profile=.5)
    bm.transform(T(Vector(c)) @ (giro or Matrix())); return bm


def rebite(p, n, r, alto=.55, lados=8): return torno([(r, -r * .3), (r * .94, r * alto * .45), (r * .55, r * alto * .9), (0, r * alto)], lados), T(Vector(p)) @ Vector(n).to_track_quat('Z', 'Y').to_matrix().to_4x4()


def parafuso(p, n, r, giro):
    """Cabeça chata com fenda, como na placa da folha."""
    bm = torno([(r, -r * .4), (r, r * .28), (r * .86, r * .42), (0, r * .42)], 12); return bm, T(Vector(p)) @ Vector(n).to_track_quat('Z', 'Y').to_matrix().to_4x4() @ R(giro, 4, 'Z')


# ---------- o que veio da Tripo ----------
CHEIA = {}


def da_tripo(nome, lugar=(0, 0, 0)):
    v, f = Z[nome + '_v'] + np.array(lugar, np.float32), Z[nome + '_f']
    me = bpy.data.meshes.new(nome); me.from_pydata(v.tolist(), [], f.tolist()); me.update()
    n = np.empty(len(v) * 3, np.float32); me.vertex_normals.foreach_get('vector', n); CHEIA[nome] = (BVHTree.FromPolygons(v.tolist(), f.tolist()), v, f, n.reshape(-1, 3))
    o = bpy.data.objects.new(nome, me); cena.collection.objects.link(o); m = o.modifiers.new('reduz', 'DECIMATE'); m.ratio = ALVO[nome] / len(f); m.use_collapse_triangulate = True
    d = o.evaluated_get(bpy.context.evaluated_depsgraph_get()); bm = bmesh.new(); bm.from_mesh(d.to_mesh()); bpy.data.objects.remove(o); bm.faces.layers.int.new('mat'); return bm


corpo = Peca('corpo'); corpo.poe(da_tripo('corpo'), 'corpo', TRIPO); LISOS = [('corpo', 0)]
tampa = Peca('tampa'); tampa.poe(da_tripo('tampa'), 'tampa', TRIPO)
# A tampa solta: um aro fecha o corte por fora, e um disco quente fica por baixo dela.
tampa.poe(torno([(.215, .776), (.2385, .776), (.2420, .781), (.2405, .789), (.2300, .794), (.222, .797)], 40, [ESCURO, LATAO, LATAO, LATAO, LATAO]), 'tampa', M=T((0, -.004, 0)))
corpo.poe(torno([(.2500, .770), (.2440, .7765), (.2250, .7765), (.2180, .752), (0, .752)], 40, [LATAO, LATAO, ESCURO, BRASA]), 'cabeca', M=T((0, -.004, 0)))

# ---------- olho ----------
olho = Peca('olho'); O = Vector(OLHO)
n = 11; olho.poe(torno([(R_OLHO * math.sin(a), R_OLHO * math.cos(a)) for a in (math.pi * .62 * i / n for i in range(n + 1))], 20), 'olho', GLOBO, M=T(O) @ R(math.pi / 2, 4, 'X'))
for osso, s in (('palpebra_cima', 1), ('palpebra_baixo', -1)):
    bm = bmesh.new(); grade = []; r = R_OLHO + .0035
    for i in range(7):          # do eixo do lado até a frente, meia casca
        a = math.pi * .5 * i / 6; linha = []
        for j in range(17):
            b = math.pi * j / 16; linha.append(bm.verts.new((r * math.cos(b), -r * math.sin(b) * math.cos(a), s * r * math.sin(b) * math.sin(a))))
        grade.append(linha)
    borda = [bm.verts.new((v.co.x * .955, v.co.y * .955, 0)) for v in grade[0]]
    for a, b in zip([borda] + grade, grade):
        for j in range(16): bm.faces.new([a[j], a[j + 1], b[j + 1], b[j]] if s > 0 else [a[j], b[j], b[j + 1], a[j + 1]])
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4); bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    olho.poe(bm, osso, FERRO, M=T(O))

corpo.poe(torno([(.0600, -.012), (.0600, .001), (.0628, .005), (.0668, .005), (.0690, .001)], 32, [ESCURO, FERRO, FERRO, FERRO]), 'cabeca', M=T((0, -.3080, OLHO[2])) @ R(math.pi / 2, 4, 'X'))

# ---------- mandíbula ----------
mand = Peca('mandibula'); D = Vector(DOBRADICA); A, B = .262, .192
def arco(a, fora=0): return Vector(((A + fora) * math.sin(a), D.y - (B + fora) * math.cos(a), 0))
bm = bmesh.new(); voltas = []; N = 22
for i in range(N + 1):
    a = math.radians(-88 + 176 * i / N); k = abs(a) / math.radians(88); sobe = .050 * k ** 3.2; alto = .034 * (1 - .25 * k ** 3)
    voltas.append([bm.verts.new(arco(a, e) + Vector((0, 0, .470 + sobe + z * alto))) for e, z in ((-.010, -.85), (.008, -1), (.014, -.78), (.011, .8), (.004, 1), (-.010, 1))])
for p, q in zip(voltas, voltas[1:]):
    for j in range(6): bm.faces.new([p[j], q[j], q[(j + 1) % 6], p[(j + 1) % 6]])
bm.faces.new(voltas[0][::-1]); bm.faces.new(voltas[-1]); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); mand.poe(bm, 'mandibula', FERRO)
for g in (-54, -32, -11, 11, 32, 54):
    a = math.radians(g); sobe = .050 * (abs(a) / math.radians(88)) ** 3.2; frente = Vector((math.sin(a) / A, -math.cos(a) / B, 0)).normalized(); giro = R(math.atan2(frente.x, -frente.y), 4, 'Z')
    d = caixa((0, 0, 0), (.036, .024, .062), .006, (1.45, 1.05)); mand.poe(d, 'mandibula', DENTE, M=T(arco(a, .000) + Vector((0, 0, .512 + sobe))) @ giro)
for g in (-66, -43, -21.5, 0, 21.5, 43, 66):
    a = math.radians(g); sobe = .050 * (abs(a) / math.radians(88)) ** 3.2; b, M = rebite(arco(a, .0125) + Vector((0, 0, .461 + sobe)), (math.sin(a) / A, -math.cos(a) / B, 0), .0105); mand.poe(b, 'mandibula', FERRO, M=M)
for s in (-1, 1):
    b = torno([(0, -.016), (.050, -.016), (.0535, -.011), (.0535, .013), (.0500, .0185), (.031, .0195), (.029, .0165), (.0245, .0165), (.0235, .0285), (.0195, .0315), (0, .0315)], 22, [LATAO] * 5 + [ESCURO] * 2 + [LATAO] * 3, 'X')
    mand.poe(b, 'mandibula', M=T((s * .258, D.y, D.z)) @ (Matrix() if s > 0 else R(math.pi, 4, 'Z')))

# ---------- placa ----------
placa = Peca('placa'); bm = bmesh.new(); fr, tr = [], []
def na_placa(x, z, e): return Vector((x, -.376 + x * x * .85 + (z - .245) ** 2 * .35 - e, z))
L, H, C = .150, .132, .026; xs = np.r_[-L, np.linspace(-L + C, L - C, 6), L]; zs = np.r_[-H, np.linspace(-H + C, H - C, 5), H]
gr = {}
for camada, e, k in ((0, 0, 1), (1, .013, 1), (2, .020, .955)):
    for i, x in enumerate(xs):
        for j, z in enumerate(zs):
            if (i in (0, 7)) and (j in (0, 6)): continue
            if camada != 2 and 0 < i < 7 and 0 < j < 6: continue
            gr[camada, i, j] = bm.verts.new(na_placa(x * k, .245 + z * k, e))
for i in range(7):
    for j in range(6):
        q = [gr[2, a, b] for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)) if (2, a, b) in gr]; bm.faces.new(q)
volta = [(i, 0) for i in range(1, 7)] + [(7, j) for j in range(1, 6)] + [(i, 6) for i in range(6, 0, -1)] + [(0, j) for j in range(5, 0, -1)]
for (a, b), (c, d) in zip(volta, volta[1:] + volta[:1]):
    for k in (0, 1): bm.faces.new([gr[k, a, b], gr[k, c, d], gr[k + 1, c, d], gr[k + 1, a, b]])
bm.faces.new([gr[0, i, j] for i, j in volta][::-1]); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); placa.poe(bm, 'placa', FERRO)
for i, (x, z) in enumerate(((-1, 1), (1, 1), (-1, -1), (1, -1))):
    p = na_placa(x * .112, .245 + z * .094, .0205); b, M = parafuso(p, (p.x * -1.7 * -1, -1, 0), .0195, (.9, -.5, .5, -.8)[i]); placa.poe(b, 'placa', LATAO, M=M)

# ---------- braço direito ----------
S0, E0, W0 = Vector(OMBRO), Vector(COTOVELO), Vector(PUNHO); rb, _, boca = Z['_medidas']
braco = Peca('braco_D'); braco.poe(da_tripo('ombro', S0), 'ombro_D', TRIPO)
bm = bmesh.new(); bmesh.ops.create_uvsphere(bm, u_segments=18, v_segments=10, radius=rb - .0022); braco.poe(bm, 'ombro_D', FERRO, M=T(S0))
braco.poe(da_tripo('braco', E0), 'braco_D', COBRE)
braco.poe(torno([(.0465, .150), (.0465, .116)], 18), 'braco_D', EIXO, M=T(E0))
braco.poe(torno([(.0521, .050), (.0535, .040), (.0540, .012), (.0505, .004), (.034, .004), (0, .03)], 18, [COBRE, COBRE, COBRE, ESCURO, ESCURO]), 'braco_D', M=T(E0))
pt = Z['_perfil_eixo']; esc = [(0, pt[0][0] - .001)] + [(float(r), float(t)) for t, r in pt[[0, 3, 5, 7, 14, 15, 17, 21, 23, 33, 35, 37, 40, 42, 44, 50, 54, 56]]] + [(0, float(pt[-1][0]) + .001)]
braco.poe(torno(esc, 16, None, 'X'), 'antebraco_D', EIXO, M=T(E0))
braco.poe(da_tripo('antebraco', E0), 'antebraco_D', TRIPO)
braco.poe(torno([(.0780, -.0425), (.0755, -.0345), (.0610, -.0345), (.0560, -.052), (0, -.052)], 22, [LATAO, LATAO, ESCURO, ESCURO]), 'antebraco_D', M=T(E0))

# mão: a palma olha para trás (+Y) e o polegar para o corpo (+X)
mao = Peca('mao_D'); M0 = T(W0); BR = 'mao_D'
def dedo(osso, c, t, giro=None, mat=FERRO, afina=(.92, .9)): mao.poe(caixa(c, t, .0055, afina, giro), osso, mat, M=M0)
mao.poe(torno([(.030, .09), (.030, -.012), (.044, -.012), (.0460, -.016), (.0460, -.029), (.040, -.033)], 16, [EIXO, FERRO, FERRO, FERRO, FERRO]), BR, M=M0)
mao.poe(caixa((0, .002, -.066), (.132, .066, .076), .013, (1.03, .92)), BR, FERRO, M=M0)
mao.poe(caixa((0, -.036, -.064), (.116, .022, .070), .008, (1.02, .95)), BR, FERRO, M=M0)
for x in (-.043, .043): b, M = rebite((x, -.0465, -.078), (0, -1, 0), .0095); mao.poe(b, BR, FERRO, M=M0 @ M)
for i, x in enumerate(DEDOS, 1):
    a, b = f'dedo{i}_a_D', f'dedo{i}_b_D'; k = (.94, 1, .98, .88)[i - 1]
    mao.poe(torno([(0, -.0155), (.0150, -.0155), (.0150, .0155), (0, .0155)], 9, None, 'X'), a, EIXO, M=M0 @ T((x, .003, -.110)))
    dedo(a, (x, 0, -.110 - .021 * k), (.0315, .040, .034 * k)); mao.poe(torno([(0, -.0140), (.0135, -.0140), (.0135, .0140), (0, .0140)], 9, None, 'X'), b, EIXO, M=M0 @ T((x, .003, -.110 - .040 * k)))
    dedo(b, (x, .001, -.110 - .060 * k), (.0300, .037, .033 * k)); dedo(b, (x, .007, -.110 - .091 * k), (.0285, .032, .034 * k), R(-.28, 4, 'X'), afina=(.72, .66))
g = R(-.72, 4, 'Y'); p = Vector((.062, 0, -.045)); d = g @ Vector((0, 0, -1))
mao.poe(torno([(0, -.018), (.0175, -.018), (.0175, .018), (0, .018)], 9, None, 'Y'), 'polegar_a_D', EIXO, M=M0 @ T(p))
dedo('polegar_a_D', p + d * .024, (.037, .043, .038), g); q = p + d * .046; mao.poe(torno([(0, -.0155), (.0145, -.0155), (.0145, .0155), (0, .0155)], 9, None, 'Y'), 'polegar_b_D', EIXO, M=M0 @ T(q))
g2 = R(-.25, 4, 'Y'); d2 = g2 @ Vector((0, 0, -1)); dedo('polegar_b_D', q + d2 * .029, (.034, .039, .046), g2, afina=(.74, .7))

# canudo: três gomos e a boca de sino, como na folha
can = Peca('canudo_D'); P0 = M0
can.poe(torno([(.026, .20), (.026, .012), (.053, .012), (.0565, .007), (.0565, -.022), (.0530, -.028), (.0455, -.029), (.0455, -.124), (.0510, -.124), (.0530, -.128), (.0530, -.143), (.0500, -.148), (.036, -.148)], 18, [EIXO, FERRO, FERRO, FERRO, FERRO, FERRO, FERRO, LATAO, LATAO, LATAO, LATAO, ESCURO]), 'canudo1_D', M=P0)
can.poe(torno([(.0375, -.050), (.0375, -.232), (.0425, -.232), (.0445, -.236), (.0445, -.250), (.0415, -.255), (.028, -.255)], 16, [FERRO, LATAO, LATAO, LATAO, LATAO, ESCURO]), 'canudo2_D', M=P0)
can.poe(torno([(.0295, -.155), (.0295, -.338), (.0345, -.338), (.0360, -.343), (.0360, -.352), (.0335, -.357), (.0400, -.380), (.0530, -.405), (.0575, -.409), (.0575, -.418), (.0530, -.421), (.0475, -.418), (.0270, -.365), (0, -.350)], 18, [FERRO, LATAO, LATAO, LATAO, LATAO, LATAO, LATAO, LATAO, LATAO, LATAO, ESCURO, ESCURO, ESCURO]), 'canudo3_D', M=P0)

# ---------- vira objeto, com normais da malha cheia ----------
OBJ = {}
def normais(ob, fontes):
    """Cada canto copia a normal da malha cheia, do lado da sua própria face. Assim a quina continua quina."""
    me = ob.data; ns = [None] * len(me.loops); mat = me.attributes['mat'].data
    for p in me.polygons:
        fonte = fontes.get(p.index)
        for li in p.loop_indices:
            v = me.vertices[me.loops[li].vertex_index].co
            if fonte:
                bvh, V, F, N = fonte; q = v.lerp(p.center, .22); a = bvh.find_nearest(q)
                if a[0] is not None and a[1].dot(p.normal) > .35:
                    i, j, k = F[a[2]]; pesos = 1 / (np.linalg.norm(V[[i, j, k]] - np.array(a[0]), axis=1) + 1e-6); ns[li] = Vector((N[[i, j, k]] * pesos[:, None]).sum(0)).normalized(); continue
            ns[li] = None
    # O que foi feito aqui: média só entre faces com dobra pequena.
    viz = {}
    for p in me.polygons:
        for li in p.loop_indices: viz.setdefault(me.loops[li].vertex_index, []).append((p.normal, p.area))
    for p in me.polygons:
        for li in p.loop_indices:
            if ns[li] is None:
                s = Vector()
                for n, a in viz[me.loops[li].vertex_index]:
                    if n.dot(p.normal) > .80: s += n * a
                ns[li] = s.normalized() if s.length > 1e-12 else p.normal.copy()
    me.normals_split_custom_set(ns)


for nome, p in PARTES.items():
    me = bpy.data.meshes.new(nome); fonte_de = {}
    p.bm.verts.ensure_lookup_table(); bmesh.ops.triangulate(p.bm, faces=p.bm.faces); p.bm.faces.ensure_lookup_table()
    osso_v = [NOMES[v[p.osso]] for v in p.bm.verts]
    chave = {'corpo': {'corpo': 'corpo'}, 'tampa': {'tampa': 'tampa'}, 'braco_D': {'ombro_D': 'ombro', 'braco_D': 'braco', 'antebraco_D': 'antebraco'}}.get(nome, {})
    for f in p.bm.faces:
        if f[p.mat] == TRIPO or (nome == 'braco_D' and f[p.mat] == COBRE and all(v.co.z > E0.z + .045 for v in f.verts)):
            q = chave.get(NOMES[f.verts[0][p.osso]]); fonte_de[f.index] = CHEIA.get(q)
    p.bm.to_mesh(me); p.bm.free(); ob = bpy.data.objects.new(nome, me); cena.collection.objects.link(ob); OBJ[nome] = ob
    normais(ob, fonte_de)
    for n in sorted(set(osso_v)): ob.vertex_groups.new(name=n)
    if nome == 'corpo':
        for n in ('bojo', 'cabeca'): n in ob.vertex_groups or ob.vertex_groups.new(name=n)
        suave = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(min(1, max(0, (x - a) / (b - a))))
        for v, n in zip(me.vertices, osso_v):
            if n != 'corpo': ob.vertex_groups[n].add([v.index], 1, 'REPLACE'); continue
            z = v.co.z; c = suave(.450, .520, z); b = suave(.055, .13, z) * (1 - c)
            for g, w in (('cabeca', c), ('bojo', b), ('corpo', 1 - c - b)):
                if w > .001: ob.vertex_groups[g].add([v.index], w, 'REPLACE')
    else:
        for v, n in zip(me.vertices, osso_v): ob.vertex_groups[n].add([v.index], 1, 'REPLACE')
    print(f'  {nome:10s} {len(me.polygons)} triângulos')

# ---------- UV: uma folha só. O braço esquerdo usa a do direito ----------
def ativa(obs):
    bpy.ops.object.select_all(action='DESELECT')
    for o in obs: o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
obs = list(OBJ.values())
for o in obs: o.data.uv_layers.new(name='UVMap')
ativa(obs); bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=.0, area_weight=.4, correct_aspect=True, scale_to_bounds=False)
bpy.ops.uv.average_islands_scale(); bpy.ops.object.mode_set(mode='OBJECT')
for o in obs:       # rosto e olho com mais detalhe
    if o.name in ('olho', 'mandibula'):
        u = o.data.uv_layers[0].uv; a = np.empty(len(u) * 2, np.float32); u.foreach_get('vector', a); u.foreach_set('vector', a * (1.7 if o.name == 'olho' else 1.15))
bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.uv.select_all(action='SELECT'); bpy.ops.uv.pack_islands(rotate=True, margin_method='FRACTION', margin=.0022, shape_method='CONCAVE'); bpy.ops.object.mode_set(mode='OBJECT')

# ---------- sombra das dobras, com cada parte longe das outras ----------
copias = []
for i, o in enumerate(obs):
    c = o.copy(); c.data = o.data.copy(); c.location = (i * 6, 40, 0); cena.collection.objects.link(c); copias.append(c)
img = bpy.data.images.new('sombra', 1024, 1024); mt = bpy.data.materials.new('sombra'); mt.use_nodes = True; no = mt.node_tree.nodes.new('ShaderNodeTexImage'); no.image = img; mt.node_tree.nodes.active = no
for c in copias: c.data.materials.clear(); c.data.materials.append(mt)
ativa(copias); bpy.ops.object.join(); cena.render.engine = 'CYCLES'; cena.cycles.device = 'CPU'; cena.cycles.samples = 24; w = bpy.data.worlds.new('w'); cena.world = w; w.light_settings.distance = .22
bpy.ops.object.bake(type='AO', margin=6, use_clear=True); img.filepath_raw = f'{pasta}/sombra.png'; img.file_format = 'PNG'; img.save(); bpy.data.objects.remove(bpy.context.view_layer.objects.active)

sai = {}
for o in obs:
    me = o.data; n = len(me.loops); a = np.empty(n, np.int32); me.loops.foreach_get('vertex_index', a); co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get('co', co)
    u = np.empty(n * 2, np.float32); me.uv_layers[0].uv.foreach_get('vector', u); nn = np.empty(n * 3, np.float32); me.corner_normals.foreach_get('vector', nn); m = np.empty(len(me.polygons), np.int32); me.attributes['mat'].data.foreach_get('value', m)
    g = np.array([v.groups[0].group for v in me.vertices]); osso = np.array([o.vertex_groups[i].name for i in range(len(o.vertex_groups))])[g][a[::3]]
    sai |= {f'{o.name}_p': co.reshape(-1, 3)[a].reshape(-1, 3, 3), f'{o.name}_u': u.reshape(-1, 3, 2), f'{o.name}_n': nn.reshape(-1, 3, 3), f'{o.name}_m': m, f'{o.name}_o': osso}
np.savez_compressed(f'{pasta}/malha.npz', **sai)

# ---------- lado esquerdo, em espelho ----------
for nome in ('braco_D', 'mao_D', 'canudo_D'):
    o = OBJ[nome].copy(); o.data = OBJ[nome].data.copy(); o.name = o.data.name = nome[:-1] + 'E'; cena.collection.objects.link(o); me = o.data
    nn = [Vector((-l.vector.x, l.vector.y, l.vector.z)) for l in me.corner_normals]
    for v in me.vertices: v.co.x *= -1
    lp = [(p.loop_start, p.loop_total) for p in me.polygons]; me.flip_normals(); novo = [None] * len(nn)
    for a, n in lp:     # flip troca a ordem dos cantos, menos o primeiro
        idx = [a] + list(range(a + n - 1, a, -1))
        for i, j in zip(range(a, a + n), idx): novo[i] = nn[j]
    me.normals_split_custom_set(novo)
    for g in o.vertex_groups: g.name = g.name[:-1] + 'E'
    OBJ[o.name] = o

# ---------- ossos ----------
arm = bpy.data.armatures.new('Caldeira'); ao = bpy.data.objects.new('Caldeira', arm); cena.collection.objects.link(ao); ativa([ao]); bpy.ops.object.mode_set(mode='EDIT')
for n, (pai, p) in ossos().items():
    b = arm.edit_bones.new(n); b.head = Vector(p) * ESCALA; b.tail = b.head + Vector((0, .05 * ESCALA, 0)); b.roll = 0
    if pai: b.parent = arm.edit_bones[pai]
bpy.ops.object.mode_set(mode='OBJECT')
total = 0
for o in OBJ.values():
    nn = [l.vector.copy() for l in o.data.corner_normals]
    for v in o.data.vertices: v.co *= ESCALA
    o.data.normals_split_custom_set(nn); o.parent = ao; m = o.modifiers.new('ossos', 'ARMATURE'); m.object = ao; total += len(o.data.polygons)
    for a in ('mat', 'duro', 'osso'): a in o.data.attributes and o.data.attributes.remove(o.data.attributes[a])
print('TOTAL', total, 'triângulos,', len(arm.bones), 'ossos')
bpy.context.preferences.filepaths.save_version = 0; bpy.ops.wm.save_as_mainfile(filepath=f'{pasta}/montado.blend', compress=True)
