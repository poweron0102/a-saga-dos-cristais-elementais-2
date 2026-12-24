"""Grava os movimentos e exporta. Uso: -- pasta saida.glb [movimento ...]   (lê pasta/ossos.blend e pasta/corpo.json)"""
import json
import os
import struct
import sys
import time
import bpy
import numpy as np
from bpy_extras import anim_utils
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import esqueleto
import marionete

FPS = 30


def curvas(arm, clipe, quadros):
    R = {b.name: b.matrix_local.to_quaternion() for b in arm.data.bones}
    acao = bpy.data.actions.new(clipe.nome)
    acao.use_fake_user = True
    slot = acao.slots.new('OBJECT', arm.name)
    saco = anim_utils.action_ensure_channelbag_for_slot(acao, slot)

    def curva(caminho, i, valores, grupo):
        f = saco.fcurves.new(caminho, index=i, group_name=grupo)
        f.keyframe_points.add(len(valores))
        f.keyframe_points.foreach_set('co', [x for k, v in enumerate(valores) for x in (k, v)])
        for k in f.keyframe_points:
            k.interpolation = 'LINEAR'
        f.update()
    for n in quadros[0][0]:
        qs, ant = [], None
        for r, _ in quadros:
            q = R[n].inverted() @ r[n] @ R[n]
            if ant and ant.dot(q) < 0:
                q.negate()
            qs.append(q)
            ant = q
        for i in range(4):
            curva(f'pose.bones["{n}"].rotation_quaternion', i, [q[i] for q in qs], n)
    ls = [R['quadril'].inverted() @ q[1] for q in quadros]
    for i in range(3):
        curva('pose.bones["quadril"].location', i, [v[i] for v in ls], 'quadril')
    return acao


def texturas_do_jogo(pasta):
    """O jogo não lê JPEG. Tudo vira PNG: 2048 para cor e relevo, 1024 para metal e aspereza."""
    for mt in {m for o in bpy.data.objects if o.type == 'MESH' for m in o.data.materials if m and m.node_tree}:
        for no in [n for n in mt.node_tree.nodes if n.type == 'TEX_IMAGE' and n.image]:
            im, usos = no.image, {l.to_node.type for l in no.outputs[0].links}
            N, alvo = im.size[0], 1024 if 'SEPARATE_COLOR' in usos else 2048
            if im.file_format == 'PNG' and N <= alvo:
                continue
            a = np.empty(N * im.size[1] * 4, np.float32)
            im.pixels.foreach_get(a)
            a, k = a.reshape(im.size[1], N, 4), max(1, N // alvo)
            h, w = a.shape[0] // k, N // k
            a = a[:h * k, :w * k].reshape(h, k, w, k, 4).mean((1, 3))
            nova = bpy.data.images.new(im.name.split('.')[0] + '_jogo', w, h)
            nova.colorspace_settings.name = im.colorspace_settings.name
            nova.pixels.foreach_set(a.astype(np.float32).ravel())
            nova.filepath_raw, nova.file_format = os.path.join(pasta, nova.name + '.png'), 'PNG'
            nova.save()
            nova.pack()
            os.remove(nova.filepath_raw)
            no.image = nova


def conferir_glb(glb, resumo):
    with open(glb, 'rb') as f:
        n = struct.unpack('<5I', f.read(20))[3]
        g = json.loads(f.read(n))
    tipos = {i['mimeType'] for i in g.get('images', [])}
    if tipos - {'image/png'}:
        sys.exit(f'O jogo só abre PNG, e o GLB saiu com {tipos}')
    falta = {c['nome'] for c in resumo} - {a['name'] for a in g['animations']}
    if falta:
        sys.exit(f'Movimentos que não saíram no GLB: {falta}')
    formas = max(len(p.get('targets', [])) for m in g['meshes'] for p in m['primitives'])
    print(f'glb: {os.path.getsize(glb) / 1e6:.1f} MB, {len(g["animations"])} movimentos, {len(g["skins"][0]["joints"])} ossos, {formas} formas de rosto, texturas PNG', flush=True)


if __name__ == '__main__':
    pasta, glb, *so = sys.argv[sys.argv.index('--') + 1:]
    cfg = esqueleto.ler(pasta)
    bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'ossos.blend'))
    arm = bpy.data.objects[cfg['nome']]
    bpy.context.scene.render.fps = FPS
    arm.animation_data_create()
    for pb in arm.pose.bones:
        pb.rotation_mode = 'QUATERNION'
    t0, tr, resumo = time.time(), marionete.Transfere(cfg), []
    for c in marionete.escolher(cfg, pasta):
        if so and c.nome not in so:
            continue
        q = tr.gravar(c, FPS)
        curvas(arm, c, q)
        resumo.append(dict(nome=c.nome, legenda=c.legenda, dura=round((len(q) - 1) / FPS, 4), laco=c.laco, velocidade=round(c.velocidade * tr.kp, 4), impacto=c.impacto))
    print(f'{len(resumo)} movimentos em {time.time() - t0:.1f}s; braço {tr.kb:.2f} e perna {tr.kp:.2f} do tamanho da Mine', flush=True)
    acao = bpy.data.actions[resumo[0]['nome']]
    arm.animation_data.action = acao
    arm.animation_data.action_slot = acao.slots[0]
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'animado.blend'), compress=True)
    with open(os.path.join(pasta, 'clipes.json'), 'w') as f:
        json.dump(resumo, f, ensure_ascii=False, indent=1)
    if glb != '-':
        texturas_do_jogo(pasta)
        bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', export_animation_mode='ACTIONS', export_animations=True, export_force_sampling=False, export_optimize_animation_size=True,
                                  export_morph=True, export_morph_normal=True, export_skins=True, export_influence_nb=4, export_image_format='AUTO', export_extras=False, export_try_sparse_sk=False,
                                  export_yup=True, export_apply=False, export_def_bones=False)
        conferir_glb(glb, resumo)
