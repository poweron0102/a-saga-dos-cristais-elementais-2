"""A caneca da Dona Odete, na mão direita. Só aparece em `servir` (campo `mostra` do corpo.json)."""
import os
import bpy
from mathutils import Matrix, Vector
import vivo_pano


def montar(arm, prender):
    arq = os.path.join(os.path.dirname(vivo_pano.__file__), '../odete/odete_caneca.blend')
    with bpy.data.libraries.load(arq) as (de, para):
        para.objects = de.objects
    o = next(x for x in para.objects if x and x.type == 'MESH')
    bpy.context.scene.collection.objects.link(o)
    o.name = o.data.name = 'OdeteCaneca'
    # Na mão parada: o alto da caneca do lado do polegar (-Y) e o corpo dela do lado da palma, com os dedos passando pela asa.
    alto, palma = Vector((0, -1, 0)), Vector((.70, 0, -.71)).normalized()
    y = -palma
    prender(o, 'pega_caneca', Matrix((y.cross(alto), y, alto)).transposed().to_4x4())
