"""Grava os movimentos da Faísca e exporta. Uso: -- pasta saida.glb|- [movimento ...]    lê pasta/ossos.blend, grava animado.blend e clipes.json"""
import json
import multiprocessing
import os
import sys
import time
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI]
import quadrupede as QD
import clipes_faisca
import bpy
import numpy as np
from bpy_extras import anim_utils
sys.path.append(os.path.join(AQUI, '../../comum'))
import vivo_animar as VA                                   # só separar_rosto; o resto é daqui
import animar
import esqueleto
FPS = 30


def _um(i):
    return [({o: tuple(q) for o, q in r.items()}, tuple(d), tuple(c)) for r, d, c in QD.gravar(LISTA[i], FPS)]


def curvas(arm, clipe, qs):
    acao = animar.curvas(arm, clipe, [(r, d) for r, d, _ in qs])
    saco = anim_utils.action_ensure_channelbag_for_slot(acao, acao.slots[0])
    Ri = arm.data.bones['cabeca'].matrix_local.to_quaternion().inverted()
    ls = [Ri @ c for _, _, c in qs]
    for i in range(3):
        f = saco.fcurves.new('pose.bones["cabeca"].location', index=i, group_name='cabeca')
        f.keyframe_points.add(len(ls))
        f.keyframe_points.foreach_set('co', [x for t, v in enumerate(ls) for x in (t, v[i])])
        for k in f.keyframe_points:
            k.interpolation = 'LINEAR'
        f.update()


def patas(clipe, qs):
    """Quanto a sola passa do chão e quanto a pata encostada escorrega em relação à velocidade do movimento, em alturas por segundo."""
    b, pior, fundo = QD.Raposa(), 0., 9.
    antes = {}
    for r, d, c in qs:
        b.zerar()
        b.rot.update({o: q.copy() for o, q in r.items()})
        b.desloca['quadril'], b.desloca['cabeca'] = d, c
        b.calcular()
        for k, (_, _, pe, _) in QD.PATAS.items():
            s = -1 if k[1] == 'D' else 1
            sola = np.array([b.G[pe] @ QD.Vector((v[0] * s, v[1], v[2])) for v in QD.SOLA[k[0]]])
            z = sola[:, 2].min()
            fundo = min(fundo, z)
            if z < .0015 and k in antes and antes[k][0] < .0015:
                j = int(sola[:, 2].argmin())
                pior = max(pior, float(np.linalg.norm((sola[j] - antes[k][1][j])[:2] * FPS - np.array((0, clipe.velocidade)))))
            antes[k] = (z, sola)
    return pior, fundo


def fundo_da_malha(arm, clipe, qs):
    """O ponto mais baixo de cada peça, em alturas."""
    b, r = QD.Raposa(), {}
    for rr, d, c in qs[::max(1, len(qs) // 10)]:
        b.zerar()
        b.rot.update({o: q.copy() for o, q in rr.items()})
        b.desloca['quadril'], b.desloca['cabeca'] = d, c
        b.calcular()
        T = np.einsum('vb,bij->vij', W, np.array([np.array(b.G[n]) for n in GRUPOS]))
        z = np.einsum('vj,vj->v', T[:, 2, :3], BASE) + T[:, 2, 3]
        for i, n in enumerate(PECAS):
            r[n] = min(r.get(n, 9), z[PC == i].min())
    return {n: round(v, 3) for n, v in r.items() if v < -.006}


if __name__ == '__main__':
    pasta, glb, *so = sys.argv[sys.argv.index('--') + 1:]
    cfg = esqueleto.ler(pasta)
    bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'ossos.blend'))
    arm, ob = bpy.data.objects[cfg['nome']], bpy.data.objects[cfg['nome'] + 'Corpo']
    bpy.context.scene.render.fps = FPS
    arm.animation_data_create()
    for pb in arm.pose.bones:
        pb.rotation_mode = 'QUATERNION'
    PECAS, GRUPOS = list(ob['pecas']), [g.name for g in ob.vertex_groups]
    BASE = np.array([v.co[:] for v in ob.data.vertices])
    PC = np.array([d.value for d in ob.data.attributes['peca'].data])
    W = np.zeros((len(BASE), len(GRUPOS)))
    for v in ob.data.vertices:
        for g in v.groups:
            W[v.index, g.group] = g.weight
    t0, LISTA, resumo = time.time(), [c for c in clipes_faisca.CLIPES if not so or c.nome in so], []
    with multiprocessing.get_context('fork').Pool(min(3, len(LISTA))) as p:
        feitos = p.map(_um, range(len(LISTA)), chunksize=1)
    for c, q in zip(LISTA, feitos):
        q = [({o: QD.Quaternion(v) for o, v in r.items()}, QD.Vector(d), QD.Vector(h)) for r, d, h in q]
        curvas(arm, c, q)
        desliza, fundo = patas(c, q)
        print(f'  {c.nome:13s} pata encostada foge {desliza:.3f}/s de {c.velocidade:.2f}/s; sola {fundo:+.4f}; abaixo do chão: {fundo_da_malha(arm, c, q) or "nada"}', flush=True)
        resumo.append(dict(nome=c.nome, legenda=c.legenda, dura=round((len(q) - 1) / FPS, 4), laco=c.laco, velocidade=round(c.velocidade, 4), impacto=c.impacto))
    print(f'{len(resumo)} movimentos em {time.time() - t0:.1f}s', flush=True)
    acao = bpy.data.actions[resumo[0]['nome']]
    arm.animation_data.action = acao
    arm.animation_data.action_slot = acao.slots[0]
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'animado.blend'), compress=True)
    with open(os.path.join(pasta, 'clipes.json'), 'w') as f:
        json.dump(resumo, f, ensure_ascii=False, indent=1)
    if glb != '-':
        VA.separar_rosto(ob, cfg)
        animar.texturas_do_jogo(pasta)
        bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', export_animation_mode='ACTIONS', export_animations=True, export_force_sampling=False, export_optimize_animation_size=True,
                                  export_morph=True, export_morph_normal=True, export_skins=True, export_influence_nb=4, export_image_format='AUTO', export_extras=False, export_try_sparse_sk=False,
                                  export_yup=True, export_apply=False, export_def_bones=False)
        animar.conferir_glb(glb, resumo)
