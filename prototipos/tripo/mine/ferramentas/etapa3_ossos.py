"""Etapa 3: esqueleto, pesos e acessórios. Uso: -- entrada.blend saida.blend"""
import importlib
import os
import sys
import bpy
from mathutils import Matrix, Vector
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import acessorios
import ossos

entrada, saida = sys.argv[sys.argv.index('--') + 1:][:2]
bpy.ops.wm.open_mainfile(filepath=entrada)
corpo, face = bpy.data.objects['MineCorpo'], bpy.data.objects['MineRosto']
ossos.medir(corpo)
importlib.reload(ossos)                    # os ossos do pano nascem da medida
arm = ossos.criar()
ossos.pesar_corpo(corpo, arm)
ossos.pesar_rosto(face, arm)
mat, lugar = acessorios.material()


def prender(ob, osso, base=Matrix()):
    ob.parent = arm
    ob.parent_type = 'BONE'
    ob.parent_bone = osso
    # O Blender prende na cauda do osso. Volta para a cabeça e desfaz o giro dele.
    b = arm.data.bones[osso]
    ob.matrix_parent_inverse = Matrix()
    ob.matrix_basis = Matrix.Translation((0, -b.length, 0)) @ b.matrix_local.to_3x3().inverted().to_4x4() @ base


# Cajado de pé na mão direita, livro na esquerda e o fechado no cinto.
dedo, palma = Vector((.829, 0, -.559)), Vector((-.559, 0, -.829))
vira = Vector((-1, 1, 1))


def base(x, y, z):
    return Matrix((x, y, z)).transposed().to_4x4()


# O cabo cruza a palma, com a ponta de cima do lado do polegar.
d = dedo * vira
z = Vector((0, -1, 0))
prender(acessorios.cajado(mat, lugar), 'pega_D', base(d, z.cross(d), z))
prender(acessorios.livro_aberto(mat, lugar), 'pega_E', base((-palma).cross(dedo), -palma, dedo) @ Matrix.Translation((0, 0, .030)))
eixos = Matrix(ossos.LIVRO_EIXOS.tolist())
prender(acessorios.grimorio(mat, lugar), 'cinto', eixos.to_4x4() @ Matrix.Translation((-.043, 0, 0)))


def cintura(x):
    p, e = ossos.ponto_na_saia(ossos.LIVRO_EM[0] - x / .0215, .35)
    return Vector(p + e[:, 1] * .0045)


tiras, altos = acessorios.alcas(mat, lugar, cintura, eixos, eixos.col[1], Vector(ossos.LIVRO))
em_cima, no_livro = tiras.vertex_groups.new(name='quadril'), tiras.vertex_groups.new(name='cinto_alca')
for v in tiras.data.vertices:
    w = altos.get(v.index, 0.)
    if w > 0:
        em_cima.add([v.index], w, 'REPLACE')
    if w < 1:
        no_livro.add([v.index], 1 - w, 'REPLACE')
tiras.parent = arm
tiras.modifiers.new('Ossos', 'ARMATURE').object = arm
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
