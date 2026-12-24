"""Passo 1: mede a malha e tira fotos com grade para marcar as peças."""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *

cfg = ler_config()
ob = carregar(MODELO, cfg)
m = Malha(ob)
s = m.soltos()
lig = [len(l) for l in m.dono.values()]
diz(f'{m.n} faces, {len(m.P)} vértices, {len(s)} pedaços soltos, {lig.count(1)} arestas abertas, {sum(x > 2 for x in lig)} com mais de 2 faces')
diz('UV existente:', [u.name for u in ob.data.uv_layers] or 'nenhuma', '| texturas:', [i.name for i in bpy.data.images if i.size[0]] or 'nenhuma')
diz('caixa (altura 1):', m.P.min(0).round(3), m.P.max(0).round(3))
for i, g in enumerate(s[:25]):
    v = m.P[m.T[g]].reshape(-1, 3)
    print(f'  solto {i}: {len(g)} faces, de {v.min(0).round(2)} a {v.max(0).round(2)}')
for tipo, p, tam in sobras(m):
    print(f'  SOBRA {tipo} de {tam:.2f} em {p.round(3).tolist()}  <- candidata para correcoes.json')
if m.n > 60000:
    diz('AVISO: malha pesada. O corte foi testado com até 20 mil faces; reduza antes ou espere bastante.')
pintar(ob, np.zeros(m.n, int), [(.72, .72, .75)])
cena().display.shading.show_cavity = True
fs = []
for nome, v in vistas(cfg).items():
    fs.append(arq(f'foto_{nome}.png'))
    foto(fs[-1], v)
    grade(fs[-1])
mosaico(fs, 4, arq('fotos.png'), 2)
# Meio rosto, visto do corte: mostra se a boca tem cavidade, dentes e língua.
bm = bmesh.new()
bm.from_mesh(ob.data)
bmesh.ops.delete(bm, geom=[f for f in bm.faces if m.cen[f.index][0] < 0], context='FACES')
bm.to_mesh(ob.data)
foto(arq('corte_rosto.png'), (270, 0, .12, .68, .22))
diz('fotos em', PASTA)
