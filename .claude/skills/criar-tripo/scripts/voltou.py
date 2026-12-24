"""Depois da Tripo: confere se o GLB texturizado que voltou manteve a nossa UV.

Aqui o modelo é o GLB da Tripo, e a pasta é a que tem o nosso modelo_uv.glb.
"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *

cfg = ler_config()
nosso, uva = ler_uv(carregar(arq('modelo_uv.glb'), cfg))
ob = carregar(MODELO, cfg)
dela, uvb = ler_uv(ob)
dif, erro = casar(dela, nosso, uvb, uva, 5e-4)
uso, antes = ocupacao(uvb)[0], ocupacao(uva)[0]
print(f'  uso da textura: {100 * uso:.1f}% (o nosso: {100 * antes:.1f}%), UV de {uvb.min():.4f} a {uvb.max():.4f}')
ok = True
# A Tripo arredonda a UV em passos de 1/4096, daí a folga de 0,0003.
for t, r in ((f'mesma malha ({len(dela)} triângulos, {dif} diferentes)', len(dela) == len(nosso) and dif == 0), (f'mesma UV (difere no máximo {erro:.5f})', erro <= 3e-4)):
    ok &= r
    print('  OK     ' if r else '  FALHOU ', t)
# Luz pintada na textura briga com a luz do jogo: a sombra aparece duas vezes.
m = Malha(ob)
nomes, lab, _ = separar_pecas(m, cfg)
cor = cor_das_faces(ler_pixels(imagem_de_cor(ob)), uvb)
print('  luz pintada (acima de 10% e explicada pela forma, a Tripo não removeu a iluminação):')
grupos = [(x, np.flatnonzero(lab == i)) for i, x in enumerate(nomes)]
if len(nomes) == 1:         # sem peças marcadas, mede cada pedaço solto grande
    grupos = [(f'pedaço em {m.cen[g].mean(0).round(2).tolist()}', np.array(g)) for g in m.soltos() if len(g) > 300]
for x, g in grupos:
    r = luz_pintada(m, g, cor)
    if r:
        print(f'    {x}: varia {100 * r[0]:.0f}%, {100 * r[1]:.0f}% pela forma, {100 * r[2]:+.0f}% de baixo para cima', '  <- ALTA' if r[0] > .1 and r[1] > .4 else '')
if not ok:
    sys.exit(1)
