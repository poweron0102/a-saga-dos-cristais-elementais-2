"""Modelo sem etapa de rosto: marca as peças e grava pronto para o esqueleto. Uso: -- modelo.glb pasta (com o pecas.json)

Usa o mesmo pecas.json da skill criar-tripo. Personagem com rosto pula este passo: quem prepara o rosto grava as peças.
"""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../criar-tripo/scripts'))
from uvlib import *

cfg = ler_config()
ob = carregar(MODELO, cfg)
m = Malha(ob)
nomes, lab, _ = separar_pecas(m, cfg)
peca = np.zeros(len(m.P), np.int32)
peca[m.T.ravel()] = np.repeat(lab, 3)
if np.abs(np.array(ob.matrix_world) - np.eye(4)).max() > 1e-4:
    sys.exit('Esperava o modelo com altura 1, pé em zero e centrado.')
at = ob.data.attributes.new('peca', 'INT', 'POINT')
at.data.foreach_set('value', peca)
ob['pecas'] = nomes
for i, n in enumerate(nomes):
    p = m.P[peca == i]
    if len(p):
        diz(f'{n:12s} {len(p):6d} pontos   de {p.min(0).astype(float).round(3).tolist()} a {p.max(0).astype(float).round(3).tolist()}')
bpy.ops.wm.save_as_mainfile(filepath=arq('modelo.blend'), compress=True)
diz('pronto:', arq('modelo.blend'))
