"""Passo 2: separa as peças a partir das sementes do pecas.json e fotografa."""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *

cfg = ler_config()
ob = carregar(MODELO, cfg)
m = Malha(ob)
nomes, lab, _ = separar_pecas(m, cfg, True)
pal = cores(len(nomes))
for i, n in enumerate(nomes):
    print(f'  {n}: {(lab == i).sum()} faces, cor #{"".join("%02x" % round(255 * c) for c in pal[i])}')
pintar(ob, lab, pal)
cena()
fs = []
for nome, v in vistas(cfg).items():
    fs.append(arq(f'pecas_{nome}.png'))
    foto(fs[-1], v)
mosaico(fs, 4, arq('pecas.png'), 2)
for f in fs:
    grade(f)
diz('veja', arq('pecas.png'))
