"""Etapa 4: grava os clipes e exporta. Uso: -- entrada.blend saida.blend saida.glb [clipe ...]"""
import json
import os
import sys
import time
import bpy
from bpy_extras import anim_utils
from mathutils import Matrix
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import clipes
import normais
import poses
import rosto

entrada, saida, glb = sys.argv[sys.argv.index('--') + 1:][:3]
so = sys.argv[sys.argv.index('--') + 4:]
bpy.ops.wm.open_mainfile(filepath=entrada)
arm = bpy.data.objects['Mine']
FPS = 30
bpy.context.scene.render.fps = FPS
arm.animation_data_create()
for pb in arm.pose.bones:
    pb.rotation_mode = 'QUATERNION'
R = {b.name: b.matrix_local.to_quaternion() for b in arm.data.bones}
Ri = {n: q.inverted() for n, q in R.items()}
t0 = time.time()
resumo = []
lista = [c for c in clipes.CLIPES if not so or c.nome in so]
prontos = poses.gravar_todos(lista)
print(f'contas em {time.time() - t0:.1f}s', flush=True)
for c in lista:
    quadros = prontos[c.nome]
    acao = bpy.data.actions.new(c.nome)
    acao.use_fake_user = True
    slot = acao.slots.new('OBJECT', 'Mine')
    saco = anim_utils.action_ensure_channelbag_for_slot(acao, slot)

    def curva(caminho, i, valores, grupo):
        f = saco.fcurves.new(caminho, index=i, group_name=grupo)
        f.keyframe_points.add(len(valores))
        co = [x for k, v in enumerate(valores) for x in (k, v)]
        f.keyframe_points.foreach_set('co', co)
        for k in f.keyframe_points:
            k.interpolation = 'LINEAR'
        f.update()
    for n in [*(n for n in quadros[0][0] if n not in quadros[0][4]), 'pega_D']:
        qs, ant = [], None
        for r, _, _, roda, _ in quadros:
            q = Ri[n] @ (roda if n == 'pega_D' else r[n]) @ R[n]
            if ant and ant.dot(q) < 0:
                q.negate()
            qs.append(q)
            ant = q
        for i in range(4):
            curva(f'pose.bones["{n}"].rotation_quaternion', i, [q[i] for q in qs], n)
    ls = [Ri['quadril'] @ q[1] for q in quadros]
    for i in range(3):
        curva('pose.bones["quadril"].location', i, [v[i] for v in ls], 'quadril')
    # Pano e alça do livro: cada osso vai direto para o lugar dele.
    for n in quadros[0][4]:
        L = arm.data.bones[n].matrix_local
        Li, qs, ls, ant = L.inverted(), [], [], None
        for quadro in quadros:
            m = Li @ Matrix(quadro[4][n].tolist()) @ L
            q = m.to_quaternion()
            if ant and ant.dot(q) < 0:
                q.negate()
            ant = q
            qs.append(q)
            ls.append(m.translation)
        for i in range(4):
            curva(f'pose.bones["{n}"].rotation_quaternion', i, [q[i] for q in qs], n)
        for i in range(3):
            curva(f'pose.bones["{n}"].location', i, [v[i] for v in ls], n)
    # O livro aberto aparece na mão e o fechado some do cinto, e vice-versa.
    for i in range(3):
        curva('pose.bones["pega_E"].scale', i, [max(.001, q[2]) for q in quadros], 'pega_E')
        curva('pose.bones["cinto"].scale', i, [max(.001, min(1, 1 - q[2])) for q in quadros], 'cinto')
    resumo.append(dict(nome=c.nome, legenda=c.legenda, dura=round((len(quadros) - 1) / FPS, 4), laco=c.laco, velocidade=round(c.velocidade, 4), impacto=c.impacto))
print(f'{len(resumo)} clipes, {sum(r["dura"] for r in resumo):.1f}s de movimento, gravados em {time.time() - t0:.1f}s', flush=True)
acao = bpy.data.actions[resumo[0]['nome']]
arm.animation_data.action = acao
arm.animation_data.action_slot = acao.slots[0]
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
with open(os.path.splitext(saida)[0] + '.json', 'w') as f:
    json.dump(resumo, f, ensure_ascii=False, indent=1)
if glb != '-':
    t0 = time.time()
    bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', export_animation_mode='ACTIONS', export_animations=True, export_force_sampling=False, export_optimize_animation_size=True,
                              export_morph=True, export_morph_normal=True, export_skins=True, export_influence_nb=4, export_image_format='AUTO', export_extras=False, export_try_sparse_sk=False, export_yup=True, export_apply=False, export_def_bones=False)
    normais.corrigir(glb, rosto.Rosto(bpy.data.objects['MineRosto']))
    print(f'glb: {os.path.getsize(glb) / 1e6:.1f} MB em {time.time() - t0:.1f}s', flush=True)
