"""Etapa 3: esqueleto, pesos e acessórios. Uso: -- entrada.blend saida.blend"""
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
prender(acessorios.grimorio(mat, lugar), 'cinto', Matrix.Translation((.020, .045, -.045)) @ Matrix.Rotation(1.45, 4, 'Z') @ Matrix.Rotation(.18, 4, 'Y'))
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
