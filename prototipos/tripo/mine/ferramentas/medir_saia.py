"""Quanto da coxa a câmera do jogo vê através da saia, em cada clipe. Uso: -- 3-ossos.blend [clipe ...]"""
import os
import sys
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import boneco
import clipes
import malha as M
import poses

args = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.open_mainfile(filepath=args[0])
ob = bpy.data.objects['MineCorpo']
me = ob.data
p = np.array([v.co[:] for v in me.vertices])
nor = np.array([v.normal[:] for v in me.vertices])
ilha = np.array(M.ilha_de(ob))
nomes = [g.name for g in ob.vertex_groups]
W = np.zeros((len(p), len(nomes)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, g.group] = g.weight
saia = [i for i, n in enumerate(nomes) if n.startswith('saia')]
de_saia = (ilha == M.CORPO) & (W[:, saia].sum(1) > .05)
faces = [list(f.vertices) for f in me.polygons if all(de_saia[v] for v in f.vertices)]
# Coxa que a saia cobre com ela parada.
coxa = np.flatnonzero((ilha == M.PERNAS) & (p[:, 2] > .285) & (p[:, 2] < .385))
# Câmera do jogo: 42 graus para baixo, em oito direções em volta dela.
CAMERAS = [np.array((np.sin(a) * .743, -np.cos(a) * .743, .669)) for a in np.arange(8) * np.pi / 4]


def mede(nome):
    c = next(x for x in clipes.CLIPES if x.nome == nome)
    pior, soma = 0, 0
    quadros = poses.gravar(c)[::2]
    b = boneco.Boneco()
    for q in quadros:
        b.rot, b.desloca = q[0], {'raiz': Vector(), 'quadril': q[1]}
        b.calcular()
        G = np.array([[list(l) for l in b.G[n]] for n in nomes])
        T = np.einsum('vb,bij->vij', W, G)
        x = np.einsum('vij,vj->vi', T[:, :3, :3], p) + T[:, :3, 3]
        n = np.einsum('vij,vj->vi', T[:, :3, :3], nor)
        arv = BVHTree.FromPolygons([Vector(v) for v in x], faces)
        vista = 0
        for d in CAMERAS:
            de_frente = [i for i in coxa if n[i] @ d > .1]
            livre = sum(arv.ray_cast(Vector(x[i]) + Vector(n[i]) * .001, Vector(d), .6)[0] is None for i in de_frente)
            vista += livre / max(len(de_frente), 1)
        fora = vista / len(CAMERAS)
        pior, soma = max(pior, fora), soma + fora
    return soma / len(quadros), pior


if __name__ == '__main__':
    for nome in args[1:] or ['parada', 'correr', 'andar', 'guarda', 'carona', 'esquiva', 'pousar', 'reviver']:
        print('%-10s média %5.1f%%  pior %5.1f%%' % (nome, *(100 * v for v in mede(nome))), flush=True)
