"""Folha grande de poucos movimentos. -- pasta quadros az,el[;az,el...] mov [mov ...]    uma linha por movimento e ângulo; grava pasta/ver.png"""
import os
import sys
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../comum')]
from atelie import *
pasta, q, angs, *movs = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'animado.blend'))
arm = bpy.data.objects['Faisca']
sc = bpy.context.scene
T = 300
cam = cena_foto('BLENDER_WORKBENCH')
sc.display.shading.light, sc.display.shading.color_type = 'STUDIO', 'TEXTURE'
sc.world.color = (.8, .8, .8)
for no in bpy.data.objects['FaiscaCorpo'].data.materials[0].node_tree.nodes:
    if no.type == 'TEX_IMAGE' and no.image.name.split('.')[0].endswith('_cor'):
        no.id_data.nodes.active = no
bpy.ops.mesh.primitive_plane_add(size=3)
linhas = []
for m in movs:
    m, _, faixa = m.partition(':')          # andar:0-10 mostra só esses quadros
    a = bpy.data.actions[m]
    arm.animation_data.action, arm.animation_data.action_slot = a, a.slots[0]
    fim = int(a.frame_range[1])
    i0, i1 = map(int, faixa.split('-')) if faixa else (0, fim)
    for ang in angs.split(';'):
        az, el = map(float, ang.split(','))
        r = []
        for i in np.linspace(i0, i1, int(q)).round().astype(int):
            sc.frame_set(int(i))
            foto(cam, os.path.join(pasta, '_v.png'), (az, el, 0, .42, 1.12, (T, T)))
            r.append(ler_png(os.path.join(pasta, '_v.png')))
        linhas.append(np.concatenate(r, 1))
os.remove(os.path.join(pasta, '_v.png'))
salvar_png(os.path.join(pasta, 'ver.png'), np.concatenate(linhas))
