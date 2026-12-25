"""Cajado e Grimório da Mine, desenhados a partir da arte do jogo (assets/ui/cena-dupla.png).

Cada um é um objeto próprio, preso a um osso, então troca de mão, some ou cai
sem mexer no corpo. As cores vão em uma textura pequena só dos dois.
"""
import math
import bpy
import bmesh
import numpy as np
from mathutils import Matrix, Vector

# Paleta: (cor, metal, aspereza, brilho próprio)
PALETA = {
    'madeira': (0x8a5a34, 0, .7, 0), 'madeira2': (0x6b4226, 0, .75, 0), 'ouro': (0xe0b04a, .85, .32, 0), 'ouro2': (0xb98431, .85, .4, 0),
    'cristal': (0x3fd6dc, 0, .12, .75), 'cristal2': (0x9ff6f2, 0, .1, 1.), 'cristal3': (0x1fa6c0, 0, .15, .5), 'roxo': (0x5a3aa3, 0, .6, 0),
    'capa': (0xaa436a, 0, .55, 0), 'capa2': (0x7d2c50, 0, .6, 0), 'papel': (0xfff0d0, 0, .85, 0), 'papel2': (0xe2cda0, 0, .85, 0), 'couro': (0x6b3f4a, 0, .6, 0), 'tinta': (0x7a4fc0, 0, .6, .35),
}


def material():
    n = 4
    px = 16
    base, rm, brilho = (np.ones((n * px, n * px, 4), np.float32) for _ in range(3))
    brilho[:, :, :3] = 0
    lugar = {}
    for i, (nome, (cor, metal, asp, luz)) in enumerate(PALETA.items()):
        l, c = divmod(i, n)
        q = (slice(l * px, (l + 1) * px), slice(c * px, (c + 1) * px))
        rgb = np.array([(cor >> 16 & 255), (cor >> 8 & 255), cor & 255]) / 255
        base[q][..., :3] = rgb
        rm[q][..., :3] = (0, asp, metal)
        brilho[q][..., :3] = rgb * luz
        lugar[nome] = ((c + .5) / n, (l + .5) / n)
    imgs = []
    for nome, a, esp in (('cor', base, 'sRGB'), ('metal', rm, 'Non-Color'), ('brilho', brilho, 'sRGB')):
        im = bpy.data.images.new('acessorio_' + nome, n * px, n * px, alpha=False)
        im.colorspace_settings.name = esp
        im.pixels.foreach_set(a.ravel())
        im.update()
        im.pack()
        imgs.append(im)
    m = bpy.data.materials.new('MineAcessorios')
    m.use_nodes = True
    t = m.node_tree
    b = next(x for x in t.nodes if x.type == 'BSDF_PRINCIPLED')
    nos = []
    for im in imgs:
        x = t.nodes.new('ShaderNodeTexImage')
        x.image = im
        x.interpolation = 'Closest'
        nos.append(x)
    t.links.new(nos[0].outputs[0], b.inputs['Base Color'])
    sep = t.nodes.new('ShaderNodeSeparateColor')
    t.links.new(nos[1].outputs[0], sep.inputs[0])
    t.links.new(sep.outputs['Green'], b.inputs['Roughness'])
    t.links.new(sep.outputs['Blue'], b.inputs['Metallic'])
    t.links.new(nos[2].outputs[0], b.inputs['Emission Color'])
    b.inputs['Emission Strength'].default_value = 1.
    return m, lugar


class Forma:
    """Junta peças simples numa malha só. A cor de cada face é um ponto na paleta."""

    def __init__(self, lugar):
        self.bm = bmesh.new()
        self.uv = self.bm.loops.layers.uv.new('UVMap')
        self.lugar = lugar

    def pinta(self, faces, cor, liso=True):
        for i, f in enumerate(faces):
            c = cor[i % len(cor)] if isinstance(cor, (list, tuple)) else cor
            for l in f.loops:
                l[self.uv].uv = self.lugar[c]
            f.smooth = liso

    def torno(self, perfil, cor, lados=12, m=Matrix(), liso=True):
        """Gira um perfil [(raio, z)] em volta de Z."""
        aros = []
        for r, z in perfil:
            if r < 1e-5:
                aros.append([self.bm.verts.new(m @ Vector((0, 0, z)))] * lados)
            else:
                aros.append([self.bm.verts.new(m @ Vector((r * math.cos(2 * math.pi * i / lados), r * math.sin(2 * math.pi * i / lados), z))) for i in range(lados)])
        faces = []
        for a, b in zip(aros, aros[1:]):
            for i in range(lados):
                v = [a[i], a[(i + 1) % lados], b[(i + 1) % lados], b[i]]
                v = list(dict.fromkeys(v))
                if len(v) > 2:
                    faces.append(self.bm.faces.new(v))
        self.pinta(faces, cor, liso)
        return faces

    def tubo(self, pontos, raios, cor, lados=8, achata=1.):
        """Tubo que segue uma linha de pontos."""
        pts = [Vector(p) for p in pontos]
        aros = []
        for i, p in enumerate(pts):
            d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
            u = d.cross(Vector((0, 1, 0))).normalized()
            v = d.cross(u).normalized()
            r = raios[i]
            aros.append([self.bm.verts.new(p + u * r * math.cos(2 * math.pi * k / lados) + v * r * achata * math.sin(2 * math.pi * k / lados)) for k in range(lados)])
        faces = []
        for a, b in zip(aros, aros[1:]):
            for i in range(lados):
                faces.append(self.bm.faces.new([a[i], a[(i + 1) % lados], b[(i + 1) % lados], b[i]]))
        for a in (aros[0], aros[-1]):
            faces.append(self.bm.faces.new(a))
        self.pinta(faces, cor)

    def caixa(self, centro, tam, cor, quina=.0, m=Matrix()):
        r = bmesh.ops.create_cube(self.bm, size=1)
        vs = r['verts']
        for v in vs:
            v.co = m @ (Vector((v.co.x * tam[0], v.co.y * tam[1], v.co.z * tam[2])) + Vector(centro))
        faces = list({f for v in vs for f in v.link_faces})
        if quina:
            r = bmesh.ops.bevel(self.bm, geom=list({e for f in faces for e in f.edges}), offset=quina, segments=2, affect='EDGES', profile=.6)
            faces = list({f for v in {v for f in r['faces'] for v in f.verts} for f in v.link_faces})
        self.pinta(faces, cor, bool(quina))

    def objeto(self, nome, mat):
        bmesh.ops.recalc_face_normals(self.bm, faces=self.bm.faces)
        me = bpy.data.meshes.new(nome)
        self.bm.to_mesh(me)
        self.bm.free()
        me.materials.append(mat)
        ob = bpy.data.objects.new(nome, me)
        bpy.context.scene.collection.objects.link(ob)
        return ob


def cajado(mat, lugar):
    """Origem no punho, cabo ao longo de Z. Quase da altura dela, como na arte."""
    f = Forma(lugar)
    # Cabo com leve barriga, para não parecer cano.
    f.torno([(0, -.330), (.0105, -.328), (.0125, -.20), (.0135, 0), (.0125, .20), (.0115, .345), (0, .347)], 'madeira', 10)
    for z, r in ((-.302, .0165), (-.055, .0165), (.055, .0165), (.300, .0170)):
        f.torno([(0, z - .010), (r, z - .009), (r + .0022, z), (r, z + .009), (0, z + .010)], 'ouro', 12)
    # Empunhadura de couro entre os dois anéis do meio.
    f.torno([(.0138, -.046), (.0152, -.040), (.0152, .040), (.0138, .046)], 'couro', 10)
    # Ponta de baixo: copinho dourado e cristal pequeno.
    f.torno([(0, -.350), (.0165, -.338), (.0125, -.318), (0, -.316)], 'ouro2', 8, liso=False)
    f.torno([(0, -.418), (.0155, -.368), (.0085, -.338), (0, -.336)], ['cristal', 'cristal2', 'cristal3'], 4, liso=False)
    # Cabeça: nó, meia-lua que abre em garfo e o cristal alto no meio.
    f.torno([(0, .338), (.019, .342), (.0245, .358), (.019, .374), (0, .380)], 'ouro', 12)
    f.caixa((0, 0, 0), (.021, .034, .021), 'cristal', .002, Matrix.Translation((0, 0, .358)) @ Matrix.Rotation(math.pi / 4, 4, 'Y'))
    for s in (-1, 1):
        pts = [(s * x, 0, z) for x, z in ((.006, .372), (.030, .384), (.050, .408), (.055, .440), (.046, .470), (.040, .488))]
        f.tubo(pts, [.0125, .0135, .0125, .0105, .0075, .0015], 'ouro', 8, .8)
        pts = [(s * x, 0, z) for x, z in ((.050, .410), (.066, .420), (.078, .440))]
        f.tubo(pts, [.0085, .0065, .0012], 'ouro2', 6, .8)
    f.torno([(0, .384), (.0255, .452), (.0225, .492), (0, .575)], ['cristal', 'cristal2', 'cristal', 'cristal3'], 6, liso=False)
    # Encurta um pouco e sobe a pegada, para a ponta não entrar no chão.
    for v in f.bm.verts:
        v.co = v.co * .92 + Vector((0, 0, .032))
    return f.objeto('Cajado', mat)


def grimorio(mat, lugar):
    """Livro de pé, origem na lombada. Três peças: a capa da frente abre por forma (`aberto`)."""
    f = Forma(lugar)
    L, A, E = .086, .112, .030      # largura, altura, espessura
    # Miolo de papel, um pouco menor que as capas.
    f.caixa((L * .48, 0, 0), (L * .90, E * .70, A * .92), 'papel', .0015)
    for k in (-1, 0, 1):
        f.caixa((L * .485, k * E * .19, 0), (L * .905, .0012, A * .925), 'papel2')
    # Lombada com três nervuras douradas.
    f.caixa((.001, 0, 0), (.011, E * 1.04, A), 'capa2', .003)
    for z in (-.034, 0, .034):
        f.caixa((0, 0, z), (.0145, E * 1.10, .0060), 'ouro', .0014)

    def capa(lado):
        y = lado * E * .46
        f.caixa((L * .5, y, 0), (L, .0062, A), 'capa', .0022)
        for sx in (0, 1):
            for sz in (-1, 1):
                f.caixa((L * (.10 + .80 * sx) + (.0005 if sx else 0), y + lado * .0022, sz * A * .425), (.0165, .0048, .0165), 'ouro', .0014)
        m = Matrix.Translation((L * .52, y + lado * .0035, 0)) @ Matrix.Rotation(math.pi / 4, 4, 'Y')
        f.caixa((0, 0, 0), (.034, .0052, .034), 'ouro', .0014, m)
        f.caixa((0, lado * .0016, 0), (.0215, .0056, .0215), 'cristal', .0018, m)
    capa(1)
    capa(-1)
    # Fecho de couro.
    f.caixa((L * .985, 0, 0), (.0090, E * 1.12, .018), 'couro', .002)
    f.caixa((L * 1.00, -E * .30, 0), (.0070, .010, .011), 'ouro', .0014)
    return f.objeto('Grimorio', mat)


def alcas(mat, lugar, cintura, topo, fora, meio):
    """Duas tiras de couro que descem da cintura e abraçam o livro. Já nas medidas do corpo.

    `cintura(x)` dá o ponto da cintura por cima da saia, `topo` é o giro do livro, `meio` o centro dele.
    """
    f = Forma(lugar)
    L, A, E, g = .086, .112, .030, .0022
    alto = []
    for x in (-L * .24, L * .24):
        a, e = A / 2 + g, E / 2 + g + .0012
        # Volta em torno do livro, no plano (y para fora, z para cima), e a subida até a cintura.
        volta = [(-e, a * .92), (-e, -a * .96), (-e * .9, -a), (e * .9, -a), (e, -a * .96), (e, a * .96), (e * .9, a), (-e * .9, a)]
        pts = [meio + topo @ Vector((x, y, z)) for y, z in volta]
        larg = topo @ Vector((.0058, 0, 0))

        def fita(linha, cor, grossa, normais):
            aros = [[f.bm.verts.new(p + larg * s + n * t) for s, t in ((-1, 0), (1, 0), (1, grossa), (-1, grossa))] for p, n in zip(linha, normais)]
            faces = [f.bm.faces.new([a1[i], a1[(i + 1) % 4], b1[(i + 1) % 4], b1[i]]) for a1, b1 in zip(aros, aros[1:]) for i in range(4)]
            faces += [f.bm.faces.new(aros[0]), f.bm.faces.new(aros[-1])]
            f.pinta(faces, cor, False)
            return aros
        fecho = pts + [pts[0]]
        fita(fecho, 'couro', .0022, [(p - meio - topo @ Vector((x, 0, 0))).normalized() for p in fecho])
        c = cintura(x)
        inicio = pts[-1]
        aros = fita([c, c.lerp(inicio, .5) + fora * .002, inicio], 'couro', .0024, [fora] * 3)
        alto += [(v, 1.) for v in aros[0]] + [(v, .5) for v in aros[1]]
        # Passador dourado na cintura e fivela na frente do livro.
        m = topo.to_4x4()
        antes = len(f.bm.verts)
        f.caixa((0, 0, 0), (.0165, .0060, .0100), 'ouro', .0014, Matrix.Translation(c + fora * .001) @ m)
        f.bm.verts.ensure_lookup_table()
        alto += [(v, 1.) for v in f.bm.verts[antes:]]
        f.caixa((0, 0, 0), (.0170, .0046, .0140), 'ouro', .0014, Matrix.Translation(meio + topo @ Vector((x, e + .0016, a * .52))) @ m)
    f.bm.verts.index_update()
    presos = {v.index: w for v, w in alto if v.is_valid}
    return f.objeto('Alcas', mat), presos


def livro_aberto(mat, lugar):
    """O mesmo livro aberto, para ler e lançar. Páginas curvas e um círculo desenhado."""
    f = Forma(lugar)
    L, A = .086, .112
    f.caixa((0, .006, 0), (.016, .007, A), 'capa2', .002)
    for s in (-1, 1):
        m = Matrix.Rotation(-s * .16, 4, 'Z')
        f.caixa((s * L * .53, .0055, 0), (L, .0062, A), 'capa', .002, m)
        for sz in (-1, 1):
            f.caixa((s * L * .93, .0050, sz * A * .425), (.0165, .0090, .0165), 'ouro', .0014, m)
        # Folhas: um arco que sobe da lombada e pousa na beirada.
        n = 7
        linha = [(s * L * .96 * i / n, -.001 - .165 * L * i / n - .0135 * math.sin(math.pi * min(1, i / n * .90 + .10))) for i in range(n + 1)]
        cima = [[f.bm.verts.new((x, y, z)) for x, y in linha] for z in (-A * .46, A * .46)]
        baixo = [[f.bm.verts.new((x, .0035 - .165 * abs(x), z)) for x, y in linha] for z in (-A * .46, A * .46)]
        faces, beira = [], []
        for i in range(n):
            faces.append(f.bm.faces.new([cima[0][i], cima[0][i + 1], cima[1][i + 1], cima[1][i]]))
            for k in (0, 1):
                beira.append(f.bm.faces.new([cima[k][i], cima[k][i + 1], baixo[k][i + 1], baixo[k][i]]))
        beira.append(f.bm.faces.new([cima[0][n], cima[1][n], baixo[1][n], baixo[0][n]]))
        f.pinta(faces, 'papel')
        f.pinta(beira, 'papel2', False)
        # Desenhos: anel de magia de um lado, linhas de texto do outro.
        yq = lambda x: float(np.interp(abs(x), [abs(a) for a, _ in linha], [b for _, b in linha])) - .0009
        if s > 0:
            c, R = L * .50, .026
            for r0, r1 in ((R, R - .0035), (R * .42, R * .42 - .003)):
                aro = [[f.bm.verts.new((c + r * math.cos(t), yq(c + r * math.cos(t)), r * math.sin(t))) for t in np.linspace(0, 2 * math.pi, 25)[:-1]] for r in (r0, r1)]
                f.pinta([f.bm.faces.new([aro[0][i], aro[0][(i + 1) % 24], aro[1][(i + 1) % 24], aro[1][i]]) for i in range(24)], 'tinta')
            for t in np.linspace(0, 2 * math.pi, 7)[:-1]:
                q = [(c + r * math.cos(t) - e * math.sin(t), r * math.sin(t) + e * math.cos(t)) for r, e in ((R * .42, .0012), (R - .003, .0012), (R - .003, -.0012), (R * .42, -.0012))]
                f.pinta([f.bm.faces.new([f.bm.verts.new((a, yq(a), b)) for a, b in q])], 'tinta')
        else:
            for i, z in enumerate(np.linspace(A * .30, -A * .30, 7)):
                a, b = -L * .18, -L * (.82 if i % 3 else .62)
                q = [(a, z + .0014), (b, z + .0014), (b, z - .0014), (a, z - .0014)]
                f.pinta([f.bm.faces.new([f.bm.verts.new((u, yq(u), v)) for u, v in q])], 'couro')
    return f.objeto('GrimorioAberto', mat)
