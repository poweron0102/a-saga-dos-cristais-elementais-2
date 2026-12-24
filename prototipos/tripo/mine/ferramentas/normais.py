"""Acerta a luz das pálpebras no GLB pronto.

A borda da pálpebra aponta para dentro do olho. Com o olho fechado ela passa a
ser pele de frente, então a normal de cada forma é refeita só com as faces da pele.
"""
import json
import struct
import numpy as np


def abrir(caminho):
    d = open(caminho, 'rb').read()
    n = struct.unpack('<I', d[12:16])[0]
    return json.loads(d[20:20 + n]), bytearray(d[28 + n:])


def salvar(caminho, j, b):
    t = json.dumps(j, separators=(',', ':'), ensure_ascii=False).encode()
    t += b' ' * (-len(t) % 4)
    b = bytes(b) + b'\0' * (-len(b) % 4)
    with open(caminho, 'wb') as f:
        f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(t) + len(b)))
        f.write(struct.pack('<I4s', len(t), b'JSON') + t)
        f.write(struct.pack('<I4s', len(b), b'BIN\0') + b)


def vista(j, b, i, tipo, colunas):
    a = j['accessors'][i]
    assert 'sparse' not in a, 'exporte sem acessor esparso'
    v = j['bufferViews'][a['bufferView']]
    return np.frombuffer(b, tipo, a['count'] * colunas, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, colunas)


def unitario(v):
    return v / np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)


def corrigir(caminho, r):
    """`r` é o Rosto analisado no Blender: diz quais vértices são borda, pele e órbita."""
    j, b = abrir(caminho)
    malha = next(m for m in j['meshes'] if m['name'] == 'MineRosto')
    prim = malha['primitives'][0]
    p = vista(j, b, prim['attributes']['POSITION'], np.float32, 3)
    n0 = vista(j, b, prim['attributes']['NORMAL'], np.float32, 3)
    ind = j['accessors'][prim['indices']]
    tri = vista(j, b, prim['indices'], np.uint16 if ind['componentType'] == 5123 else np.uint32, 1).reshape(-1, 3)
    # Do glTF (x, z, -y) para o vértice do Blender mais próximo.
    q = np.column_stack([p[:, 0], -p[:, 2], p[:, 1]])
    de = np.array([np.argmin(((r.p - x) ** 2).sum(1)) for x in q])
    assert np.abs(r.p[de] - q).max() < 1e-4
    borda = (r.borda_cima | r.borda_baixo)[de]
    mexe = borda | ((r.sobre + r.sob) > .02)[de]
    frente = ~r.orbita[tri_de := de[tri]].any(1) & r.pele[tri_de].all(1)
    nomes = malha['extras']['targetNames']
    chave = {tuple(x): i for i, x in enumerate(np.round(q, 5))}
    dono = np.array([chave[tuple(x)] for x in np.round(q, 5)])      # junta cópias da costura de UV
    for nome, alvo in zip(nomes, prim['targets']):
        if not nome.startswith(('piscar', 'olhos')):
            continue
        d = vista(j, b, alvo['POSITION'], np.float32, 3)
        dn = vista(j, b, alvo['NORMAL'], np.float32, 3)
        nova = p + d
        t = tri[frente]
        f = np.cross(nova[t[:, 1]] - nova[t[:, 0]], nova[t[:, 2]] - nova[t[:, 0]])
        soma = np.zeros_like(p, dtype=np.float64)
        for k in range(3):
            np.add.at(soma, dono[t[:, k]], f)
        certa = unitario(soma[dono])
        anda = np.clip(np.linalg.norm(d, axis=1) / .012, 0, 1)[:, None]
        usa = mexe & (np.linalg.norm(soma[dono], axis=1) > 1e-12) & (np.linalg.norm(d, axis=1) > 1e-4)
        dn[usa] = ((certa - n0) * anda)[usa]
    salvar(caminho, j, b)
