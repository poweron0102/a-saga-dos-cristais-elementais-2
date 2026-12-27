"""enxerta.py novo.glb base.glb saida.glb: põe em base os movimentos de novo, sem mexer no resto. Os de mesmo nome são trocados."""
import json, struct, sys
def ler(f):
    b = open(f, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]
    j = json.loads(b[20:20 + n]); return j, b[28 + n:28 + n + j['buffers'][0]['byteLength']]
(N, NB), (B, BB) = ler(sys.argv[1]), ler(sys.argv[2])
osso = {n['name']: i for i, n in enumerate(B['nodes']) if 'name' in n}
out, feitos = bytearray(BB), {}
def acessor(i):
    if i not in feitos:
        a = dict(N['accessors'][i]); v = dict(N['bufferViews'][a['bufferView']]); o = v.get('byteOffset', 0)
        out.extend(b'\0' * (-len(out) % 4)); d = NB[o:o + v['byteLength']]
        v.update(buffer=0, byteOffset=len(out)); out.extend(d)
        B['bufferViews'].append(v); a['bufferView'] = len(B['bufferViews']) - 1
        B['accessors'].append(a); feitos[i] = len(B['accessors']) - 1
    return feitos[i]
nomes = {a['name'] for a in N['animations']}
B['animations'] = [a for a in B['animations'] if a['name'] not in nomes]
for a in N['animations']:
    a = json.loads(json.dumps(a))
    for s in a['samplers']: s['input'], s['output'] = acessor(s['input']), acessor(s['output'])
    for c in a['channels']: c['target']['node'] = osso[N['nodes'][c['target']['node']]['name']]
    B['animations'].append(a)
B['animations'].sort(key=lambda a: a['name'])
out.extend(b'\0' * (-len(out) % 4)); B['buffers'][0]['byteLength'] = len(out)
J = json.dumps(B, separators=(',', ':')).encode(); J += b' ' * (-len(J) % 4)
open(sys.argv[3], 'wb').write(struct.pack('<4sII', b'glTF', 2, 28 + len(J) + len(out)) + struct.pack('<I4s', len(J), b'JSON') + J + struct.pack('<I4s', len(out), b'BIN\0') + out)
print(len(B['animations']), 'movimentos')
