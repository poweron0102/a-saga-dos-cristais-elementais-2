"""Conta, nas pessoas prontas, pontos de uma peça que aparecem por fora da peça que devia cobri-la. atravessa.py -- <pasta> [mov:fração ...]

Cada par é (o que fica por dentro, o que cobre). Um ponto conta quando está coberto na pose parada sem movimento e passa mais de 0,004 para fora na pose medida."""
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
pasta, *movs = sys.argv[sys.argv.index('--') + 1:]
movs = [(m.split(':')[0], float(m.split(':')[1])) for m in (movs or ['parada:0', 'sentada:.3'])]
with open(os.path.join(AQUI, 'combos.json')) as f:
    ps = json.load(f)['pessoas']
bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'animado.blend'))
ob, arm = bpy.data.objects['FigurantesCorpo'], bpy.data.objects['Figurantes']
nomes, donos = list(ob['pecas']), json.loads(ob['objetos'])
PARES = [('calca', ('corpo', 'colete', 'avental')), ('perna', ('saia',)), ('corpo', ('xale', 'capuz_gola', 'capa', 'peitoral', 'avental')), ('manga', ('xale', 'capuz_gola', 'capa')), ('ombreira', ('capa',)), ('saia', ('corpo', 'colete', 'saia_avental')),
         ('calota', ('gorro', 'boina', 'lenco', 'capuz', 'elmo')), ('cabeca', ('calota', 'gorro', 'elmo', 'lenco', 'capuz', 'cachos')), ('mao', ('manga', 'luva')), ('corpo', ('saia',))]
base = lambda n: n.rsplit('_', 1)[0]


def quer(n, k):
    return n == k or n.startswith(k + '_')


total = {}
for p in ps:
    c = F.pessoa(ob, dict(p, cores={}))
    usados = [n for o in p['pecas'] for n in donos[o]]
    pc = np.array([d.value for d in c.data.attributes['peca'].data])
    faces = [tuple(f.vertices) for f in c.data.polygons]
    fp = np.array([pc[f[0]] for f in faces])
    rest = np.array([v.co[:] for v in c.data.vertices])

    def medir(P):
        r = {}
        for dentro, foras in PARES:
            vs = np.flatnonzero([any(False for _ in ()) or quer(nomes[i], dentro) for i in pc])
            quais = [nomes.index(n) for n in usados if any(quer(n, f) for f in foras) and not (dentro == 'saia' and n.startswith('saia_saia')) and not quer(n, dentro)]
            fs = [f for f, q in zip(faces, np.isin(fp, quais)) if q]
            if not len(vs) or not fs:
                continue
            arv = BVHTree.FromPolygons(P.tolist(), fs)
            fundo = np.full(len(vs), 9.)
            for k, v in enumerate(vs):
                h, n, _, d = arv.find_nearest(Vector(P[v]), .035)
                if h is not None:
                    fundo[k] = (Vector(P[v]) - h).dot(n)
            r[dentro + '>' + '/'.join(sorted({base(nomes[q]) for q in quais}))] = vs, fundo
        return r
    antes = medir(rest)
    F.abrir(arm, p, [m for m, _ in movs])
    for m, t in movs:
        acao = bpy.data.actions[m]
        arm.animation_data.action = acao
        arm.animation_data.action_slot = acao.slots[0]
        bpy.context.scene.frame_set(round(acao.frame_range[1] * t))
        dg = bpy.context.evaluated_depsgraph_get()
        me = c.evaluated_get(dg).data
        agora = medir(np.array([v.co[:] for v in me.vertices]))
        x = []
        for k, (vs, f) in agora.items():
            f0 = antes[k][1]
            n = int(((f0 < -.0005) & (f > .004) & (f < 8)).sum())
            if n:
                x.append(f'{k} {n}')
                total[m] = total.get(m, 0) + n
        print(f'{p["nome"]:<18} {m}:{t}  {"; ".join(x) or "limpo"}', flush=True)
    bpy.data.objects.remove(c)
print('TOTAL', total)
