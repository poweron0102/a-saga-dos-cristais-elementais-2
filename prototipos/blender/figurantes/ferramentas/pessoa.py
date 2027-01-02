"""Tira do GLB completo o de uma pessoa: só as peças dela, `largo` aplicado e as cores no material, como o jogo vai fazer. pessoa.py -- <pasta> <pessoa>[+extra__peca] [...]"""
import copy
import json
import os
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(AQUI, 'ferramentas'), os.path.join(os.path.dirname(AQUI), 'comum')]
import numpy as np
import medidas as M
from glb import Glb
pasta, *quem = sys.argv[sys.argv.index('--') + 1:]
with open(os.path.join(AQUI, 'combos.json')) as f:
    ps = json.load(f)['pessoas']
os.makedirs(os.path.join(pasta, 'glb'), exist_ok=True)


def linear(h):
    c = np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255
    return [*np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4).tolist(), 1.]


for q in [n for x in quem for n in ([p['nome'] for p in ps] if x == 'todas' else [x])]:
    nome, *mais = q.split('+')
    p = next(x for x in ps if x['nome'] == nome)
    g = Glb(os.path.join(pasta, 'figurantes_animado.glb'))
    d, pecas = g.g, p['pecas'] + mais
    base = d['materials']
    d['materials'], feito = [], {}

    def material(i, peca):
        r = base[i]['name']
        cor = p.get('por_peca', {}).get(peca, {}).get(r, p['cores'].get(r))
        if (r, cor) not in feito:
            m = copy.deepcopy(base[i])
            if cor:
                m['name'] = f'{r}_{len(feito)}'
                m['pbrMetallicRoughness']['baseColorFactor'] = linear(cor)
            d['materials'].append(m)
            feito[r, cor] = len(d['materials']) - 1
        return feito[r, cor]
    malhas = []
    falta = set(pecas) - {n['name'] for n in d['nodes']}
    assert not falta, falta
    for n in d['nodes']:
        if 'mesh' not in n:
            continue
        m = copy.deepcopy(d['meshes'][n['mesh']])
        if n['name'] not in pecas:
            del n['mesh']
            n.pop('skin', None)
            continue
        alvos = m.get('extras', {}).get('targetNames', [])
        for pr in m['primitives']:
            pr['material'] = material(pr['material'], n['name'])
            if 'largo' in alvos:
                t = pr['targets'].pop(alvos.index('largo'))
                for k in ('POSITION', 'NORMAL'):
                    v = g.ler(pr['attributes'][k]) + g.ler(t[k]) * p['largo']
                    if k == 'NORMAL':
                        v = v / np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)
                    pr['attributes'][k] = g.criar(v, 'VEC3')
                if not pr['targets']:
                    del pr['targets']
        if 'largo' in alvos:
            i = alvos.index('largo')
            alvos.pop(i)
            m.get('weights', [0]).pop(i) if m.get('weights') else None
            if not alvos:
                m.pop('weights', None)
                m.pop('extras', None)
        malhas.append(m)
        n['mesh'] = len(malhas) - 1
    d['meshes'] = malhas
    vazios = {i for i, n in enumerate(d['nodes']) if '__' in n.get('name', '') and 'mesh' not in n}
    for n in [*d['nodes'], *d['scenes']]:
        k = 'children' if 'children' in n else 'nodes'
        if k in n:
            n[k] = [i for i in n[k] if i not in vazios]
    for n in d['nodes']:
        if n.get('name') == 'Figurantes':
            n['scale'] = [p['altura']] * 3
        elif n.get('name') == 'cabeca' and p['cabeca'] != 1:
            n['scale'] = [p['cabeca']] * 3
    for a in d['animations']:               # o braço de quem é largo ou leva bolsa abre no ombro
        for lado, sinal, gr, quanto in zip('ED', (1, -1), M.ABRE.get(a['name'], (0, 0)), M.abre(p)):
            t = np.radians(sinal * gr * quanto) / 2
            z, w = np.sin(t), np.cos(t)
            for ch in a['channels']:
                if ch['target']['path'] == 'rotation' and d['nodes'][ch['target']['node']]['name'] == 'braco_' + lado:
                    sa = a['samplers'][ch['sampler']]
                    assert sa.get('interpolation', 'LINEAR') == 'LINEAR'
                    x, y, k, r = g.ler(sa['output']).astype(float).T
                    sa['output'] = g.criar(np.stack([w * x - z * y, w * y + z * x, w * k + z * r, w * r - z * k], 1), 'VEC4')
    s = os.path.join(pasta, 'glb', nome + ('_' + mais[0].split('__')[1] if mais else '') + '.glb')
    g.gravar(s)
    print(f'{nome}: {sum(d["accessors"][x["indices"]]["count"] // 3 for m in d["meshes"] for x in m["primitives"])} triângulos, {os.path.getsize(s) / 1e6:.1f} MB')
