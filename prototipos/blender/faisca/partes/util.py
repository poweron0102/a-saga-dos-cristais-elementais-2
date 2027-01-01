"""Ferramentas comuns às partes da Faísca: corte de UV por região, tufo de pelo e a tinta do pelo."""
import hashlib

from atelie import *
import medidas as M


def rotula(p, f):
    """Corta a UV entre faces de rótulo diferente. f(centro, normal) devolve um número por face."""
    c = np.array([p.V[list(q)].mean(0) for q in p.F])
    n = normaliza(np.array([np.cross(p.V[q[1]] - p.V[q[0]], p.V[q[2]] - p.V[q[0]]) for q in p.F]))
    r = np.asarray(f(c, n)).astype(int)
    dono = {}
    for i, q in enumerate(p.F):
        for a, b in zip(q, q[1:] + q[:1]):
            dono.setdefault((min(a, b), max(a, b)), []).append(r[i])
    p.costura = {e for e, d in dono.items() if len(d) == 2 and d[0] != d[1]}
    return p


def tufo(P, pts, raios, chato=1., cima=None):
    """Distância até uma mecha gorda que passa por pts; raios em cada ponto. chato < 1 achata na direção cima."""
    pts = np.asarray(pts, float)
    n = max(5, 2 * len(pts))
    q = trilha(pts, n)
    s = np.linspace(0, 1, n)
    r = curva(np.linspace(0, 1, len(raios)), raios)(s)
    if chato != 1.:
        c = normaliza(cima)
        estica = lambda X: X + ((X @ c) * (1 / chato - 1))[..., None] * c
        P, q = estica(P), estica(q)
    d = np.min([capsula(P, a, b, u, v) for a, b, u, v in zip(q, q[1:], r, r[1:])], 0)
    return d * (chato if chato < 1 else 1)


def soma(d, P, pts, raios, k, chato=1., cima=None):
    """Funde um tufo no volume d, fazendo a conta só perto dele."""
    q, m = np.asarray(pts, float), max(raios) + 4 * k + .012
    i = np.flatnonzero(((P > q.min(0) - m) & (P < q.max(0) + m)).all(1))
    d[i] = smin(d[i], tufo(P[i], pts, raios, chato, cima), k)
    return d


def guarda(arquivo, nome, faz):
    """Malha de volume guardada na pasta de saída: só refaz quando o código antes de `# pintura` ou as ferramentas mudam."""
    fonte = open(arquivo, encoding='utf-8').read().split('# ---------- pintura')[0] + open(__file__, encoding='utf-8').read().split('\ndef pelo')[0]
    c = os.path.join(sys.argv[sys.argv.index('--') + 2], f'.{nome}_{hashlib.md5(fonte.encode()).hexdigest()[:12]}.npz')
    if not os.path.exists(c):
        p = faz()
        # A redução às vezes deixa uma aba sem volume: duas faces de costas uma para a outra, com os mesmos pontos.
        vezes = {}
        for f in p.F:
            vezes[frozenset(f)] = vezes.get(frozenset(f), 0) + 1
        p.F = [f for f in p.F if vezes[frozenset(f)] == 1]
        p.alisar(1, .30)
        np.savez(c, V=p.V, F=np.array([(*f, -1)[:4] for f in p.F]))
    q = np.load(c)
    return Peca(nome, q['V'], [tuple(i for i in f if i >= 0) for f in q['F'].tolist()])


def pelo(c, luz=.30, sombra=.45):
    return pintura_base(c, M.COR['pelo'], M.COR['pelo_claro'], M.COR['pelo_escuro'], luz=luz, sombra=sombra, mancha=.012)


def azul(c, luz=.18, sombra=.5):
    return pintura_base(c, M.COR['azul'], M.COR['azul_claro'], M.COR['azul_escuro'], luz=luz, sombra=sombra, mancha=.012)


def branco(c, luz=.5, sombra=.55):
    return pintura_base(c, M.COR['branco'], M.COR['branco_claro'], M.COR['branco_escuro'], luz=luz, sombra=sombra, mancha=.006)
