"""Roupa que passa por cima dos ombros: xale, capa, gola do capuz e alças copiam o peso do corpo e da manga que estão embaixo delas."""
import numpy as np
from mathutils import Vector
from mathutils.kdtree import KDTree

# peça -> (de quais peças copia, quanto do braço ela acompanha)
COPIA = {
    'xale': (('corpo_sueter', 'manga_sueter_E', 'manga_sueter_D'), 1.),
    'capuz_gola': (('corpo_sueter', 'manga_sueter_E', 'manga_sueter_D'), 1.),
    'capa': (('corpo_sueter', 'manga_sueter_E', 'manga_sueter_D'), .85),
    'cachecol_ponta': (('corpo_sueter',), 1.),
    'bolsa_alca': (('corpo_sueter',), 1.),
    'alca': (('corpo_avental',), 1.),
}


def ajustar(k, me, pc, nomes):
    ossos = list(k.w)
    W = np.stack([k.w[o] for o in ossos], 1)
    W /= np.maximum(W.sum(1, keepdims=True), 1e-9)
    dos_bracos = np.array([o[:-2] in ('ombro', 'braco', 'antebraco', 'mao') for o in ossos])
    de_pano = np.array([o.startswith('saia') for o in ossos])
    peito, quadril = ossos.index('peito'), ossos.index('quadril')
    todos = np.zeros(len(pc), bool)
    for i, n in enumerate(nomes):
        chave = max((c for c in COPIA if n == c or n.startswith(c + '_')), key=len, default=None)
        if chave is None or (chave == 'bolsa_alca') != n.startswith('bolsa_alca'):
            continue
        fontes, quanto = COPIA[chave]
        src = np.flatnonzero(np.isin(pc, [nomes.index(f) for f in fontes]))
        arv = KDTree(len(src))
        for a, j in enumerate(src):
            arv.insert(Vector(k.p[j]), int(j))
        arv.balance()
        for v in np.flatnonzero(pc == i):
            r = arv.find_n(Vector(k.p[v]), 8)
            p = np.array([1 / (d + .004) ** 2 for _, _, d in r])
            w = (W[[j for _, j, _ in r]] * p[:, None]).sum(0) / p.sum()
            # Abaixo do sovaco a capa pende das costas, e não do braço.
            f = quanto * (np.clip((k.p[v, 2] - .47) / .06, 0, 1) if chave == 'capa' else 1.)
            tira = w[dos_bracos] * (1 - f)
            w[dos_bracos] -= tira
            w[peito] += tira.sum()
            s = w[de_pano].sum()
            w[de_pano] = 0
            w[quadril] += s
            W[v] = w
        todos |= pc == i
    for j, o in enumerate(ossos):
        k.w[o] = W[:, j]
    k.alisar(todos, 4)
    # Empate entre pesos iguais deixaria cinco ossos num ponto: desempata pela ordem.
    for j, o in enumerate(ossos):
        k.w[o] = np.where(k.w[o] > 0, k.w[o] * (1 - 1e-5 * j), 0)
