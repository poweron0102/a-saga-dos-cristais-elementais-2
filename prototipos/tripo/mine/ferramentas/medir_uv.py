"""Mede uma UV: quantos pedaços, quanto da textura usa, esticamento e sobreposição."""
import numpy as np


def ler(ob, camada=None):
    me = ob.data
    me.calc_loop_triangles()
    n = len(me.loop_triangles)
    laco, vert, face = np.empty(n * 3, int), np.empty(n * 3, int), np.empty(n, int)
    me.loop_triangles.foreach_get('loops', laco)
    me.loop_triangles.foreach_get('vertices', vert)
    me.loop_triangles.foreach_get('polygon_index', face)
    uv = np.empty(len(me.loops) * 2)
    (me.uv_layers[camada] if camada else me.uv_layers.active).data.foreach_get('uv', uv)
    p = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get('co', p)
    return uv.reshape(-1, 2), p.reshape(-1, 3), laco.reshape(-1, 3), vert.reshape(-1, 3), face


def pedacos(ob, camada=None):
    """Número do pedaço de UV de cada face, unindo faces que dividem a aresta também na UV."""
    me = ob.data
    uv = (me.uv_layers[camada] if camada else me.uv_layers.active).data
    pai = list(range(len(me.polygons)))

    def raiz(a):
        while pai[a] != a:
            pai[a] = pai[pai[a]]
            a = pai[a]
        return a
    visto = {}
    for f in me.polygons:
        l = list(f.loop_indices)
        for a, b in zip(l, l[1:] + l[:1]):
            k = sorted((me.loops[i].vertex_index, round(uv[i].uv.x, 5), round(uv[i].uv.y, 5)) for i in (a, b))
            k = tuple(k)
            if k in visto:
                pai[raiz(f.index)] = raiz(visto[k])
            else:
                visto[k] = f.index
    r = [raiz(i) for i in range(len(pai))]
    ordem = {x: i for i, x in enumerate(dict.fromkeys(r))}
    return np.array([ordem[x] for x in r])


def medir(obs, camada=None, lado=2048):
    conta = np.zeros((lado, lado), np.int16)
    total, dens, peso, avesso = 0, [], [], 0
    for ob in obs:
        uv, p, laco, vert, _ = ler(ob, camada)
        total += pedacos(ob, camada).max() + 1
        q, w = uv[laco], p[vert]
        d = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]) / 2
        a3 = np.linalg.norm(np.cross(w[:, 1] - w[:, 0], w[:, 2] - w[:, 0]), axis=1) / 2
        ok = a3 > 1e-10
        avesso += int((d[ok] < -1e-9).sum())
        dens.append(np.sqrt(np.abs(d[ok]) / a3[ok]) * lado)
        peso.append(a3[ok])
        for t in q * lado - .5:
            lo, hi = np.maximum(np.ceil(t.min(0)).astype(int), 0), np.minimum(np.floor(t.max(0)).astype(int), lado - 1)
            if (hi < lo).any():
                continue
            gx, gy = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
            (x0, y0), (x1, y1), (x2, y2) = t
            det = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
            if abs(det) < 1e-9:
                continue
            a = ((y1 - y2) * (gx - x2) + (x2 - x1) * (gy - y2)) / det
            b = ((y2 - y0) * (gx - x2) + (x0 - x2) * (gy - y2)) / det
            conta[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1] += (a > .001) & (b > .001) & (a + b < .999)
    dens, peso = np.concatenate(dens), np.concatenate(peso)
    o = np.argsort(dens)
    ac = np.cumsum(peso[o]) / peso.sum()
    q = [dens[o][np.searchsorted(ac, k)] for k in (.05, .5, .95)]
    return dict(pedacos=int(total), uso=round(float((conta > 0).mean()), 3), sobreposto=round(float((conta > 1).sum() / max((conta > 0).sum(), 1)), 5),
                invertidas=avesso, densidade=[round(float(x)) for x in q])
