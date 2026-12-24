"""Confere o corpo animado: números e folha de quadros. Uso: -- pasta [movimento ...]   (lê pasta/animado.blend)

Reprova se houver ponto com peso errado, malha esticada, pé dentro do chão ou laço que não fecha.
"""
import json
import math
import os
import sys
import bpy
import numpy as np
from mathutils import Matrix, Vector

pasta, *so = sys.argv[sys.argv.index('--') + 1:]
arq = lambda n: os.path.join(pasta, n)
with open(arq('corpo.json')) as f:
    cfg = json.load(f)
with open(arq('clipes.json')) as f:
    lista = [c for c in json.load(f) if not so or c['nome'] in so]
bpy.ops.wm.open_mainfile(filepath=arq('animado.blend'))
sc = bpy.context.scene
arm = bpy.data.objects[cfg['nome']]
ob = bpy.data.objects[cfg['nome'] + 'Corpo']
me = ob.data
base = np.array([v.co[:] for v in me.vertices])
nomes = [g.name for g in ob.vertex_groups]
W = np.zeros((len(base), len(nomes)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, g.group] = g.weight
ruim = []


def diz(ok, texto):
    print('  OK     ' if ok else '  FALHOU ', texto)
    if not ok:
        ruim.append(texto)


diz(np.abs(W.sum(1) - 1).max() < 1e-3, f'pesos somam 1 (erro máximo {np.abs(W.sum(1) - 1).max():.4f})')
diz((W > 0).sum(1).max() <= 4, f'no máximo 4 ossos por ponto ({(W > 0).sum(1).max()})')
lado = np.where(base[:, 0] > .02, 'E', np.where(base[:, 0] < -.02, 'D', ''))
troca = [n for i, n in enumerate(nomes) if n[-2:] in ('_E', '_D') and ((W[:, i] > .3) & (lado == ('D' if n[-1] == 'E' else 'E'))).any()]
diz(not troca, f'nenhum osso puxa o lado errado {troca or ""}')
e = np.array([x.vertices[:] for x in me.edges])
c0 = np.linalg.norm(base[e[:, 0]] - base[e[:, 1]], axis=1)
usa = c0 > .004                                       # aresta minúscula estica muito sem aparecer
rest = {b.name: b.matrix_local.inverted() for b in arm.data.bones}


def pele():
    G = np.array([np.array(arm.pose.bones[n].matrix @ rest[n]) for n in nomes])
    T = np.einsum('vb,bij->vij', W, G)
    return np.einsum('vij,vj->vi', T[:, :3, :3], base) + T[:, :3, 3]


pes = np.flatnonzero(W[:, [i for i, n in enumerate(nomes) if n.startswith('pe_')]].sum(1) > .5)
quadros = {}
print(f'  {"movimento":15s} estica  fundo do pé  laço')
for c in lista:
    acao = bpy.data.actions[c['nome']]
    arm.animation_data.action = acao
    arm.animation_data.action_slot = acao.slots[0]
    n = round(c['dura'] * 30)
    pior, chao, onde = 1., 9., None
    for i in sorted({round(n * k / 10) for k in range(11)}):
        sc.frame_set(i)
        p = pele()
        r = np.linalg.norm(p[e[:, 0]] - p[e[:, 1]], axis=1)[usa] / c0[usa]
        # O percentil ignora a dobra normal de cotovelo e axila, que é pouca aresta.
        k = np.percentile(r, 99.8)
        if k > pior:
            pior, onde = k, base[e[usa][r.argmax()][0]].round(2).tolist()
        chao = min(chao, p[pes][:, 2].min())
    sc.frame_set(0)
    a = pele()
    sc.frame_set(n)
    fecha = np.abs(pele() - a).max() if c['laco'] else 0
    ok = pior < 2.6 and chao > -.035 and fecha < .002
    print(f'  {c["nome"]:15s} {pior:5.2f}   {chao:+.3f}      {fecha:.4f}', '' if ok else f'  <- OLHE, perto de {onde}')
    if not ok:
        ruim.append(c['nome'])
# ---------- folha ----------
sc.render.engine = 'BLENDER_WORKBENCH'
sc.display.shading.light, sc.display.shading.color_type = 'STUDIO', 'TEXTURE'
sc.view_settings.view_transform = 'Standard'
T = 200
sc.render.resolution_x = sc.render.resolution_y = T
if not sc.world:
    sc.world = bpy.data.worlds.new('w')
sc.world.color = (.8, .8, .8)
for mt in {m for o in bpy.data.objects if o.type == 'MESH' for m in o.data.materials if m}:
    for x in mt.node_tree.nodes if mt.node_tree else ():
        if x.type == 'BSDF_PRINCIPLED' and x.inputs['Base Color'].links and x.inputs['Base Color'].links[0].from_node.type == 'TEX_IMAGE':
            mt.node_tree.nodes.active = x.inputs['Base Color'].links[0].from_node
cam = bpy.data.objects.new('foto', bpy.data.cameras.new('foto'))
sc.collection.objects.link(cam)
cam.data.type, cam.data.ortho_scale = 'ORTHO', 1.35
sc.camera = cam
bpy.ops.mesh.primitive_plane_add(size=3)              # o chão mostra pé enterrado
arm.show_in_front = False
arm.hide_render = True


def foto(az, el, i, saida):
    r, t = math.radians(az), math.radians(el)
    f = Vector((math.sin(r) * math.cos(t), -math.cos(r) * math.cos(t), math.sin(t)))
    d = Vector((math.cos(r), math.sin(r), 0))
    m = Matrix((d, f.cross(d), f)).transposed().to_4x4()
    m.translation = Vector((0, 0, .5)) + f * 4
    cam.matrix_world = m
    sc.frame_set(i)
    sc.render.filepath = saida
    bpy.ops.render.render(write_still=True)
    im = bpy.data.images.load(saida)
    a = np.empty(T * T * 4, np.float32)
    im.pixels.foreach_get(a)
    bpy.data.images.remove(im)
    os.remove(saida)
    return a.reshape(T, T, 4)[::-1]


linhas = []
for c in lista:
    acao = bpy.data.actions[c['nome']]
    arm.animation_data.action = acao
    arm.animation_data.action_slot = acao.slots[0]
    n = round(c['dura'] * 30)
    linhas.append(np.concatenate([foto(az, 12, round(n * k), arq('_f.png')) for az in (30, 100) for k in (0, .25, .5, .75)], 1))
por = 14
for i in range(0, len(linhas), por):
    a = np.concatenate(linhas[i:i + por])
    img = bpy.data.images.new('s', a.shape[1], a.shape[0])
    img.pixels.foreach_set(np.ascontiguousarray(a[::-1]).ravel())
    img.filepath_raw, img.file_format = arq(f'movimentos_{i // por + 1}.png'), 'PNG'
    img.save()
    print('folha:', arq(f'movimentos_{i // por + 1}.png'), [c['nome'] for c in lista[i:i + por]])
if ruim:
    sys.exit(1)
