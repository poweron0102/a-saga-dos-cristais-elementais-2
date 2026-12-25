# /// script
# dependencies = ["numpy", "scipy", "fast-simplification"]
# ///
"""Etapa 1. Lê os dois GLBs da Tripo (2 milhões de triângulos cada), tira o excesso e corta em peças que giram.
Uso: uv run 1_preparar.py corpo.glb braco.glb pasta_de_trabalho
Sai: pecas.npz, com cada peça e o quanto cada ponto é quina ou sulco. A redução para o jogo é na etapa 2."""
import json, struct, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import fast_simplification as fs
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

OLHO = np.array([0., .628]); RAIO_OLHO = .0655      # x, z. O olho da Tripo sai: o do jogo gira
CORTE_TAMPA = .783
ESCALA_BRACO = .53                                  # o braço veio maior que o corpo


def ler(p):
    b = open(p, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); B = b[28 + n:]
    def acc(i, t, c):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]
        return np.frombuffer(B, t, a['count'] * (c if a['type'] == 'VEC3' else 1), v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, c)
    pr = j['meshes'][0]['primitives'][0]
    t = {5125: '<u4', 5123: '<u2'}[j['accessors'][pr['indices']]['componentType']]
    v, f = acc(pr['attributes']['POSITION'], '<f4', 3), acc(pr['indices'], t, 3).astype(np.int32)
    u, inv = np.unique(np.round(v, 6), axis=0, return_inverse=True)
    f = inv.ravel()[f].astype(np.int32)
    f = f[(f[:, 0] != f[:, 1]) & (f[:, 1] != f[:, 2]) & (f[:, 0] != f[:, 2])]
    return np.c_[u[:, 0], -u[:, 2], u[:, 1]].astype(np.float32), f      # eixos do Blender: frente é -Y


def faces(v, f):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    n = np.cross(b - a, c - a); s = np.linalg.norm(n, axis=1)
    return (a + b + c) / 3, n / np.maximum(s, 1e-15)[:, None], s


def quinas(v, f):
    """Positivo na quina, negativo no sulco. Média das dobras em volta de cada vértice."""
    c, n, _ = faces(v, f)
    e = np.r_[f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]; quem = np.tile(np.arange(len(f)), 3)
    e.sort(axis=1); k = e[:, 0].astype(np.int64) * len(v) + e[:, 1]; o = np.argsort(k, kind='stable'); k = k[o]
    i = np.flatnonzero(k[1:] == k[:-1]); a, b = quem[o[i]], quem[o[i + 1]]; ar = e[o[i]]
    g = np.arccos(np.clip((n[a] * n[b]).sum(1), -1, 1)) * np.sign(-((c[b] - c[a]) * n[a]).sum(1))
    comp = np.linalg.norm(v[ar[:, 0]] - v[ar[:, 1]], axis=1)
    s, w = np.zeros(len(v)), np.full(len(v), 1e-9)
    for q in (0, 1):
        np.add.at(s, ar[:, q], g * comp); np.add.at(w, ar[:, q], comp)
    s /= w
    viz = coo_matrix((np.ones(2 * len(ar)), (np.r_[ar[:, 0], ar[:, 1]], np.r_[ar[:, 1], ar[:, 0]])), shape=(len(v),) * 2).tocsr()
    grau = np.maximum(np.asarray(viz.sum(1)).ravel(), 1)
    for _ in range(3):
        s = .5 * s + .5 * (viz @ s) / grau
    return s


def recorta(v, f, q, k, minimo=.02):
    """Só as faces pedidas, sem os farelos que sobram na borda do corte."""
    f = f[k]; u, inv = np.unique(f, return_inverse=True); f = inv.reshape(-1, 3); v, q = v[u], q[u]
    g = coo_matrix((np.ones(2 * len(f)), (np.r_[f[:, 0], f[:, 1]], np.r_[f[:, 1], f[:, 2]])), shape=(len(v),) * 2)
    _, l = connected_components(g, directed=False); n = np.bincount(l[f[:, 0]])
    f = f[n[l[f[:, 0]]] > minimo * len(f)]; u, inv = np.unique(f, return_inverse=True)
    return v[u], inv.reshape(-1, 3).astype(np.int32), q[u].astype(np.float32)


def eixo(c, n, chute, raio, tol=.003, voltas=400, abre=.6):
    """Eixo de uma peça torneada: toda reta normal à superfície cruza o eixo."""
    rng, melhor = np.random.default_rng(0), None
    def ajusta(q):
        o = c[q].mean(0); M = np.c_[np.cross(c[q] - o, n[q]), n[q]]; x = np.linalg.eigh(M.T @ M)[1][:, 0]; s = np.linalg.norm(x[:3])
        if s < 1e-3: return None
        d, m = x[:3] / s, x[3:] / s; a = np.cross(d, m) + o; R = np.linalg.norm(np.cross(c - a, d), axis=1)
        return a, d * np.sign(d @ chute), (np.abs(np.cross(c - o, n) @ d + n @ m) < tol) & (R > raio[0]) & (R < raio[1])
    for _ in range(voltas):
        r = ajusta(rng.choice(len(c), 6, replace=False))
        if r and r[1] @ chute > np.cos(abre) and (melhor is None or r[2].sum() > melhor.sum()): melhor = r[2]
    for _ in range(4): a, d, melhor = ajusta(melhor)
    return a, d


def base(x, z):
    """Leva x e z para os eixos do Blender. z manda, x se ajeita."""
    z = z / np.linalg.norm(z); x = x - z * (x @ z); x /= np.linalg.norm(x)
    return np.stack([x, np.cross(z, x), z])


def corpo(p):
    v, f = ler(p); n0 = len(f); v, f = fs.simplify(v, f, target_count=200000); q = quinas(v, f); c, _, _ = faces(v, f)
    r = np.hypot(c[:, 0] - OLHO[0], c[:, 2] - OLHO[1]); olho = (r < RAIO_OLHO) & (c[:, 1] < -.255)
    # O aro do olho e a sobrancelha ficam: são o que está à frente do globo.
    olho &= ~((c[:, 1] < -.2965) & ((r > .058) | (c[:, 2] > OLHO[1] + .034)))
    # A tampa é a cúpula com as chaminés. A cinta de cima é inclinada, então o corte é pelo raio também.
    alto = (c[:, 2] > CORTE_TAMPA) & (np.hypot(c[:, 0], c[:, 1] + .004) < .2385)
    for a, d in (((-.1692, -.0046, .9332), (-.2764, .0007, .9611)), ((.1706, -.0048, .938), (.277, -.0036, .9609))):
        w = c - np.array(a); alto |= (np.linalg.norm(np.cross(w, np.array(d)), axis=1) < .1005) & (c[:, 2] > .794)
    return {'corpo': recorta(v, f, q, ~olho & ~alto), 'tampa': recorta(v, f, q, alto)}, f'corpo da Tripo: {n0} triângulos'


def braco(p):
    v, f = ler(p); n0 = len(f); v, f = fs.simplify(v, f, target_count=150000); q = quinas(v, f); c, n, _ = faces(v, f)
    k = c[:, 2] > .70; o, raio = np.array([-.039, .064, .82]), .1717
    for _ in range(8):
        A = np.c_[2 * c[k], np.ones(k.sum())]; x = np.linalg.lstsq(A, (c[k] ** 2).sum(1), rcond=None)[0]; o, raio = x[:3], np.sqrt(x[3] + x[:3] @ x[:3])
        k = (np.abs(np.linalg.norm(c - o, axis=1) - raio) < .004) & (c[:, 2] > .6)
    k = c[:, 2] < .42; fa, fd = eixo(c[k], n[k], np.array([-.1, -.3, -.95]), (.1, .2))
    k = (c[:, 2] > .50) & (c[:, 2] < .70) & (np.linalg.norm(c - o, axis=1) > .18); ba, bd = eixo(c[k], n[k], np.array([.2, 0, -1.]), (.07, .11))
    k = (c[:, 2] > .38) & (c[:, 2] < .58); ea, ed = eixo(c[k], n[k], np.array([.9, -.4, .1]), (.02, .088), abre=.7)

    def perto(a, d, b, e):      # ponto da reta (a, d) mais perto da reta (b, e)
        w = a - b; k = d @ e; return a + d * ((k * (e @ w) - d @ w) / (1 - k * k))
    cb, cf = perto(ba, bd, ea, ed), perto(fa, fd, ea, ed); meio = ((cb - ea) @ ed + (cf - ea) @ ed) / 2
    te, Re = (c - ea) @ ed, np.linalg.norm(np.cross(c - ea, ed), axis=1)
    tb, Rb = (c - cb) @ bd, np.linalg.norm(np.cross(c - cb, bd), axis=1); tf, Rf = (c - cf) @ fd, np.linalg.norm(np.cross(c - cf, fd), axis=1)
    longe = np.linalg.norm(c - o, axis=1); bola = (((c - o) * n).sum(1) > .5 * raio) & (longe > raio - .012) & (longe < raio + .02) & (tb < -.20)
    # O fim do braço e a boca de cima do antebraço são refeitos torneados: ali as peças da Tripo estão coladas no eixo.
    A = {}
    disco = np.array([.5713, -.531, .6258])      # a tampa grande da bola encosta no corpo
    for nome, k, B, m in (('ombro', bola, base(disco, -bd), o), ('braco', ~bola & (tb < -.082) & (tb > -.27) & (Rb < .106) & (longe > raio - .02), base(ed, -bd), cb), ('antebraco', (tf > .075) & (Rf < .21), base(ed, -fd), cf)):
        vv, ff, qq = recorta(v, f, q, k); A[nome] = ((vv - m) @ B.T * ESCALA_BRACO).astype(np.float32), ff, qq
    k0 = (Re < .0885) & (tb > .0) & (tf < .06); pt = []
    for t in np.arange(-.18, .115, .005):
        k = k0 & (te > t) & (te < t + .005)
        if k.sum() > 4: pt.append(((t + .0025 - meio) * ESCALA_BRACO, np.quantile(Re[k], .75) * ESCALA_BRACO))
    A['_perfil_eixo'] = np.array(pt); A['_medidas'] = np.array([raio, np.linalg.norm(cb - o), tf[Rf < .21].max()]) * ESCALA_BRACO
    return A, f'braço da Tripo: {n0} triângulos. Cotovelo dobrado {np.degrees(np.arccos(bd @ fd)):.0f} graus. Bola, ombro ao cotovelo, cotovelo à boca: {A["_medidas"].round(4)}'


if __name__ == '__main__':
    sai = {}
    with ProcessPoolExecutor(2) as px:
        for r, texto in (t.result() for t in (px.submit(corpo, sys.argv[1]), px.submit(braco, sys.argv[2]))):
            print(texto)
            for nome, x in r.items():
                if nome[0] == '_': sai[nome] = x; continue
                sai |= {nome + '_v': x[0], nome + '_f': x[1], nome + '_q': x[2]}; print(f'  {nome:10s} {len(x[1]):7d}', x[0].min(0).round(3), x[0].max(0).round(3))
    np.savez_compressed(f'{sys.argv[3]}/pecas.npz', **sai)
