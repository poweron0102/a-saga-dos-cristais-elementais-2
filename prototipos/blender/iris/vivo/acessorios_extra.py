"""A lira na mão esquerda: cópia da que pende do cinto, com a mesma malha e a mesma pintura. Só aparece em `tocar` e `cantar` (campo `mostra` do corpo.json)."""
import json
import os
import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
import lira_viva as L


def montar(arm, prender):
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'corpo.json')) as f:
        cfg = json.load(f)
    corpo = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
    quais = [i for i, n in enumerate(corpo['pecas']) if n.startswith('lira')]
    o = bpy.data.objects.new('IrisLiraMao', corpo.data.copy())
    o.data.name = 'IrisLiraMao'
    bpy.context.scene.collection.objects.link(o)
    o.shape_key_clear()
    bm = bmesh.new()
    bm.from_mesh(o.data)
    cam = bm.verts.layers.int['peca']
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[cam] not in quais], context='VERTS')
    bm.to_mesh(o.data)
    bm.free()
    # Do lugar no cinto para os eixos dela, e dali para a mão.
    R = Matrix(L.EIXOS.tolist())
    o.data.transform(R.to_4x4() @ Matrix.Translation(-Vector(L.CENTRO)))
    o.data.update()
    cabeca = Vector(cfg['encaixes']['pega_lira'][1])
    prender(o, 'pega_lira', Matrix.Translation(-cabeca) @ L.na_mao(cfg['juntas'], cfg['palma']))
    print(f'  IrisLiraMao: {len(o.data.vertices)} pontos')
