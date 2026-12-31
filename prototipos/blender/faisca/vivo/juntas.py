"""Juntas da Faísca, em alturas dela: frente em -Y, lado E em +X. Só o lado E está escrito; o D é espelho."""
TRONCO = [('quadril', (0, .100, .250), 'raiz'), ('coluna', (0, .030, .262), 'quadril'), ('peito', (0, -.045, .268), 'coluna'), ('pescoco', (0, -.115, .300), 'peito'), ('cabeca', (0, -.135, .365), 'pescoco')]
TOPO = (0, -.150, .790)
PARES = [  # nome, cabeça, cauda, pai
    ('coxa', (.0930, .0850, .2100), (.0950, .0600, .1250), 'quadril'), ('canela', (.0950, .0600, .1250), (.0945, .1180, .0600), 'coxa'), ('pe', (.0945, .1180, .0600), (.0930, .0400, .0150), 'canela'),
    ('braco', (.0830, -.1120, .2150), (.0830, -.0985, .1350), 'peito'), ('antebraco', (.0830, -.0985, .1350), (.0815, -.1240, .0600), 'braco'), ('mao', (.0815, -.1240, .0600), (.0845, -.2050, .0150), 'antebraco'),
    ('orelha1', (.1650, -.1100, .6900), (.2250, -.1150, .8300), 'cabeca'), ('orelha2', (.2250, -.1150, .8300), (.2630, -.1340, 1.), 'orelha1')]
CAUDA = [(0, .120, .285), (0, .200, .310), (0, .270, .375), (0, .325, .465), (0, .356, .585), (0, .340, .738)]
TUFO = [(0, -.200, .290), (0, -.235, .215), (0, -.195, .140)]


def lista(cfg=None):
    """[(nome, cabeça, cauda, pai)], na forma que a skill usa."""
    r = [('raiz', (0, 0, 0), (0, 0, .08), None)]
    fins = [q[1] for q in TRONCO[1:]] + [TOPO]
    r += [(n, a, b, pai) for (n, a, pai), b in zip(TRONCO, fins)]
    for n, a, b, pai in PARES:
        for s, k in (('E', 1), ('D', -1)):
            r.append((f'{n}_{s}', (a[0] * k, *a[1:]), (b[0] * k, *b[1:]), pai if pai in ('peito', 'quadril', 'cabeca') else f'{pai}_{s}'))
    for nome, pts, pai in (('cauda', CAUDA, 'quadril'), ('tufo', TUFO, 'peito')):
        for i, (a, b) in enumerate(zip(pts, pts[1:]), 1):
            r.append((f'{nome}{i}', a, b, pai))
            pai = f'{nome}{i}'
    return r
