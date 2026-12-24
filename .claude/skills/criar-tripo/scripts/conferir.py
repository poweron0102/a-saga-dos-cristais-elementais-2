"""Passo 4: reabre o GLB exportado, compara com o original e faz as imagens de prova."""
import collections
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *

cfg = ler_config()


ob = carregar(MODELO, cfg)
orig = np.array([[ob.matrix_world @ ob.data.vertices[i].co for i in f.vertices] for f in ob.data.polygons])
novo, uv = ler_uv(carregar(arq('modelo_uv.glb'), cfg))
dif, _ = casar(novo, orig)
uso, sobre = ocupacao(uv)
testes = {
    f'malha igual à original ({len(novo)} triângulos, {dif} diferentes)': dif == 0,
    f'UV dentro de 0 a 1 ({uv.min():.4f} a {uv.max():.4f})': bool(np.isfinite(uv).all() and uv.min() >= 0 and uv.max() <= 1),
    f'sobreposição abaixo de 0,1% ({100 * sobre:.3f}%)': sobre < .001,
}
for tipo in ('fbx', 'obj'):
    if not os.path.exists(arq('modelo_uv.' + tipo)):
        testes[f'{tipo.upper()} existe'] = False
        continue
    t, u = ler_uv(carregar(arq('modelo_uv.' + tipo), cfg))
    dif, erro = casar(t, novo, u, uv)
    testes[f'{tipo.upper()} igual ao GLB ({len(t)} triângulos, {dif} diferentes, UV difere no máximo {erro:.1e})'] = len(t) == len(novo) and dif == 0 and erro <= 1e-5
print(f'  uso da textura: {100 * uso:.1f}%  <- comparar com a "Ocupação do espaço UV" da Tripo')
for t, ok in testes.items():
    print('  OK     ' if ok else '  FALHOU ', t)

# Imagens: usam o .blend, que guarda a ordem das faces.
z = np.load(arq('retalhos.npz'))
chart, lab = z['chart'], z['lab']
bpy.ops.wm.open_mainfile(filepath=arq('modelo_uv.blend'))
ob = next(o for o in bpy.data.objects if o.type == 'MESH' and len(o.data.polygons) == len(chart))
for o in bpy.data.objects:
    o.hide_render = o is not ob
me = ob.data
p = np.array([ob.matrix_world @ v.co for v in me.vertices])
lo, hi = p.min(0), p.max(0)
ob.matrix_world = Matrix.Rotation(math.radians(cfg.get('girar_z', 0)), 4, 'Z') @ Matrix.Scale(1 / (hi[2] - lo[2]), 4) @ Matrix.Translation((-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2])) @ ob.matrix_world
camada = me.uv_layers[-1]
me.uv_layers.active = camada
uv = np.empty(len(me.loops) * 2)
camada.data.foreach_get('uv', uv)
uv = uv.reshape(-1, 2)
vs = vistas(cfg)
quais = ['corpo_frente', 'corpo_costas', 'alto_3q_dir', 'alto_frente']
fs = []
pintar(ob, chart)
cena()
for v in quais:
    fs.append(arq(f'prova_r_{v}.png'))
    foto(fs[-1], vs[v])
i = np.arange(1024)
xad = np.ones((1024, 1024, 4), np.float32)
faixa = np.add.outer(i // 128, 2 * (i // 128)) % 5
for k in range(5):
    xad[faixa == k, :3] = colorsys.hsv_to_rgb(k / 5, .45, 1)
xad[np.add.outer(i // 16, i // 16) % 2 == 0, :3] *= .35
img = bpy.data.images.new('xadrez', 1024, 1024)
img.pixels.foreach_set(xad.ravel())
mt = bpy.data.materials.new('xadrez')
mt.use_nodes = True
no = mt.node_tree.nodes.new('ShaderNodeTexImage')
no.image = img
mt.node_tree.nodes.active = no
me.materials.clear()
me.materials.append(mt)
me.polygons.foreach_set('material_index', np.zeros(len(chart), np.int32))
cena('TEXTURE')
for v in quais:
    fs.append(arq(f'prova_x_{v}.png'))
    foto(fs[-1], vs[v])
mosaico(fs, 4, arq('prova.png'))
for f in fs:
    os.remove(f)

# Folha: cor da peça, linha grossa na borda do retalho.
ob.hide_render = True
F = bpy.data.meshes.new('folha')
F.from_pydata([(u, 0, v) for u, v in uv.tolist()], [], [list(x.loop_indices) for x in me.polygons])
fo = bpy.data.objects.new('folha', F)
bpy.context.scene.collection.objects.link(fo)
pintar(fo, lab, cores(int(lab.max()) + 1, .5))
lados = collections.Counter()
for x in me.polygons:
    l = [tuple(uv[i].round(6)) for i in x.loop_indices]
    for a, b in zip(l, l[1:] + l[:1]):
        lados[min(a, b), max(a, b)] += 1
vt, fc = [], []
for (a, b), c in lados.items():
    a, b = np.array(a), np.array(b)
    t = np.linalg.norm(b - a)
    if t < 1e-9:
        continue
    s = np.array([a[1] - b[1], b[0] - a[0]]) / t * (.0006 if c == 1 else .0001)
    y = -.02 if c == 1 else -.01
    fc.append(tuple(range(len(vt), len(vt) + 4)))
    vt += [(z_[0], y, z_[1]) for z_ in (a + s, b + s, b - s, a - s)]
L = bpy.data.meshes.new('linhas')
L.from_pydata(vt, [], fc)
lo_ = bpy.data.objects.new('linhas', L)
bpy.context.scene.collection.objects.link(lo_)
pintar(lo_, np.zeros(len(fc), int), [(.05, .05, .08)])
cena('MATERIAL', 'FLAT', 1600)
foto(arq('folha.png'), (0, 0, .5, .5, 1.))
diz('imagens:', arq('prova.png'), arq('folha.png'))
if not all(testes.values()):
    sys.exit(1)
