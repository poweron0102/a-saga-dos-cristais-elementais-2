"""Importa o GLB do Tripo, solda, apaga sobras internas e separa corpo e rosto."""
import bpy, bmesh

# Pedaços soltos, do maior para o menor, na ordem em que `ilhas` devolve.
CORPO, CABELO, ROSTO, PERNAS, CAPA = 0, 1, 2, 3, 4
COQUES, BOTAS, MECHAS = (5, 6), (7, 8), (9, 10)
CILIOS, IRIS, VINCOS = (11, 12), (16, 17), (21, 22)
DENTES, LINGUA, ESTRELA, BROCHE = 13, 14, 15, 18
PONTAS = (26, 28)            # cílio solto de cada olho
BRILHOS = (29, 30, 37, 38)
SOBRANCELHAS = (31, 33)
CILIOS_BAIXO = (32, 34, 46, 47)
NARIZ = 48
# Restos dentro da cabeça e duas tiras soltas ao lado da gola: ninguém vê.
SOBRAS = (19, 20, 23, 24, 25, 27, 35, 36, 39, 40, 41, 42, 43, 44, 45, 49, 50)
DO_ROSTO = {ROSTO, *CILIOS, *IRIS, *VINCOS, DENTES, LINGUA, *PONTAS, *BRILHOS, *SOBRANCELHAS, *CILIOS_BAIXO, NARIZ}


def ilhas(bm):
    visto, todas = set(), []
    for v in bm.verts:
        if v in visto:
            continue
        pilha, grupo = [v], []
        visto.add(v)
        while pilha:
            a = pilha.pop()
            grupo.append(a)
            for e in a.link_edges:
                b = e.other_vert(a)
                if b not in visto:
                    visto.add(b)
                    pilha.append(b)
        todas.append(grupo)
    todas.sort(key=len, reverse=True)
    return todas


def soldar(velha):
    """Junta os vértices repetidos do glTF e devolve uma malha nova.

    Na boca os lábios se encostam e dividem ponto e até aresta. Soldados, a boca
    não abre. Ali cada vértice é repartido entre as superfícies que passam por ele.
    """
    casas, unico = {}, []
    for v in velha.vertices:
        unico.append(casas.setdefault(tuple(round(c, 5) for c in v.co), v.index))
    faces = [[unico[i] for i in f.vertices] for f in velha.polygons]
    cantos = [list(f.loop_indices) for f in velha.polygons]
    altura = [f.center.z for f in velha.polygons]

    def na_boca(i):
        x, y, z = velha.vertices[i].co
        return abs(x) < .016 and .640 < z < .670 and y < -.15
    arestas, em_volta = {}, {}
    for f, vs in enumerate(faces):
        if any(na_boca(i) for i in vs):
            for a, b in zip(vs, vs[1:] + vs[:1]):
                arestas.setdefault((min(a, b), max(a, b)), []).append((f, a < b))
            for i in vs:
                if na_boca(i):
                    em_volta.setdefault(i, []).append(f)
    liga, estranho = {}, set()
    for k, l in arestas.items():
        if len(l) == 2:
            pares = [(l[0][0], l[1][0])]
        elif len(l) == 4:
            # Quatro faces: as duas de cima são um lábio, as duas de baixo, o outro.
            sobe = sorted((x for x in l if x[1]), key=lambda x: -altura[x[0]])
            desce = sorted((x for x in l if not x[1]), key=lambda x: -altura[x[0]])
            pares = [(a[0], b[0]) for a, b in zip(sobe, desce)]
        else:
            pares = []
            estranho.update(k)
        for i in k:
            liga.setdefault(i, []).extend(pares)
    pontos = [tuple(v.co) for v in velha.vertices]
    novo = {}
    for i, fs in em_volta.items():
        if i in estranho:
            continue
        pai = {f: f for f in fs}

        def raiz(a):
            while pai[a] != a:
                a = pai[a]
            return a
        for a, b in liga[i]:
            if a in pai and b in pai:
                pai[raiz(a)] = raiz(b)
        grupos = sorted({raiz(f) for f in fs})
        for g in grupos[1:]:
            pontos.append(pontos[i])
            for f in fs:
                if raiz(f) == g:
                    novo[f, i] = len(pontos) - 1
    faces = [[novo.get((f, i), i) for i in vs] for f, vs in enumerate(faces)]
    usados = sorted({i for vs in faces for i in vs})
    ordem = {i: k for k, i in enumerate(usados)}
    certas = [f for f, vs in enumerate(faces) if len(set(vs)) == len(vs)]
    malha = bpy.data.meshes.new('soldada')
    malha.from_pydata([pontos[i] for i in usados], [], [[ordem[i] for i in faces[f]] for f in certas])
    uv = malha.uv_layers.new(name='UVMap')
    de = velha.uv_layers[0].data
    normais = []
    for nova, f in zip(malha.polygons, certas):
        for a, b in zip(nova.loop_indices, cantos[f]):
            uv.data[a].uv = de[b].uv
            normais.append(velha.corner_normals[b].vector[:])
    malha.shade_smooth()
    malha.normals_split_custom_set(normais)
    print('lábios: ', len(pontos) - len(velha.vertices), 'pontos repartidos;', len(faces) - len(certas), 'faces vazias descartadas')
    return malha


def importar(origem):
    """Devolve (corpo, rosto). Cada vértice guarda sua ilha no atributo `ilha`."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=origem)
    fonte = next(o for o in bpy.data.objects if o.type == 'MESH')
    bm = bmesh.new()
    bm.from_mesh(soldar(fonte.data))
    marca = bm.verts.layers.int.new('ilha')
    grupos = ilhas(bm)
    assert len(grupos) == 51, f'esperava 51 pedaços, vieram {len(grupos)}'
    for i, g in enumerate(grupos):
        for v in g:
            v[marca] = i
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[marca] in SOBRAS], context='VERTS')
    partes = []
    for nome, dentro in (('MineCorpo', False), ('MineRosto', True)):
        copia = bm.copy()
        m = copia.verts.layers.int['ilha']
        bmesh.ops.delete(copia, geom=[v for v in copia.verts if (v[m] in DO_ROSTO) != dentro], context='VERTS')
        malha = bpy.data.meshes.new(nome)
        copia.to_mesh(malha)
        for mat in fonte.data.materials:
            malha.materials.append(mat)
        ob = bpy.data.objects.new(nome, malha)
        bpy.context.scene.collection.objects.link(ob)
        partes.append(ob)
        copia.free()
    bm.free()
    for o in list(bpy.data.objects):
        if o not in partes:
            bpy.data.objects.remove(o)
    return partes


def ilha_de(ob):
    a = ob.data.attributes['ilha'].data
    return [d.value for d in a]
