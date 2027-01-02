"""Uma pessoa do combos.json numa pasta própria, do jeito que conferir.py da skill espera: <pasta>/<pessoa>/animado.blend, corpo.json, clipes.json. separar.py -- <pasta> <pessoa>"""
import json
import os
import shutil
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(os.path.dirname(AQUI), 'comum'), os.path.join(AQUI, 'ferramentas')]
import bpy
import numpy as np
from atelie import hexa
import foto_pessoas as F
pasta, quem = sys.argv[sys.argv.index('--') + 1:][:2]
with open(os.path.join(AQUI, 'combos.json')) as f:
    p = next(p for p in json.load(f)['pessoas'] if p['nome'] == quem)
bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'animado.blend'))
ob, arm = bpy.data.objects['FigurantesCorpo'], bpy.data.objects['Figurantes']
im = next(n.image for m in ob.data.materials for n in m.node_tree.nodes if n.type == 'TEX_IMAGE')
N = im.size[0]
a = np.empty(N * N * 4, np.float32)
im.pixels.foreach_get(a)
a = a.reshape(N, N, 4)
a = a.reshape(N // 2, 2, N // 2, 2, 4).mean((1, 3))
F.abrir(arm, p)
c = F.pessoa(ob, dict(p, cores={}))
regs = [m.name.split('.')[0] for m in ob.data.materials]
donos, nomes = json.loads(ob['objetos']), list(ob['pecas'])
dono = {nomes.index(n): o for o in p['pecas'] for n in donos[o]}


def tingida(r, h):
    """A folha de conferência mostra só a textura: cada região ganha a sua cópia já na cor."""
    m = ob.data.materials[regs.index(r)].copy()
    i = bpy.data.images.new(f'{r}_{h}', N // 2, N // 2)
    b = a.copy()
    b[..., :3] *= hexa(h)
    i.pixels.foreach_set(b.ravel())
    i.pack()
    next(n for n in m.node_tree.nodes if n.type == 'TEX_IMAGE').image = i
    return m


for i, r in enumerate(regs):
    c.data.materials[i] = tingida(r, p['cores'].get(r, '#FFFFFF'))
pc = [d.value for d in c.data.attributes['peca'].data]
for o, cs in p['por_peca'].items():
    for r, h in cs.items():
        c.data.materials.append(tingida(r, h))
        for f in c.data.polygons:
            if f.material_index == regs.index(r) and dono[pc[f.vertices[0]]] == o:
                f.material_index = len(c.data.materials) - 1
bpy.data.objects.remove(ob)
c.name = c.data.name = 'FigurantesCorpo'
d = os.path.join(pasta, quem)
os.makedirs(d, exist_ok=True)
for n in ('corpo.json', 'clipes.json'):
    shutil.copy(os.path.join(pasta, n), d)
print(quem, sum(len(f.vertices) - 2 for f in c.data.polygons), 'triângulos', flush=True)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(d, 'animado.blend'))
