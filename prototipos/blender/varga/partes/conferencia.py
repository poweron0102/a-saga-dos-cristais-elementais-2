"""Mede se o que balança ou se mexe atravessa o resto. Não cria peça: rode com `--partes conferencia --barro --vistas ""`."""
from atelie import *


def fundura(p, q):
    """Pontos de p dentro da peça fechada q e o mais fundo deles."""
    b, pior, n = q.bvh(), 0., 0
    lo, hi = q.V.min(0), q.V.max(0)
    for v in p.V[((p.V > lo) & (p.V < hi)).all(1)]:
        cruza, o, d = 0, Vector(v), Vector((.31, .87, .38)).normalized()
        while (h := b.ray_cast(o, d))[0] is not None:
            cruza, o = cruza + 1, h[0] + d * 1e-5
        if cruza % 2:
            n, pior = n + 1, max(pior, b.find_nearest(Vector(v))[3])
    return n, pior


def construir():
    import importlib
    ps = {p.nome: p for n in ('rosto', 'cabelo', 'tronco', 'chapas', 'capa', 'pernas', 'maos') for p in importlib.import_module('partes.' + n).construir()}
    capa = ps['capa']
    # Folga entre o direito e o avesso da capa, em 45 pontos de cada face do avesso.
    marca = capa.st[np.cumsum([0] + [len(f) for f in capa.F])[:-1], 0] >= 1000
    direito = BVHTree.FromPolygons([tuple(v) for v in capa.V], [f for f, a in zip(capa.F, marca) if not a])
    ruins, menor, onde = 0, 1., []
    for f, a in zip(capa.F, marca):
        if a:
            q = capa.V[list(f)]
            for c in [(q[0] * i + q[1] * j + q[2] * (8 - i - j)) / 8 for i in range(9) for j in range(9 - i)]:
                o, n, _, d = direito.find_nearest(Vector(c))
                s = -(Vector(c) - o).dot(n)
                if d > .0005:
                    ruins, menor = ruins + (s < .0015), min(menor, s)
                    if s < .0015: onde.append((round(s, 4), *np.round(c, 3).tolist()))
    print(f'  capa x avesso: {ruins} pontos com menos de 0,0015 de folga; a menor é {menor:.4f}', *(sorted(onde)[:3] if menor < 0 else []))
    for n, p in ps.items():
        if n == 'capa' or n.startswith('rosto'):
            continue
        a, b = fundura(p, capa), fundura(capa, p) if n in ('ombreira_E', 'ombreira_D', 'manga_E', 'bota_E', 'mao_E', 'escarcela_E') or n.startswith(('mecha', 'cabelo')) else (0, 0)
        if a[0] or b[0]:
            print(f'  capa x {n}: {a[0]} pontos dentro, até {a[1]:.4f}; {b[0]} da capa dentro dela, até {b[1]:.4f}')
    for n, p in ps.items():
        if n.startswith(('mecha', 'cabelo_massa')):
            for q in ('ombreira_E', 'ombreira_crista_E', 'ombreira_D', 'ombreira_crista_D', 'gorjal', 'gola'):
                a, b = fundura(p, ps[q]), fundura(ps[q], p)
                if a[0] or b[0]:
                    print(f'  {n} x {q}: {a[0]} até {a[1]:.4f}; {b[0]} até {b[1]:.4f}')
    for a_, b_ in (('mao_E', 'bracadeira_E'), ('mao_E', 'escarcela_E'), ('manga_E', 'ombreira_baixa_E'), ('manga_E', 'bracadeira_placa_E'), ('calca', 'escarcela_E'), ('calca', 'escarcela_baixa_E')):
        print(f'  {a_} x {b_}: {fundura(ps[a_], ps[b_])}')
    return [ps['pescoco']]
