"""UV nova para a Mine e transferência das três texturas do Tripo.

1. Divide cada peça em poucos retalhos, com corte onde não se vê.
2. Desdobra com o mínimo de esticamento e deixa cada retalho em pé.
3. Dá mais textura ao rosto e aos olhos e menos ao que fica escondido.
4. Copia cor, metal e relevo ponto a ponto. O relevo é girado para a UV nova.
"""
import heapq
import time
import math
import bpy
import numpy as np
import malha as M
import medir_uv as U

ANTIGA, NOVA = 'UVMap', 'UVMine'
FRENTE, COSTAS, ESQ, DIR, TOPO, FUNDO = (0, -1, 0), (0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)


class Peca:
    """Faces, vizinhança e retalhos de um objeto."""

    def __init__(self, ob, zona=None):
        self.ob = ob
        me = ob.data
        self.n = len(me.polygons)
        self.nor = np.array([f.normal[:] for f in me.polygons])
        self.cen = np.array([f.center[:] for f in me.polygons])
        self.area = np.array([f.area for f in me.polygons])
        ilha = M.ilha_de(ob)
        self.ilha = np.array([ilha[f.vertices[0]] for f in me.polygons])
        self.zona = np.zeros(self.n, int) if zona is None else zona
        dono = {}
        for f in me.polygons:
            for k in f.edge_keys:
                dono.setdefault(k, []).append(f.index)
        self.viz = [[] for _ in range(self.n)]
        for (a, b), l in dono.items():
            if len(l) == 2:
                w = (me.vertices[a].co - me.vertices[b].co).length
                self.viz[l[0]].append((l[1], w))
                self.viz[l[1]].append((l[0], w))
        self.chart = np.full(self.n, -1)

    def crescer(self, semente, limite, onde):
        """Junta faces vizinhas enquanto olham para um lado parecido."""
        cos = math.cos(math.radians(limite))
        media = self.nor[semente].copy()
        dentro, visto = [], {semente}
        fila = [(0., semente)]
        while fila:
            _, f = heapq.heappop(fila)
            m = media / np.linalg.norm(media)
            if self.nor[f] @ m < cos:
                visto.discard(f)
                continue
            dentro.append(f)
            media += self.nor[f] * self.area[f] / max(self.area[semente], 1e-9)
            for g, _ in self.viz[f]:
                if g not in visto and onde[g] and self.chart[g] < 0:
                    visto.add(g)
                    heapq.heappush(fila, (1 - self.nor[g] @ m, g))
        return dentro

    def cortar(self, faces, direcoes, limite):
        """Divide `faces` em retalhos. As direções dizem por onde começar."""
        onde = np.zeros(self.n, bool)
        onde[faces] = True
        novos = []
        ordem = list(direcoes)
        while True:
            livres = np.flatnonzero(onde & (self.chart < 0))
            if not len(livres):
                break
            if ordem:
                d = np.array(ordem.pop(0), float)
                nota = (self.nor[livres] @ d) * np.sqrt(self.area[livres])
                if (self.nor[livres] @ d).max() < .8:
                    continue
                s = livres[np.argmax(nota)]
            else:
                s = livres[np.argmax(self.area[livres])]
            r = self.crescer(s, limite, onde)
            k = self.chart.max() + 1
            self.chart[r] = k
            novos.append(k)
        self.limpar(onde)

    def partir(self, faces):
        """Divide em dois por direção e posição. Sempre avança, ao contrário do recorte por ângulo."""
        x = np.column_stack([self.nor[faces], (self.cen[faces] - self.cen[faces].mean(0)) / np.ptp(self.cen[faces], axis=0).max()])
        w = self.area[faces]
        a = np.argmax(((x - np.average(x, 0, w)) ** 2).sum(1))
        b = np.argmax(((x - x[a]) ** 2).sum(1))
        c = np.array([x[a], x[b]])
        for _ in range(12):
            perto = ((x[:, None] - c[None]) ** 2).sum(2).argmin(1)
            if perto.min() == perto.max():
                break
            c = np.array([np.average(x[perto == i], 0, w[perto == i]) for i in (0, 1)])
        k = self.chart.max() + 1
        self.chart[faces] = k + perto
        for _ in range(3):
            for f in faces:
                votos = {}
                for g, l in self.viz[f]:
                    if self.chart[g] in (k, k + 1):
                        votos[self.chart[g]] = votos.get(self.chart[g], 0) + l
                if votos and max(votos, key=votos.get) != self.chart[f] and max(votos.values()) > 1.6 * votos.get(self.chart[f], 0):
                    self.chart[f] = max(votos, key=votos.get)

    def limpar(self, onde):
        """Alisa a divisa e entrega retalho pequeno ao vizinho com maior divisa."""
        for _ in range(4):
            for f in np.flatnonzero(onde):
                votos = {}
                for g, w in self.viz[f]:
                    if onde[g]:
                        votos[self.chart[g]] = votos.get(self.chart[g], 0) + w
                if votos:
                    k = max(votos, key=votos.get)
                    if k != self.chart[f] and votos[k] > 1.6 * votos.get(self.chart[f], 0):
                        self.chart[f] = k
        self.separar()
        total = self.area[onde].sum()
        faces = np.flatnonzero(onde)
        for _ in range(40):
            n = self.chart.max() + 1
            area = np.bincount(self.chart[faces], self.area[faces], n)
            conta = np.bincount(self.chart[faces], minlength=n)
            pequeno = (conta > 0) & ((area < total * .012) | (conta <= 10))
            votos = {}
            for f in faces[pequeno[self.chart[faces]]]:
                k = self.chart[f]
                for g, w in self.viz[f]:
                    if onde[g] and self.chart[g] != k:
                        v = votos.setdefault(k, {})
                        v[self.chart[g]] = v.get(self.chart[g], 0) + w
            if not votos:
                break
            troca, mexeu = np.arange(n), set()
            for k in sorted(votos, key=lambda k: area[k]):
                para = max(votos[k], key=votos[k].get)
                if k in mexeu or para in mexeu:
                    continue
                troca[k] = para
                mexeu.update((k, para))
            self.chart[faces] = troca[self.chart[faces]]

    def separar(self):
        """Cada retalho vira um pedaço ligado só."""
        novo = np.full(self.n, -1)
        k = 0
        for s in range(self.n):
            if novo[s] >= 0 or self.chart[s] < 0:
                continue
            pilha = [s]
            novo[s] = k
            while pilha:
                a = pilha.pop()
                for b, _ in self.viz[a]:
                    if novo[b] < 0 and self.chart[b] == self.chart[a]:
                        novo[b] = k
                        pilha.append(b)
            k += 1
        self.chart = novo

    def costurar(self):
        """Marca como costura toda aresta entre retalhos."""
        me = self.ob.data
        dono = {}
        for f in me.polygons:
            for k in f.edge_keys:
                dono.setdefault(k, set()).add(int(self.chart[f.index]))
        for e in me.edges:
            c = dono.get(tuple(sorted(e.vertices)), ())
            e.use_seam = len(c) > 1


def desdobrar(obs):
    bpy.ops.object.select_all(action='DESELECT')
    for o in obs:
        o.select_set(True)
        o.data.uv_layers.active = o.data.uv_layers[NOVA]
    bpy.context.view_layer.objects.active = obs[0]
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.unwrap(method='ANGLE_BASED', fill_holes=True, margin=.002)
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.minimize_stretch(iterations=40)
    bpy.ops.object.mode_set(mode='OBJECT')


def problemas(peca):
    """Retalhos que se sobrepõem, viram do avesso ou esticam demais."""
    uv, p, laco, vert, face = U.ler(peca.ob, NOVA)
    ruins = {}
    for k in np.unique(peca.chart):
        t = np.flatnonzero(peca.chart[face] == k)
        q, w = uv[laco[t]], p[vert[t]]
        d = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]) / 2
        a3 = np.linalg.norm(np.cross(w[:, 1] - w[:, 0], w[:, 2] - w[:, 0]), axis=1) / 2
        if d.sum() < 0:
            d = -d
        tam = np.ptp(q.reshape(-1, 2), axis=0).max()
        if tam <= 0:
            ruins[k] = 'vazio'
            continue
        g = (q - q.reshape(-1, 2).min(0)) / tam * 255
        conta = np.zeros((257, 257), int)
        for tri in g:
            lo, hi = np.ceil(tri.min(0)).astype(int), np.floor(tri.max(0)).astype(int)
            gx, gy = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
            (x0, y0), (x1, y1), (x2, y2) = tri
            det = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
            if abs(det) < 1e-9 or not gx.size:
                continue
            a = ((y1 - y2) * (gx - x2) + (x2 - x1) * (gy - y2)) / det
            b = ((y2 - y0) * (gx - x2) + (x0 - x2) * (gy - y2)) / det
            conta[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1] += (a > .01) & (b > .01) & (a + b < .99)
        sobre = (conta > 1).sum() / max((conta > 0).sum(), 1)
        dens = np.sqrt(np.maximum(d, 0) / np.maximum(a3, 1e-12))
        media = math.sqrt(max(d.sum(), 1e-12) / a3.sum())
        frouxo = a3[(dens < media * .45)].sum() / a3.sum()
        if sobre > .004:
            ruins[k] = f'sobreposto {sobre:.3f}'
        elif frouxo > .10 and len(t) > 12:
            ruins[k] = f'esticado {frouxo:.2f}'
    return ruins


def endireitar(peca, peso):
    """Põe cada retalho em pé e na escala certa: textura por área vezes o peso."""
    ob = peca.ob
    uv, p, laco, vert, face = U.ler(ob, NOVA)
    laco_face = np.empty(len(ob.data.loops), int)
    for f in ob.data.polygons:
        laco_face[list(f.loop_indices)] = f.index
    for k in np.unique(peca.chart):
        t = np.flatnonzero(peca.chart[face] == k)
        ls = np.flatnonzero(peca.chart[laco_face] == k)
        q, w = uv[laco[t]], p[vert[t]]
        d = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]) / 2
        a3 = np.linalg.norm(np.cross(w[:, 1] - w[:, 0], w[:, 2] - w[:, 0]), axis=1) / 2
        # Para onde a altura cresce dentro da UV. Peça deitada usa a frente como "cima".
        sobe = np.zeros(2)
        for eixo in (2, 1):
            g = np.zeros(2)
            for tri, w3, a in zip(q, w, a3):
                m = np.array([tri[1] - tri[0], tri[2] - tri[0]])
                if abs(np.linalg.det(m)) > 1e-12:
                    g += np.linalg.solve(m, [w3[1][eixo] - w3[0][eixo], w3[2][eixo] - w3[0][eixo]]) * a
            sobe = g if eixo == 2 else -g
            m = np.array([q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]])
            escala = math.sqrt(a3.sum() / max(abs(d.sum()), 1e-12))
            if np.linalg.norm(g) / a3.sum() / max(1 / escala, 1e-9) > .25:
                break
        ang = math.pi / 2 - math.atan2(sobe[1], sobe[0])
        c, s = math.cos(ang), math.sin(ang)
        z = uv[ls] @ np.array([[c, s], [-s, c]])
        uv[ls] = z * math.sqrt(a3.sum() / max(abs(d.sum()), 1e-12)) * peso(k)
    ob.data.uv_layers[NOVA].data.foreach_set('uv', uv.ravel())


def arrumar(obs, margem):
    bpy.ops.object.select_all(action='DESELECT')
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.pack_islands(shape_method='CONCAVE', rotate=True, rotate_method='CARDINAL', scale=True, margin_method='SCALED', margin=margem)
    bpy.ops.object.mode_set(mode='OBJECT')


# ---------- transferência ----------
def pixels(img):
    a = np.empty(img.size[0] * img.size[1] * 4, np.float32)
    img.pixels.foreach_get(a)
    return a.reshape(img.size[1], img.size[0], 4)[:, :, :3]


def amostra(a, uv):
    """Leitura bilinear, com a textura repetindo nas bordas."""
    h, w = a.shape[:2]
    x, y = uv[:, 0] * w - .5, uv[:, 1] * h - .5
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = (x - x0)[:, None], (y - y0)[:, None]
    p = lambda i, j: a[j % h, i % w]
    return (p(x0, y0) * (1 - fx) + p(x0 + 1, y0) * fx) * (1 - fy) + (p(x0, y0 + 1) * (1 - fx) + p(x0 + 1, y0 + 1) * fx) * fy


def bases(ob, camada):
    me = ob.data
    me.calc_tangents(uvmap=camada)
    n = len(me.loops)
    t, nn, s = np.empty(n * 3), np.empty(n * 3), np.empty(n)
    me.loops.foreach_get('tangent', t)
    me.loops.foreach_get('normal', nn)
    me.loops.foreach_get('bitangent_sign', s)
    me.free_tangents()
    return t.reshape(n, 3), nn.reshape(n, 3), s


def unitario(v):
    return v / np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)


def transferir(obs, imagens, lado, folga=4.):
    """imagens: cor, rm e normal como matrizes. Devolve as três na UV nova."""
    tri = np.full((lado, lado), -1, np.int32)
    peso = np.zeros((lado, lado, 2), np.float32)
    miolo = np.zeros((lado, lado), bool)
    junto = {k: [] for k in ('velho', 'novo', 'tv', 'nv', 'sv', 'tn', 'nn', 'sn')}
    for ob in obs:
        velho, _, laco, _, _ = U.ler(ob, ANTIGA)
        novo = U.ler(ob, NOVA)[0]
        (tv, nv, sv), (tn, nn, sn) = bases(ob, ANTIGA), bases(ob, NOVA)
        for k, v in zip(junto, (velho, novo, tv, nv, sv, tn, nn, sn)):
            junto[k].append(v[laco].astype(np.float32))
    j = {k: np.concatenate(v) for k, v in junto.items()}
    for i, q in enumerate(j['novo'].astype(float) * lado - .5):
        lo = np.maximum(np.floor(q.min(0) - folga).astype(int), 0)
        hi = np.minimum(np.ceil(q.max(0) + folga).astype(int), lado - 1)
        (x0, y0), (x1, y1), (x2, y2) = q
        det = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
        if abs(det) < 1e-9:
            continue
        gx, gy = np.arange(lo[0], hi[0] + 1)[None, :], np.arange(lo[1], hi[1] + 1)[:, None]
        a = ((y1 - y2) * (gx - x2) + (x2 - x1) * (gy - y2)) / det
        b = ((y2 - y0) * (gx - x2) + (x0 - x2) * (gy - y2)) / det
        c = 1 - a - b
        d = abs(det)
        fora = np.minimum(np.minimum(a * d / math.hypot(x1 - x2, y1 - y2), b * d / math.hypot(x2 - x0, y2 - y0)), c * d / math.hypot(x0 - x1, y0 - y1))
        ja = miolo[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1]
        dentro = fora > -.02
        m = dentro | ((fora > -folga) & ~ja & (tri[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1] < 0))
        tri[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1][m] = i
        peso[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1][m] = np.stack([a, b], -1)[m]
        ja |= dentro
    saida = {k: np.zeros((lado, lado, 3), np.float32) for k in imagens}
    ys, xs = np.nonzero(tri >= 0)
    for ini in range(0, len(ys), 1 << 20):
        iy, ix = ys[ini:ini + (1 << 20)], xs[ini:ini + (1 << 20)]
        t, w = tri[iy, ix], peso[iy, ix]
        k = np.clip(np.column_stack([w, 1 - w.sum(1)]), 0, 1)
        k /= k.sum(1, keepdims=True)
        mistura = lambda nome: (j[nome][t] * k[:, :, None]).sum(1)
        uv = mistura('velho')
        for nome, img in imagens.items():
            v = amostra(img, uv).astype(np.float32)
            if nome == 'normal':
                v = v * 2 - 1
                e, n = mistura('tv'), mistura('nv')
                mundo = unitario(e * v[:, :1] + np.cross(n, e) * j['sv'][t][:, :1] * v[:, 1:2] + n * v[:, 2:])
                e, n = unitario(mistura('tn')), unitario(mistura('nn'))
                f = np.cross(n, e) * j['sn'][t][:, :1]
                v = np.column_stack([(mundo * e).sum(1), (mundo * f).sum(1), np.maximum((mundo * n).sum(1), .05)])
                v = unitario(v) * .5 + .5
            saida[nome][iy, ix] = v
    cheio = tri >= 0
    return {k: preencher(v, cheio) for k, v in saida.items()}


def preencher(a, cheio):
    """Completa o vazio com a cor dos vizinhos, de uma versão menor para a maior."""
    pilha = [(a * cheio[:, :, None], cheio.astype(np.float32))]
    while pilha[-1][0].shape[0] > 4:
        c, p = pilha[-1]
        n = c.shape[0] // 2
        p2 = p.reshape(n, 2, n, 2).sum((1, 3))
        c2 = c.reshape(n, 2, n, 2, 3).sum((1, 3)) / np.maximum(p2, 1e-6)[:, :, None]
        p2 = (p2 > 0).astype(np.float32)
        pilha.append((c2 * p2[:, :, None], p2))
    c = pilha[-1][0]
    for cor, p in reversed(pilha[:-1]):
        grande = c.repeat(2, 0).repeat(2, 1)
        c = np.where(p[:, :, None] > 0, cor, grande)
    return c


def imagem(nome, a, espaco):
    h, w = a.shape[:2]
    img = bpy.data.images.new(nome, w, h, alpha=False)
    img.colorspace_settings.name = espaco
    img.pixels.foreach_set(np.concatenate([a, np.ones((h, w, 1), np.float32)], 2).astype(np.float32).ravel())
    img.update()
    img.pack()
    return img


def refazer(corpo, rosto, r, lado=4096, transfere=True):
    """`r` é o Rosto já analisado: diz onde estão a órbita e o interior da boca."""
    t0 = time.time()
    diz = lambda *a: print(f'[{time.time() - t0:5.1f}s]', *a, flush=True)
    antes = U.medir([corpo, rosto])
    diz('medida a UV antiga')
    me = rosto.data
    # Zonas do rosto: 1 órbita, 2 interior da boca, 3 pele visível, 4 pele escondida.
    zona = np.zeros(len(me.polygons), int)
    borda = r.borda_cima | r.borda_baixo
    for f in me.polygons:
        v = list(f.vertices)
        if r.ilha[v[0]] != M.ROSTO:
            continue
        x, y, z = f.center
        if all(r.orbita[i] or borda[i] for i in v) and any(r.orbita[i] for i in v):
            zona[f.index] = 1
        elif all(r.bolsa[i] for i in v):
            zona[f.index] = 2
        elif z < .815 and y < -.045 and not (z < .645 and f.normal.z < -.8 and y > -.12):
            zona[f.index] = 3
        else:
            zona[f.index] = 4
    pc, pr = Peca(corpo), Peca(rosto, zona)

    for i in np.unique(pr.ilha):
        g = pr.ilha == i
        if i == M.ROSTO:
            for zn, dirs, lim in ((1, [], 180), (2, [], 180), (3, [FRENTE], 125), (4, [COSTAS, TOPO], 80)):
                pr.cortar(np.flatnonzero(g & (zona == zn)), dirs, lim)
        elif i in M.IRIS or i in M.BRILHOS or i in M.SOBRANCELHAS or i in M.VINCOS:
            pr.cortar(np.flatnonzero(g), [FRENTE], 100)
        else:
            pr.cortar(np.flatnonzero(g), [FRENTE, COSTAS], 85)
    for i in np.unique(pc.ilha):
        pc.cortar(np.flatnonzero(pc.ilha == i), [FRENTE, COSTAS, TOPO, FUNDO, ESQ, DIR], 82 if i != M.CABELO else 78)

    diz('retalhos cortados', len(np.unique(pc.chart)), len(np.unique(pr.chart)))
    for ob in (corpo, rosto):
        ob.data.uv_layers.new(name=NOVA)
        ob.data.uv_layers[NOVA].active_render = False
    # Retalho ruim volta para a tesoura com limite menor.
    for volta, limite in enumerate((70, 58, 0, 0, 0, 0, 0)):
        for pe in (pc, pr):
            pe.separar()
            pe.costurar()
        desdobrar([corpo, rosto])
        total = 0
        for pe in (pc, pr):
            ruins = problemas(pe)
            total += len(ruins)
            for k in ruins:
                faces = np.flatnonzero(pe.chart == k)
                if volta < 2:
                    pe.chart[faces] = -1
                    pe.cortar(faces, [], limite)
                else:
                    pe.partir(faces)
        diz(f'uv: volta {volta}, retalhos {len(np.unique(pc.chart))}+{len(np.unique(pr.chart))}, para recortar {total}')
        if not total:
            break

    def peso_corpo(k):
        f = pc.chart == k
        i = pc.ilha[f][0]
        n, c = (pc.nor[f] * pc.area[f][:, None]).sum(0), pc.cen[f].mean(0)
        if i in (M.BROCHE, M.ESTRELA):
            return 1.6
        if i in M.BOTAS and n[2] < -.7 * np.linalg.norm(n):
            return .5       # sola
        return .55 if escondido_corpo(k) else 1.

    def escondido_corpo(k):
        """Forro: a maior parte das faces dá de cara com outra parte da própria Mine."""
        f = np.flatnonzero(pc.chart == k)
        f = f[np.argsort(-pc.area[f])[:24]]
        pega = 0
        for j in f:
            o = pc.cen[j] + pc.nor[j] * .003
            livre = sum(not tapado(o, d) for d in OLHARES if pc.nor[j] @ d > .15)
            pega += livre == 0
        return pega > len(f) * .75

    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    pts, tri = [], []
    for ob in (corpo, rosto):
        b = len(pts)
        pts += [v.co.copy() for v in ob.data.vertices]
        tri += [[b + i for i in f.vertices] for f in ob.data.polygons]
    bvh = BVHTree.FromPolygons(pts, tri)
    tapado = lambda o, d: bvh.ray_cast(Vector(o), Vector(d), 3.)[0] is not None
    OLHARES = [np.array((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e))) for a in np.arange(0, 2 * math.pi, math.pi / 6) for e in (0, .7)]

    def peso_rosto(k):
        f = pr.chart == k
        i = pr.ilha[f][0]
        if i == M.ROSTO:
            return {1: .9, 2: 1.1, 3: 1.9, 4: .4}[int(np.bincount(pr.zona[f]).argmax())]
        if i in M.IRIS or i in M.BRILHOS:
            return 2.6
        return 1.8 if i not in (M.DENTES, M.LINGUA) else 1.2
    endireitar(pc, peso_corpo)
    endireitar(pr, peso_rosto)
    diz('escala pronta')
    arrumar([corpo, rosto], .0016)
    diz('arrumada', U.medir([corpo, rosto], NOVA))
    if not transfere:
        return pc, pr
    for ob in (corpo, rosto):
        ob.data.uv_layers[NOVA].active_render = True

    nos = {n.image.name.rsplit('_', 1)[-1].split('.')[0]: n for n in me.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE'}
    velhas = {k: nos[k].image for k in ('basecolor', 'rm', 'normal')}
    novas = transferir([corpo, rosto], {k: pixels(i) for k, i in velhas.items()}, lado)
    for k, a in novas.items():
        nos[k].image = imagem('mine_' + k, a, velhas[k].colorspace_settings.name)
        bpy.data.images.remove(velhas[k])
    diz('texturas transferidas')
    depois = U.medir([corpo, rosto], NOVA)
    for ob in (corpo, rosto):
        ob.data.uv_layers.remove(ob.data.uv_layers[ANTIGA])
        ob.data.uv_layers[0].name = ANTIGA
        ob.data.uv_layers.active = ob.data.uv_layers[0]
    print('uv antes ', antes)
    print('uv depois', depois)
    return antes, depois
