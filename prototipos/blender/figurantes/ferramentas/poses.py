"""Pessoas do combos.json em poses dos movimentos, no ateliê. poses.py -- <pasta> <saida.png> [--quem a,b] [--mov sentada:.3,andar:.25] [--vistas 34|...] [--largo 1] [--px 300]

Uma linha por pose e vista, uma coluna por pessoa."""
import argparse
import json
import os
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(os.path.dirname(AQUI), 'comum'), os.path.join(AQUI, 'ferramentas')]
import bpy
from atelie import cena_foto, ler_png, salvar_png
import foto_pessoas as F
import numpy as np
ap = argparse.ArgumentParser()
ap.add_argument('pasta')
ap.add_argument('saida')
ap.add_argument('--quem', default='')
ap.add_argument('--mov', default='parada:0')
ap.add_argument('--vistas', default='34')
ap.add_argument('--largo', type=float)
ap.add_argument('--px', type=int, default=300)
ap.add_argument('--alt', type=float, default=1.12)
a = ap.parse_args(sys.argv[sys.argv.index('--') + 1:])
with open(os.path.join(AQUI, 'combos.json')) as f:
    ps = json.load(f)['pessoas']
if a.quem:
    ps = [next(p for p in ps if p['nome'] == n) for n in a.quem.split(',')]
bpy.ops.wm.open_mainfile(filepath=os.path.join(a.pasta, 'animado.blend'))
ob, arm = bpy.data.objects['FigurantesCorpo'], bpy.data.objects['Figurantes']
movs = [(m.split(':')[0], float(m.split(':')[1])) for m in a.mov.split(',')]
gente = []
for p in ps:
    p = dict(p, largo=p['largo'] if a.largo is None else a.largo)
    gente.append((F.pessoa(ob, p), F.pessoa(ob, dict(p, pecas=p['pecas'] + ['extra__sopa'])) if any(m == 'sentada_comer' for m, _ in movs) else None))
ob.hide_render = arm.hide_render = True
for g in gente:
    for q in g:
        if q:
            q.hide_render = True
cam, linhas = cena_foto(), []
for m, t in movs:
    acao = bpy.data.actions[m]
    arm.animation_data.action = acao
    arm.animation_data.action_slot = acao.slots[0]
    fim = acao.frame_range[1]
    bpy.context.scene.frame_set(round(fim * t))
    obs = []
    for p, (sem, com) in zip(ps, gente):
        F.abrir(arm, p if a.largo is None else dict(p, largo=a.largo), [m])
        bpy.context.scene.frame_set(round(fim * t))
        g = com if m == 'sentada_comer' else sem
        g.hide_render = g.hide_viewport = False
        dg = bpy.context.evaluated_depsgraph_get()
        me = bpy.data.meshes.new_from_object(g.evaluated_get(dg), depsgraph=dg)
        g.hide_render = True
        o = bpy.data.objects.new('parado', me)
        bpy.context.scene.collection.objects.link(o)
        obs.append(o)
    f = a.saida + '.linha.png'
    F.fotos(obs, a.vistas.split('|'), f, cam, a.alt, a.px)
    linhas.append(ler_png(f))
    for o in obs:
        bpy.data.objects.remove(o)
salvar_png(a.saida, np.vstack(linhas))
print('folha:', a.saida)
