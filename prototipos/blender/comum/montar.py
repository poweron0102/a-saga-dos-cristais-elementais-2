"""Junta as peças, abre a UV, pinta, fotografa e exporta.

montar.py -- <personagem> <pasta de saída> [--partes a,b] [--fundo c,d] [--tam 1024] [--vistas frente,lado,...] [--vista nome:az,el,x,z,altura] [--barro] [--glb] [--final]
"""
import argparse
import importlib
import os
import sys
import traceback
QUEM = sys.argv[sys.argv.index('--') + 1]
AQUI = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), QUEM)
sys.path[:0] = [AQUI, os.path.dirname(os.path.abspath(__file__))]
from atelie import *
import medidas as M

TODAS = M.PARTES
REF = os.path.join(AQUI, 'imagens')
MAPA = {'frente': 'ref_frente.png', 'lado': 'ref_lado.png', 'costas': 'ref_costas.png', 'esq': 'ref_esq.png', 'rosto': 'ref_frente.png', 'rostolado': 'ref_lado.png'}
ESC, CHAO, EIXO = 2000, 2120, 1400          # iguais em todas as referências: veja referencias.py


def construir(nomes, exige):
    r = []
    for n in nomes:
        n, _, so = n.partition('.')          # "rascunho.saia" pega só as peças que começam com "saia"
        if not os.path.exists(os.path.join(AQUI, 'partes', n + '.py')):
            continue
        try:
            t = time.time()
            ps = [p.sem_soltos() for p in importlib.import_module('partes.' + n).construir() if p.nome.startswith(so)]
            for p in ps:
                p.parte = n
            r += ps
            diz(f'{n}: {len(ps)} peças, {sum(p.tris for p in ps)} triângulos, {time.time() - t:.1f} s')
        except Exception:
            if exige:
                raise
            diz(f'AVISO: {n} não montou e ficou de fora')
            traceback.print_exc()
    return r


def conferir(ps):
    """Erros de malha de cada peça."""
    for p in ps:
        dono = {}
        for f in p.F:
            for a, b in zip(f, f[1:] + f[:1]):
                dono[(a, b)] = dono.get((a, b), 0) + 1
        dup = sum(v > 1 for v in dono.values())
        aberta = sum((b, a) not in dono for a, b in dono)
        area = []
        for f in p.F:
            q = p.V[list(f)]
            area.append(sum(np.linalg.norm(np.cross(q[k] - q[0], q[k + 1] - q[0])) / 2 for k in range(1, len(f) - 1)))
        ruim = sum(a < 1e-10 for a in area)
        av = []
        if not np.isfinite(p.V).all():
            av.append('PONTO INVÁLIDO')
        if dup:
            av.append(f'{dup} arestas com faces viradas ou repetidas')
        if ruim:
            av.append(f'{ruim} faces sem área')
        # Em casca aberta a conta só vale quando ela quase fecha um volume; tira fina, como a gola, engana.
        if p.volume() < (-.3 * sum(area) ** 1.5 / 10.6 if aberta else -1e-9) and not getattr(p, 'para_dentro', False):
            av.append('VIRADA DO AVESSO')
        print(f'  {p.nome:<16} {p.tris:6d} tris  {"fechada" if not aberta else str(aberta) + " bordas abertas":<20} {"; ".join(av)}')


def sombra(ps, todas, raios=40, longe=.11):
    """Sombra de contato por ponto."""
    V, F, q = [], [], 0
    for p in todas:
        V += [tuple(v) for v in p.V]
        F += [tuple(i + q for i in f) for f in p.F]
        q += len(p.V)
    bvh = BVHTree.FromPolygons(V, F)
    k = np.arange(raios) + .5
    fi, th = np.arccos(1 - k / raios), np.pi * (1 + 5 ** .5) * k
    D = np.stack([np.cos(th) * np.sin(fi), np.sin(th) * np.sin(fi), np.cos(fi)], 1)
    for p in ps:
        N = np.zeros_like(p.V)
        for f in p.F:
            v = p.V[list(f)]
            N[list(f)] += np.cross(v[1] - v[0], v[2] - v[0]) + (np.cross(v[2] - v[0], v[3] - v[0]) if len(f) > 3 else 0)
        N = normaliza(N)
        ao = np.ones(len(p.V))
        for i, (v, n) in enumerate(zip(p.V, N)):
            a = np.array((1, 0, 0)) if abs(n[0]) < .8 else np.array((0, 1, 0))
            t = normaliza(np.cross(n, a))
            R = D @ np.stack([t, np.cross(n, t), n])
            o = Vector(v + n * .0025)
            s = 0.
            for r in R:
                h = bvh.ray_cast(o, Vector(r), longe)[3]
                if h is not None:
                    s += 1 - (h / longe) ** 1.0
            ao[i] = 1 - s / raios
        p.ao = ao


def malha_blender(nome, ps):
    V = np.vstack([p.V for p in ps])
    F, q = [], 0
    for p in ps:
        F += [tuple(i + q for i in f) for f in p.F]
        q += len(p.V)
    me = bpy.data.meshes.new(nome)
    me.from_pydata(V.tolist(), [], F)
    me.validate(verbose=False)
    if len(me.polygons) != len(F):
        sys.exit(f'{nome}: há faces repetidas ou inválidas; veja a conferência acima')
    me.polygons.foreach_set('use_smooth', np.ones(len(F), bool))
    ob = bpy.data.objects.new(nome, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def abrir_uv(ob, ps, caprichada=False):
    """Corta nas costuras de cada peça, abre, iguala a densidade e encaixa tudo."""
    me = ob.data
    cost, q = set(), 0
    for p in ps:
        cost |= {(a + q, b + q) for a, b in p.costura}
        q += len(p.V)
    for e in me.edges:
        a, b = e.vertices
        e.use_seam = (min(a, b), max(a, b)) in cost
    me.uv_layers.new(name='UVMap')
    bpy.context.view_layer.objects.active = ob
    for o in bpy.data.objects:
        o.select_set(o is ob)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.context.scene.tool_settings.use_uv_select_sync = True
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.unwrap(method='ANGLE_BASED', margin=.0)
    bpy.ops.object.mode_set(mode='OBJECT')
    # Cada ilha fica do tamanho real vezes a densidade da peça.
    uv = np.empty(len(me.loops) * 2, np.float32)
    me.uv_layers[0].data.foreach_get('uv', uv)
    uv = uv.reshape(-1, 2).astype(float)
    pai = list(range(len(me.polygons)))

    def raiz(i):
        while pai[i] != i:
            pai[i] = pai[pai[i]]
            i = pai[i]
        return i
    dono = {}
    for f in me.polygons:
        for li in f.loop_indices:
            l = me.loops[li]
            dono.setdefault(l.edge_index, []).append(f.index)
    for e, fs in dono.items():
        if not me.edges[e].use_seam and len(fs) == 2:
            pai[raiz(fs[0])] = raiz(fs[1])
    ilhas = {}
    for i in range(len(pai)):
        ilhas.setdefault(raiz(i), []).append(i)
    dens = np.concatenate([np.full(len(p.F), p.dens) for p in ps])
    esticada = 0
    for fs in ilhas.values():
        a3 = a2 = 0.
        ls = []
        for i in fs:
            f = me.polygons[i]
            a3 += f.area
            u = uv[f.loop_start:f.loop_start + f.loop_total]
            a2 += abs(sum(u[k, 0] * u[(k + 1) % len(u), 1] - u[(k + 1) % len(u), 0] * u[k, 1] for k in range(len(u)))) / 2
            ls += range(f.loop_start, f.loop_start + f.loop_total)
        k = (a3 / max(a2, 1e-12)) ** .5 * dens[fs[0]]
        c = uv[ls].mean(0)
        uv[ls] = c + (uv[ls] - c) * min(k, 1e3)
    me.uv_layers[0].data.foreach_set('uv', uv.astype(np.float32).ravel())
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method='FRACTION', margin=.003, shape_method='CONCAVE' if caprichada else 'AABB')
    bpy.ops.object.mode_set(mode='OBJECT')
    me.uv_layers[0].data.foreach_get('uv', b := np.empty(len(me.loops) * 2, np.float32))
    uv = b.reshape(-1, 2).astype(float)
    if uv.min() < -.001 or uv.max() > 1.001:
        sys.exit('A UV saiu do quadrado')
    diz(f'UV: {len(ilhas)} ilhas')
    return uv


def pintar(ob, ps, uv, tam):
    me = ob.data
    me.calc_loop_triangles()
    nt = len(me.loop_triangles)
    tl, tp = np.empty(nt * 3, np.int32), np.empty(nt, np.int32)
    me.loop_triangles.foreach_get('loops', tl)
    me.loop_triangles.foreach_get('polygon_index', tp)
    tl = tl.reshape(-1, 3)
    lv = np.empty(len(me.loops), np.int32)
    me.loops.foreach_get('vertex_index', lv)
    V = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get('co', V)
    V = V.reshape(-1, 3)
    Nl = np.empty(len(me.loops) * 3, np.float32)
    me.corner_normals.foreach_get('vector', Nl)
    Nl = Nl.reshape(-1, 3)
    st = np.vstack([p.st for p in ps])
    ao = np.concatenate([p.ao for p in ps])
    vals = np.concatenate([V[lv[tl]], Nl[tl], st[tl], ao[lv[tl]][..., None]], 2)
    dono, img = raster(uv, tl, vals, tam)
    mask = dono >= 0
    # Pixels por altura do modelo, em cada triângulo.
    U, X = uv[tl] * tam, V[lv[tl]]
    a2 = np.abs((U[:, 1, 0] - U[:, 0, 0]) * (U[:, 2, 1] - U[:, 0, 1]) - (U[:, 2, 0] - U[:, 0, 0]) * (U[:, 1, 1] - U[:, 0, 1]))
    a3 = np.linalg.norm(np.cross(X[:, 1] - X[:, 0], X[:, 2] - X[:, 0]), axis=1)
    ppu = np.sqrt(a2 / np.maximum(a3, 1e-14))
    fp = np.concatenate([np.full(len(p.F), i) for i, p in enumerate(ps)])
    pec = np.where(mask, fp[tp[np.maximum(dono, 0)]], -1)
    cor, rm, alt, emi = np.zeros((tam, tam, 3)), np.zeros((tam, tam, 3)), np.zeros((tam, tam)), np.zeros((tam, tam, 3))
    dens = {}
    for i, p in enumerate(ps):
        m = pec == i
        if not m.any():
            diz(f'AVISO: {p.nome} ficou sem textura')
            continue
        q = img[m].astype(float)
        px = 1 / np.median(ppu[dono[m]])
        dens[p.nome] = 1 / px
        c = Tela(q[:, :3], normaliza(q[:, 3:6]), q[:, 6:8], np.clip(q[:, 8], 0, 1), px)
        r = p.tinta(c) if p.tinta else dict(cor=c.cheia(p.cor))
        cor[m] = np.clip(r['cor'], 0, 1)
        rm[m] = np.stack([np.ones(c.n), np.broadcast_to(np.clip(r.get('rug', .5), .04, 1), c.n), np.broadcast_to(r.get('metal', 0.), c.n)], 1)
        alt[m] = r.get('alt', 0.)
        emi[m] = r.get('emi', 0.)
    perto = vizinho(mask)
    alt = preenche(alt[..., None], mask, perto)[..., 0]
    k = np.where(mask, ppu[np.maximum(dono, 0)], 0)
    gx = (np.roll(alt, -1, 1) - np.roll(alt, 1, 1)) / 2 * k
    gy = (np.roll(alt, -1, 0) - np.roll(alt, 1, 0)) / 2 * k
    nor = normaliza(np.stack([-gx, -gy, np.ones_like(gx)], -1)) * .5 + .5
    nor[~mask] = (.5, .5, 1)
    nor = preenche(nor, mask, perto)
    diz('textura: ocupa', f'{mask.mean():.0%};', 'pixels por altura:', ', '.join(f'{k} {v:.0f}' for k, v in sorted(dens.items(), key=lambda x: -x[1])[:4]), '...', ', '.join(f'{k} {v:.0f}' for k, v in sorted(dens.items(), key=lambda x: x[1])[:2]))
    return preenche(cor, mask, perto), preenche(rm, mask, perto), nor, preenche(emi, mask, perto) if emi.any() else None


def imagem(nome, a, cor):
    t = a.shape[0]
    im = bpy.data.images.new(nome, t, t, alpha=False)
    im.colorspace_settings.name = 'sRGB' if cor else 'Non-Color'
    im.pixels.foreach_set(np.concatenate([np.clip(a, 0, 1), np.ones((t, t, 1))], 2).astype(np.float32).ravel())
    im.pack()
    return im


def material(nome, im=None, cor=None):
    mt = bpy.data.materials.new(nome)
    mt.use_nodes = True
    nt = mt.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    if im is None:
        b.inputs['Base Color'].default_value = (*(np.where(cor <= .04045, cor / 12.92, ((cor + .055) / 1.055) ** 2.4)), 1)
        b.inputs['Roughness'].default_value = .55
        return mt
    c, rm, n, *e = im
    def tex(i):
        x = nt.nodes.new('ShaderNodeTexImage')
        x.image = i
        return x
    nt.links.new(tex(c).outputs[0], b.inputs['Base Color'])
    if e:
        nt.links.new(tex(e[0]).outputs[0], b.inputs['Emission Color'])
        b.inputs['Emission Strength'].default_value = 1.
    s = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(tex(rm).outputs[0], s.inputs[0])
    nt.links.new(s.outputs[1], b.inputs['Roughness'])
    nt.links.new(s.outputs[2], b.inputs['Metallic'])
    m = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex(n).outputs[0], m.inputs['Color'])
    nt.links.new(m.outputs[0], b.inputs['Normal'])
    return mt


def comparar(vista, v, foto_png, saida):
    """Referência, foto e as duas silhuetas por cima (vermelha é a referência, azul é o modelo)."""
    r, mask = ler_png(os.path.join(REF, MAPA[vista]), True)
    f = ler_png(foto_png)
    h, w = f.shape[:2]
    ppu = h / v[4]
    # Cada pixel da foto é a média de um quadradinho da referência, que tem mais resolução.
    n = max(1, round(ESC / ppu))
    R, A = 0, 0
    for i in range(n):
        for j in range(n):
            X = ((np.arange(w) + (j + .5) / n - w / 2) / ppu + v[2]) * ESC + EIXO
            Y = CHAO - (v[3] - (np.arange(h) + (i + .5) / n - h / 2) / ppu) * ESC
            y, x = np.clip(Y, 0, r.shape[0] - 1).astype(int), np.clip(X, 0, r.shape[1] - 1).astype(int)
            q = mask[np.ix_(y, x)][..., None] * ((Y >= 0) & (Y < r.shape[0]))[:, None, None] * ((X >= 0) & (X < r.shape[1]))[None, :, None]
            R, A = R + r[np.ix_(y, x)] * q, A + q
    fundo = np.median(f[:8].reshape(-1, 3), 0)
    A = A / n ** 2
    R = R / n ** 2 + fundo * (1 - A)
    mr = A[..., 0] > .5
    mf = np.abs(f - fundo).max(2) > .05
    def linha(m):
        e = np.zeros_like(m)
        e[1:-1, 1:-1] = m[1:-1, 1:-1] & ~(m[:-2, 1:-1] & m[2:, 1:-1] & m[1:-1, :-2] & m[1:-1, 2:])
        return e | np.roll(e, 1, 0) | np.roll(e, 1, 1)
    S = (R * .5 + f * .5) * .6 + .4
    S[linha(mr)] = (.9, .1, .1)
    S[linha(mf)] = (.1, .2, .95)
    salvar_png(saida, np.hstack([R, f, S]))
    print(f'  silhueta {vista}: coincide {(mr & mf).sum() / (mr | mf).sum():.1%}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('quem')
    ap.add_argument('saida')
    ap.add_argument('--partes', default='')
    ap.add_argument('--fundo', default='')
    ap.add_argument('--tam', type=int, default=1024)
    ap.add_argument('--vistas', default='frente,34')
    ap.add_argument('--vista', action='append', default=[])
    ap.add_argument('--barro', action='store_true')
    ap.add_argument('--arame', action='store_true')
    ap.add_argument('--final', action='store_true')
    ap.add_argument('--nome', default=QUEM)      # nome do arquivo final; use para um acessório de mão, que sai à parte
    ap.add_argument('--glb', action='store_true')      # exporta com o encaixe rápido da UV, para ver no jogo
    a = ap.parse_args(sys.argv[sys.argv.index('--') + 1:])
    os.makedirs(a.saida, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    partes = a.partes.split(',') if a.partes else TODAS
    ps = construir(partes, exige=not a.final and bool(a.partes))
    fundo = construir([n for n in a.fundo.split(',') if n and n not in partes], exige=False)
    conferir(ps)
    print(f'  TOTAL {sum(p.tris for p in ps)} triângulos')
    obs = []
    if a.barro:
        for p in ps:
            ob = malha_blender(p.nome, [p])
            ob.data.materials.append(material(p.nome, cor=hexa(p.cor)))
            obs.append(ob)
    else:
        sombra(ps, ps + fundo)
        diz('sombra de contato pronta')
        ob = malha_blender(QUEM.capitalize(), ps)
        uv = abrir_uv(ob, ps, a.final)
        c, rm, n, e = pintar(ob, ps, uv, a.tam)
        ims = [imagem(QUEM + '_cor', c, True), imagem(QUEM + '_metal', rm, False), imagem(QUEM + '_relevo', n, False)]
        if e is not None:
            ims.append(imagem(QUEM + '_brilho', e, True))
        ob.data.materials.append(material(QUEM.capitalize(), ims))
        at = ob.data.attributes.new('peca', 'INT', 'POINT')
        at.data.foreach_set('value', np.concatenate([np.full(len(p.V), i) for i, p in enumerate(ps)]).astype(np.int32))
        ob['pecas'] = [p.nome for p in ps]
        obs.append(ob)
        salvar_png(os.path.join(a.saida, 'textura.png'), c[::-1])
        diz('pintura pronta')
    for p in fundo:
        ob2 = malha_blender('fundo_' + p.nome, [p])
        ob2.data.materials.append(material('f_' + p.nome, cor=hexa(p.cor)))
    cam = cena_foto()
    vistas = {n: VISTAS[n] for n in a.vistas.split(',') if n}
    for n in vistas:
        if n.startswith('rosto') and hasattr(M, 'ROSTO_VISTA'):          # z do centro e altura vista
            vistas[n] = (*vistas[n][:3], *M.ROSTO_VISTA, vistas[n][5])
        elif hasattr(M, 'CORPO_VISTA') and not n.startswith('rosto'):       # altura vista
            vistas[n] = (*vistas[n][:4], M.CORPO_VISTA, vistas[n][5])
    for x in a.vista:
        n, q = x.split(':')
        az, el, cx, cz, alt = map(float, q.split(','))
        vistas[n] = (az, el, cx, cz, alt, (720, 720))
    if a.arame:
        for o in obs:
            md = o.modifiers.new('w', 'WIREFRAME')
            md.thickness, md.use_replace, md.material_offset = .0006, False, 0
    for n, v in vistas.items():
        f = os.path.join(a.saida, n + '.png')
        foto(cam, f, v)
        if n in MAPA and os.path.exists(os.path.join(REF, MAPA[n])):
            comparar(n, v, f, os.path.join(a.saida, 'cmp_' + n + '.png'))
    diz('fotos:', ' '.join(vistas))
    if a.final or a.glb:
        exportar(obs[0], ps, a.saida, a.nome)


def exportar(ob, ps, pasta, nome):
    for o in [o for o in bpy.data.objects if o.type != 'MESH']:
        bpy.data.objects.remove(o)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, nome + '.blend'), compress=True)
    # Rosto à parte, para as expressões não pesarem no corpo; o que um dia vai se soltar também. A textura é uma só.
    nomes = sorted({p.objeto for p in ps})
    if len(nomes) > 1:
        q = np.concatenate([np.full(len(p.F), nomes.index(p.objeto)) for p in ps])
        for i, n in enumerate(nomes):
            c = ob.copy()
            c.data = ob.data.copy()
            c.name = c.data.name = QUEM.capitalize() + n
            bpy.context.scene.collection.objects.link(c)
            bm = bmesh.new()
            bm.from_mesh(c.data)
            bm.faces.ensure_lookup_table()
            bmesh.ops.delete(bm, geom=[f for f in bm.faces if q[f.index] != i], context='FACES')
            bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
            bm.to_mesh(c.data)
            bm.free()
        bpy.data.objects.remove(ob)
    bpy.ops.export_scene.gltf(filepath=os.path.join(pasta, nome + '.glb'), export_format='GLB', export_image_format='AUTO', export_yup=True, export_apply=True)
    diz(f'{nome}.blend e {nome}.glb gravados')


main()
