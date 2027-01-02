"""Ler, enxugar e gravar GLB com numpy."""
import json
import struct
import numpy as np

TIPO = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
N = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}


class Glb:
    def __init__(self, caminho):
        with open(caminho, 'rb') as f:
            b = f.read()
        n = struct.unpack('<I', b[12:16])[0]
        self.g, self.bin = json.loads(b[20:20 + n]), b[28 + n:]
        self.novos = {}                     # acessor -> valores trocados

    def ler(self, i):
        if i in self.novos:
            return self.novos[i]
        a = self.g['accessors'][i]
        v = self.g['bufferViews'][a['bufferView']]
        t, k = np.dtype(TIPO[a['componentType']]), N[a['type']]
        ini = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        passo = v.get('byteStride', 0) or t.itemsize * k
        if passo == t.itemsize * k:
            return np.frombuffer(self.bin, t, a['count'] * k, ini).reshape(-1, k)
        q = np.frombuffer(self.bin, np.uint8, passo * (a['count'] - 1) + t.itemsize * k, ini)
        return np.stack([np.frombuffer(q[j * passo:j * passo + t.itemsize * k].tobytes(), t) for j in range(a['count'])])

    def trocar(self, i, v):
        self.novos[i] = np.asarray(v, TIPO[self.g['accessors'][i]['componentType']]).reshape(len(v), -1)

    def criar(self, v, tipo, comp=5126):
        v = np.asarray(v, TIPO[comp]).reshape(-1, N[tipo])
        self.g['accessors'].append(dict(componentType=comp, type=tipo, count=len(v)))
        self.novos[len(self.g['accessors']) - 1] = v
        return len(self.g['accessors']) - 1

    def gravar(self, caminho):
        """Só vai para o arquivo o que alguém usa; valores iguais ficam uma vez só."""
        g, usa = self.g, {}
        alvo = lambda a: 34963 if a == 'i' else 34962

        def marca(d, k, papel=None):
            usa.setdefault(d[k], papel)
            return d, k
        refs = []
        for m in g['meshes']:
            for p in m['primitives']:
                refs += [marca(p['attributes'], k, 'v') for k in p['attributes']] + [marca(t, k, 'v') for t in p.get('targets', []) for k in t]
                if 'indices' in p:
                    refs.append(marca(p, 'indices', 'i'))
        for s in g.get('skins', []):
            refs.append(marca(s, 'inverseBindMatrices'))
        for a in g.get('animations', []):
            refs += [marca(s, k) for s in a['samplers'] for k in ('input', 'output')]
        sai, vistas, acess, onde, igual = bytearray(), [], [], {}, {}

        def por(dados, papel):
            while len(sai) % 4:
                sai.append(0)
            vistas.append(dict(buffer=0, byteOffset=len(sai), byteLength=len(dados), **({'target': alvo(papel)} if papel else {})))
            sai.extend(dados)
            return len(vistas) - 1
        for i in sorted(usa):
            v, a = self.ler(i), g['accessors'][i]
            dados = np.ascontiguousarray(v).tobytes()
            chave = dados, a['type'], a['componentType'], usa[i]
            if chave not in igual:
                q = dict(bufferView=por(dados, usa[i]), componentType=a['componentType'], count=len(v), type=a['type'])
                if a.get('normalized'):
                    q['normalized'] = True
                if a['type'] in ('VEC3', 'SCALAR') and a['componentType'] == 5126:
                    q.update(min=v.min(0).astype(float).tolist(), max=v.max(0).astype(float).tolist())
                acess.append(q)
                igual[chave] = len(acess) - 1
            onde[i] = igual[chave]
        for d, k in refs:
            d[k] = onde[d[k]] if not isinstance(d[k], str) else d[k]
        for im in g.get('images', []):
            v = g['bufferViews'][im['bufferView']]
            im['bufferView'] = por(self.bin[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']], None)
        while len(sai) % 4:
            sai.append(0)
        g['accessors'], g['bufferViews'], g['buffers'] = acess, vistas, [dict(byteLength=len(sai))]
        j = json.dumps(g, separators=(',', ':'), ensure_ascii=False).encode()
        j += b' ' * (-len(j) % 4)
        with open(caminho, 'wb') as f:
            f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(j) + len(sai)) + struct.pack('<I4s', len(j), b'JSON') + j + struct.pack('<I4s', len(sai), b'BIN\0') + bytes(sai))


def enxuga(t, v, tol):
    """Índices das chaves que bastam para a linha reta entre elas não errar mais que tol."""
    fica, pilha = {0, len(t) - 1}, [(0, len(t) - 1)]
    while pilha:
        a, b = pilha.pop()
        if b - a < 2:
            continue
        k = ((t[a + 1:b] - t[a]) / (t[b] - t[a]))[:, None]
        e = np.abs(v[a + 1:b] - (v[a] * (1 - k) + v[b] * k)).max(1)
        i = int(e.argmax())
        if e[i] > tol:
            fica.add(a + 1 + i)
            pilha += [(a, a + 1 + i), (a + 1 + i, b)]
    return sorted(fica)
