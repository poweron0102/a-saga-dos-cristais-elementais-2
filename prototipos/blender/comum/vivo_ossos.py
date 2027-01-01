"""Esqueleto e pesos dos bonecos do ateliê: o esqueleto.py da skill animar-personagem mais pano simulado. Uso: -- modelo.blend pasta

A pasta tem o corpo.json. Grava ossos.blend e panos.json.
"""
import importlib
import os
import sys
import bpy
import numpy as np
from mathutils import Matrix
AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.abspath(os.path.join(AQUI, '../../..'))
sys.path[:0] = [os.path.join(RAIZ, '.claude/skills/animar-personagem/scripts'), AQUI]
import esqueleto as E
import vivo_pano as VP

entrada, pasta = sys.argv[sys.argv.index('--') + 1:][:2]
cfg = E.ler(pasta)
bpy.ops.wm.open_mainfile(filepath=entrada)
ob = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
ob.name = ob.data.name = cfg['nome'] + 'Corpo'
me = ob.data
NOMES = list(ob['pecas'])
P = np.array([v.co[:] for v in me.vertices])
pc = np.array([d.value for d in me.attributes['peca'].data])


def regra_de(n):
    """`luva` vale para luva_E, luva_D e luva_qualquer: ganha a chave mais comprida que começa o nome."""
    r = max((k for k in cfg['pecas'] if n == k or n.startswith(k + '_') or n.startswith(k) and k.endswith('_')), key=len, default=None)
    return cfg['pecas'].get(r)


regras = {n: regra_de(n) for n in NOMES}
falta = [n for i, n in enumerate(NOMES) if regras[n] is None and (pc == i).any()]
if falta:
    sys.exit(f'Peças sem regra no corpo.json: {falta}')
cfg['_panos'] = []
faces = [tuple(f.vertices) for f in me.polygons]
for p in cfg.get('panos', []):
    f = VP.completo(p)
    cfg['_panos'].append(dict(f=f, medidas=VP.medir(f, P, faces, pc, NOMES, cfg['juntas'])))
de_pano = {n: r for n, r in regras.items() if r and r['regra'] == 'pano'}
cfg['pecas'] = {n: (r.get('base', {'regra': 'tronco'}) if n in de_pano else r) for n, r in regras.items() if r}
lista0, Pesos0 = E.lista, E.Pesos
E.lista = lambda c: lista0(c) + VP.ossos(cfg)


class Pesos(Pesos0):
    def gravar(self, arm):
        for p in cfg['_panos']:
            quem = np.isin(pc, [NOMES.index(n) for n, r in de_pano.items() if r['pano'] == p['f']['nome']])
            VP.pesos(self, quem, p['f'], np.array(p['medidas']['grade']).reshape(p['f']['linhas'], p['f']['colunas'], 3))
        extra = os.path.join(pasta, 'pesos_extra.py')
        if os.path.exists(extra):                   # último recurso: ajustar(pesos, malha, peça de cada ponto, nomes)
            sys.path.insert(0, pasta)
            importlib.import_module('pesos_extra').ajustar(self, me, pc, NOMES)
        super().gravar(arm)


E.Pesos = Pesos
arm = E.criar(cfg)
E.pesar(ob, arm, cfg)
if cfg.get('esconde'):
    # {"forro": 0.14}: some com as faces da peça acima dessa altura, que ninguém vê. O forro tem malha grossa, cruza as dobras do pano e faz sombra
    # nele: manchas escuras. Os pontos continuam, para não mudar a numeração.
    import bmesh
    bm = bmesh.new()
    bm.from_mesh(me)
    corte = {i: z for i, n in enumerate(NOMES) for k, z in cfg['esconde'].items() if n == k or n.startswith(k + '_')}
    fora = [f for f in bm.faces if max(v.co.z for v in f.verts) > corte.get(pc[f.verts[0].index], 9)]
    bmesh.ops.delete(bm, geom=fora, context='FACES_ONLY')
    bm.to_mesh(me)
    bm.free()
    print(f'{len(fora)} faces escondidas tiradas')
print(f'{len(arm.data.bones)} ossos ({len(VP.ossos(cfg))} de pano), {len(me.vertices)} pontos com peso')
if os.path.exists(os.path.join(pasta, 'acessorios_extra.py')):
    sys.path[:0] = [pasta, os.path.join(RAIZ, 'prototipos/tripo/mine/ferramentas')]
    importlib.import_module('acessorios_extra').montar(arm, lambda o, osso, base=Matrix(): E.prender(arm, o, osso, base))
    print('acessórios:', [o.name for o in arm.children if o.parent_type == 'BONE'])
VP.guardar(pasta, cfg)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'ossos.blend'), compress=True)
