"""A vara de pescar do Nilo, na mão direita. Só aparece em `pescar`, `lancar` e `fisgar` (campo `mostra` do corpo.json).

O cabo é duro (osso `vara1`, preso à mão), a metade de cima verga (`ponta1` a `ponta3`, molas) e a linha pende da ponta (`linha1`).
São malhas com peso, e não objetos presos num encaixe: só assim a vareta verga sem se partir.
"""
import os
import bpy
import numpy as np
from mathutils import Matrix, Vector
import vivo_pano

PEGA = Vector((-.2400, .0115, .3080))         # o mesmo começo do osso vara1
PONTA = Vector((0, -.0262, .9000))            # o passador da ponta, de onde a linha cai (partes/vara.py)
LINHA = ('linha_solta', 'boia')
JUNTAS = (.300, .500, .700)                       # onde a vareta passa de um osso para o outro, na altura dela
FAIXA = .19


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def montar(arm, prender):
    arq = os.path.join(os.path.dirname(vivo_pano.__file__), '../nilo/nilo_vara.blend')
    with bpy.data.libraries.load(arq) as (de, para):
        para.objects = de.objects
    tudo = next(o for o in para.objects if o and o.type == 'MESH')
    bpy.context.scene.collection.objects.link(tudo)
    nomes = list(tudo['pecas'])
    da_linha = [i for i, n in enumerate(nomes) if n.startswith(LINHA)]
    # Na mão parada: a vara aponta para a frente (-Y), o lado do polegar, e o carretel olha para onde os dedos apontam.
    z = Vector((0, -1, 0))
    d = Vector((-.713, 0, -.70)).normalized()
    lugar = Matrix.Translation(PEGA) @ Matrix((z.cross(d), -d, z)).transposed().to_4x4()
    for nome, quer in (('NiloVara', False), ('NiloLinha', True)):
        import bmesh
        o = tudo.copy()
        o.data = tudo.data.copy()
        o.name = o.data.name = nome
        bpy.context.scene.collection.objects.link(o)
        bm = bmesh.new()
        bm.from_mesh(o.data)
        cam = bm.verts.layers.int['peca']
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if (v[cam] in da_linha) != quer], context='VERTS')
        bm.to_mesh(o.data)
        bm.free()
        for k in [k for k in o.keys()]:
            del o[k]
        alt = np.array([v.co.z for v in o.data.vertices])
        if quer:
            pesos = {'linha1': np.ones(len(alt))}
        else:
            a, b, c = (suave((alt - j) / FAIXA + .5) for j in JUNTAS)
            pesos = {'vara1': 1 - a, 'ponta1': a * (1 - b), 'ponta2': a * b * (1 - c), 'ponta3': a * b * c}
        for osso, w in pesos.items():
            g = o.vertex_groups.new(name=osso)
            for i in np.flatnonzero(w > .003):
                g.add([int(i)], float(w[i]), 'REPLACE')
        # A linha já nasce pendurada para o chão, com o passador da ponta no começo do osso dela.
        o.data.transform(Matrix.Translation(lugar @ PONTA - PONTA) if quer else lugar)
        o.matrix_world = Matrix()
        o.parent = arm
        o.modifiers.new('Ossos', 'ARMATURE').object = arm
        print(f'  {nome}: {len(alt)} pontos')
    bpy.data.objects.remove(tudo)
