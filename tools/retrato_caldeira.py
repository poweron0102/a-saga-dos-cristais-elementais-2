"""blender -b -P tools/retrato_caldeira.py

Fotografa a Caldeira em camadas, uma por parte que se perde na luta, para a barra
de vida. As camadas têm o mesmo enquadramento e se empilham na tela.
"""

from pathlib import Path

import bpy
from mathutils import Vector

RAIZ = Path(__file__).resolve().parents[1]
DEMO = {"Fogo", "Vapor", "Névoa", "Espiral", "Faíscas", "Canal", "Ondas", "Vaporizador"}
BRACO = {"Braço", "Antebraço", "Pulso", "Mão", "Dedos", "Polegar", "Canudo", "Bocal"}

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(RAIZ / "assets/modelos/caldeira.glb"))
cena = bpy.context.scene
rig = next(o for o in cena.objects if o.type == "ARMATURE")
acao = next(a for a in bpy.data.actions if a.name.startswith("Repouso"))
rig.animation_data_create()
for faixa in list(rig.animation_data.nla_tracks):
    rig.animation_data.nla_tracks.remove(faixa)
rig.animation_data.action = acao
if acao.slots:
    rig.animation_data.action_slot = acao.slots[0]
cena.frame_set(1)


def camada(nome):
    if not nome.startswith("Malha "):
        return None
    base = nome.removeprefix("Malha ").split(".")[0]
    if base in DEMO:
        return None
    if base in BRACO:
        return "braco_e" if ".L" in nome else "braco_d"
    return "placa" if base == "Placa" else "corpo"


partes = {o: camada(o.name) for o in cena.objects if o.type == "MESH"}
print({o.name: c for o, c in partes.items()})

cena.render.engine = "BLENDER_WORKBENCH"
luz = cena.display.shading
luz.light = "STUDIO"
luz.color_type = "TEXTURE" if bpy.data.images else "MATERIAL"
luz.show_cavity = True
luz.show_object_outline = True
luz.object_outline_color = (0.02, 0.02, 0.05)
cena.render.film_transparent = True
cena.render.resolution_x = cena.render.resolution_y = 256
cena.view_settings.view_transform = "Standard"
# Na tela ele fica pequeno e sobre pedra escura.
cena.view_settings.exposure = 0.9

olho = bpy.data.objects.new("Olho", bpy.data.cameras.new("Olho"))
cena.collection.objects.link(olho)
olho.data.type = "ORTHO"
olho.data.ortho_scale = 6.4
centro = Vector((0, 0, 1.95))
# A frente dela, um pouco de cima.
olho.location = centro + Vector((0, -12, 1.6))
olho.rotation_euler = (centro - olho.location).to_track_quat("-Z", "Y").to_euler()
cena.camera = olho

for nome in ("corpo", "placa", "braco_e", "braco_d"):
    for o, c in partes.items():
        o.hide_render = c != nome
    cena.render.filepath = str(RAIZ / f"assets/ui/hud/caldeira_{nome}.png")
    bpy.ops.render.render(write_still=True)
