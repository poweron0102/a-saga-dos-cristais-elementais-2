"""Base do ateliê: malha, UV, pintura e fotos, tudo em código, sem modelo pronto de lugar nenhum.

Espaço: altura 1, pé em z=0, centro em x=0, frente olhando para -Y. O lado E é o esquerdo do personagem, em +X.
Cor é sempre sRGB de 0 a 1. Comprimento é sempre em alturas do modelo.
"""
import math
import os
import sys
import time

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

T0 = time.time()


def diz(*a):
    print(f'[{time.time() - T0:5.1f}s]', *a, flush=True)


# ---------- contas ----------
def suave(a, b, x):
    """0 antes de a, 1 depois de b, com passagem macia. Aceita a > b."""
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def hexa(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float) / 255


def mistura(a, b, t):
    """Mistura cores ou números. t pode ter um valor por ponto."""
    a, b, t = np.asarray(a, float), np.asarray(b, float), np.asarray(t, float)
    if t.ndim and (a.ndim > t.ndim or b.ndim > t.ndim or (a.ndim == 1 and len(a) == 3) or (b.ndim == 1 and len(b) == 3)):
        t = t[..., None]
    return a + (b - a) * t


def curva(xs, ys):
    """Interpolação suave que não passa dos valores dados (PCHIP). ys pode ter colunas."""
    xs, ys = np.asarray(xs, float), np.asarray(ys, float)
    if xs[0] > xs[-1]:
        xs, ys = xs[::-1], ys[::-1]
    plano = ys.ndim == 1
    Y = ys[:, None] if plano else ys
    h = np.diff(xs)[:, None]
    d = np.diff(Y, axis=0) / h
    m = np.zeros_like(Y)
    if len(xs) > 2:
        w1, w2 = 2 * h[1:] + h[:-1], h[1:] + 2 * h[:-1]
        ok = d[:-1] * d[1:] > 0
        with np.errstate(divide='ignore', invalid='ignore'):
            m[1:-1] = np.where(ok, (w1 + w2) / (w1 / d[:-1] + w2 / d[1:]), 0)
    m[0], m[-1] = d[0], d[-1]

    def f(x):
        x = np.clip(np.asarray(x, float), xs[0], xs[-1])
        i = np.clip(np.searchsorted(xs, x, side='right') - 1, 0, len(xs) - 2)
        hh = (xs[i + 1] - xs[i])[..., None]
        t = (x - xs[i])[..., None] / hh
        r = (1 + 2 * t) * (1 - t) ** 2 * Y[i] + t * (1 - t) ** 2 * hh * m[i] + t * t * (3 - 2 * t) * Y[i + 1] + t * t * (t - 1) * hh * m[i + 1]
        return r[..., 0] if plano else r
    return f


def trilha(pts, n):
    """Curva lisa que passa pelos pontos, em n pontos igualmente espaçados."""
    pts = np.asarray(pts, float)
    if len(pts) == 2:
        return pts[0] + (pts[1] - pts[0]) * np.linspace(0, 1, n)[:, None]
    e = np.vstack([2 * pts[0] - pts[1], pts, 2 * pts[-1] - pts[-2]])
    fino = []
    for i in range(1, len(e) - 2):
        p0, p1, p2, p3 = e[i - 1:i + 3]
        t0 = 0.
        t1 = t0 + max(np.linalg.norm(p1 - p0), 1e-9) ** .5
        t2 = t1 + max(np.linalg.norm(p2 - p1), 1e-9) ** .5
        t3 = t2 + max(np.linalg.norm(p3 - p2), 1e-9) ** .5
        t = np.linspace(t1, t2, 40, endpoint=False)[:, None]
        a1 = (t1 - t) / (t1 - t0) * p0 + (t - t0) / (t1 - t0) * p1
        a2 = (t2 - t) / (t2 - t1) * p1 + (t - t1) / (t2 - t1) * p2
        a3 = (t3 - t) / (t3 - t2) * p2 + (t - t2) / (t3 - t2) * p3
        b1 = (t2 - t) / (t2 - t0) * a1 + (t - t0) / (t2 - t0) * a2
        b2 = (t3 - t) / (t3 - t1) * a2 + (t - t1) / (t3 - t1) * a3
        fino.append((t2 - t) / (t2 - t1) * b1 + (t - t1) / (t2 - t1) * b2)
    fino = np.vstack(fino + [pts[-1:]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(fino, axis=0), axis=1))]
    q = np.linspace(0, s[-1], n)
    return np.stack([np.interp(q, s, fino[:, k]) for k in range(fino.shape[1])], 1)


def normaliza(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def ruido(P, freq, semente=0):
    """Ruído macio de -1 a 1 em 3D."""
    q = np.asarray(P, float) * freq + 100 + semente * 17.3
    i = np.floor(q).astype(np.int64)
    f = q - i
    f = f * f * (3 - 2 * f)

    def h(a, b, c):
        n = (a * 73856093) ^ (b * 19349663) ^ (c * 83492791) ^ (semente * 2654435)
        n = (n ^ (n >> 13)) * 1274126177 & 0x7fffffff
        return n / 0x7fffffff * 2 - 1
    r = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = (f[..., 0] if dx else 1 - f[..., 0]) * (f[..., 1] if dy else 1 - f[..., 1]) * (f[..., 2] if dz else 1 - f[..., 2])
                r = r + w * h(i[..., 0] + dx, i[..., 1] + dy, i[..., 2] + dz)
    return r


# ---------- peças ----------
class Peca:
    """Um pedaço fechado (ou casca) da personagem.

    V: pontos. F: lista de faces (tuplas de índices, 3 ou 4). st: dois números livres por canto de face, para a pintura.
    costura: pares de pontos onde a UV corta. tinta: função que pinta (veja `Tela`). dens: quanto de textura ela ganha.
    """

    def __init__(self, nome, V, F, st=None, costura=(), tinta=None, dens=1., objeto='Corpo', cor='#999999'):
        self.nome, self.V, self.F = nome, np.asarray(V, float), [tuple(int(i) for i in f) for f in F]
        L = np.concatenate([np.asarray(f) for f in self.F])
        self.L = L
        if st is None:
            st = np.zeros((len(L), 2))
        st = np.asarray(st, float)
        self.st = st[L] if len(st) == len(self.V) and len(st) != len(L) else st
        self.costura = {(min(a, b), max(a, b)) for a, b in costura}
        self.tinta, self.dens, self.objeto, self.cor = tinta, dens, objeto, cor

    @property
    def tris(self):
        return sum(len(f) - 2 for f in self.F)

    def volume(self):
        """Positivo quando as faces olham para fora. Numa casca aberta, cada boca é fechada por um leque antes da conta."""
        v, dono = 0., {(a, b) for f in self.F for a, b in zip(f, f[1:] + f[:1])}
        for f in self.F:
            for k in range(1, len(f) - 1):
                v += np.dot(self.V[f[0]], np.cross(self.V[f[k]], self.V[f[k + 1]]))
        prox = {b: a for a, b in dono if (b, a) not in dono}
        while prox:
            i, boca = next(iter(prox)), []
            while i in prox:
                boca.append(i)
                i = prox.pop(i)
            q = self.V[boca]
            c = q.mean(0)
            v += sum(np.dot(c, np.cross(q[k], q[(k + 1) % len(q)])) for k in range(len(q)))
        return v / 6

    def virar(self):
        novo, i = [], 0
        for f in self.F:
            novo.append(self.st[i:i + len(f)][::-1])
            i += len(f)
        self.st, self.F = np.vstack(novo), [f[::-1] for f in self.F]
        self.L = np.concatenate([np.asarray(f) for f in self.F])
        return self

    def para_fora(self):
        return self.virar() if self.volume() < 0 else self

    def sem_soltos(self):
        """Tira os pontos que nenhuma face usa: atrapalham o alisamento dos pesos no esqueleto."""
        usado = np.unique(self.L)
        if len(usado) < len(self.V):
            novo = np.full(len(self.V), -1)
            novo[usado] = np.arange(len(usado))
            self.V, self.L = self.V[usado], novo[self.L]
            self.F = [tuple(int(novo[i]) for i in f) for f in self.F]
            self.costura = {(int(novo[a]), int(novo[b])) for a, b in self.costura if novo[a] >= 0 and novo[b] >= 0}
        return self

    def espelho(self, nome=None):
        """A mesma peça do outro lado (x trocado de sinal). O nome troca _E por _D."""
        p = Peca(nome or (self.nome[:-2] + '_D' if self.nome.endswith('_E') else self.nome + '_D'), self.V * (-1, 1, 1), self.F, self.st, self.costura, self.tinta, self.dens, self.objeto, self.cor)
        return p.virar()

    def bvh(self):
        return BVHTree.FromPolygons([tuple(v) for v in self.V], self.F)

    def aplicar(self, f):
        """Troca os pontos por f(V)."""
        self.V = np.asarray(f(self.V), float)
        return self

    def alisar(self, vezes=1, forca=.5, mascara=None):
        """Aproxima cada ponto da média dos vizinhos. mascara de 0 a 1 por ponto."""
        a = np.array([(f[i], f[(i + 1) % len(f)]) for f in self.F for i in range(len(f))])
        a = np.unique(np.sort(a, 1), axis=0)
        g = np.bincount(a.ravel(), minlength=len(self.V)).astype(float)
        m = np.ones(len(self.V)) if mascara is None else np.asarray(mascara, float)
        for _ in range(vezes):
            s = np.zeros_like(self.V)
            np.add.at(s, a[:, 0], self.V[a[:, 1]])
            np.add.at(s, a[:, 1], self.V[a[:, 0]])
            self.V = self.V + (s / np.maximum(g, 1)[:, None] - self.V) * (forca * m)[:, None]
        return self


def loft(nome, aneis, tampas=(False, False), fecha=True, corte=0, **k):
    """Casca que liga anéis (m, n, 3). tampas: False, True (leque) no começo e no fim. st = (volta, comprimento), de 0 a 1.

    Com fecha=False as bordas laterais ficam abertas. corte é a coluna da costura da UV.
    Se as duas pontas têm tampa, as faces saem viradas para fora sozinhas; senão confira e use .virar().
    """
    A = np.asarray(aneis, float)
    m, n = A.shape[:2]
    V = [A.reshape(-1, 3)]
    d = np.linalg.norm(np.diff(A, axis=0), axis=2).mean(1)
    t = np.r_[0, np.cumsum(d)] / max(d.sum(), 1e-12)
    F, st, cost = [], [], []
    nn = n if fecha else n - 1
    s = lambda j: ((j - corte) % n) / n if fecha else j / (n - 1)
    for i in range(m - 1):
        for j in range(nn):
            j2 = (j + 1) % n
            F.append((i * n + j, i * n + j2, (i + 1) * n + j2, (i + 1) * n + j))
            s0 = s(j)
            s1 = s0 + 1 / n if fecha else s(j2)
            st += [(s0, t[i]), (s1, t[i]), (s1, t[i + 1]), (s0, t[i + 1])]
        if fecha:
            cost.append((i * n + corte, (i + 1) * n + corte))
    q = m * n
    for lado, tem in enumerate(tampas):
        if not tem:
            continue
        i = 0 if lado == 0 else m - 1
        V.append(A[i].mean(0)[None])
        for j in range(nn):
            j2 = (j + 1) % n
            a, b = i * n + j, i * n + j2
            F.append((b, a, q) if lado == 0 else (a, b, q))
            s0, s1 = s(j), s(j) + 1 / n if fecha else s(j2)
            st += [(s1, t[i]), (s0, t[i]), ((s0 + s1) / 2, t[i])] if lado == 0 else [(s0, t[i]), (s1, t[i]), ((s0 + s1) / 2, t[i])]
            cost.append((a, b))
        q += 1
    p = Peca(nome, np.vstack(V), F, np.array(st), cost, **k)
    return p.para_fora() if all(tampas) and fecha else p


def quadros(C, cima):
    """Tangente, lado e normal ao longo de uma curva, sem torcer. cima é a direção da normal no começo (ou uma por ponto)."""
    C = np.asarray(C, float)
    T = normaliza(np.gradient(C, axis=0))
    cima = np.asarray(cima, float)
    if cima.ndim == 2:
        N = normaliza(cima - T * (cima * T).sum(1, keepdims=True))
    else:
        N = np.zeros_like(C)
        n = normaliza(cima - T[0] * cima.dot(T[0]))
        for i in range(len(C)):
            n = normaliza(n - T[i] * n.dot(T[i]))
            N[i] = n
    return T, np.cross(T, N), N


def mecha(nome, pts, larg, esp, cima, n=16, volta=10, forma=1.6, quina=0., ponta=(False, True), torce=0., **k):
    """Tira gorda ao longo de pts: mecha de cabelo, tira de couro, dedo.

    larg e esp: meia largura e meia espessura, número ou lista de (t, valor) ou função de t (0 na raiz, 1 na ponta).
    cima: para onde olha a face larga (uma direção, ou uma por ponto da curva de n pontos).
    forma: 2 é elipse, menor que 2 é lente com quina nas bordas, maior é caixa arredondada. quina: vinco no meio, de 0 a 1.
    ponta: afina até um ponto no começo e no fim (True) ou fecha com tampa (False).
    """
    def fn(x):
        return x if callable(x) else curva(*zip(*x)) if isinstance(x, (list, tuple)) else (lambda t: np.full(np.shape(t), float(x)))
    C = trilha(pts, n)
    t = np.linspace(0, 1, n)
    T, B, N = quadros(C, cima)
    if np.any(torce):
        a = fn(torce)(t)[:, None]
        B, N = B * np.cos(a) + N * np.sin(a), N * np.cos(a) - B * np.sin(a)
    w, h = np.maximum(fn(larg)(t), 1e-5), np.maximum(fn(esp)(t), 1e-5)
    a = np.linspace(0, 2 * np.pi, volta, endpoint=False) - np.pi
    e = 2 / forma
    cx, cy = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e
    cy = cy * (1 - quina * np.exp(-(cx / .28) ** 2) * .5)
    A = C[:, None] + B[:, None] * (cx[None] * w[:, None])[..., None] + N[:, None] * (cy[None] * h[:, None])[..., None]
    if ponta[0]:
        A[0] = C[0] + (A[0] - C[0]) * .02
    if ponta[1]:
        A[-1] = C[-1] + (A[-1] - C[-1]) * .02
    return loft(nome, A, (True, True), corte=int(np.argmin(np.abs(a + np.pi / 2))), **k)


def junta(nome, pecas, **k):
    """Várias peças numa só, com a mesma tinta. st e costuras são mantidos."""
    V, F, st, c, q = [], [], [], [], 0
    for p in pecas:
        V.append(p.V)
        F += [tuple(i + q for i in f) for f in p.F]
        st.append(p.st)
        c += [(a + q, b + q) for a, b in p.costura]
        q += len(p.V)
    kk = dict(tinta=pecas[0].tinta, dens=pecas[0].dens, objeto=pecas[0].objeto, cor=pecas[0].cor)
    kk.update(k)
    return Peca(nome, np.vstack(V), F, np.vstack(st), c, **kk)


# ---------- volumes (SDF) ----------
def smin(a, b, k):
    """União macia de dois volumes; k é o tamanho da emenda."""
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)


def capsula(P, a, b, ra, rb):
    """Distância até um cone redondo de a (raio ra) a b (raio rb)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    h = np.clip(((P - a) @ d) / d.dot(d), 0, 1)
    return np.linalg.norm(P - a - h[..., None] * d, axis=-1) - (ra + (rb - ra) * h)


def elipsoide(P, c, r):
    """Aproximação boa perto da superfície."""
    q = (P - np.asarray(c, float)) / np.asarray(r, float)
    k0 = np.linalg.norm(q, axis=-1)
    k1 = np.linalg.norm(q / np.asarray(r, float), axis=-1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-9)


def volume(nome, f, lo, hi, passo, tris=None, alisa=2, costuras=None, **k):
    """Malha de um volume f(P) < 0 dentro. tris: reduz para perto desse número. costuras(V, a, b) -> True corta a UV ali."""
    import openvdb
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    n = np.ceil((hi - lo) / passo).astype(int) + 1
    g = np.stack(np.meshgrid(*[lo[i] + np.arange(n[i]) * passo for i in range(3)], indexing='ij'), -1)
    d = np.clip(f(g.reshape(-1, 3)).reshape(n), -4 * passo, 4 * passo).astype(np.float32)
    G = openvdb.FloatGrid(float(4 * passo))
    G.copyFromArray(d)
    V, T, Q = G.convertToPolygons(0., 0.)
    p = Peca(nome, lo + V * passo, [tuple(q) for q in Q] + [tuple(t) for t in T], **k).para_fora()
    p.alisar(alisa)
    if tris:
        p = reduzir(p, tris)
    if costuras:
        cortar(p, costuras)
    return p


def reduzir(p, tris):
    """Menos triângulos, com o Decimate do Blender. Perde st e costuras."""
    ob = _objeto_cru(p)
    md = ob.modifiers.new('d', 'DECIMATE')
    md.ratio = min(1, tris / max(p.tris, 1))
    dg = bpy.context.evaluated_depsgraph_get()
    me = ob.evaluated_get(dg).to_mesh()
    V = np.array([v.co[:] for v in me.vertices])
    F = [tuple(q.vertices) for q in me.polygons]
    bpy.data.objects.remove(ob)
    return Peca(p.nome, V, F, None, (), p.tinta, p.dens, p.objeto, p.cor)


def cortar(p, regra):
    """Marca costura nas arestas em que regra(ponto a, ponto b, normal da face 1, normal da face 2) é verdade."""
    N, dono = [], {}
    for i, f in enumerate(p.F):
        q = p.V[list(f)]
        N.append(normaliza(np.cross(q[1] - q[0], q[2] - q[0])))
        for a, b in zip(f, f[1:] + f[:1]):
            dono.setdefault((min(a, b), max(a, b)), []).append(i)
    p.costura |= {e for e, d in dono.items() if len(d) == 2 and regra(p.V[e[0]], p.V[e[1]], N[d[0]], N[d[1]])}
    return p


def _objeto_cru(p):
    me = bpy.data.meshes.new(p.nome)
    me.from_pydata(p.V.tolist(), [], p.F)
    ob = bpy.data.objects.new(p.nome, me)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.update()
    return ob


def empurra(V, bvh, folga, so=None):
    """Tira os pontos de dentro de um corpo fechado: cada um fica a pelo menos `folga` da superfície."""
    V = np.array(V, float)
    for i in range(len(V)) if so is None else np.flatnonzero(so):
        co, n, _, d = bvh.find_nearest(Vector(V[i]))
        if co is None:
            continue
        s = (Vector(V[i]) - co).dot(n)
        if s < folga:
            V[i] = np.array(co + n * folga)
    return V


# ---------- pintura ----------
class Tela:
    """O que a tinta recebe: um valor por texel da peça.

    P posição, N normal, st os dois números livres da peça, ao sombra de contato (1 aberto, 0 fechado),
    px o tamanho de um texel em alturas do modelo (use para a borda das formas não serrilhar).
    A tinta devolve um dict: cor (n, 3) sRGB; rug e metal, número ou (n,); alt, relevo em alturas do modelo.
    """

    def __init__(self, P, N, st, ao, px):
        self.P, self.N, self.st, self.ao, self.px = P, N, st, ao, px
        self.x, self.y, self.z, self.s, self.t = P[:, 0], P[:, 1], P[:, 2], st[:, 0], st[:, 1]
        self.n = len(P)

    def cheia(self, c):
        return np.tile(hexa(c) if isinstance(c, str) else np.asarray(c, float), (self.n, 1))

    def dentro(self, d, macio=None):
        """1 onde a distância d é negativa, com borda de um texel (ou `macio`)."""
        m = macio or self.px * 1.2
        return suave(m, -m, d)


def pintura_base(c, cor, claro, escuro, luz=.35, sombra=.65, mancha=.02, freq=14):
    """Pintura de boneco igual para todas as peças: clareia para cima, escurece nas dobras, mancha leve."""
    h = lambda q: hexa(q) if isinstance(q, str) else np.asarray(q, float)
    r = mistura(c.cheia(cor), h(claro), luz * suave(-.15, .95, c.N[:, 2]))
    r = mistura(r, h(escuro), sombra * (1 - c.ao) ** 1.2)
    return r * (1 + mancha * ruido(c.P, freq))[:, None]


def raster(uv, tri, vals, tam):
    """Preenche a imagem com vals (por canto de triângulo) interpolados. Devolve máscara, imagem, triângulo."""
    T = uv[tri] * tam - .5
    nt = len(T)
    dono = np.full((tam, tam), -1, np.int32)
    img = np.zeros((tam, tam, vals.shape[2]), np.float32)
    lo = np.floor(T.min(1)).astype(int)
    hi = np.ceil(T.max(1)).astype(int)
    lado = (hi - lo).max(1) + 1
    a, b, c = T[:, 0], T[:, 1], T[:, 2]
    det = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (c[:, 0] - a[:, 0]) * (b[:, 1] - a[:, 1])
    ok = np.abs(det) > 1e-9
    k = 4
    while True:
        sel = np.flatnonzero(ok & (lado <= k) & (lado > (k // 2 if k > 4 else 0)))
        if len(sel):
            gx, gy = np.meshgrid(np.arange(k), np.arange(k))
            gx, gy = gx.ravel(), gy.ravel()
            passo = max(1, 2_000_000 // (k * k))
            for i in range(0, len(sel), passo):
                q = sel[i:i + passo]
                X, Y = lo[q, 0][:, None] + gx, lo[q, 1][:, None] + gy
                dx, dy = X - a[q, 0][:, None], Y - a[q, 1][:, None]
                w1 = (dx * (c[q, 1] - a[q, 1])[:, None] - dy * (c[q, 0] - a[q, 0])[:, None]) / det[q][:, None]
                w2 = (dy * (b[q, 0] - a[q, 0])[:, None] - dx * (b[q, 1] - a[q, 1])[:, None]) / det[q][:, None]
                w0 = 1 - w1 - w2
                fora = -.02
                m = (w0 >= fora) & (w1 >= fora) & (w2 >= fora) & (X >= 0) & (Y >= 0) & (X < tam) & (Y < tam)
                r, s = np.nonzero(m)
                W = np.stack([w0[r, s], w1[r, s], w2[r, s]], 1)
                img[Y[r, s], X[r, s]] = (vals[q[r]] * W[..., None]).sum(1)
                dono[Y[r, s], X[r, s]] = q[r]
        if k > tam * 2 or not (lado[ok] > k).any():
            break
        k *= 2
    return dono, img


def vizinho(mask, passos=8):
    """Para cada texel vazio até `passos` de uma ilha, o índice do texel pintado mais perto; -1 no resto."""
    t = mask.shape[1]
    q = np.where(mask, np.arange(mask.size, dtype=np.int32).reshape(mask.shape), -1)
    for _ in range(passos):
        novo = q.copy()
        for eixo in (0, 1):
            for lado in (1, -1):
                r = np.roll(q, lado, eixo)
                novo = np.where(novo < 0, r, novo)
        q = novo
    return q


def preenche(img, mask, perto=None):
    """Estende a cor para fora das ilhas: rente a elas vale o texel mais perto, senão a cor da ilha vizinha
    vaza na costura; longe, uma média em pirâmide, que só importa nas reduções da textura."""
    if perto is not None:
        img = np.where((perto >= 0)[..., None], img.reshape(-1, img.shape[2])[np.maximum(perto, 0)], 0)
        mask = perto >= 0
    niveis = [(img * mask[..., None], mask.astype(np.float32))]
    while niveis[-1][0].shape[0] > 1:
        a, w = niveis[-1]
        s = lambda q: q[0::2, 0::2] + q[1::2, 0::2] + q[0::2, 1::2] + q[1::2, 1::2]
        w2 = s(w)
        a2 = s(a) / np.maximum(w2, 1e-6)[..., None]
        niveis.append((a2 * (w2 > 0)[..., None], (w2 > 0).astype(np.float32)))
    r = niveis[-1][0]
    for a, w in niveis[-2::-1]:
        r = np.where(w[..., None] > 0, a, np.repeat(np.repeat(r, 2, 0), 2, 1))
    return r


# ---------- fotos ----------
VISTAS = {  # azimute, elevação, x do centro, z do centro, altura vista, (largura, altura) em pixels
    'frente': (0, 0, 0, .5, 1.12, (560, 740)), 'lado': (-90, 0, 0, .5, 1.12, (560, 740)), 'costas': (180, 0, 0, .5, 1.12, (560, 740)),
    'esq': (90, 0, 0, .5, 1.12, (560, 740)), '34': (35, 8, 0, .5, 1.12, (560, 740)), '34d': (-35, 8, 0, .5, 1.12, (560, 740)), '34c': (145, 8, 0, .5, 1.12, (560, 740)),
    'rosto': (0, 0, 0, .74, .5, (720, 720)), 'rosto34': (35, 5, 0, .74, .5, (720, 720)), 'rosto34d': (-35, 5, 0, .74, .5, (720, 720)), 'rostolado': (-90, 0, 0, .76, .5, (720, 720)),
    'cima': (20, 55, 0, .62, 1.0, (640, 640)), 'jogo': (25, 40, 0, .5, 1.25, (420, 560)),
}


def cena_foto(motor='BLENDER_EEVEE'):
    sc = bpy.context.scene
    w = bpy.data.worlds.new('w')
    sc.world = w
    w.use_nodes = True
    for n in w.node_tree.nodes:
        if n.type == 'BACKGROUND':
            n.inputs[0].default_value, n.inputs[1].default_value = (.75, .78, .82, 1), .75
    for rot, e in (((50, 0, -35), 2.2), ((60, 0, 140), .8)):
        l = bpy.data.lights.new('sol', 'SUN')
        l.energy, l.angle = e, .3
        o = bpy.data.objects.new('sol', l)
        o.rotation_euler = [math.radians(a) for a in rot]
        sc.collection.objects.link(o)
    sc.view_settings.view_transform = 'Standard'
    sc.render.engine = motor
    c = bpy.data.cameras.new('cam')
    c.type = 'ORTHO'
    o = bpy.data.objects.new('cam', c)
    sc.collection.objects.link(o)
    sc.camera = o
    return o


def foto(cam, caminho, v):
    az, el, cx, cz, alt, res = v
    a, e = math.radians(az), math.radians(el)
    f = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    d = Vector((math.cos(a), math.sin(a), 0))
    cam.location = Vector((0, 0, cz)) + d * cx + f * 5
    cam.rotation_euler = (-f).to_track_quat('-Z', 'Y').to_euler()
    cam.data.ortho_scale = alt * max(1, res[0] / res[1])
    r = bpy.context.scene.render
    r.resolution_x, r.resolution_y, r.filepath = *res, caminho
    r.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)


def ler_png(c, mascara=False):
    """Cor de 0 a 1. Com mascara, devolve também a transparência; a cor vem sem multiplicar por ela."""
    import OpenImageIO as oiio
    cfg = oiio.ImageSpec()
    cfg['oiio:UnassociatedAlpha'] = 1
    a = oiio.ImageInput.open(c, cfg).read_image('float')
    a = a if a.ndim == 3 else a[..., None]
    return (a[..., :3], a[..., 3]) if mascara else a[..., :3]


def salvar_png(c, a):
    import OpenImageIO as oiio
    a = np.clip(a, 0, 1).astype(np.float32)
    o = oiio.ImageOutput.create(c)
    o.open(c, oiio.ImageSpec(a.shape[1], a.shape[0], a.shape[2], 'uint8'))
    o.write_image(a.copy())
    o.close()
