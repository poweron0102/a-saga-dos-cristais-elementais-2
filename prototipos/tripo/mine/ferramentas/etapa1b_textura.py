"""Etapa 1b: troca a UV e a pintura pelas que voltaram da Tripo. Uso: -- 1-uv.blend texturizada.glb saida.blend [objeto ...]

Casa os triângulos pela posição, porque a malha é a mesma e só a ordem muda.
"""
import sys
import bpy
import numpy as np
from mathutils.kdtree import KDTree

entrada, glb, saida, *nomes = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.open_mainfile(filepath=entrada)
partes = [bpy.data.objects[n] for n in nomes or ('MineCorpo', 'MineRosto')]
antes = set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=glb)
nova = next(o for o in bpy.data.objects if o not in antes and o.type == 'MESH')


def cantos(ob):
    me = ob.data
    p = np.array([ob.matrix_world @ v.co for v in me.vertices])
    return p[np.array([f.vertices[:] for f in me.polygons])], np.array([list(f.loop_indices) for f in me.polygons])


pn, ln = cantos(nova)
# A Tripo pode mudar tamanho e lugar: iguala pela caixa.
pv = np.concatenate([cantos(o)[0] for o in partes])
a, b = pn.reshape(-1, 3), pv.reshape(-1, 3)
esc = np.ptp(b[:, 2]) / np.ptp(a[:, 2])
pn = (pn - (a.min(0) + a.max(0)) / 2) * esc + (b.min(0) + b.max(0)) / 2
uv = np.empty(len(nova.data.loops) * 2)
nova.data.uv_layers[0].data.foreach_get('uv', uv)
uv = uv.reshape(-1, 2)
kd = KDTree(len(pn))
for i, c in enumerate(pn.mean(1)):
    kd.insert(c, i)
kd.balance()
voltas = np.array([(0, 1, 2), (1, 2, 0), (2, 0, 1), (0, 2, 1), (2, 1, 0), (1, 0, 2)])
usado = set()
for ob in partes:
    pt, lt = cantos(ob)
    q = np.zeros((len(ob.data.loops), 2))
    pior = 0
    for t, l in zip(pt, lt):
        melhor = min(((np.linalg.norm(pn[i][o] - t, axis=1).max(), i, k) for _, i, _ in kd.find_n(t.mean(0), 6) if i not in usado for k, o in enumerate(voltas)), default=(9, 0, 0))
        pior = max(pior, melhor[0])
        usado.add(melhor[1])
        q[l] = uv[ln[melhor[1]][voltas[melhor[2]]]]
    if pior > 1e-3:
        sys.exit(f'{ob.name}: triângulo sem par, diferença {pior:.4f}. A malha não é a mesma.')
    while len(ob.data.uv_layers) > 1:
        ob.data.uv_layers.remove(ob.data.uv_layers[-1])
    ob.data.uv_layers[0].data.foreach_set('uv', q.ravel())
    print(ob.name, len(pt), 'triângulos casados, diferença máxima', round(float(pior), 6))

# As imagens novas entram nos mesmos nós das antigas.
mat = nova.data.materials[0].node_tree
novas = {}
for n in mat.nodes:
    if n.type == 'TEX_IMAGE':
        para = {l.to_node.type for l in n.outputs[0].links}
        novas['normal' if 'NORMAL_MAP' in para else 'rm' if 'SEPARATE_COLOR' in para else 'basecolor'] = n.image
feito = set()
for m in {m for o in partes for m in o.data.materials}:
    for n in m.node_tree.nodes:
        if n.type == 'TEX_IMAGE':
            prefixo, k = n.image.name.split('.')[0].rsplit('_', 1)
            n.image = novas[k]
            feito.add(k)
if feito != set(novas):
    sys.exit(f'Imagens trocadas {feito}, esperava {set(novas)}')
for k, im in novas.items():
    im.name = f'{prefixo}_{k}'
bpy.data.objects.remove(nova)
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
