"""Movimentos dos bonecos do ateliê: o marionete.py da skill mais pano simulado, e o GLB com o rosto separado do corpo.

Uso: -- pasta saida.glb|- [movimento ...]    lê pasta/ossos.blend, corpo.json, panos.json e clipes_extra.py. Grava animado.blend e clipes.json.
"""
import json
import multiprocessing
import os
import sys
import time
import bpy
import numpy as np
from bpy_extras import anim_utils
from mathutils import Matrix, Quaternion, Vector
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(AQUI, '../../../.claude/skills/animar-personagem/scripts'), AQUI]
import esqueleto
import vivo_pano as VP
lista0 = esqueleto.lista
esqueleto.lista = lambda c: lista0(c) + VP.ossos(c)
import animar
import marionete
import boneco
FPS, SUB = 30, 3
MOSTRA = {}


class Transfere(marionete.Transfere):
    def gravar(self, clipe, fps=FPS):
        cfg = self.cfg
        if not cfg['_panos']:
            return [(r, d, {}) for r, d in super().gravar(clipe, fps)]
        b, modo = self.b, marionete.modo_da_direita(clipe.nome, cfg)
        molas = marionete.Molas(b, cfg, clipe.vento)
        rajada = boneco.Rajada(clipe.vento, clipe.dura)
        grades = [VP.Grade(p['f'], p['medidas'], b, rajada, clipe.assento) for p in cfg['_panos']]
        leitores = [VP.Leitor(p['f'], p['medidas']) for p in cfg['_panos']]
        n, saida, panos = max(1, round(clipe.dura * fps)), [], [[] for _ in grades]

        def quadro(i, guarda):
            for k in range(SUB):
                t = (i - 1 + (k + 1) / SUB) / n * clipe.dura
                self.pose(clipe, t % clipe.dura if clipe.laco else max(0., t), modo)
                for g in grades:
                    g.passo(1 / fps / SUB, t)
                molas.passo(1 / fps / SUB)
            if guarda:
                saida.append(({o: b.rot[o].copy() for o in b.ordem}, b.desloca['quadril'].copy(), {}))
                for g, l in zip(grades, panos):
                    l.append(g.do_corpo())
        # Vai de pé até a primeira pose: a saia é levada pelas pernas, e não nasce debaixo delas.
        self.pose(clipe, 0, modo)
        fim, onde = {o: q.copy() for o, q in b.rot.items()}, b.desloca['quadril'].copy()
        for i in range(17):
            k = min(1., i / 12)
            k = k * k * (3 - 2 * k)
            b.rot = {o: Quaternion().slerp(q, k) for o, q in fim.items()}
            b.desloca['quadril'] = onde * k
            b.calcular()
            if not i:
                molas.passo(1e-4, True)
            for _ in range(SUB):
                for g in grades:
                    g.passo(1 / fps / SUB, 0.)
                molas.passo(1 / fps / SUB)
        if clipe.laco:
            for i in range(-(-max(n, 40) // n) * n):
                quadro(i % n, False)
            for i in range(n + 1):
                quadro(i % n, True)
            salto = [l[0] - l[n] for l in panos]            # "emenda_soma" no corpo.json: reparte só o salto do laço
            for j in range(1, 6):
                f = 1 - j / 6
                if n + 1 - j > 0:
                    for o in molas.ossos:
                        saida[n + 1 - j][0][o] = saida[n + 1 - j][0][o].slerp(saida[0][0][o], f)
                    for l, s in zip(panos, salto):
                        l[n + 1 - j] = l[n + 1 - j] + s * f if cfg.get('emenda_soma', True) else l[n + 1 - j] * (1 - f) + l[0] * f
        else:
            for _ in range(5):
                quadro(0, False)
            for i in range(n + 1):
                quadro(i, True)
        for l, le in zip(panos, leitores):
            x = np.array(l)
            if n > 3:                                       # tira o tremor de um quadro só, sem atrasar
                y = x.copy()
                y[1:-1] = (x[2:] + 2 * x[1:-1] + x[:-2]) / 4
                if clipe.laco:
                    y[0] = y[-1] = (x[1] + 2 * x[0] + x[-2]) / 4
                x = y
            for q, z in zip(saida, x):
                q[2].update(le.matrizes(z))
        if clipe.laco:
            saida[n] = saida[0]
        return saida


def _um(i):
    c = _LISTA[i]
    return [({o: tuple(r) for o, r in q[0].items()}, tuple(q[1]), q[2]) for q in _TR.gravar(c, FPS)]


def gravar_todos(tr, lista):
    """No máximo 3 processos, para a máquina continuar livre."""
    global _LISTA, _TR
    _LISTA, _TR = sorted(lista, key=lambda c: -c.dura * (3 if c.laco else 1)), tr
    if len(lista) < 2:
        r = [_um(0)]
    else:
        with multiprocessing.get_context('fork').Pool(min(3, len(lista))) as p:
            r = p.map(_um, range(len(_LISTA)), chunksize=1)
    return {c.nome: [({o: Quaternion(v) for o, v in a.items()}, Vector(d), m) for a, d, m in q] for c, q in zip(_LISTA, r)}


def curvas(arm, clipe, quadros):
    """Como em animar.py, mais giro e lugar dos ossos de pano."""
    acao = animar.curvas(arm, clipe, [({o: q for o, q in r.items() if o not in m}, d) for r, d, m in quadros])
    # Objeto que só aparece em alguns movimentos: nos outros o osso dele encolhe até sumir.
    for osso, onde in MOSTRA.items():
        saco = anim_utils.action_ensure_channelbag_for_slot(acao, acao.slots[0])
        for i in range(3):
            f = saco.fcurves.new(f'pose.bones["{osso}"].scale', index=i, group_name=osso)
            f.keyframe_points.add(2)
            v = 1. if clipe.nome in onde else .001
            f.keyframe_points.foreach_set('co', [0, v, len(quadros) - 1, v])
            f.update()
    if not quadros[0][2]:
        return acao
    saco = anim_utils.action_ensure_channelbag_for_slot(acao, acao.slots[0])
    for n in quadros[0][2]:
        R = arm.data.bones[n].matrix_local
        Ri = R.inverted()
        qs, ls, ant = [], [], None
        for _, _, m in quadros:
            B = Ri @ Matrix(m[n].tolist()) @ R
            q = B.to_quaternion()
            if ant and ant.dot(q) < 0:
                q.negate()
            ant = q
            qs.append(q)
            ls.append(B.to_translation())
        for caminho, vs, k in (('rotation_quaternion', qs, 4), ('location', ls, 3)):
            for i in range(k):
                f = saco.fcurves.new(f'pose.bones["{n}"].{caminho}', index=i, group_name=n)
                f.keyframe_points.add(len(vs))
                f.keyframe_points.foreach_set('co', [x for t, v in enumerate(vs) for x in (t, v[i])])
                for p in f.keyframe_points:
                    p.interpolation = 'LINEAR'
                f.update()
    return acao


def separar_rosto(ob, cfg):
    """O rosto e as peças de `objetos` saem do corpo: só o rosto leva as formas, e o GLB fica leve."""
    me = ob.data
    pc = np.array([d.value for d in me.attributes['peca'].data])
    nomes = list(ob['pecas'])
    ks = me.shape_keys.key_blocks if me.shape_keys else []
    base = np.array([d.co[:] for d in ks[0].data]) if ks else None
    mexe = np.zeros(len(pc), bool)
    for k in list(ks)[1:]:
        mexe |= np.abs(np.array([d.co[:] for d in k.data]) - base).max(1) > 1e-6
    donos = {}                                              # objeto -> peças
    for o, ps in cfg.get('objetos', {}).items():
        donos[o] = [i for i, n in enumerate(nomes) if any(n == p or n.startswith(p + '_') for p in ps)]
    fora = {i for v in donos.values() for i in v}
    rosto = [i for i in range(len(nomes)) if i not in fora and mexe[pc == i].any()]
    if rosto:
        donos[cfg['nome'] + 'Rosto'] = rosto
        fora |= set(rosto)
    donos[ob.name] = [i for i in range(len(nomes)) if i not in fora]
    import bmesh
    for nome, ps in donos.items():
        o = ob if nome == ob.name else ob.copy()
        if o is not ob:
            o.data = me.copy()
            o.name = o.data.name = nome
            bpy.context.scene.collection.objects.link(o)
        if o.data.shape_keys and not mexe[np.isin(pc, ps)].any():
            o.shape_key_clear()
        bm = bmesh.new()
        bm.from_mesh(o.data)
        cam = bm.verts.layers.int['peca']
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[cam] not in ps], context='VERTS')
        bm.to_mesh(o.data)
        bm.free()
        usa = {g.group for v in o.data.vertices for g in v.groups}
        for g in [g for g in o.vertex_groups if g.index not in usa]:
            o.vertex_groups.remove(g)
        print(f'  {nome}: {sum(len(f.vertices) - 2 for f in o.data.polygons)} triângulos, {len(o.data.shape_keys.key_blocks) - 1 if o.data.shape_keys else 0} formas')


if __name__ == '__main__':
    pasta, glb, *so = sys.argv[sys.argv.index('--') + 1:]
    cfg = VP.ler(pasta, esqueleto.ler(pasta))
    MOSTRA.update(cfg.get('mostra', {}))
    bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'ossos.blend'))
    arm = bpy.data.objects[cfg['nome']]
    bpy.context.scene.render.fps = FPS
    arm.animation_data_create()
    for pb in arm.pose.bones:
        pb.rotation_mode = 'QUATERNION'
    t0, tr, resumo = time.time(), Transfere(cfg), []
    lista = [c for c in marionete.escolher(cfg, pasta) if not so or c.nome in so]
    feitos = gravar_todos(tr, lista)
    for c in lista:
        q = feitos[c.nome]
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
        separar_rosto(bpy.data.objects[cfg['nome'] + 'Corpo'], cfg)
        animar.texturas_do_jogo(pasta)
        bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', export_animation_mode='ACTIONS', export_animations=True, export_force_sampling=False, export_optimize_animation_size=True,
                                  export_morph=True, export_morph_normal=True, export_skins=True, export_influence_nb=4, export_image_format='AUTO', export_extras=False, export_try_sparse_sk=False,
                                  export_yup=True, export_apply=False, export_def_bones=False)
        animar.conferir_glb(glb, resumo)
