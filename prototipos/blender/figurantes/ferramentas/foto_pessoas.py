"""Fotos de ateliê de várias pessoas lado a lado, a partir da malha com todas as peças."""
import json
import os
import bmesh
import bpy
import medidas as M
import numpy as np
from mathutils import Quaternion
from atelie import VISTAS, cena_foto, foto, hexa, ler_png, salvar_png

ORIGINAL = {}


def linear(h):
    c = hexa(h)
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)


def ler(pedido):
    """"peca+peca/largo/forma=1,forma=.5;..." ou a lista de pessoas do combos.json."""
    if isinstance(pedido, list):
        return pedido
    r = []
    for x in pedido.split(';'):
        q = x.split('/') + ['', '']
        r.append(dict(pecas=q[0].split('+'), largo=float(q[1] or 0), formas={k.split('=')[0]: float(k.split('=')[1]) for k in q[2].split(',') if k}))
    return r


def _co(k, n):
    a = np.empty(n * 3, np.float32)
    k.data.foreach_get('co', a)
    return a.reshape(-1, 3).astype(float)


def pinta(m, h):
    """Multiplica a textura pela cor, como o jogo faz."""
    nt = m.node_tree
    ent = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED').inputs['Base Color']
    cor = (*linear(h), 1)
    if not ent.links:
        ent.default_value = cor
        return
    x = nt.nodes.new('ShaderNodeVectorMath')
    x.operation = 'MULTIPLY'
    x.inputs[1].default_value = cor[:3]
    nt.links.new(ent.links[0].from_socket, x.inputs[0])
    nt.links.new(x.outputs[0], ent)


def abrir(arm, p, movs=None):
    """Gira braco_E e braco_D nas curvas dos movimentos, como o jogo faz com quem é largo ou leva bolsa (M.ABRE). Pode repetir: parte sempre das curvas originais."""
    for nome, graus in M.ABRE.items():
        if nome not in bpy.data.actions or movs and nome not in movs:
            continue
        acao = bpy.data.actions[nome]
        fcs = [f for l in acao.layers for s in l.strips for b in s.channelbags for f in b.fcurves]
        for s, lado, g, quanto in zip('ED', (1, -1), graus, M.abre(p)):
            osso = arm.data.bones['braco_' + s]
            r = (osso.parent.matrix_local.inverted() @ osso.matrix_local).to_quaternion()
            a = np.radians(lado * g * quanto) / 2
            q = r.inverted() @ Quaternion((np.cos(a), 0, 0, np.sin(a))) @ r
            G = np.array([(q @ Quaternion(e))[:] for e in np.eye(4)]).T
            c = sorted((f for f in fcs if f.data_path == f'pose.bones["braco_{s}"].rotation_quaternion'), key=lambda f: f.array_index)
            assert len(c) == 4 and len({len(f.keyframe_points) for f in c}) == 1, (nome, s, len(c))
            for k in ('co', 'handle_left', 'handle_right'):
                v = np.empty((4, len(c[0].keyframe_points) * 2), np.float32)
                for i, f in enumerate(c):
                    f.keyframe_points.foreach_get(k, v[i])
                v = ORIGINAL.setdefault((nome, s, k), v)
                n = v.copy()
                n[:, 1::2] = G @ v[:, 1::2]
                for i, f in enumerate(c):
                    f.keyframe_points.foreach_set(k, n[i])
            for f in c:
                f.update()


def pessoa(ob, p):
    """Cópia só com as peças da pessoa, `largo` e formas já aplicados e as cores dela. Os ossos, se houver, vão junto."""
    dono, nomes = json.loads(ob['objetos']), list(ob['pecas'])
    quais = {nomes.index(n): o for o in p['pecas'] for n in dono[o]}
    c = ob.copy()
    c.data = ob.data.copy()
    c.name = c.data.name = 'pessoa'
    bpy.context.scene.collection.objects.link(c)
    c.hide_render = False
    ks, n = c.data.shape_keys.key_blocks, len(c.data.vertices)
    base = _co(ks[0], n)
    V = base.copy()
    for nome, v in {'largo': p.get('largo', 0.), **p.get('formas', {})}.items():
        V += (_co(ks[nome], n) - base) * v
    c.shape_key_clear()
    c.data.vertices.foreach_set('co', V.astype(np.float32).ravel())
    bm = bmesh.new()
    bm.from_mesh(c.data)
    cam = bm.verts.layers.int['peca']
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[cam] not in quais], context='VERTS')
    bm.to_mesh(c.data)
    bm.free()
    if p.get('cores'):
        regs = [s.name.split('.')[0] for s in ob.data.materials]
        for i, r in enumerate(regs):
            c.data.materials[i] = ob.data.materials[i].copy()
            if r in p['cores']:
                pinta(c.data.materials[i], p['cores'][r])
        pc = [d.value for d in c.data.attributes['peca'].data]
        for o, cs in p.get('por_peca', {}).items():
            for r, h in cs.items():
                m = ob.data.materials[regs.index(r)].copy()
                pinta(m, h)
                c.data.materials.append(m)
                for f in c.data.polygons:
                    if f.material_index == regs.index(r) and quais[pc[f.vertices[0]]] == o:
                        f.material_index = len(c.data.materials) - 1
    return c


def fila(ob, pedido, vistas, saida, alt=1.12, px=620):
    obs = [pessoa(ob, p) for p in ler(pedido)]
    ob.hide_render = True
    fotos(obs, vistas, saida, cena_foto(), alt, px)


def fotos(obs, vistas, saida, cam, alt=1.12, px=620):
    """Uma linha por vista, uma coluna por pessoa. Vista: nome de atelie.VISTAS ou nome:azimute,elevação,x,z,altura."""
    linhas = []
    for v in vistas:
        nome, _, q = v.partition(':')
        vis = tuple(float(k) for k in q.split(',')) if q else (*VISTAS[nome][:4], alt)
        larg = px if nome.startswith('rosto') else round(px * .68)
        # Todas numa foto só, enfileiradas no eixo da câmera: uma foto por pessoa levava dez vezes mais.
        az, el, cx, cz, h = vis
        d = np.array((np.cos(np.radians(az)), np.sin(np.radians(az)), 0))
        vao = h * larg / px
        for k, o in enumerate(obs):
            o.location = d * (k - (len(obs) - 1) / 2) * vao
        f = saida + '.tmp.png'
        foto(cam, f, (*vis, (larg * len(obs), px)))
        linhas.append(ler_png(f))
    w = max(l.shape[1] for l in linhas)
    salvar_png(saida, np.vstack([np.pad(l, ((0, 0), (0, w - l.shape[1]), (0, 0))) for l in linhas]))
    print('folha:', saida)
