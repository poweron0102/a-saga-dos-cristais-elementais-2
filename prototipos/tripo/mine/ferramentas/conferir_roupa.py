"""Procura o que atravessa o quê, em todos os movimentos. Uso: -- mine.blend [movimento ...]

Cada número é o pior quadro, com o segundo em que acontece:
  capa    pontos do braço do lado de fora da capa, sem contar os que já aparecem com ela parada
  coxa    pontos da coxa do lado de fora da saia
  mão     pontos de mão e antebraço dentro da saia
  livro   pontos de mão e braço dentro do livro
  cajado  quanto do cabo (em %) está dentro do corpo, tirando a mão que segura
  giro    maior giro da mão em relação ao antebraço de um quadro para o outro, em graus
  pano    maior solavanco de um osso da roupa (mudança de velocidade por quadro)
"""
import math
import os
import sys
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import malha as M

blend, *so = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.open_mainfile(filepath=blend)
sc, arm, ob = bpy.context.scene, bpy.data.objects['Mine'], bpy.data.objects['MineCorpo']
cajado, livro = bpy.data.objects['Cajado'], bpy.data.objects['Grimorio']
for o in bpy.data.objects:
    if o.type == 'MESH' and o not in (cajado, livro):
        o.hide_viewport = True
me = ob.data
base = np.array([v.co[:] for v in me.vertices])
norm = np.array([v.normal[:] for v in me.vertices])
ilha = np.array(M.ilha_de(ob))
nomes = [g.name for g in ob.vertex_groups]
W = np.zeros((len(base), len(nomes)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, g.group] = g.weight
peso = lambda *p: W[:, [i for i, n in enumerate(nomes) if n.startswith(p)]].sum(1)
capa = ilha == M.CAPA
saia = (ilha == M.CORPO) & (peso('saia_') > .05)
braco = (ilha == M.CORPO) & (peso('ombro_', 'braco_', 'antebraco_') > .5)
mao = (ilha == M.CORPO) & (peso('mao_', 'dedos', 'polegar', 'antebraco_') > .6)
coxa = (ilha == M.PERNAS) & (base[:, 2] > .285) & (base[:, 2] < .385)
direita = (ilha == M.CORPO) & (peso('antebraco_D', 'mao_D', 'dedos_D', 'dedos2_D', 'polegar_D') > .3)
corpo = np.isin(ilha, (M.CORPO, M.PERNAS, M.CAPA, *M.BOTAS)) & ~direita
F = [tuple(f.vertices) for f in me.polygons]
de = lambda m: [f for f in F if all(m[i] for i in f)]
fcapa, fsaia, fcorpo = de(capa), de(saia), de(corpo)
rest = {b.name: b.matrix_local.inverted() for b in arm.data.bones}
cabo = np.array([(0, 0, z) for z in np.arange(-.36, .34, .012)])
caixa = np.array([v.co[:] for v in livro.data.vertices])
lmin, lmax = caixa.min(0) + .003, caixa.max(0) - .003


def pele():
    G = np.array([np.array(arm.pose.bones[n].matrix @ rest[n]) for n in nomes])
    T = np.einsum('vb,bij->vij', W, G)
    n = np.einsum('vij,vj->vi', T[:, :3, :3], norm)
    return np.einsum('vij,vj->vi', T[:, :3, :3], base) + T[:, :3, 3], n / np.linalg.norm(n, axis=1, keepdims=True)


def por_fora(p, n, quem, faces, ate=.03):
    arv = BVHTree.FromPolygons(p.tolist(), faces)
    return {v for v in np.flatnonzero(quem) if arv.ray_cast(Vector(p[v]), Vector(-n[v]), ate)[0] is not None}


def dentro_da_saia(p):
    """Do ponto para longe do eixo do corpo: se achar saia, o ponto está do lado de dentro."""
    arv = BVHTree.FromPolygons(p.tolist(), fsaia)
    g = arm.pose.bones['quadril'].matrix @ rest['quadril']
    c, u = g @ Vector((0, -.055, .33)), (g.to_3x3() @ Vector((0, 0, 1))).normalized()
    r = 0
    for v in np.flatnonzero(mao):
        x = Vector(p[v])
        d = x - c
        d -= u * d.dot(u)
        if d.length > 1e-4 and arv.ray_cast(x, d.normalized(), .2)[0] is not None and arv.ray_cast(x, -d.normalized(), .02)[0] is None:
            r += 1
    return r


arm.data.pose_position = 'POSE'
ja_capa, ja_coxa = por_fora(base, norm, braco, fcapa), por_fora(base, norm, coxa, fsaia)
print(f'{"movimento":15s}' + ''.join(f'{t:>13s}' for t in ('capa', 'coxa', 'mão', 'livro', 'cajado', 'giro', 'pano')))
roupa = [b.name for b in arm.data.bones if b.name.startswith(('saia_', 'capa_'))]
for ac in bpy.data.actions:
    if not ac.slots or not ac.name[0].islower() or so and ac.name not in so:
        continue
    arm.animation_data.action, arm.animation_data.action_slot = ac, ac.slots[0]
    a, b = map(round, ac.frame_range)
    pior = {k: (0, 0) for k in ('capa', 'coxa', 'mão', 'livro', 'cajado', 'giro', 'pano')}

    def nota(k, v, f):
        if v > pior[k][0]:
            pior[k] = (v, f / 30)
    antes, P = {}, []
    for f in range(a, b + 1):
        sc.frame_set(f)
        for s in 'ED':
            q = (arm.pose.bones['antebraco_' + s].matrix.inverted() @ arm.pose.bones['mao_' + s].matrix).to_quaternion()
            if s in antes:
                nota('giro', math.degrees(antes[s].rotation_difference(q).angle) if antes[s].dot(q) >= 0 else math.degrees((-antes[s]).rotation_difference(q).angle), f)
            antes[s] = q
        P.append([arm.pose.bones[n].matrix.translation[:] for n in roupa])
        if (f - a) % 2:
            continue
        p, n = pele()
        nota('capa', len(por_fora(p, n, braco, fcapa) - ja_capa), f)
        nota('coxa', len(por_fora(p, n, coxa, fsaia) - ja_coxa), f)
        nota('mão', dentro_da_saia(p), f)
        if arm.pose.bones['cinto'].scale.x > .5:
            m = np.array(livro.matrix_world.inverted())
            q = p[mao | braco] @ m[:3, :3].T + m[:3, 3]
            nota('livro', int(((q > lmin) & (q < lmax)).all(1).sum()), f)
        m = np.array(cajado.matrix_world)
        arv = BVHTree.FromPolygons(p.tolist(), fcorpo)
        bate = 0
        for x in cabo @ m[:3, :3].T + m[:3, 3]:
            c, nn, _, d = arv.find_nearest(Vector(x))
            bate += d < .010 or (d < .08 and (Vector(x) - c).dot(nn) < 0)
        nota('cajado', 100 * bate / len(cabo), f)
    if len(P) > 3:
        d = np.linalg.norm(np.diff(np.array(P), 2, axis=0), axis=2).max(1)
        nota('pano', d.max(), a + 1 + int(d.argmax()))
    print(f'{ac.name:15s}' + ''.join(f'{v:7.3f} {t:4.2f}s' if k == 'pano' else f'{v:7.0f} {t:4.2f}s' for k, (v, t) in pior.items()), flush=True)
