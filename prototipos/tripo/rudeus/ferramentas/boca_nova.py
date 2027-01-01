"""Troca a boca do Rudeus pela aprovada em 28/12/2026, sem corado nem brilho. Uso: -- rudeus_pronto.blend saida.blend

Parte da pele do sorriso original, a menos deformada. Olhos, sobrancelhas e mãos ficam como estão.
"""
import os, sys
import bpy
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../.claude/skills/animar-personagem/scripts'))
from boca import Boca, suave, hexa
entrada, saida = sys.argv[sys.argv.index('--') + 1:][:2]
bpy.ops.wm.open_mainfile(filepath=entrada)
ob = bpy.data.objects['Rudeus']
me = ob.data
ks = me.shape_keys.key_blocks
le = lambda n: np.array([d.co[:] for d in ks[n].data])
attr = lambda n: np.array([d.value for d in me.attributes[n].data])
base, sorriso = le('Base'), le('boca_sorrisao')
ordem = [k.name for k in ks[1:]]
chaves = {n: le(n) - base for n in ordem if not n.startswith(('boca', 'fala'))}
ROSTO = list(ob['pecas']).index('rosto')
peca, parte = attr('peca'), attr('parte')
ob.shape_key_clear()
me.attributes.remove(me.attributes['parte'])
me.vertices.foreach_set('co', sorriso.ravel())
me.update()

Z0 = .6278
x, y, z = sorriso.T
pele = (peca == ROSTO) & (parte == 0)
# Quanto cada ponto está para dentro do rosto: acha a dobra dos lábios velhos.
sup = lambda q: np.stack([np.ones(len(q)), q[:, 0] ** 2, q[:, 2] - .63, (q[:, 2] - .63) ** 2, q[:, 0] ** 4, q[:, 0] ** 2 * (q[:, 2] - .63)], 1)
janela = (np.abs(x) < .045) & (z > .609) & (z < .6445) & (y < -.11)
volta = pele & (y < -.11) & (np.abs(x) < .06) & (z > .600) & (z < .665) & ~janela & ~((np.abs(x) < .012) & (z > .645))
K = np.linalg.lstsq(sup(sorriso[volta]), y[volta], rcond=None)[0]
dobra = pele & janela & (y - sup(sorriso) @ K > .003)
labio = pele & (y < -.11) & (np.hypot(x / .0480, (z - Z0) / np.where(z > Z0, .0175, .0195)) < 1)
# O sorriso original deixou um vinco em cada canto. Alisa só o que sobra em relação à curva do rosto.
fica = pele & ~dobra & ~labio & (parte == 0)
em_volta = fica & (y < -.10) & (np.hypot(x / .0480, (z - Z0) / np.where(z > Z0, .0175, .0195)) < 1.45) & (z < .6480) & (z > .6180) & (np.abs(x) > .024)
viz = [[] for _ in x]
for e in me.edges:
    a_, b_ = e.vertices
    if fica[a_] and fica[b_]:
        viz[a_].append(b_)
        viz[b_].append(a_)
r = y - sup(sorriso) @ K
for _ in range(25):
    m_ = np.array([np.mean(r[v]) if v else r[i] for i, v in enumerate(viz)])
    r = np.where(em_volta, r * .5 + m_ * .5, r)
liso = sorriso.copy()
liso[em_volta, 1] += np.clip((sup(sorriso) @ K + r - y)[em_volta], -np.where(z > Z0, .007, .003)[em_volta], np.where(z > Z0, .007, .003)[em_volta])
print('vinco: maior acerto', float(np.abs(liso - sorriso).max()))
me.vertices.foreach_set('co', liso.ravel())
me.update()
b = Boca(ob, pele, (parte > 0) | dobra | labio, z0=Z0, larg=.0393, sobe=.0110, desce=.0137, nariz_z=.652, y_max=-.11)
de = b.gravar()
Q = b.Q
me.attributes['peca'].data.foreach_set('value', np.where(de >= 0, peca[de], ROSTO).astype(np.int32))
perto = (de >= 0) & pele[de] & (Q[:, 1] < -.085) & (np.abs(Q[:, 0]) < .095) & (Q[:, 2] > .575) & (Q[:, 2] < .665)
queixo = suave((.066 - np.abs(Q[:, 0])) / .05) * suave((-.075 - Q[:, 1]) / .05) * suave((.640 - Q[:, 2]) / .02)
b.preparar(perto, Rcima=.0135, Rbaixo=.027, Rlado=.040, queixo=queixo)
F = lambda larg, canto, cima, baixo, queda=0., bico=0., **k: b.forma(larg, canto, cima, baixo, queda, bico, **k)
fechada = F(.0225, .0032, .0000, .0000, redonda=1, dc=0)
novas = {
    'fala_A': F(.0240, .0022, .0085, -.0195, .0060, redonda=.8, cheia=.62, dente=-.0018),
    'fala_E': F(.0275, .0032, .0080, -.0120, .0030, redonda=.8, cheia=.7, dente=-.0016),
    'fala_I': F(.0305, .0045, .0076, -.0070, .0010, redonda=.8, cheia=.7, lingua=.3),
    'fala_O': F(.0145, -.0015, .0088, -.0158, .0050, .0025, dente=.0055, lingua=.2),
    'fala_U': F(.0085, -.0013, .0037, -.0073, .0020, .0040, dente=.0060, lingua=.2),
    'boca_sorrisao': F(.0385, .0108, .0085, -.0140, redonda=1, cheia=.60, dc=0, db=0),
    'boca_sorriso': F(.0310, .0087, .0007, .0007, redonda=1, dc=0),
    'boca_riso': F(.0350, .0085, .0115, -.0225, .0060, redonda=.9, cheia=.8, dente=-.0042),
    'boca_triste': F(.0225, -.0043, .0027, .0027, redonda=1, dc=0),
    'boca_grito': F(.0280, .0005, .0105, -.0255, .0090, redonda=.7, cheia=.6, dente=-.0012),
    'boca_dentes': F(.0330, .0012, .0105, -.0095, .0010, redonda=.5, dc=0, db=0, lingua=0),
    'boca_bico': F(.0120, -.0003, .0022, .0022, bico=.0030, redonda=1, dc=0),
    'boca_torta': F(.0280, -.0003, -.0033, -.0033, redonda=1, torto=.0105, dc=0),
}
nos = {}
for no in me.materials[0].node_tree.nodes:
    if no.type == 'TEX_IMAGE' and no.image:
        nos[next(k for k in ('basecolor', 'normal', 'rm') if k in no.image.name)] = no
telas = {}
for k, no in nos.items():
    a = np.empty(no.image.size[0] * no.image.size[1] * 4, np.float32)
    no.image.pixels.foreach_get(a)
    telas[k] = a.reshape(no.image.size[1], no.image.size[0], 4)[:, :, :3].copy()
b.pintar(telas, linha=hexa(0x5a2a1c), fio=hexa(0x4a1a14), corado=(hexa(0xe07f82), 0, .0105), brilho=0)
for k, no in nos.items():
    n = no.image.size[0]
    img = bpy.data.images.new('rudeus_' + k, n, n, alpha=False)
    img.colorspace_settings.name = no.image.colorspace_settings.name
    a = np.ones((n, n, 4), np.float32)
    a[:, :, :3] = np.clip(telas[k], 0, 1)
    img.pixels.foreach_set(a.ravel())
    img.file_format = 'PNG'
    img.pack()
    no.image = img
me.vertices.foreach_set('co', fechada.ravel())
ob.shape_key_add(name='Base')
for n in ordem:
    k = ob.shape_key_add(name=n)
    p = novas.get(n)
    if p is None:
        d = np.zeros_like(Q)
        d[de >= 0] = chaves[n][de[de >= 0]]
        p = fechada + d
    k.data.foreach_set('co', p.ravel())
    k.value = 0
fora = (de >= 0) & (np.abs(Q[:, 2] - .63) > .07)
print('boca nova do Rudeus:', len(me.polygons), 'triângulos; longe da boca, a malha mudou', float(np.abs(fechada[fora] - base[de[fora]]).max()))
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
