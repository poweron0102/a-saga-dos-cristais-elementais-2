"""Separa as peças em objetos <grupo>__<variante>, exporta e enxuga as curvas. exportar.py -- <pasta>"""
import json
import os
import shutil
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(os.path.dirname(AQUI), 'comum'), os.path.join(AQUI, 'ferramentas'), os.path.join(AQUI, '../../../.claude/skills/animar-personagem/scripts')]
import bmesh
import bpy
import numpy as np
import animar
import medidas as M
from glb import Glb, enxuga
pasta = sys.argv[sys.argv.index('--') + 1]
bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'animado.blend'))
ob = bpy.data.objects['FigurantesCorpo']
donos, nomes = json.loads(ob['objetos']), list(ob['pecas'])
me = ob.data
pc = np.array([d.value for d in me.attributes['peca'].data])
co = lambda k: np.array([d.co[:] for d in k.data])
ks = me.shape_keys.key_blocks
base = co(ks[0])
mexe = {k.name: np.abs(co(k) - base).max(1) > 1e-6 for k in list(ks)[1:]}
for o, ps in donos.items():
    if o.startswith('molde'):
        continue
    quem = np.isin(pc, [nomes.index(n) for n in ps])
    c = ob.copy()
    c.data = me.copy()
    c.name = c.data.name = o
    for p in ('pecas', 'objetos'):
        del c[p]
    bpy.context.scene.collection.objects.link(c)
    for n, m in mexe.items():
        if not m[quem].any():
            c.shape_key_remove(c.data.shape_keys.key_blocks[n])
    if c.data.shape_keys and len(c.data.shape_keys.key_blocks) == 1:
        c.shape_key_clear()
    bm = bmesh.new()
    bm.from_mesh(c.data)
    cam = bm.verts.layers.int['peca']
    vale = {nomes.index(n) for n in ps}
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[cam] not in vale], context='VERTS')
    bm.to_mesh(c.data)
    bm.free()
    usa = {g.group for v in c.data.vertices for g in v.groups}
    for g in [g for g in c.vertex_groups if g.index not in usa]:
        c.vertex_groups.remove(g)
    mats = {f.material_index for f in c.data.polygons}
    for i in range(len(c.data.materials) - 1, -1, -1):
        if i not in mats:
            c.data.materials.pop(index=i)
bpy.data.objects.remove(ob)
bpy.data.meshes.remove(me)
animar.texturas_do_jogo(pasta)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'figurantes.blend'), compress=True)
bruto = os.path.join(pasta, 'bruto.glb')
bpy.ops.export_scene.gltf(filepath=bruto, export_format='GLB', export_animation_mode='ACTIONS', export_animations=True, export_force_sampling=False, export_optimize_animation_size=True, export_morph=True, export_morph_normal=True, export_skins=True, export_influence_nb=4,
                          export_image_format='AUTO', export_extras=False, export_try_sparse_sk=False, export_yup=True, export_apply=False, export_def_bones=False)
g = Glb(bruto)
antes = depois = 0
for a in g.g['animations']:
    for ch in a['channels']:
        s = a['samplers'][ch['sampler']]
        t, v = g.ler(s['input'])[:, 0].astype(float), g.ler(s['output']).astype(float)
        antes += len(t)
        if len(t) > 2:
            i = enxuga(t, v, .0016 if ch['target']['path'] == 'rotation' else .0005)
            s['input'], s['output'] = g.criar(t[i], 'SCALAR'), g.criar(v[i], 'VEC4' if v.shape[1] == 4 else 'VEC3')
            t = t[i]
        depois += len(t)
final = os.path.join(pasta, 'figurantes_animado.glb')
g.gravar(final)
with open(os.path.join(pasta, 'clipes.json')) as f:
    cs = json.load(f)
animar.conferir_glb(final, cs)
for c in cs:
    c['abre'] = M.ABRE.get(c['nome'], (0., 0.))
with open(os.path.join(pasta, 'clipes.json'), 'w') as f:
    json.dump(cs, f, ensure_ascii=False, indent=1)
tri = lambda m: sum(g.g['accessors'][p['indices']]['count'] // 3 for p in m['primitives'])
T = {n['name']: tri(g.g['meshes'][n['mesh']]) for n in g.g['nodes'] if 'mesh' in n}
print(f'chaves: {antes} -> {depois}; {len(T)} peças; materiais {[m["name"] for m in g.g["materials"]]}')
with open(os.path.join(AQUI, 'combos.json')) as f:
    ps = json.load(f)['pessoas']
q = sorted((sum(T[o] for o in p['pecas']), p['nome']) for p in ps)
print('triângulos por pessoa:', q[0], 'a', q[-1], ' acima de 8 mil:', [x for x in q if x[0] > 8000])
