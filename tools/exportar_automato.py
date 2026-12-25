"""blender -b prototipos/automato/automato.blend -P tools/exportar_automato.py

Produz uma malha por articulação, com pivô no vazio correspondente.
Não salva as simplificações no arquivo de trabalho.
"""

from math import cos, sin, sqrt
from pathlib import Path

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree


def juntar(grupo, depsgraph):
    """Aplica os modificadores e mantém as normais das peças chanfradas."""
    bpy.ops.object.select_all(action="DESELECT")
    malha = bpy.data.meshes.new(grupo.name)
    pivo = bpy.data.objects.new(grupo.name, malha)
    bpy.context.scene.collection.objects.link(pivo)
    pivo.location = grupo.location
    pivo.select_set(True)
    bpy.context.view_layer.objects.active = pivo
    for obj in grupo.children:
        if obj.hide_render:
            continue
        mesh = bpy.data.meshes.new_from_object(obj.evaluated_get(depsgraph))
        parte = bpy.data.objects.new(obj.name, mesh)
        bpy.context.scene.collection.objects.link(parte)
        parte.matrix_world = obj.matrix_world
        parte.select_set(True)
    bpy.ops.object.join()
    grupo.name, pivo.name = "_" + grupo.name, grupo.name
    return pivo


def oclusao(partes):
    """Sombra de contato em COLOR_0, amostrada num hemisfério por vértice."""
    pontos, faces = [], []
    for obj in partes:
        inicio = len(pontos)
        pontos.extend(v.co + obj.location for v in obj.data.vertices)
        faces.extend([inicio + i for i in f.vertices] for f in obj.data.polygons)
    arvore = BVHTree.FromPolygons(pontos, faces)
    raios = []
    for i in range(32):
        r = sqrt((i + 0.5) / 32)
        a = i * 2.399963
        raios.append(Vector((r * cos(a), r * sin(a), sqrt(1 - r * r))))
    for obj in partes:
        mesh = obj.data
        cores = mesh.color_attributes.new(name="AO", type="BYTE_COLOR", domain="POINT")
        for v in mesh.vertices:
            ponto = obj.location + v.co + v.normal * 0.002
            giro = v.normal.to_track_quat("Z", "Y")
            sombra = 0
            for raio in raios:
                distancia = arvore.ray_cast(ponto, giro @ raio, 0.19)[3]
                if distancia is not None:
                    sombra += 1 - distancia / 0.19
            luz = 1 - 0.75 * sombra / len(raios)
            cores.data[v.index].color = (luz, luz, luz, 1)


destino = Path(__file__).resolve().parents[1] / "assets/modelos/pecas/automato.glb"
destino.parent.mkdir(exist_ok=True)
objetos = bpy.data.collections["Autômato"].objects
for obj in objetos:
    for mod in obj.modifiers:
        if mod.type == "BEVEL":
            mod.segments = min(mod.segments, 2)
deps = bpy.context.evaluated_depsgraph_get()
partes = [juntar(o, deps) for o in objetos if o.type == "EMPTY"]
oclusao(partes)
bpy.ops.object.select_all(action="DESELECT")
for obj in partes:
    obj.select_set(True)
bpy.ops.export_scene.gltf(
    filepath=str(destino),
    export_format="GLB",
    use_selection=True,
    export_texcoords=False,
    export_animations=False,
    export_vertex_color="ACTIVE",
)
