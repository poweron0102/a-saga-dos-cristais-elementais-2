"""Base comum: carregar o modelo, marcar peças por pixel e fotografar.

O trabalho todo acontece num espaço padronizado: altura 1, pé em z=0, centro em
x=0 e y=0, frente olhando para -Y. O GLB exportado volta à posição original.
"""
import colorsys
import heapq
import json
import math
import os
import sys
import time

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

MODELO, PASTA = sys.argv[sys.argv.index('--') + 1:][:2]
LADO = 900      # lado das fotos em pixels; as sementes usam esta medida
T0 = time.time()


def diz(*a):
    print(f'[{time.time() - T0:5.1f}s]', *a, flush=True)


def arq(nome):
    return os.path.join(PASTA, nome)


def ler_config():
    cam = arq('pecas.json')
    if not os.path.exists(cam):
        return {}
    with open(cam) as f:
        return json.load(f)


# Vistas: azimute, elevação, x e z do centro, largura vista.
def vistas(cfg):
    v = {}
    for nome, az in (('frente', 0), ('direita', 90), ('costas', 180), ('esquerda', 270)):
        v['corpo_' + nome] = (az, 0, 0, .5, 1.06)
        v['alto_' + nome] = (az, 0, 0, .78, .5)
        v['baixo_' + nome] = (az, 0, 0, .28, .6)
    v['de_cima'] = (0, 75, 0, .6, 1.06)
    v['de_baixo'] = (0, -60, 0, .4, 1.06)
    v['alto_3q_dir'] = (35, 10, 0, .78, .5)
    v['alto_3q_esq'] = (325, 10, 0, .78, .5)
    v.update({k: tuple(x) for k, x in cfg.get('vistas', {}).items()})
    return v


def eixos(vista):
    az, el, cx, cz, _ = vista
    r, t = math.radians(az), math.radians(el)
    f = Vector((math.sin(r) * math.cos(t), -math.cos(r) * math.cos(t), math.sin(t)))
    d = Vector((math.cos(r), math.sin(r), 0))
    return Vector((0, 0, cz)) + d * cx, f, d, f.cross(d)


def carregar(caminho, cfg=None):
    """Importa, solda vértices repetidos e devolve o objeto no espaço padronizado."""
    cfg = cfg or {}
    bpy.ops.wm.read_factory_settings(use_empty=True)
    tipo = os.path.splitext(caminho)[1].lower()
    {'.fbx': bpy.ops.import_scene.fbx, '.obj': bpy.ops.wm.obj_import}.get(tipo, bpy.ops.import_scene.gltf)(filepath=caminho)
    obs = [o for o in bpy.data.objects if o.type == 'MESH']
    if cfg.get('malha') and tipo not in ('.fbx', '.obj'):     # esses dois só levam a malha trabalhada
        obs = [o for o in obs if o.name == cfg['malha']]
    if len(obs) != 1:
        sys.exit(f'Preciso de uma malha só e achei {[o.name for o in obs]}. Diga qual em "malha", no pecas.json.')
    ob = obs[0]
    me = ob.data
    if any(len(p.vertices) != 3 for p in me.polygons):
        sys.exit('A malha tem faces que não são triângulos. Triangule antes.')
    p = np.array([ob.matrix_world @ v.co for v in me.vertices])
    lo, hi = p.min(0), p.max(0)
    alt = hi[2] - lo[2]
    unicos = len({tuple(x) for x in np.round((p - lo) / alt, 6)})
    if unicos < len(p):
        n0, nor = len(me.polygons), [c.vector.copy() for c in me.corner_normals]
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6 * alt / max(ob.matrix_world.median_scale, 1e-9))
        bm.to_mesh(me)
        bm.free()
        if len(me.polygons) == n0:
            me.normals_split_custom_set(nor)
        diz(f'soldados {len(p)} -> {len(me.vertices)} vértices, faces {n0} -> {len(me.polygons)}')
    giro = Matrix.Rotation(math.radians(cfg.get('girar_z', 0)), 4, 'Z')
    centro = Vector(((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]))
    ob['uv_base'] = [x for l in ob.matrix_basis for x in l]
    ob.matrix_world = giro @ Matrix.Scale(1 / alt, 4) @ Matrix.Translation(-centro) @ ob.matrix_world
    bpy.context.view_layer.update()
    return ob


def devolver(ob):
    v = list(ob['uv_base'])
    del ob['uv_base']
    ob.matrix_basis = Matrix([v[i:i + 4] for i in range(0, 16, 4)])


class Malha:
    def __init__(self, ob):
        self.ob, me = ob, ob.data
        self.n = len(me.polygons)
        self.P = np.array([ob.matrix_world @ v.co for v in me.vertices])
        self.T = np.array([p.vertices[:] for p in me.polygons])
        self.LT = np.array([list(p.loop_indices) for p in me.polygons])
        w = self.P[self.T]
        c = np.cross(w[:, 1] - w[:, 0], w[:, 2] - w[:, 0])
        d = np.linalg.norm(c, axis=1)
        self.area, self.nor, self.cen = d / 2, c / np.maximum(d, 1e-20)[:, None], w.mean(1)
        self.bvh = BVHTree.FromPolygons(self.P.tolist(), self.T.tolist())
        self.dono = {}
        for i, t in enumerate(self.T.tolist()):
            for a, b in ((0, 1), (1, 2), (2, 0)):
                self.dono.setdefault((min(t[a], t[b]), max(t[a], t[b])), []).append(i)
        # viz: (vizinha, comprimento da aresta, distância, ângulo se for vinco para dentro)
        self.viz = [[] for _ in range(self.n)]
        self.arestas = []
        for (a, b), l in self.dono.items():
            if len(l) != 2:
                continue
            i, j = l
            self.arestas.append(((a, b), i, j))
            e = self.cen[j] - self.cen[i]
            ang = math.acos(max(-1, min(1, float(self.nor[i] @ self.nor[j]))))
            r = (float(np.linalg.norm(self.P[a] - self.P[b])), float(np.linalg.norm(e)), ang if self.nor[i] @ e > 0 else 0.)
            self.viz[i].append((j, *r))
            self.viz[j].append((i, *r))

    def soltos(self):
        visto, grupos = np.zeros(self.n, bool), []
        for i in range(self.n):
            if visto[i]:
                continue
            pilha, g = [i], []
            visto[i] = True
            while pilha:
                a = pilha.pop()
                g.append(a)
                for t in self.viz[a]:
                    if not visto[t[0]]:
                        visto[t[0]] = True
                        pilha.append(t[0])
            grupos.append(g)
        return sorted(grupos, key=len, reverse=True)

    def no_pixel(self, vista, px, py, espelho=False):
        """Face que aparece naquele pixel da foto da vista."""
        c, f, d, u = eixos(vista)
        k = vista[4] / LADO
        o, r = c + f * 5 + d * ((px - LADO / 2) * k) + u * ((LADO / 2 - py) * k), -f
        if espelho:
            o.x, r.x = -o.x, -r.x
        return self.bvh.ray_cast(o, r)[2]

    def rotular(self, sementes, vinco, dentro=None):
        """Espalha os rótulos a partir das sementes. Atravessar vinco custa caro."""
        dist, lab, fila = np.full(self.n, 1e9), np.full(self.n, -1), []
        for l, f in sementes:
            dist[f], lab[f] = 0, l
            heapq.heappush(fila, (0., int(f)))
        while fila:
            d, f = heapq.heappop(fila)
            if d > dist[f]:
                continue
            for g, _, c, conc in self.viz[f]:
                if dentro is not None and not dentro[g]:
                    continue
                e = d + c + vinco * max(0, conc - .25)
                if e < dist[g]:
                    dist[g], lab[g] = e, lab[f]
                    heapq.heappush(fila, (e, g))
        return lab


def ler_uv(ob):
    """Posição e UV (última camada) dos três cantos de cada triângulo."""
    me = ob.data
    uv = np.empty(len(me.loops) * 2)
    me.uv_layers[-1].data.foreach_get('uv', uv)
    cantos = np.array([list(p.loop_indices) for p in me.polygons])
    p = np.array([ob.matrix_world @ v.co for v in me.vertices])
    return p[np.array([f.vertices[:] for f in me.polygons])], uv.reshape(-1, 2)[cantos]


def casar(a, b, uva=None, uvb=None, tol=5e-5):
    """Casa os triângulos de `a` com os de `b` pela posição, em qualquer ordem.

    Devolve quantos ficaram sem par e a maior diferença de UV entre os que casaram.
    """
    ordens = np.array([(0, 1, 2), (1, 2, 0), (2, 0, 1), (0, 2, 1), (2, 1, 0), (1, 0, 2)])
    kd = KDTree(len(b))
    for i, c in enumerate(b.mean(1)):
        kd.insert(c, i)
    kd.balance()
    usado, sem, pior = set(), 0, 0.
    for k, t in enumerate(a):
        melhor = None
        for _, i, _ in kd.find_range(t.mean(0), tol):
            if i in usado:
                continue
            for o in ordens[np.linalg.norm(b[i][ordens] - t, axis=2).max(1) < tol]:
                d = 0. if uva is None else float(np.abs(uvb[i][o] - uva[k]).max())
                if melhor is None or d < melhor[0]:
                    melhor = d, i
        if melhor is None:
            sem += 1
        else:
            pior = max(pior, melhor[0])
            usado.add(melhor[1])
    return sem + max(0, len(b) - len(a)), pior


def ocupacao(uv, lado=2048):
    """Fração da textura usada e fração do usado que está sobreposta."""
    conta = np.zeros((lado, lado), np.int16)
    for t in uv * lado - .5:
        a, b = np.maximum(np.ceil(t.min(0)).astype(int), 0), np.minimum(np.floor(t.max(0)).astype(int), lado - 1)
        (xa, ya), (xb, yb), (xc, yc) = t
        det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
        if (b < a).any() or abs(det) < 1e-9:
            continue
        gx, gy = np.arange(a[0], b[0] + 1)[None], np.arange(a[1], b[1] + 1)[:, None]
        u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
        v = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
        conta[a[1]:b[1] + 1, a[0]:b[0] + 1] += (u > .001) & (v > .001) & (u + v < .999)
    return float((conta > 0).mean()), float((conta > 1).sum() / max((conta > 0).sum(), 1))


def imagem_de_cor(ob):
    """Nó e imagem ligados à cor base do material."""
    for mt in ob.data.materials:
        for no in mt.node_tree.nodes if mt and mt.node_tree else ():
            if no.type == 'BSDF_PRINCIPLED' and no.inputs['Base Color'].links:
                pilha = [no.inputs['Base Color'].links[0].from_node]
                while pilha:
                    x = pilha.pop()
                    if x.type == 'TEX_IMAGE' and x.image:
                        mt.node_tree.nodes.active = x
                        return x.image
                    pilha += [l.from_node for i in x.inputs for l in i.links]
    sys.exit('O modelo não tem textura de cor.')


def ler_pixels(img):
    """Cor de 0 a 1, com a linha 0 embaixo, como na UV."""
    a = np.empty(img.size[0] * img.size[1] * 4, np.float32)
    img.pixels.foreach_get(a)
    return a.reshape(img.size[1], img.size[0], 4)[:, :, :3]


def cor_das_faces(cor, uv):
    b = np.array([(1 / 3, 1 / 3, 1 / 3), (.6, .2, .2), (.2, .6, .2), (.2, .2, .6)])
    p = np.einsum('kj,ijl->ikl', b, uv) * (cor.shape[1], cor.shape[0])
    p = np.clip(p.astype(int), 0, (cor.shape[1] - 1, cor.shape[0] - 1))
    return cor[p[:, :, 1], p[:, :, 0]].mean(1)


def luz_pintada(m, faces, cor):
    """Quanto a pintura já vem sombreada: variação do claro, parte explicada pela forma e de baixo para cima."""
    c, faces = cor[faces], np.asarray(faces)
    med = np.median(c, 0)
    # Só a mesma tinta, mais clara ou mais escura. Desenho e outras cores ficam de fora.
    faces = faces[np.abs(c / np.maximum(c.sum(1, keepdims=True), 1e-3) - med / max(med.sum(), 1e-3)).max(1) < .05]
    if len(faces) < 60:
        return None
    rng = np.random.default_rng(1)
    faces = rng.choice(faces, min(1500, len(faces)), False)
    d = rng.normal(size=(32, 3))
    d /= np.linalg.norm(d, axis=1)[:, None]
    aberto = np.array([np.mean([m.bvh.ray_cast(Vector(m.cen[f] + m.nor[f] * .002), Vector(v if v @ m.nor[f] > 0 else -v), .25)[0] is None for v in d]) for f in faces])
    faces, aberto = faces[aberto > .35], aberto[aberto > .35]
    if len(faces) < 40:
        return None
    w = m.area[faces] / m.area[faces].sum()
    l = cor[faces] @ (.299, .587, .114)
    l /= max(np.average(l, weights=w), 1e-6)
    var = np.average((l - 1) ** 2, weights=w)
    x = np.stack([np.ones(len(faces)), m.nor[faces, 2], aberto], 1)
    k = np.linalg.lstsq(x * np.sqrt(w)[:, None], l * np.sqrt(w), rcond=None)[0]
    return math.sqrt(var), max(0., 1 - np.average((l - x @ k) ** 2, weights=w) / max(var, 1e-12)), 2 * k[1]


def sobras(m):
    """Lascas soltas e bicos esticados, comuns na malha da Tripo. Devolve (tipo, ponto, tamanho)."""
    r = []
    for g in m.soltos():
        if len(g) <= 4:
            w = m.P[m.T[g]]
            maior = np.linalg.norm(w - np.roll(w, 1, 1), axis=2).max()
            if maior > .04:
                r.append(('solto', w.reshape(-1, 3).mean(0), maior))
    por = {}
    for (a, b) in m.dono:
        c = float(np.linalg.norm(m.P[a] - m.P[b]))
        por.setdefault(a, []).append((c, b))
        por.setdefault(b, []).append((c, a))
    for v, l in por.items():
        viz = m.P[[b for _, b in l]]
        # Bico: toda aresta que chega nele é comprida e a base é estreita.
        if len(l) >= 3 and min(c for c, _ in l) > .05 and np.ptp(viz, axis=0).max() < .3 * min(c for c, _ in l):
            r.append(('bico', m.P[v], min(c for c, _ in l)))
    return r


def separar_pecas(m, cfg, avisar=False):
    """Devolve os nomes das peças e a peça de cada face."""
    if not cfg.get('sementes'):
        return ['corpo'], np.zeros(m.n, int), {}
    nomes, vs = list(cfg['sementes']), vistas(cfg)
    sem, erros = [], 0
    for i, nome in enumerate(nomes):
        par = cfg.get('pecas', {}).get(nome, {}).get('par')
        for v, pontos in cfg['sementes'][nome].items():
            if v not in vs:
                sys.exit(f'Vista desconhecida em {nome}: {v}. Existem: {", ".join(vs)}')
            for px, py in pontos:
                for esp in ((False, True) if par else (False,)):
                    f = m.no_pixel(vs[v], px, py, esp)
                    if f is None:
                        erros += 1
                        diz(f'ERRO semente no vazio: {nome} {v} [{px}, {py}]{" espelhada" if esp else ""}')
                    else:
                        sem.append((i, f))
    dona = {}
    for i, f in sem:
        if dona.setdefault(f, i) != i:
            erros += 1
            diz(f'ERRO mesma face marcada como {nomes[dona[f]]} e {nomes[i]}, perto de {m.cen[f].round(3)}')
    if erros:
        sys.exit(f'{erros} semente(s) com problema. Corrija o pecas.json.')
    lab = m.rotular(sem, .8)
    # Pedaço solto sem semente segue a peça mais próxima.
    com = np.flatnonzero(lab >= 0)
    kd = KDTree(len(com))
    for f in com:
        kd.insert(m.cen[f], int(f))
    kd.balance()
    for g in m.soltos():
        if lab[g[0]] < 0:
            votos = np.bincount([lab[kd.find(m.cen[f])[1]] for f in g])
            lab[g] = votos.argmax()
            if avisar and len(g) > 10:
                diz(f'pedaço solto de {len(g)} faces em {m.cen[g].mean(0).round(2)} entrou em {nomes[votos.argmax()]}')
    for _ in range(3):
        for f in range(m.n):
            v = {}
            for g, L, _c, conc in m.viz[f]:
                v[lab[g]] = v.get(lab[g], 0) + L * (1 - .8 * min(conc, 1))
            if v:
                k = max(v, key=v.get)
                if k != lab[f] and v[k] > 1.8 * v.get(lab[f], 0):
                    lab[f] = k
    primeira = {}
    for i, f in sem:
        primeira.setdefault(i, []).append(f)
    return nomes, lab, primeira


# ---------- fotos ----------
def cores(n, s=.6):
    return [colorsys.hsv_to_rgb((i * .381966) % 1, s - .2 * (i % 2), .95 - .25 * (i % 3 == 2)) for i in range(n)]


def pintar(ob, lab, paleta=None):
    me = ob.data
    paleta = paleta or cores(int(lab.max()) + 1)
    me.materials.clear()
    for c in paleta:
        mt = bpy.data.materials.new('p')
        mt.diffuse_color = (*c, 1)
        me.materials.append(mt)
    me.polygons.foreach_set('material_index', np.asarray(lab, dtype=np.int32))


def cena(cor='MATERIAL', luz='STUDIO', lado=LADO):
    sc = bpy.context.scene
    sc.render.engine = 'BLENDER_WORKBENCH'
    sc.view_settings.view_transform = 'Standard'
    sc.display.shading.light, sc.display.shading.color_type = luz, cor
    sc.render.resolution_x = sc.render.resolution_y = lado
    sc.render.film_transparent = False
    if not sc.world:
        sc.world = bpy.data.worlds.new('w')
    sc.world.color = (.8, .8, .8)
    if not sc.camera:
        c = bpy.data.cameras.new('foto')
        c.type = 'ORTHO'
        sc.camera = bpy.data.objects.new('foto', c)
        sc.collection.objects.link(sc.camera)
    return sc


def foto(caminho, vista):
    sc = bpy.context.scene
    c, f, d, u = eixos(vista)
    m = Matrix((d, u, f)).transposed().to_4x4()
    m.translation = c + f * 5
    sc.camera.matrix_world = m
    sc.camera.data.ortho_scale = vista[4]
    sc.render.filepath = caminho
    bpy.ops.render.render(write_still=True)


def ler_png(caminho):
    img = bpy.data.images.load(caminho)
    a = np.empty(img.size[0] * img.size[1] * 4, np.float32)
    img.pixels.foreach_get(a)
    a = a.reshape(img.size[1], img.size[0], 4)[::-1].copy()
    bpy.data.images.remove(img)
    return a


def gravar_png(caminho, a):
    img = bpy.data.images.new('s', a.shape[1], a.shape[0])
    img.pixels.foreach_set(np.ascontiguousarray(a[::-1], np.float32).ravel())
    img.filepath_raw, img.file_format = caminho, 'PNG'
    img.save()
    bpy.data.images.remove(img)


def grade(caminho):
    """Linha a cada 100 pixels, mais escura no 500, para ler coordenadas."""
    a = ler_png(caminho)
    for i in range(100, LADO, 100):
        k = .45 if i == 500 else .8
        a[i, :, :3] *= k
        a[:, i, :3] *= k
    gravar_png(caminho, a)


def mosaico(caminhos, colunas, saida, passo=1):
    f = [ler_png(c)[::passo, ::passo] for c in caminhos]
    while len(f) % colunas:
        f.append(np.ones_like(f[0]))
    gravar_png(saida, np.concatenate([np.concatenate(f[i:i + colunas], 1) for i in range(0, len(f), colunas)]))
