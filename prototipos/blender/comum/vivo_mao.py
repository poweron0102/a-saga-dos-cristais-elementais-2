"""Mede se a mão entra na cabeça (com pescoço e cabelo) ou no tronco, a cada dois quadros. Uso: -- animado.blend [movimento ...]

fundo: o ponto da mão que mais entrou, em alturas do modelo, e o quadro. Mostra só os movimentos em que entra mais de 0,004 (tudo, com nomes na linha de comando).
Conta também os pontos escondidos: a luva cruzada no peito e a mão no quadril podem afundar um pouco sem aparecer. Confirme na foto.
"""
import sys
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

blend, *so = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.open_mainfile(filepath=blend)
ob = next(o for o in bpy.data.objects if o.type == 'MESH' and o.name.endswith('Corpo'))
arm, me = ob.find_armature(), ob.data
nomes = [g.name for g in ob.vertex_groups]
V, W = np.array([v.co[:] for v in me.vertices]), np.zeros((len(me.vertices), len(nomes)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, g.group] = g.weight
soma = lambda *a: W[:, [i for i, n in enumerate(nomes) if n.startswith(a)]].sum(1) > .5
mao = np.flatnonzero(soma('mao_', 'dedo', 'indicador', 'polegar'))
F = [tuple(p.vertices) for p in me.polygons]
alvos = {'cabeça': soma('cabeca', 'pescoco'), 'tronco': soma('peito', 'coluna', 'quadril')}
alvos = {k: [f for f in F if q[list(f)].all()] for k, q in alvos.items()}
rest = [arm.data.bones[n].matrix_local.inverted() for n in nomes]
acoes = [a for a in sorted(bpy.data.actions, key=lambda a: a.name) if a.slots and a.name[0].islower() and (not so or a.name in so)]
for ac in acoes:
    arm.animation_data.action, arm.animation_data.action_slot = ac, ac.slots[0]
    a, b = map(round, ac.frame_range)
    pior = {k: (0, 0., 0) for k in alvos}
    for f in range(a, b + 1, 2):
        bpy.context.scene.frame_set(f)
        G = np.array([np.array(arm.pose.bones[n].matrix @ m) for n, m in zip(nomes, rest)])
        T = np.einsum('vb,bij->vij', W, G)
        L = (np.einsum('vij,vj->vi', T[:, :3, :3], V) + T[:, :3, 3]).tolist()
        for k, fs in alvos.items():
            arv, n, fundo = BVHTree.FromPolygons(L, fs), 0, 0.
            for i in mao:
                p = Vector(L[i])
                q, nor, _, d = arv.find_nearest(p, .06)
                if q is not None and (q - p).dot(nor) > .6 * d:
                    n, fundo = n + 1, max(fundo, d)
            if fundo > pior[k][1]:
                pior[k] = n, fundo, f
    if so or max(x[1] for x in pior.values()) > .004:
        print(f'  {ac.name:15s}', '   '.join(f'{k} {fundo:.3f} ({n} pontos, quadro {f})' for k, (n, fundo, f) in pior.items()), '  <- VEJA DE PERTO' if pior['cabeça'][1] > .010 else '')
print(f'mão: {len(mao)} pontos, {len(acoes)} movimentos medidos')
