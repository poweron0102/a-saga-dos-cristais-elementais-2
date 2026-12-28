"""Etapa 2b: troca a boca que veio do Tripo pela aprovada em 28/12/2026. Uso: -- 2-rosto.blend saida.blend"""
import os, sys
import bpy
import numpy as np
aqui = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [aqui, os.path.join(aqui, '../../../../.claude/skills/animar-personagem/scripts')]
import malha as M
from boca import Boca, suave, hexa
entrada, saida = sys.argv[sys.argv.index('--') + 1:][:2]
bpy.ops.wm.open_mainfile(filepath=entrada)
ob = bpy.data.objects['MineRosto']
me = ob.data
ilha = np.array(M.ilha_de(ob))
base = np.array([d.co[:] for d in me.shape_keys.key_blocks['Base'].data])
chaves = {k.name: np.array([d.co[:] for d in k.data]) - base for k in me.shape_keys.key_blocks[1:] if not k.name.startswith(('boca', 'fala'))}
ordem = [k.name for k in me.shape_keys.key_blocks[1:]]
ob.shape_key_clear()
me.vertices.foreach_set('co', base.ravel())
if 'custom_normal' in me.attributes:
    me.attributes.remove(me.attributes['custom_normal'])
me.shade_smooth()
pele = ilha == M.ROSTO
x, y, z = base.T
interior = pele & (np.abs(x) < .022) & (z > .640) & (z < .672) & (y > -.176) & (y < -.150)
Z0 = .6558
b = Boca(ob, pele, np.isin(ilha, (M.DENTES, M.LINGUA)) | interior, z0=Z0, larg=.0315, sobe=.0080, desce=.0120, nariz_z=.6745, y_max=-.14)
de = b.gravar()
Q = b.Q
# A ilha dos pontos novos: pele, dentes ou língua, para o esqueleto e as normais.
nova = np.where(de >= 0, ilha[de], np.select([np.isin(b.parte, (2, 3)), b.parte == 4], [M.DENTES, M.LINGUA], M.ROSTO))
me.attributes['ilha'].data.foreach_set('value', nova.astype(np.int32))
ve = (de >= 0) & (nova == M.ROSTO) & (Q[:, 1] < -.09) & (np.abs(Q[:, 0]) < .085) & (Q[:, 2] < .680) & (Q[:, 2] > .60)
queixo = suave((.060 - np.abs(Q[:, 0])) / .05) * suave((-.095 - Q[:, 1]) / .04) * suave((.660 - Q[:, 2]) / .02)
b.preparar(ve, queixo=queixo)
# As mesmas formas do Rudeus, com a boca um pouco menor.
F = lambda larg, canto, cima, baixo, queda=0., bico=0., **k: b.forma(larg, canto, cima, baixo, queda, bico, **k)
fechada = F(.0165, .0030, .0000, .0000, redonda=1, dc=0)
novas = {
    'fala_A': F(.0190, .0022, .0066, -.0140, .0045, redonda=.8, cheia=.62, dente=-.0018),
    'fala_E': F(.0215, .0026, .0062, -.0080, .002, redonda=.8, cheia=.7, dente=-.0016),
    'fala_I': F(.0240, .0034, .0058, -.0046, .001, redonda=.8, cheia=.7, lingua=.3),
    'fala_O': F(.0118, -.0010, .0066, -.0112, .0035, .0018, dente=.0045, lingua=.2),
    'fala_U': F(.0070, -.0010, .0030, -.0052, .0015, .0030, dente=.005, lingua=.2),
    'boca_sorriso': F(.0235, .0066, -.0010, -.0010, redonda=1, dc=0),
    'boca_sorrisao': F(.0300, .0070, .0082, -.0105, .001, redonda=.8, cheia=.75, dente=-.0045),
    'boca_riso': F(.0285, .0058, .0088, -.0165, .005, redonda=.9, cheia=.8, dente=-.0034),
    'boca_triste': F(.0170, -.0045, .0020, .0020, redonda=1, dc=0),
    'boca_grito': F(.0220, .0010, .0080, -.0180, .0060, redonda=.7, cheia=.6, dente=-.0010),
    'boca_dentes': F(.0265, .0015, .0075, -.0066, .001, dc=0, db=0, redonda=.5, lingua=0),
    'boca_bico': F(.0095, -.0004, .0014, .0014, bico=.0028, redonda=1, dc=0),
    'boca_torta': F(.0215, -.0010, -.0036, -.0036, redonda=1, torto=.0088, dc=0),
}
nos = {n.image.name.split('.')[0]: n for n in me.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE'}
nome = {'basecolor': 'mine_cor', 'normal': 'mine_relevo', 'rm': 'mine_metal'}
print('imagens', {k: n.image.size[:] for k, n in nos.items()})
telas = {}
for k, n in nome.items():
    im = nos[n].image
    a = np.empty(im.size[0] * im.size[1] * 4, np.float32)
    im.pixels.foreach_get(a)
    telas[k] = a.reshape(im.size[1], im.size[0], 4)[:, :, :3].copy()
b.pintar(telas, linha=hexa(0x7a2a38), aspero=(0, .85, 0))
for k, n in nome.items():
    im = nos[n].image
    a = np.ones((im.size[1], im.size[0], 4), np.float32)
    a[:, :, :3] = np.clip(telas[k], 0, 1)
    im.pixels.foreach_set(a.ravel())
    im.update()
    im.pack()
me.vertices.foreach_set('co', fechada.ravel())
ob.shape_key_add(name='Base')
for n in ordem + ['boca_sorrisao']:
    k = ob.shape_key_add(name=n)
    if n in novas:
        p = novas[n]
    else:
        d = np.zeros_like(Q)
        d[de >= 0] = chaves[n][de[de >= 0]]
        p = fechada + d
    k.data.foreach_set('co', p.ravel())
    k.slider_max = 1
    k.value = 0
me['boca_nova'] = 1
print('boca nova:', len(me.polygons), 'triângulos')
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
