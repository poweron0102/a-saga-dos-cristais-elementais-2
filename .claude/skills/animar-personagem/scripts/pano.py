"""Mede roupa solta sobre o corpo. Uso: -- animado.blend peça ossos_de_dentro ossos_do_pano [movimento ...]

fura: pontos do corpo (dos ossos de dentro) que ficam do lado de fora do pano, no pior de 7 quadros, por lado.
      Quem já aparece com o personagem parado no repouso não conta. Serve para comparar versões, não como nota:
      braço que sai pela frente da capa também entra na conta.
tranco: maior mudança de passo de um quadro para o outro, na ponta do pano e na ponta dos ossos de dentro.
      Pano com tranco e corpo sem tranco é pulo da animação. Os dois juntos é só um golpe rápido.
Peça: nome da lista ob['pecas'] ou número do atributo `ilha`. Ossos: começos de nome, separados por vírgula.
"""
import sys
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

blend, peca, dentro, pano, *so = sys.argv[sys.argv.index('--') + 1:]
dentro, pano = tuple(dentro.split(',')), tuple(pano.split(','))
bpy.ops.wm.open_mainfile(filepath=blend)
tem = lambda o: next((n for n in ('peca', 'ilha') if n in o.data.attributes), None)
ob = max((o for o in bpy.data.objects if o.type == 'MESH' and o.find_armature() and tem(o)), key=lambda o: len(o.data.vertices))
me, arm, sc = ob.data, ob.find_armature(), bpy.context.scene
pc = np.array([d.value for d in me.attributes[tem(ob)].data])
qual = int(peca) if peca.isdigit() else list(ob['pecas']).index(peca)
nomes = [g.name for g in ob.vertex_groups]
W = np.zeros((len(pc), len(nomes)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, g.group] = g.weight
lados = {s: (pc != qual) & (W[:, [i for i, n in enumerate(nomes) if n.startswith(dentro) and n.endswith('_' + s)]].sum(1) > .5) for s in 'ED'}
faces = [tuple(f.vertices) for f in me.polygons if pc[f.vertices[0]] == qual]
opano = [b.name for b in arm.data.bones if b.name.startswith(pano)]
ocorpo = [b.name for b in arm.data.bones if b.name.startswith(dentro)]
if not faces or not opano or not any(m.any() for m in lados.values()):
    sys.exit(f'Nada para medir: {len(faces)} faces na peça, ossos do pano {opano}, pontos de dentro { {s: int(m.sum()) for s, m in lados.items()} }')
base = np.array([v.co[:] for v in me.vertices])
norm = np.array([v.normal[:] for v in me.vertices])
rest = {b.name: b.matrix_local.inverted() for b in arm.data.bones}


def pele():
    G = np.array([np.array(arm.pose.bones[n].matrix @ rest[n]) for n in nomes])
    T = np.einsum('vb,bij->vij', W, G)
    return np.einsum('vij,vj->vi', T[:, :3, :3], base) + T[:, :3, 3], np.einsum('vij,vj->vi', T[:, :3, :3], norm)


def fura(p, n):
    """De dentro do corpo para o osso: se achar pano logo ali, aquele ponto está do lado de fora dele."""
    arv = BVHTree.FromPolygons(p.tolist(), faces)
    return {s: {v for v in np.flatnonzero(m) if arv.ray_cast(Vector(p[v]), Vector(-n[v]), .03)[0] is not None} for s, m in lados.items()}


ja = fura(base, norm)
print(f'{ob.name}: {len(faces)} faces de pano, ossos {opano}; no repouso já aparecem', {s: len(v) for s, v in ja.items()})
print(f'  {"movimento":15s} fura E   D    tranco pano  corpo')
soma, linhas = 0, []
for ac in sorted(bpy.data.actions, key=lambda x: x.name):
    if not ac.slots or not ac.name[0].islower() or so and ac.name not in so:
        continue
    arm.animation_data.action = ac
    arm.animation_data.action_slot = ac.slots[0]
    a, b = map(round, ac.frame_range)
    pior = dict.fromkeys('ED', 0)
    for f in {round(x) for x in np.linspace(a, b, 7)}:
        sc.frame_set(f)
        r = fura(*pele())
        pior = {s: max(pior[s], len(r[s] - ja[s])) for s in 'ED'}
    P = []
    for f in range(a, b + 1):
        sc.frame_set(f)
        g = arm.pose.bones['peito'].matrix.inverted()
        P.append([list(g @ arm.pose.bones[n].tail) for n in opano + ocorpo])
    d = np.linalg.norm(np.diff(np.array(P), 2, axis=0), axis=2).max(0) if len(P) > 2 else np.zeros(len(opano + ocorpo))
    tp, tc = d[:len(opano)].max(), d[len(opano):].max()
    soma += sum(pior.values())
    linhas.append((ac.name, pior, tp, tc))
for n, r, tp, tc in sorted(linhas, key=lambda x: -sum(x[1].values())):
    print(f'  {n:15s} {r["E"]:6d} {r["D"]:3d}    {tp:.3f}        {tc:.3f}', '  <- PULO' if tp > .06 and tp > tc * 2 else '')
print('TOTAL fura', soma)
