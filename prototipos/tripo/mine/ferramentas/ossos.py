"""Esqueleto da Mine e o peso de cada vértice.

Unidades do Tripo (1,0 de altura, frente em -Y). Lado E é o esquerdo dela, +X.
"""
import json
import math
import os
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import malha as M
import tecido


def esq(nome, a, b, pai):
    return nome, a, b, pai


# nome, cabeça, cauda, pai. Os terminados em _E ganham o espelho _D.
OSSOS = [
    ('raiz', (0, 0, 0), (0, 0, .08), None),
    ('quadril', (0, -.055, .400), (0, -.055, .455), 'raiz'),
    ('coluna', (0, -.055, .455), (0, -.055, .520), 'quadril'),
    ('peito', (0, -.055, .520), (0, -.050, .598), 'coluna'),
    ('pescoco', (0, -.048, .598), (0, -.045, .635), 'peito'),
    ('cabeca', (0, -.045, .635), (0, -.045, .960), 'pescoco'),
    ('ombro_E', (.030, -.052, .572), (.090, -.056, .556), 'peito'),
    ('braco_E', (.090, -.056, .556), (.172, -.060, .444), 'ombro_E'),
    ('antebraco_E', (.172, -.060, .444), (.236, -.064, .357), 'braco_E'),
    ('mao_E', (.236, -.064, .357), (.276, -.062, .330), 'antebraco_E'),
    ('dedos_E', (.274, -.062, .334), (.294, -.064, .318), 'mao_E'),
    ('dedos2_E', (.294, -.064, .318), (.313, -.067, .303), 'dedos_E'),
    ('polegar_E', (.232, -.092, .346), (.226, -.124, .319), 'mao_E'),
    ('coxa_E', (.066, -.056, .400), (.066, -.062, .218), 'quadril'),
    ('canela_E', (.066, -.062, .218), (.066, -.052, .060), 'coxa_E'),
    ('pe_E', (.066, -.052, .060), (.064, -.118, .014), 'canela_E'),
    ('coque_E', (.150, -.017, .930), (.200, -.017, .960), 'cabeca'),
    ('mecha1_E', (.180, .000, .884), (.246, .004, .845), 'cabeca'),
    ('mecha2_E', (.246, .004, .845), (.228, .014, .755), 'mecha1_E'),
    # Mecha da frente, que cai por cima da capa.
    ('frente1_E', (.132, -.108, .740), (.130, -.112, .650), 'cabeca'),
    ('frente2_E', (.130, -.112, .650), (.112, -.138, .575), 'frente1_E'),
    ('frente3_E', (.112, -.138, .575), (.088, -.146, .505), 'frente2_E'),
    # Lateral solta e as costas.
    ('lado1_E', (.182, .040, .700), (.220, .066, .610), 'cabeca'),
    ('lado2_E', (.220, .066, .610), (.252, .088, .520), 'lado1_E'),
    ('lado3_E', (.252, .088, .520), (.232, .092, .415), 'lado2_E'),
    ('tras1_E', (.092, .100, .700), (.105, .128, .600), 'cabeca'),
    ('tras2_E', (.105, .128, .600), (.118, .152, .500), 'tras1_E'),
    ('tras3_E', (.118, .152, .500), (.115, .150, .385), 'tras2_E'),
    ('tras1', (0, .112, .700), (0, .145, .600), 'cabeca'),
    ('tras2', (0, .145, .600), (0, .172, .490), 'tras1'),
    ('tras3', (0, .172, .490), (0, .160, .372), 'tras2'),
]
def ponto_na_saia(coluna, linha):
    """Ponto da saia parada e os eixos dali: em volta, para fora e para cima."""
    f = tecido.FORMA['saia']
    P = tecido.MEDIDAS['saia'].reshape(f['linhas'], f['colunas'], 3)
    c0, l0 = int(np.floor(coluna)), min(int(linha), f['linhas'] - 2)
    s, t = coluna - c0, linha - l0
    q = lambda l, c: P[l, c % f['colunas']]
    p = (q(l0, c0) * (1 - s) + q(l0, c0 + 1) * s) * (1 - t) + (q(l0 + 1, c0) * (1 - s) + q(l0 + 1, c0 + 1) * s) * t
    volta, desce = q(l0, c0 + 2) - q(l0, c0 - 2), q(min(l0 + 2, f['linhas'] - 1), c0) - q(max(l0 - 1, 0), c0)
    fora = np.cross(desce, volta)
    fora /= np.linalg.norm(fora)
    cima = -desce / np.linalg.norm(desce)
    return p, np.stack((np.cross(fora, cima), fora, cima), 1)


# O livro vai deitado sobre a saia, atrás e do lado esquerdo: coluna e linha da grade.
LIVRO_EM = 12, 2.9
LIVRO = (.120, -.005, .362)
if 'saia' in tecido.MEDIDAS:
    _p, LIVRO_EIXOS = ponto_na_saia(*LIVRO_EM)
    LIVRO = tuple(_p + LIVRO_EIXOS[:, 1] * .0215)


def lista():
    todos = list(OSSOS)
    for tipo in ('saia', 'capa'):
        if tipo in tecido.MEDIDAS:
            f = tecido.FORMA[tipo]
            P = tecido.MEDIDAS[tipo].reshape(f['linhas'], f['colunas'], 3)
            # Todos presos direto no corpo: o pano dá a posição de cada um.
            todos += [(n, tuple(P[l, c]), tuple(P[l, c] - np.array((0, 0, .03))), f['preso']) for n, l, c in tecido.nomes(tipo)]
    todos.append(('cinto_alca', LIVRO, tuple(np.add(LIVRO, (0, 0, .06))), 'quadril'))
    final = []
    for n, a, b, pai in todos:
        final.append((n, a, b, pai))
        if n.endswith('_E'):
            vira = lambda p: (-p[0], p[1], p[2])
            final.append((n[:-2] + '_D', vira(a), vira(b), pai[:-2] + '_D' if pai.endswith('_E') else pai))
    return final


def criar():
    arm = bpy.data.armatures.new('MineOssos')
    ob = bpy.data.objects.new('Mine', arm)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode='EDIT')
    for nome, a, b, pai in lista():
        o = arm.edit_bones.new(nome)
        o.head, o.tail = a, b
        o.parent = arm.edit_bones[pai] if pai else None
    # Giro previsível: o eixo Z de cada osso olha para a frente, ou para cima quando ele aponta para a frente.
    for o in arm.edit_bones:
        d = (o.tail - o.head).normalized()
        o.align_roll(Vector((0, 0, 1)) if abs(d.y) > .75 else Vector((0, -1, 0)))
    # Pontos de encaixe dos acessórios. Não deformam nada.
    for nome, a, b, pai in (('pega_D', (-.2535, -.066, .312), (-.2535, -.146, .312), 'mao_D'), ('pega_E', (.2580, -.066, .3180), (.2580, -.146, .3180), 'mao_E'), ('cinto', LIVRO, tuple(np.add(LIVRO, (0, 0, .06))), 'cinto_alca')):
        o = arm.edit_bones.new(nome)
        o.head, o.tail = a, b
        o.parent = arm.edit_bones[pai]
        o.use_deform = False
    bpy.ops.object.mode_set(mode='OBJECT')
    return ob


# ---------- grade do pano ----------
def pele_da_saia(p, ilha, braco):
    return (ilha == M.CORPO) & ~braco & (p[:, 2] < .428) & (np.hypot(p[:, 0] / .098, (p[:, 1] + .055) / .080) > .82)


def medir(ob):
    """Tira da malha a grade da saia e a da capa e grava em medidas.json."""
    k = Pesos(ob)
    p, faces = k.p, [tuple(f.vertices) for f in ob.data.polygons]
    saia = pele_da_saia(p, k.ilha, achar_braco(k))
    grades = {}
    for tipo, quem in (('saia', saia), ('capa', k.ilha == M.CAPA)):
        f = tecido.FORMA[tipo]
        arv = BVHTree.FromPolygons(p.tolist(), [t for t in faces if all(quem[i] for i in t)])

        def raio(ang, z):
            """Meio da espessura do pano, saindo do eixo do corpo."""
            d = Vector((math.sin(ang), -math.cos(ang), 0))
            o, r = Vector((0, tecido.EIXO_Y, z)), []
            while len(r) < 2:
                h = arv.ray_cast(o, d, .3)[0]
                if h is None:
                    break
                r.append((h - Vector((0, tecido.EIXO_Y, z))).length)
                o = h + d * .0008
            return sum(r) / len(r) if r else None
        L, C = f['linhas'], f['colunas']
        R, Z, A = np.zeros((L, C)), np.zeros((L, C)), np.zeros((L, C))
        for c in range(C):
            if tipo == 'saia':
                base = topo = 2 * math.pi * c / C
                z0 = .415
            else:
                # Da beira da frente de um lado, pelas costas, até a do outro. A beira abre para baixo.
                u = c / (C - 1) * 2 - 1
                topo, base = math.pi + u * (math.pi - math.radians(16)), math.pi + u * (math.pi - math.radians(28))
                z0 = .592
            z1 = next(z for z in np.arange(.24, .60, .002) if raio(base, z)) + .002
            for l in range(L):
                t = l / (L - 1)
                z, ang = z0 + (z1 - z0) * t, topo + (base - topo) * t
                r = raio(ang, z) or raio(ang, z - .004) or raio(ang, z + .004) or R[l - 1, c]
                R[l, c], Z[l, c], A[l, c] = r, z, ang
        # As pregas saem da grade: ela passa pelo meio delas.
        for M_ in (R, Z):
            for _ in range(3 if tipo == 'saia' else 1):
                if f['fecha']:
                    M_[:] = (np.roll(M_, 1, 1) + 2 * M_ + np.roll(M_, -1, 1)) / 4
                else:
                    M_[:, 1:-1] = (M_[:, 2:] + 2 * M_[:, 1:-1] + M_[:, :-2]) / 4
        # Os dois lados iguais.
        espelho = (-np.arange(C)) % C if f['fecha'] else np.arange(C)[::-1]
        R, Z = (R + R[:, espelho]) / 2, (Z + Z[:, espelho]) / 2
        P = np.stack((R * np.sin(A), tecido.EIXO_Y - R * np.cos(A), Z), -1)
        grades[tipo] = P.reshape(-1, 3)
        print(tipo, 'raio na barra', R[-1].min().round(3), R[-1].max().round(3), 'altura', Z[-1].min().round(3), Z[-1].max().round(3))
    with open(os.path.join(tecido.AQUI, 'medidas.json'), 'w') as f:
        json.dump({k: v.round(5).tolist() for k, v in grades.items()}, f)
    tecido.MEDIDAS.update(grades)


def lugar_na_grade(q, tipo):
    """(coluna, linha) de cada ponto da malha, medida no triângulo mais perto da grade."""
    f = tecido.FORMA[tipo]
    L, C = f['linhas'], f['colunas']
    P = tecido.MEDIDAS[tipo]
    tri, uv = [], []
    for l in range(L - 1):
        for c in range(C if f['fecha'] else C - 1):
            i = lambda a, b: a * C + b % C
            tri += [(i(l, c), i(l, c + 1), i(l + 1, c)), (i(l, c + 1), i(l + 1, c + 1), i(l + 1, c))]
            uv += [((c, l), (c + 1, l), (c, l + 1)), ((c + 1, l), (c + 1, l + 1), (c, l + 1))]
    arv = BVHTree.FromPolygons(P.tolist(), tri)
    u, v = np.zeros(len(q)), np.zeros(len(q))
    for k, x in enumerate(q):
        h, _, i, _ = arv.find_nearest(Vector(x))
        a, b, c = (P[j] for j in tri[i])
        m = np.stack((b - a, c - a), 1)
        s, t = np.linalg.lstsq(m, np.array(h) - a, rcond=None)[0]
        e = np.array(uv[i], float)
        u[k], v[k] = e[0] + (e[1] - e[0]) * s + (e[2] - e[0]) * t
    return u, v


# ---------- pesos ----------
def dist_segmento(p, a, b):
    a, b = np.array(a), np.array(b)
    d = b - a
    t = np.clip(((p - a) @ d) / (d @ d), 0, 1)
    return np.linalg.norm(p - (a + t[:, None] * d), axis=1), t


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


class Pesos:
    def __init__(self, ob):
        self.ob = ob
        me = ob.data
        self.p = np.array([v.co[:] for v in me.vertices])
        self.ilha = np.array(M.ilha_de(ob))
        self.w = {}
        self.pos = {n: (np.array(a), np.array(b)) for n, a, b, _ in lista()}
        self.viz = None

    def soma(self, osso, quem, valor):
        w = self.w.setdefault(osso, np.zeros(len(self.p)))
        w[quem] += np.broadcast_to(valor, quem.shape)[quem] if np.ndim(valor) else valor

    def corrente(self, quem, ossos, passagem):
        """Distribui ao longo de uma corrente: cada junta mistura numa faixa de largura `passagem`."""
        p = self.p
        resto = np.ones(len(p))
        for i in range(len(ossos) - 1):
            a, b = self.pos[ossos[i]]
            c, d = self.pos[ossos[i + 1]]
            n = (b - a) / np.linalg.norm(b - a) + (d - c) / np.linalg.norm(d - c)
            n /= np.linalg.norm(n)
            t = suave(((p - c) @ n) / passagem[i] + .5)
            self.soma(ossos[i], quem, resto * (1 - t))
            resto = resto * t
        self.soma(ossos[-1], quem, resto)

    def misturar(self, quem, nomes, valores):
        """valores: matriz pontos × ossos, normalizada aqui."""
        v = valores / np.maximum(valores.sum(1, keepdims=True), 1e-9)
        for i, n in enumerate(nomes):
            self.soma(n, quem, v[:, i])

    def vizinhos(self):
        if self.viz is None:
            self.viz = [[] for _ in self.p]
            for e in self.ob.data.edges:
                a, b = e.vertices
                self.viz[a].append(b)
                self.viz[b].append(a)
        return self.viz

    def alisar(self, quem, vezes):
        """Média com os vizinhos da malha, para a dobra não marcar."""
        nomes = list(self.w)
        W = np.stack([self.w[n] for n in nomes], 1)
        e = np.array([x.vertices[:] for x in self.ob.data.edges])
        g = np.zeros(len(self.p))
        np.add.at(g, e.ravel(), 1)
        for _ in range(vezes):
            S = np.zeros_like(W)
            np.add.at(S, e[:, 0], W[e[:, 1]])
            np.add.at(S, e[:, 1], W[e[:, 0]])
            N = S / np.maximum(g, 1)[:, None]
            W[quem] = W[quem] * .5 + N[quem] * .5
        for i, n in enumerate(nomes):
            self.w[n] = W[:, i]

    def pano(self, quem, tipo):
        """Cada ponto do pano entre os quatro nós mais próximos da grade, e a borda de cima presa ao corpo."""
        f = tecido.FORMA[tipo]
        u, v = lugar_na_grade(self.p[quem], tipo)
        for w in self.w.values():
            w[quem] = 0
        nos = [0, *f['nos']]
        i = np.clip(np.searchsorted(nos, v, side='right') - 1, 0, len(nos) - 2)
        a, b = np.array(nos)[i], np.array(nos)[i + 1]
        t = np.clip((v - a) / (b - a), 0, 1)
        n = -(-f['colunas'] // f['pula'])
        c = u / f['pula']
        c0 = np.floor(c).astype(int)
        s = c - c0
        onde = np.flatnonzero(quem)
        for l, pl in ((i, 1 - t), (i + 1, t)):
            for k, pc in ((c0, 1 - s), (c0 + 1, s)):
                k = k % n if f['fecha'] else np.clip(k, 0, n - 1)
                for q, li, co, pe in zip(onde, l, k, pl * pc):
                    osso = f"{tipo}_{li}{chr(97 + co)}" if li else f['preso']
                    self.w.setdefault(osso, np.zeros(len(self.p)))[q] += pe

    def gravar(self, arm):
        nomes = list(self.w)
        W = np.stack([self.w[n] for n in nomes], 1)
        # O jogo aceita quatro ossos por vértice.
        corte = np.sort(W, 1)[:, -min(4, W.shape[1])][:, None]
        W = np.where(W >= np.maximum(corte, .004), W, 0)
        soma = W.sum(1)
        assert (soma > .01).all(), f'{(soma <= .01).sum()} vértices sem osso em {self.ob.name}'
        W /= soma[:, None]
        for i, n in enumerate(nomes):
            g = self.ob.vertex_groups.new(name=n)
            for v in np.flatnonzero(W[:, i] > 0):
                g.add([int(v)], float(W[v, i]), 'REPLACE')
        self.ob.parent = arm
        m = self.ob.modifiers.new('Ossos', 'ARMATURE')
        m.object = arm
        return W.shape[1]


def achar_braco(k):
    p, ilha = k.p, k.ilha
    x, y, z = p.T
    ax = np.abs(x)
    # Braço: parte da malha 0 mais perto da linha do braço do que da saia e do tronco.
    linha = [(.090, -.056, .556), (.172, -.060, .444), (.236, -.064, .357), (.276, -.062, .330), (.313, -.067, .303)]
    q = np.column_stack([ax, y, z])
    d = np.min([dist_segmento(q, a, b)[0] for a, b in zip(linha, linha[1:])], 0)
    fora = ax + (z - .36) * .62 > .172            # à direita da saia
    perto = (ilha == M.CORPO) & (ax > .088) & (d < np.where(ax > .200, .085, .062)) & ((z > .436) | fora) & (z > .28)
    # Só o que está ligado à mão pela malha.
    braco = np.zeros(len(p), bool)
    pilha = [int(i) for i in np.flatnonzero(perto & (ax > .29))]
    braco[pilha] = True
    viz = k.vizinhos()
    while pilha:
        for b in viz[pilha.pop()]:
            if perto[b] and not braco[b]:
                braco[b] = True
                pilha.append(b)
    return braco


def afinar(ob, k, braco):
    """Encolhe um pouco o braço debaixo da capa e a coxa debaixo da saia. Ninguém vê, e a pele para de furar o pano."""
    p = k.p
    ax, lado = np.abs(p[:, 0]), np.where(p[:, 0] >= 0, 1., -1.)
    q = np.column_stack((ax, p[:, 1], p[:, 2]))
    novo = q.copy()
    for quem, a, b, quanto in ((braco, k.pos['braco_E'][0], k.pos['antebraco_E'][0], .16 * suave((p[:, 2] - .462) / .035)), (k.ilha == M.PERNAS, k.pos['coxa_E'][0], k.pos['canela_E'][0], .08 * suave((p[:, 2] - .290) / .035) * suave((ax - .015) / .02))):
        d = b - a
        t = np.clip(((q - a) @ d) / (d @ d), 0, 1)
        eixo = a + t[:, None] * d
        novo = np.where(quem[:, None], novo + (eixo - q) * quanto[:, None], novo)
    novo[:, 0] *= lado
    for i in np.flatnonzero(np.abs(novo - p).max(1) > 1e-6):
        ob.data.vertices[i].co = novo[i]
    k.p = novo


def pesar_corpo(ob, arm):
    k = Pesos(ob)
    p, ilha = k.p, k.ilha
    x, y, z = p.T
    ax, lado = np.abs(x), np.where(x >= 0, 'E', 'D')

    braco = achar_braco(k)
    afinar(ob, k, braco)
    p = k.p
    x, y, z = p.T
    for s in 'ED':
        b = braco & (lado == s)
        sinal = 1 if s == 'E' else -1
        ps = p * (sinal, 1, 1)
        # Polegar separado dos dedos: fica à frente e abaixo da palma.
        pol = b & (ps[:, 0] < .252) & (y < -.098) & (z < .352)
        t = suave((-.090 - y) / .018)
        k.corrente(b & ~pol, [f'ombro_{s}', f'braco_{s}', f'antebraco_{s}', f'mao_{s}', f'dedos_{s}', f'dedos2_{s}'], [.050, .060, .030, .012, .010])
        k.soma(f'polegar_{s}', pol, t)
        k.soma(f'mao_{s}', pol, 1 - t)

    # Tronco e saia.
    resto = (ilha == M.CORPO) & ~braco
    saia = pele_da_saia(p, ilha, braco)
    tronco = resto & ~saia
    k.corrente(tronco, ['quadril', 'coluna', 'peito', 'pescoco'], [.05, .05, .022])
    # O tronco perto do ombro acompanha um pouco o braço.
    k.soma('quadril', saia, 1.)

    # Pernas: malha única com a bacia. Bacia no quadril, cada lado na sua coxa.
    g = ilha == M.PERNAS
    meio = suave((ax - .004) / .020)
    for s in 'ED':
        b = g & (lado == s)
        coxa = suave((.405 - z) / .070) * meio
        joelho = suave((.236 - z) / .046)
        k.soma('quadril', b, 1 - coxa)
        k.soma(f'coxa_{s}', b, coxa * (1 - joelho))
        k.soma(f'canela_{s}', b, coxa * joelho)
        b = np.isin(ilha, M.BOTAS) & (lado == s)
        tornozelo = suave((.078 - z) / .040)
        k.soma(f'canela_{s}', b, 1 - tornozelo)
        k.soma(f'pe_{s}', b, tornozelo)

    # Capa e gola: o pano entra depois do alisamento, com peso exato.
    k.soma('peito', ilha == M.CAPA, 1.)
    k.soma('peito', ilha == M.BROCHE, 1.)

    # Cabelo: tudo que está na altura da cabeça fica com ela. As mechas descem pelas correntes.
    k.soma('cabeca', ilha == M.ESTRELA, 1.)
    g = ilha == M.CABELO
    for s in 'ED':
        b = g & (lado == s)
        frente = b & (y < -.035)
        atras = b & ~frente
        cai = suave((.735 - z) / .075)
        k.soma('cabeca', frente, 1 - cai)
        guarda = {n: w.copy() for n, w in k.w.items()}
        k.corrente(frente, [f'frente1_{s}', f'frente2_{s}', f'frente3_{s}'], [.05, .05])
        for n in (f'frente1_{s}', f'frente2_{s}', f'frente3_{s}'):
            k.w[n][frente] = guarda.get(n, np.zeros(len(p)))[frente] + (k.w[n][frente] - guarda.get(n, np.zeros(len(p)))[frente]) * cai[frente]
        cai = suave((.715 - z) / .095)
        k.soma('cabeca', atras, 1 - cai)
        # Costas: mistura entre três correntes, conforme a posição de lado.
        z1, z2 = suave((.628 - z) / .06), suave((.525 - z) / .06)
        faixas = [1 - z1, z1 * (1 - z2), z1 * z2]
        centro_x = .150 + suave((.66 - z) / .2) * .030
        l = suave((ax - centro_x) / .050 + .5)
        m = (1 - l) * suave((ax - .050) / .060 + .5)
        t0 = 1 - l - m
        for i, f in enumerate(faixas, 1):
            k.soma(f'lado{i}_{s}', atras, cai * l * f)
            k.soma(f'tras{i}_{s}', atras, cai * m * f)
            k.soma(f'tras{i}', atras, cai * t0 * f)
    for i in M.COQUES:
        g = ilha == i
        s = 'E' if x[g].mean() > 0 else 'D'
        t = suave((ax - .125) / .045)
        k.soma(f'coque_{s}', g, t)
        k.soma('cabeca', g, 1 - t)
    for i in M.MECHAS:
        g = ilha == i
        s = 'E' if x[g].mean() > 0 else 'D'
        t = suave((.862 - z) / .055)
        c = suave((.262 - ax) / .03 + (z > .84) * 9)
        k.soma(f'mecha1_{s}', g, 1 - t)
        k.soma(f'mecha2_{s}', g, t)
    k.alisar(np.isin(ilha, (M.CORPO, M.CABELO, M.CAPA, M.PERNAS)), 3)
    k.pano(saia, 'saia')
    k.pano(ilha == M.CAPA, 'capa')
    k.gravar(arm)
    return k


def pesar_rosto(ob, arm):
    k = Pesos(ob)
    y, z = k.p[:, 1], k.p[:, 2]
    # A pele do rosto continua no pescoço, que some dentro da gola.
    t = np.where(k.ilha == M.ROSTO, suave((.652 - z) / .022) * (y > -.085), 0)
    todos = np.ones(len(k.p), bool)
    k.soma('cabeca', todos, 1 - t)
    k.soma('pescoco', todos, t)
    k.gravar(arm)
    return k
