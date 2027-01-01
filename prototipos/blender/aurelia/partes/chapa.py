"""Chapa grossa com borda em relevo, a peça de que a armadura toda é feita (o manto também), e as tintas que mais de uma parte usa."""
from atelie import *
import medidas as M

BORDA = np.array([0, .0020, .0062, .0084])         # distâncias da beira: quina, começo e fim do friso, volta ao campo


def malha_plana(lu, lv, nu, nv, raio, borda=BORDA):
    """Linhas (u, v) em comprimento, com os cantos arredondados. Devolve u, v e a distância até a beira."""
    def linhas(l, n):
        return np.r_[borda, np.linspace(borda[-1], l - borda[-1], n + 2)[1:-1], l - borda[::-1]]
    a, b = np.meshgrid(linhas(lu, nu), linhas(lv, nv), indexing='ij')
    d = np.minimum(np.minimum(a, lu - a), np.minimum(b, lv - b))
    da, db = np.minimum(a, lu - a), np.minimum(b, lv - b)
    canto = (da < raio) & (db < raio)
    m = np.minimum(da, db)
    q = np.stack([raio - da, raio - db], -1) / np.maximum(raio - m, 1e-9)[..., None]
    q = q / np.maximum(np.linalg.norm(q, axis=-1, keepdims=True), 1e-9)
    na, nb = raio - (raio - m) * q[..., 0], raio - (raio - m) * q[..., 1]
    a2 = np.where(canto, np.where(a < lu / 2, na, lu - na), a)
    b2 = np.where(canto, np.where(b < lv / 2, nb, lv - nb), b)
    return a2 / lu, b2 / lv, d


def placa(nome, S, nu, nv, fora, esp=.006, friso=.0022, raio=.012, borda=BORDA, alisa=0, avesso_fino=False, **k):
    """S(u, v), de 0 a 1, dá a superfície. fora: um ponto do lado de dentro, para saber para onde a chapa olha.

    st: distância da beira em milésimos; mais 1000 no avesso."""
    g = np.linspace(0, 1, 24)
    q = S(np.full(24, .5), g), S(g, np.full(24, .5))
    lv, lu = (np.linalg.norm(np.diff(x, axis=0), axis=1).sum() for x in q)
    u, v, d = malha_plana(lu, lv, nu, nv, raio, np.asarray(borda))
    P, h = S(u, v), 2e-3
    du = S(np.minimum(u + h, 1), v) - S(np.maximum(u - h, 0), v)
    dv = S(u, np.minimum(v + h, 1)) - S(u, np.maximum(v - h, 0))
    N = normaliza(np.cross(du, dv))
    if (N * (P - np.asarray(fora))).sum(-1).mean() < 0:
        N = -N
    for _ in range(alisa):                   # num vinco do pano, normal brusca faz o avesso furar o direito
        q = np.pad(N, [(1, 1), (1, 1), (0, 0)], mode='edge')
        N = normaliza(2 * N + q[:-2, 1:-1] + q[2:, 1:-1] + q[1:-1, :-2] + q[1:-1, 2:])
    b = np.asarray(borda)
    alto = np.interp(d, [b[0], b[1], b[2], b[3]], [-.0015, friso, friso, 0])
    A = P + N * alto[..., None]
    B = P - N * np.broadcast_to(esp(d) if callable(esp) else esp, d.shape)[..., None]       # esp pode mudar com a distância da beira
    m, n = d.shape
    I = np.arange(m * n).reshape(m, n)
    J = I + m * n
    beira = d <= 1e-9
    # No avesso as linhas do friso se juntam numa só: ninguém vê, e a chapa gasta menos.
    ci, cj = np.arange(m) if avesso_fino else np.clip(np.arange(m), 3, m - 4), np.clip(np.arange(n), 3, n - 4)
    J = J[ci][:, cj]
    J[beira] = I[beira]
    F, st = [], []
    for G, x in ((I, 0), (J, 1)):
        for i in range(m - 1):
            for j in range(n - 1):
                q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                # Direito e avesso partidos na mesma diagonal: com diagonais trocadas, um fura o outro onde a chapa torce.
                # Ela aponta para o canto mais perto, senão no canto os dois lados teriam a mesma face.
                q = q if (2 * i < m - 1) == (2 * j < n - 1) else q[1:] + q[:1]
                for f in ((q[0], q[1], q[2]), (q[0], q[2], q[3])):
                    f = f[::-1] if x else f
                    if len({int(G[c]) for c in f}) == 3:
                        F.append(tuple(int(G[c]) for c in f))
                        st += [(d[c] * 1000 + 1000 * x, v[c]) for c in f]
    anel = [*I[0], *I[1:, -1], *I[-1, -2::-1], *I[-2:0:-1, 0]]
    p = Peca(nome, np.vstack([A.reshape(-1, 3), B.reshape(-1, 3)]), F, np.array(st), list(zip(anel, anel[1:] + anel[:1])), **k)
    return p.para_fora().sem_soltos()


def sem_tampa_solta(p, n, coluna=3):
    """Prende cada tampa de um loft de n colunas ao tubo por uma aresta só. Solta, ela vira ilha minúscula na textura, e o encaixe a põe em cima das outras."""
    p.costura = {(a, b) for a, b in p.costura if a // n != b // n or (a % n, b % n) != (coluna, coluna + 1)}
    return p


def arcos(vs, linhas):
    """Superfície que passa por várias curvas: linhas[i] são os pontos da curva em v = vs[i]."""
    n = 60
    L = np.stack([trilha(l, n) for l in linhas])
    t = np.linspace(0, 1, n)
    f = curva(vs, L.reshape(len(vs), -1))

    def S(u, v):
        u, v = np.asarray(u, float), np.asarray(v, float)
        q = f(v).reshape(*v.shape, n, 3)
        k = np.clip(u, 0, 1) * (n - 1)
        i = np.minimum(k.astype(int), n - 2)
        w = (k - i)[..., None]
        a = np.take_along_axis(q, i[..., None, None], -2)[..., 0, :]
        b = np.take_along_axis(q, i[..., None, None] + 1, -2)[..., 0, :]
        return a + (b - a) * w
    return S


# ---------- tintas ----------
def ouro(c, claro=0., sulco=0.):
    """Ouro liso: base da ficha, mais claro em cima e no friso, mais escuro nas emendas."""
    r = pintura_base(c, M.COR['ouro'], M.COR['ouro_claro'], M.COR['ouro_escuro'], luz=.45, sombra=.60, mancha=.02, freq=16)
    r = mistura(r, hexa(M.COR['ouro_escuro']), .22 * suave(-.1, -.9, c.N[:, 2]))
    r = mistura(r, hexa(M.COR['ouro_claro']), np.clip(claro, 0, 1) * .60)
    r = mistura(r, hexa(M.COR['ouro_escuro']) * .9, np.clip(sulco, 0, 1) * .75)
    return dict(cor=r, rug=M.RUG['metal'] - .05 * np.clip(claro, 0, 1) + .10 * np.clip(sulco, 0, 1), metal=1., alt=-.0010 * np.clip(sulco, 0, 1))


def tinta_placa(c):
    d = c.s % 1000
    r = ouro(c, suave(7.4, 5.6, d), np.exp(-((d - 8.6) / 1.1) ** 2) * .8)
    r['cor'] = mistura(r['cor'], hexa(M.COR['ouro_escuro']) * .55, .7 * (c.s >= 1000))
    return r


def pano(c, nome, extra_claro=0., extra_escuro=0., luz=.5, escuro=True):
    """escuro: compensa a luz do jogo, que esbranquiça pano escuro."""
    k = M.COR
    fem = nome + ('_clara' if nome + '_clara' in k else '_claro'), nome + ('_escura' if nome + '_escura' in k else '_escuro')
    r = pintura_base(c, k[nome], k[fem[0]], k[fem[1]], luz=luz, sombra=.75)
    r = mistura(r, hexa(k[fem[0]]), np.clip(extra_claro, 0, 1))
    r = mistura(r, hexa(k[fem[1]]), np.clip(extra_escuro, 0, 1))
    return dict(cor=r * (M.PANO_CLAREIA if escuro else 1), rug=M.RUG['pano'], metal=M.PANO_METAL if escuro else 0.)
