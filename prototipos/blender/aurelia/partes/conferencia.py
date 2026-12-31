"""Mede folga e atravessamento entre as camadas. Não cria peça: rode com `--partes conferencia --barro --vistas ""`."""
from atelie import *
import importlib

import medidas as M


def dentro(p, q, fundo_max=.030):
    """Pontos de p dentro da peça fechada q (até fundo_max) e o mais fundo deles, com o lugar."""
    b, pior, n, onde = q.bvh(), 0., 0, None
    lo, hi = q.V.min(0), q.V.max(0)
    for v in p.V[((p.V > lo) & (p.V < hi)).all(1)]:
        cruza, o, d = 0, Vector(v), Vector((.31, .87, .38)).normalized()
        while (h := b.ray_cast(o, d))[0] is not None:
            cruza, o = cruza + 1, h[0] + d * 1e-5
        if cruza % 2:
            n += 1
            f = b.find_nearest(Vector(v))[3]
            if f > pior:
                pior, onde = f, np.round(v, 3).tolist()
    return n, round(pior, 4), onde


def folga(p, q, faixa):
    """Menor distância dos pontos de p até q, só na faixa de altura dada."""
    b = q.bvh()
    d = [(b.find_nearest(Vector(v))[3], np.round(v, 3).tolist()) for v in p.V if faixa[0] < v[2] < faixa[1]]
    return min(d) if d else None


def construir():
    ps = {p.nome: p for n in M.PARTES for p in importlib.import_module('partes.' + n).construir()}
    pares = [(a, b) for a in ps if a.startswith(('mecha', 'cabelo_costas')) for b in ('manto', 'manto_manga_D', 'ombreira_E', 'ombreira_crista_E', 'bracal_E', 'bracadeira_placa_E', 'malha_E', 'mao_E', 'mao_D', 'gola', 'peitoral', 'peitoral_espiral', 'manto_broche', 'colo')]
    pares += [('manto', b) for b in ('peitoral', 'saia', 'ombreira_E', 'bracal_E', 'bracadeira_E', 'bracadeira_placa_E', 'malha_E', 'gola', 'colo', 'mao_E', 'mao_D', 'bota_E')]
    pares += [('manto_manga_D', b) for b in ('peitoral', 'saia', 'mao_D')] + [('saia', b) for b in ('perna_E', 'bota_E', 'peitoral')] + [('ombreira_E', b) for b in ('gola', 'bracal_E', 'peitoral')] + [('perna_E', 'saia'), ('mao_E', 'bracadeira_E')]
    for a, b in pares:
        r, s = dentro(ps[a], ps[b]), dentro(ps[b], ps[a])
        if r[0] or s[0]:
            print(f'  {a} em {b}: {r}   ao contrário: {s}')
    for a, b, f in (('cabelo_costas', 'manto', (.28, .55)), ('manto', 'saia', (.04, .36)), ('manto_manga_D', 'saia', (.27, .36))):
        print(f'  folga {a} e {b}: {folga(ps[a], ps[b], f)}')
    return [ps['pescoco']]
