"""blender -b prototipos/caldeira/caldeira.blend -P tools/exportar_caldeira.py

Agrupa as peças rígidas por osso e exporta os clipes separadamente.
A cópia de trabalho mantém os chanfros, as câmeras e a água de demonstração.
"""

from collections import defaultdict
from pathlib import Path

import bpy
from mathutils import Matrix


def juntar(rig, osso, objetos, grafo):
    """Pivô da malha na origem do osso. Aplica os modificadores apenas à cópia."""
    bpy.ops.object.select_all(action="DESELECT")
    nome = "Malha " + osso
    pivo = bpy.data.objects.new(nome, bpy.data.meshes.new(nome))
    bpy.context.scene.collection.objects.link(pivo)
    pivo.parent = rig
    pivo.parent_type = "BONE"
    pivo.parent_bone = osso
    # A origem de um filho do osso no Blender é a ponta.
    pivo.matrix_parent_inverse = Matrix.Translation(
        (0, -rig.data.bones[osso].length, 0)
    )
    pivo.select_set(True)
    bpy.context.view_layer.objects.active = pivo
    for original in objetos:
        mesh = bpy.data.meshes.new_from_object(original.evaluated_get(grafo))
        parte = bpy.data.objects.new(original.name, mesh)
        bpy.context.scene.collection.objects.link(parte)
        parte.matrix_world = original.matrix_world
        parte.select_set(True)
    bpy.context.view_layer.update()
    bpy.ops.object.join()
    return pivo


def exportar():
    destino = Path(__file__).resolve().parents[1] / "assets/modelos/caldeira.glb"
    cena = bpy.context.scene
    rig = bpy.data.objects["Caldeira"]
    grupos = defaultdict(list)
    for obj in rig.children:
        if obj.type != "MESH" or obj.hide_render:
            continue
        if obj.parent_bone.startswith(("Canal.", "Ondas.")):
            continue
        for mod in obj.modifiers:
            if mod.type == "BEVEL":
                mod.segments = 1 if mod.width < 0.03 else min(2, mod.segments)
        if obj.parent_bone in {"Espiral", "Faíscas", "Névoa"}:
            obj.modifiers.new("Simplificar efeito", "DECIMATE").ratio = 0.37
        grupos[obj.parent_bone].append(obj)

    cena.frame_set(1)
    rig.data.pose_position = "REST"
    grafo = bpy.context.evaluated_depsgraph_get()
    partes = [juntar(rig, osso, objs, grafo) for osso, objs in grupos.items()]
    # Uma trilha por ação, sem as repetições da linha do tempo de apresentação.
    trilhas = rig.animation_data.nla_tracks
    acoes = [faixa.action for trilha in trilhas for faixa in trilha.strips]
    for trilha in list(trilhas):
        trilhas.remove(trilha)
    for acao in acoes:
        trilha = trilhas.new()
        trilha.name = acao.name
        trilha.strips.new(acao.name, 1, acao)
        trilha.mute = acao.name != "Repouso"

    rig.data.pose_position = "POSE"
    cena.frame_set(1)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in [rig, *partes]:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.export_scene.gltf(
        filepath=str(destino),
        export_format="GLB",
        use_selection=True,
        export_texcoords=False,
        export_current_frame=True,
        export_rest_position_armature=False,
        export_animation_mode="NLA_TRACKS",
        export_anim_slide_to_zero=True,
        export_force_sampling=True,
        export_optimize_animation_size=True,
    )


if __name__ == "__main__":
    exportar()
