"""blender -b prototipos/tripo/rato/rato.blend -P tools/exportar_rato.py

A vitrine usa o GLB com clipes. As arenas HTML usam as mesmas seis peças em
repouso, com cor por vértice e pivôs para o desmonte. Só altera a cena em memória.
"""

import base64
import json
import struct
from pathlib import Path

import bpy
from mathutils import Color

raiz = Path(__file__).resolve().parents[1]
cena = bpy.context.scene
jogo = bpy.data.collections["02 • Jogo"]
rig = bpy.data.collections["03 • Movimento"]
jogo.hide_viewport = jogo.hide_render = False
cena.frame_set(1)
bpy.ops.object.select_all(action="DESELECT")
deps = bpy.context.evaluated_depsgraph_get()


def juntar(grupo):
    """Deixa a geometria local a cada eixo, com as normais originais."""
    partes = list(grupo.objects)
    eixo = partes[0].parent
    obj = bpy.data.objects.new("Malha " + grupo.name, bpy.data.meshes.new(grupo.name))
    cena.collection.objects.link(obj)
    obj.parent = eixo
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    for p in partes:
        assert p.parent == eixo
        me = bpy.data.meshes.new_from_object(p.evaluated_get(deps))
        copia = bpy.data.objects.new(p.name, me)
        cena.collection.objects.link(copia)
        copia.parent = eixo
        copia.matrix_basis = p.matrix_basis
        copia.select_set(True)
    bpy.context.view_layer.update()
    bpy.ops.object.join()
    obj.select_set(False)
    return obj


def codificar(dados):
    return base64.b64encode(dados).decode("ascii")


def web(obj):
    """XYZ em milímetros, normal em bytes com sinal e índice na paleta."""
    # A frente é -Z no protótipo. Inverter X junto mantém a orientação das faces.
    me = obj.data
    me.calc_loop_triangles()
    vertices = {}
    indices = bytearray()
    for face in me.loop_triangles:
        cor = materiais.index(me.materials[face.material_index])
        for i in face.loops:
            v = me.vertices[me.loops[i].vertex_index]
            x, y, z = obj.matrix_world @ v.co
            a, b, c = me.corner_normals[i].vector
            dado = struct.pack(
                "<3h3bB",
                round(-x * 1000),
                round(z * 1000),
                round(y * 1000),
                round(-a * 127),
                round(c * 127),
                round(b * 127),
                cor,
            )
            indices.extend(struct.pack("<H", vertices.setdefault(dado, len(vertices))))

    return [codificar(b"".join(vertices)), codificar(indices)]


def paleta():
    """O shader de personagens do Bevy lê as três texturas pelo mesmo UV."""
    mat = bpy.data.materials.new("Acabamento")
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    bsdf = nodes["Principled BSDF"].inputs
    link = mat.node_tree.links.new

    def textura(nome, cores, linear=False):
        img = bpy.data.images.new(nome, width=256, height=256, alpha=False)
        if linear:
            img.colorspace_settings.name = "Non-Color"
        pixels = []
        for i in range(0, 16, 4):
            linha = []
            for j in range(i, i + 4):
                cor = cores[j % len(cores)]
                if not linear:
                    cor = (*Color(cor[:3]).from_scene_linear_to_srgb(), 1)
                linha.extend(list(cor) * 64)
            pixels.extend(linha * 64)
        img.pixels[:] = pixels
        img.pack()
        node = nodes.new("ShaderNodeTexImage")
        node.image = img
        return node.outputs["Color"]

    link(
        textura("Pintura", [m.diffuse_color[:] for m in materiais]), bsdf["Base Color"]
    )
    brilho = []
    for m in materiais:
        entradas = m.node_tree.nodes["Principled BSDF"].inputs
        acesa = entradas["Emission Strength"].default_value > 0
        brilho.append(
            entradas["Emission Color"].default_value[:] if acesa else (0, 0, 0, 1)
        )
    link(textura("Olhos", brilho), bsdf["Emission Color"])
    bsdf["Emission Strength"].default_value = 1
    canais = nodes.new("ShaderNodeSeparateColor")
    link(
        textura("Metal", [(1, m.roughness, m.metallic, 1) for m in materiais], True),
        canais.inputs[0],
    )
    link(canais.outputs[1], bsdf["Roughness"])
    link(canais.outputs[2], bsdf["Metallic"])
    return mat


partes = [juntar(grupo) for grupo in jogo.children]
materiais = list(dict.fromkeys(m for obj in partes for m in obj.data.materials if m))
assert len(materiais) <= 16
cores = [
    int.from_bytes(
        bytes(
            round(c * 255)
            for c in Color(m.diffuse_color[:3]).from_scene_linear_to_srgb()[:3]
        )
    )
    for m in materiais
]
dados = {"cores": cores, "pecas": {obj.parent.name: web(obj) for obj in partes}}
arquivo = raiz / "prototipos/arsenal/src/rato.js"
arquivo.write_text(
    "// Gerado por tools/exportar_rato.py\nconst RATO = "
    + json.dumps(dados, ensure_ascii=False, separators=(",", ":"))
    + ";\n"
)

acabamento = paleta()
for obj in partes:
    me = obj.data
    uv = me.uv_layers.new(name="Paleta")
    for face in me.polygons:
        i = materiais.index(me.materials[face.material_index])
        for j in face.loop_indices:
            uv.data[j].uv = ((i % 4 + 0.5) / 4, (i // 4 + 0.5) / 4)
    me.materials.clear()
    me.materials.append(acabamento)
    obj.select_set(True)

for obj in rig.objects:
    obj.select_set(True)
# A vitrine espera uma unidade de altura, rodas no chão e frente +Z.
bpy.data.objects["Rato de corda"].scale = (1 / 1.265,) * 3
bpy.ops.export_scene.gltf(
    filepath=str(raiz / "assets/modelos/rato_de_corda.glb"),
    export_format="GLB",
    use_selection=True,
    export_animation_mode="NLA_TRACKS",
    export_anim_slide_to_zero=True,
    export_force_sampling=True,
    export_current_frame=True,
)
