"""Copia um GLB sem esqueleto e põe nele um movimento parado, chamado `parada`. A vitrine do jogo só abre modelo com movimento.

python3 para_vitrine.py iris.glb iris_animado.glb
"""
import json
import struct
import sys

b = open(sys.argv[1], 'rb').read()
n = struct.unpack('<I', b[12:16])[0]
g, bin_ = json.loads(b[20:20 + n]), bytearray(b[28 + n:])


def dado(valores, tipo, k):
    while len(bin_) % 4:
        bin_.append(0)
    g['bufferViews'].append(dict(buffer=0, byteOffset=len(bin_), byteLength=4 * len(valores)))
    bin_.extend(struct.pack(f'<{len(valores)}f', *valores))
    a = dict(bufferView=len(g['bufferViews']) - 1, componentType=5126, count=len(valores) // k, type=tipo)
    if k == 1:
        a.update(min=[min(valores)], max=[max(valores)])
    g['accessors'].append(a)
    return len(g['accessors']) - 1


raizes = g['scenes'][g.get('scene', 0)]['nodes']
g['nodes'].append(dict(name='raiz', children=list(raizes)))
raizes[:] = [len(g['nodes']) - 1]
t, v = dado([0., 2.], 'SCALAR', 1), dado([0.] * 6, 'VEC3', 3)
g['animations'] = [dict(name='parada', samplers=[dict(input=t, output=v)], channels=[dict(sampler=0, target=dict(node=raizes[0], path='translation'))])]
while len(bin_) % 4:
    bin_.append(0)
g['buffers'][0]['byteLength'] = len(bin_)
j = json.dumps(g, separators=(',', ':')).encode()
j += b' ' * (-len(j) % 4)
with open(sys.argv[2], 'wb') as f:
    f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(j) + len(bin_)) + struct.pack('<I4s', len(j), b'JSON') + j + struct.pack('<I4s', len(bin_), b'BIN\0') + bytes(bin_))
