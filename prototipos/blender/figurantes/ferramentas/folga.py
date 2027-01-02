"""Folga entre a mão e o corpo, em milésimos da altura, por pessoa e movimento. folga.py -- <pasta> <pessoa,...> <mov,...|todos>

Medida de lado: de cada ponto da mão até onde o corpo começa, na mesma altura. Negativo é mão dentro ou, com a mão na frente do corpo, só por diante dele. Sai o menor valor dos lados E e D, e o meio (a folga típica) depois da barra."""
import json
import os
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(os.path.dirname(AQUI), 'comum'), os.path.join(AQUI, 'ferramentas')]
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import foto_pessoas as F
pasta, quem, movs = sys.argv[sys.argv.index('--') + 1:]
with open(os.path.join(AQUI, 'combos.json')) as f:
    ps = json.load(f)['pessoas']
ps = [p for p in ps if quem == 'todas' or p['nome'] in quem.split(',')]
bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'animado.blend'))
ob, arm = bpy.data.objects['FigurantesCorpo'], bpy.data.objects['Figurantes']
nomes = list(ob['pecas'])
movs = [a.name for a in bpy.data.actions if 'sentada' not in a.name] if movs == 'todos' else movs.split(',')
print(f'{"":<18}' + ' '.join(f'{m[:11]:>11}' for m in movs))
gente = []
for p in ps:
    c = F.pessoa(ob, dict(p, cores={}))
    pc = np.array([d.value for d in c.data.attributes['peca'].data])
    mao = [i for i, n in enumerate(nomes) if n.startswith(('mao_', 'luva_'))]
    braco = [i for i, n in enumerate(nomes) if n.startswith(('mao_', 'luva', 'manga', 'punho', 'ombreira', 'capa', 'xale', 'capuz_gola', 'molde'))]
    faces = [tuple(f.vertices) for f in c.data.polygons]
    fs = [f for f in faces if pc[f[0]] not in braco]
    vs = np.flatnonzero(np.isin(pc, mao))
    gente.append((p, c, fs, vs[::2], {}))
for p, c, fs, vs, r in gente:
    F.abrir(arm, p, movs)
    for m in movs:
        acao = bpy.data.actions[m]
        arm.animation_data.action = acao
        arm.animation_data.action_slot = acao.slots[0]
        for t in (0, .17, .33, .5, .67, .83):
            bpy.context.scene.frame_set(round(acao.frame_range[1] * t))
            me = c.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
            P = np.empty(len(me.vertices) * 3, np.float32)
            me.vertices.foreach_get('co', P)
            P = P.reshape(-1, 3)
            arv = BVHTree.FromPolygons(P.tolist(), fs)
            x = []
            for v in vs:
                q, lado = Vector(P[v]), 1 if P[v][0] > 0 else -1
                h = arv.ray_cast(Vector((lado * .8, q.y, q.z)), Vector((-lado, 0, 0)))[0]
                if h is not None:
                    x.append(lado * (q.x - h.x))
            r.setdefault(m, []).append(min(x, default=.2))
    c.hide_viewport = True
for p, c, fs, vs, r in gente:
    print(f'{p["nome"]:<14}{p["largo"]:.2f}' + ' '.join(f'{min(r[m]) * 1000:5.0f}|{np.median(r[m]) * 1000:<5.0f}' for m in movs), flush=True)
