"""Monta todas as peças numa malha só, abre a UV, pinta e fotografa pessoas montadas.

montar.py -- <pasta> [--so grupo,grupo] [--tam 2048] [--rapido] [--fotos peca+peca/largo/forma=1;...] [--vistas frente,34]
--rapido não pinta: cada região sai numa cor chapada. Grava <pasta>/rosto.blend, a entrada de vivo_ossos.py.
"""
import argparse
import importlib
import json
import os
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COMUM = os.path.join(os.path.dirname(AQUI), 'comum')
sys.path[:0] = [AQUI, COMUM, os.path.join(AQUI, 'ferramentas')]
import numpy as np
from atelie import *
import medidas as M
from partes import largo

ap = argparse.ArgumentParser()
ap.add_argument('pasta')
ap.add_argument('--so', default='')
ap.add_argument('--tam', type=int, default=2048)
ap.add_argument('--rapido', action='store_true')
ap.add_argument('--fotos', default='')
ap.add_argument('--vistas', default='frente')
ap.add_argument('--folha', default='folha.png')
a = ap.parse_args(sys.argv[sys.argv.index('--') + 1:])
# As contas de malha, sombra e textura são as de comum/montar.py, que roda sozinho ao ser importado: aqui entra sem a última linha.
with open(os.path.join(COMUM, 'montar.py')) as f:
    fonte = f.read().rsplit('\nmain()', 1)[0]
G = {'__name__': 'montar_comum', '__file__': os.path.join(COMUM, 'montar.py')}
antes, sys.argv = sys.argv, ['x', '--', 'figurantes']
M.PARTES = []
exec(compile(fonte, 'montar_comum', 'exec'), G)
sys.argv = antes
conferir, sombra, abrir_uv, pintar, imagem, malha_blender = (G[k] for k in ('conferir', 'sombra', 'abrir_uv', 'pintar', 'imagem', 'malha_blender'))

bpy.ops.wm.read_factory_settings(use_empty=True)
OBJ = {}
for m in ('rosto', 'cabelo', 'barba', 'chapeu', 'tronco', 'pernas', 'extra'):
    if os.path.exists(os.path.join(AQUI, 'partes', m + '.py')) and (not a.so or m in a.so.split(',')):
        t = time.time()
        OBJ.update(importlib.import_module('partes.' + m).construir())
        diz(m, f'{time.time() - t:.1f} s')
PS = []
for o, ps in OBJ.items():
    var = o.split('__')[1]
    for p in ps:
        lado = p.nome[-2:] if p.nome[-2:] in ('_E', '_D') else ''
        p.objeto, p.base = o, p.nome
        p.formas = getattr(p, 'formas', {})
        if o.split('__')[0] not in ('rosto', 'cabelo', 'barba') and not p.nome.startswith('molde'):
            d = largo.campo(p)
            if np.abs(d).max() > 1e-4:
                p.formas['largo'] = d
        p.nome = (p.nome[:-2] if lado else p.nome) + '_' + var + lado
        q = np.unique(p.L)
        if len(q) < len(p.V):                       # pontos sem face
            p.formas = {k: v[q] for k, v in p.formas.items()}
            p.sem_soltos()
    PS += ps
nomes = [p.nome for p in PS]
assert len(set(nomes)) == len(nomes), [n for n in nomes if nomes.count(n) > 1]
conferir(PS)
for o, ps in OBJ.items():
    print(f'{o:<22} {sum(p.tris for p in ps):5d} triângulos')


def material_da_face(p):
    """p.mat é o nome da região, ou uma função (centro da face, st médio) -> região."""
    if not callable(p.mat):
        return [p.mat] * len(p.F)
    i, r = 0, []
    for f in p.F:
        r.append(p.mat(p.V[list(f)].mean(0), p.st[i:i + len(f)].mean(0)))
        i += len(f)
    return r


CORES = dict(pele='#EBC0A0', cabelo='#6B4630', pano1='#7C8A5A', pano2='#E4D6B8', couro='#6E4A30', metal='#A9AEB8', fixo='#FFFFFF')
ob = malha_blender('Figurantes', PS)
me = ob.data
for r in M.REGIOES:
    mt = bpy.data.materials.new(r)
    mt.use_nodes = True
    me.materials.append(mt)
me.polygons.foreach_set('material_index', [M.REGIOES.index(x) for p in PS for x in material_da_face(p)])

if not a.rapido:
    # Cada objeto é sombreado sozinho: as peças se sobrepõem no arquivo, e a sombra de uma não pode cair na outra. VIZINHOS diz quem está sempre junto.
    VIZINHOS = {'cabelo': ['rosto__moco'], 'chapeu': ['rosto__moco'], 'barba': ['rosto__velho']}
    for o, ps in OBJ.items():
        if 'molde' in o:
            for p in ps:
                p.ao = np.ones(len(p.V))
            continue
        sombra(ps, ps + [q for v in VIZINHOS.get(o.split('__')[0], []) for q in OBJ.get(v, [])], raios=32, longe=.09)
    diz('sombra de contato pronta')
    # Gêmeas: o lado D usa a mesma textura do E, e as mãos são iguais em todos os troncos.
    donas, gemea, chave = [], {}, {}
    for i, p in enumerate(PS):
        par = p.base[-2:] in ('_E', '_D') and not getattr(p, 'unica', False)
        k = (p.base[:-2], '' if p.base.startswith('mao') else p.objeto, len(p.F)) if par else i
        if k in chave:
            gemea[i] = chave[k]
        else:
            chave[k] = i
            donas.append(i)
    DON = [PS[i] for i in donas]
    for p in DON:
        if 'molde' in p.objeto:
            p.dens = .02
    aux = malha_blender('aux', DON)
    uv = abrir_uv(aux, DON, False)
    c, _, _, _ = pintar(aux, DON, uv, a.tam)
    luv, q = {}, 0
    for i in donas:
        k = len(PS[i].L)
        luv[i] = uv[q:q + k]
        q += k
    for i, j in gemea.items():
        if PS[i].base == PS[j].base:
            luv[i] = luv[j]
        else:                                   # espelho: as mesmas faces, com os cantos ao contrário
            r, k = [], 0
            for f in PS[j].F:
                r.append(luv[j][k:k + len(f)][::-1])
                k += len(f)
            luv[i] = np.vstack(r)
    bpy.data.objects.remove(aux)
    me.uv_layers.new(name='UVMap').data.foreach_set('uv', np.vstack([luv[i] for i in range(len(PS))]).astype(np.float32).ravel())
    im = imagem('figurantes_cor', c, True)
    salvar_png(os.path.join(a.pasta, 'textura.png'), c[::-1])
    diz('pintura pronta')
for r, mt in zip(M.REGIOES, me.materials):
    b = next(n for n in mt.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    b.inputs['Roughness'].default_value = M.RUG[r]
    b.inputs['Metallic'].default_value = M.METAL.get(r, 0.)
    if a.rapido:
        b.inputs['Base Color'].default_value = (*(hexa(CORES[r]) ** 2.2), 1)
    else:
        t = mt.node_tree.nodes.new('ShaderNodeTexImage')
        t.image = im
        mt.node_tree.links.new(t.outputs[0], b.inputs['Base Color'])
# ---------- formas ----------
V = np.vstack([p.V for p in PS])
ob.shape_key_add(name='Basis', from_mix=False)
for n in ['largo'] + importlib.import_module('partes.rosto').FORMAS:
    d = np.vstack([p.formas.get(n, np.zeros_like(p.V)) for p in PS])
    k = ob.shape_key_add(name=n, from_mix=False)
    k.data.foreach_set('co', (V + d).astype(np.float32).ravel())
    k.value = 0
at = me.attributes.new('peca', 'INT', 'POINT')
at.data.foreach_set('value', np.concatenate([np.full(len(p.V), i) for i, p in enumerate(PS)]).astype(np.int32))
ob['pecas'] = nomes
ob['objetos'] = json.dumps({o: [p.nome for p in ps] for o, ps in OBJ.items()})
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(a.pasta, 'rosto.blend'), compress=False)
diz('rosto.blend gravado;', len(V), 'pontos')
if a.fotos:
    import foto_pessoas
    foto_pessoas.fila(ob, a.fotos, a.vistas.split('|'), os.path.join(a.pasta, a.folha))
