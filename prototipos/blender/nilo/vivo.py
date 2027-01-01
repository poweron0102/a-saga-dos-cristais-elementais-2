"""O rosto do Nilo no expressoes.py: o que é só dele.

O olho é um botão escuro que salta da pele, sem branco, íris nem cílio. Por isso:
- quando a pálpebra desce, o botão se achata e recua junto, senão furaria a pele no meio do caminho;
- a linha do olho fechado é uma tira escura (`risco`), que com o olho aberto fica escondida atrás do botão;
- olhar para os lados e abrir mais ou menos movem o botão inteiro, com a pele em volta.
O bigode sobe e desce um pouco com a boca.
"""
import numpy as np

ROSTO = dict(
    desce=(.965, .58, .20),       # o anel junto da beira desce quase inteiro: a tinta escura da beira não estica
    bojo=.0052, fecha=.24, sobr=.80,
)
ACHATA = .0046                    # quanto o botão fica atrás da beira com o olho fechado
RISCO = dict(n=17, meia=.0022, grossa=.0011, sobra=.0012)       # tira do olho fechado: pontos, meia altura, meia espessura, quanto passa dos cantos
PESO_ANEL = (1., .80, .55, .25, 0.)        # quanto cada anel da pálpebra acompanha o botão no olhar


# ---------- a tira escura do olho fechado ----------
def _arco_escondido(m, t):
    """Com o olho aberto: rente às costas do botão, no alto dele. t de 0 (canto de dentro) a 1."""
    O, R = m.M.OLHO, m.R
    f = np.radians(170 - 160 * t)
    x, z = O['x'] + O['rx'] * .86 * np.cos(f), O['z'] + O['rz'] * .86 * np.sin(f)
    return np.stack([x, R.fundo_olho(x, z) + .0022, z], 1)


def _secao(C, larg, grossa):
    """Quatro pontos em volta de cada ponto da linha: em cima, na frente, embaixo, atrás."""
    d = np.gradient(C[:, [0, 2]], axis=0)
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
    cima = np.stack([-d[:, 1], 0 * d[:, 0], d[:, 0]], 1)
    y = np.array((0, 1., 0))
    return np.stack([C + cima * larg[:, None], C - y * grossa[:, None], C - cima * larg[:, None], C + y * grossa[:, None]], 1)


def _larguras(t):
    k = np.clip(1 - (2 * t - 1) ** 4, 0, 1) ** .6
    return RISCO['meia'] * (.18 + .82 * k), RISCO['grossa'] * (.35 + .65 * k)


def limpar(m):
    """Acrescenta as duas tiras à malha, com a cor escura do próprio botão."""
    import bmesh
    me, n = m.me, RISCO['n']
    t = np.linspace(0, 1, n)
    S = _secao(_arco_escondido(m, t), *(v * .6 for v in _larguras(t)))
    bm = bmesh.new()
    bm.from_mesh(me)
    uvl, pc = bm.loops.layers.uv.active, bm.verts.layers.int['peca']
    nomes = list(m.ob['pecas'])
    # Um pedacinho escuro do botão, longe do brilho: a parte de cima dele, do lado de fora do brilho.
    olho = nomes.index('olho_E')
    alvo = np.array((m.M.OLHO['x'] + .0085, m.M.OLHO['z'] + .0060))
    bm.verts.ensure_lookup_table()
    v = min((v for v in bm.verts if v[pc] == olho), key=lambda v: (v.co.x - alvo[0]) ** 2 + (v.co.z - alvo[1]) ** 2)
    u0 = v.link_loops[0][uvl].uv.copy()
    for lado, nome in ((1, 'risco_E'), (-1, 'risco_D')):
        nomes.append(nome)
        vs = []
        for q in S:
            linha = []
            for p in q:
                w = bm.verts.new((p[0] * lado, p[1], p[2]))
                w[pc] = len(nomes) - 1
                linha.append(w)
            vs.append(linha)

        def face(ps, uvs):
            if lado < 0:
                ps, uvs = ps[::-1], uvs[::-1]
            f = bm.faces.new(ps)
            f.smooth, f.material_index = True, 0
            for l, (a, b) in zip(f.loops, uvs):
                l[uvl].uv = (u0.x + (a - .5) * .0022, u0.y + (b - .5) * .0022)
        for i in range(n - 1):
            for j in range(4):
                k = (j + 1) % 4
                face([vs[i][j], vs[i][k], vs[i + 1][k], vs[i + 1][j]], [(t[i], j / 4), (t[i], (j + 1) / 4), (t[i + 1], (j + 1) / 4), (t[i + 1], j / 4)])
        face(vs[0][::-1], [(0, 1), (0, .66), (0, .33), (0, 0)][::1])
        face(vs[-1], [(1, 0), (1, .33), (1, .66), (1, 1)])
    bm.to_mesh(me)
    bm.free()
    m.ob['pecas'] = nomes
    m.NOMES = nomes
    m.P0 = np.array([v.co[:] for v in me.vertices])
    m.peca0 = np.array([d.value for d in me.attributes['peca'].data])


# ---------- olhos ----------
class Botao:
    def __init__(self, m):
        self.m, self.o = m, m.OL
        o, O = self.o, m.M.OLHO
        self.globo = m.da('olho_E', m.PC) | m.da('olho_D', m.PC)
        self.risco = m.da('risco_E', m.PC) | m.da('risco_D', m.PC)
        self.k = np.minimum(o.r, 1.05) ** 2
        self.peso = np.where(self.globo | self.risco, 1., 0.)
        s = o.no_bloco
        self.peso[s] = np.interp(o.t[s], [0, *m.R.PALPEBRA, 1], PESO_ANEL)
        self.peso[o.borda] = 1
        self.c = np.array((O['x'], O['z']))
        # Inclinação do rosto debaixo do botão: ele anda duro nesse plano, sem copiar cada relevo da pele.
        x, z = m.R.contorno_olho(np.linspace(0, 2 * np.pi, 48, endpoint=False))
        self.incl = np.linalg.lstsq(np.stack([x, z, x * 0 + 1], 1), self.pele_y(x, z), rcond=None)[0][:2]
        self.duro = np.clip((self.peso - PESO_ANEL[2]) / (1 - PESO_ANEL[2]), 0, 1)

    def pele_y(self, x, z):
        R = self.m.R
        return R.pele(R.angulo(x, z), z)[..., 1]

    def fechar(self, cima, baixo, quanto, lados=(1, -1)):
        """A pálpebra de sempre, mais o botão que se achata (quanto, de 0 a 1) e a tira que acompanha a beira de cima."""
        m, o = self.m, self.o
        c = lambda v: None if v is None else (lambda x: np.interp(x, o.X, v))
        d = o.palpebra(c(cima), c(baixo), lados=lados)
        vale = np.isin(o.lado, lados)
        g = self.globo & vale
        d[g, 1] += quanto * (ACHATA - m.R.OLHO_FUNDO + m.R.OLHO_BOJO * (1 - self.k[g]))
        # A tira deita na beira da pálpebra de cima, um tico à frente da pele.
        t = np.linspace(0, 1, RISCO['n'])
        s = RISCO['sobra'] * quanto
        x = np.interp(t, [0, 1], [o.X[0] - s, o.X[-1] + s])
        z = np.interp(x, o.X, cima)
        # Fora dos cantos a linha continua na mesma direção.
        for i, f, passo in ((0, 6, -1), (-1, -7, 1)):
            incl = (cima[f] - cima[i]) / (o.X[f] - o.X[i])
            z = np.where(x * passo > o.X[i] * passo, cima[i] + np.clip(incl, -.8, .8) * (x - o.X[i]), z)
        y = o.tampa(x, z) - .0007
        y = np.minimum(y, self.pele_y(x, z) - .0004)
        S = _secao(np.stack([x, y, z], 1), *_larguras(t)).reshape(-1, 3)
        for nome, lado in (('risco_E', 1), ('risco_D', -1)):
            if lado in lados:
                q = m.da(nome, m.PC)
                d[q] = S * (lado, 1, 1) - o.Q[q]
        return d

    def mover(self, dx=0., dz=0., sx=1., sz=1.):
        """O botão inteiro anda ou muda de tamanho sobre o rosto, e os anéis da pálpebra vão junto."""
        o, w = self.o, self.peso
        s = w > 0
        x, z, lado = o.q[s, 0], o.q[s, 2], o.lado[s]
        nx = x + w[s] * (dx * lado + (x - self.c[0]) * (sx - 1))
        nz = z + w[s] * (dz + (z - self.c[1]) * (sz - 1))
        d = np.zeros_like(o.Q)
        d[s, 0], d[s, 2] = (nx - x) * lado, nz - z
        plano = (nx - x) * self.incl[0] + (nz - z) * self.incl[1]
        d[s, 1] = plano + (self.pele_y(nx, nz) - self.pele_y(x, z) - plano) * (1 - self.duro[s])
        return d


# ---------- bigode ----------
# Por forma da boca: quanto sobe o meio, quanto sobe a ponta (E, D), quanto vem para a frente e quanto estreita.
BIGODE = {
    'fala_A': (.0018, -.0030, -.0030, 0, 1.), 'fala_E': (.0012, .0014, .0014, 0, 1.), 'fala_I': (.0008, .0030, .0030, 0, 1.01), 'fala_O': (.0010, -.0026, -.0026, .0020, .965), 'fala_U': (.0004, -.0016, -.0016, .0034, .945),
    'boca_sorriso': (.0004, .0052, .0052, 0, 1.01), 'boca_sorrisao': (.0014, .0066, .0066, 0, 1.02), 'boca_riso': (.0026, .0074, .0074, 0, 1.02), 'boca_triste': (-.0004, -.0050, -.0050, 0, .99),
    'boca_grito': (.0026, -.0052, -.0052, 0, .98), 'boca_dentes': (.0022, .0026, .0026, 0, 1.01), 'boca_bico': (.0004, -.0010, -.0010, .0026, .955), 'boca_torta': (.0004, .0056, -.0010, 0, 1.)}


def _bigode(m, p, dc, de, dd, frente, estreita):
    R, base = m.R, m.fechada
    q = np.isin(m.PC, [m.NOMES.index(n) for n in ('bigode_E', 'bigode_D')])
    a = base[q]
    t = np.clip(np.abs(a[:, 0]) / .115, 0, 1)
    ponta = np.where(a[:, 0] > 0, de, dd)
    n = a.copy()
    n[:, 0] *= 1 + (estreita - 1) * t
    n[:, 2] += dc * (1 - t) ** 2 + ponta * t ** 1.5
    y = lambda v: R._base(R.angulo(np.abs(v[:, 0]), v[:, 2]), v[:, 2])[:, 1]
    n[:, 1] += y(n) - y(a) - frente * (1 - .5 * t)
    p[q] = n


def formas(m, olhos, boca):
    o, b = m.OL, Botao(m)
    U, L, X = o.U, o.L, o.X
    t = np.clip((X - X[0]) / (X[-1] - X[0]), 0, 1)
    arco = np.clip(1 - ((X - (X[0] + X[-1]) / 2) / (o.larg / 2)) ** 2, 0, 1)
    z0, z1 = o.z_cantos
    base = z0 + (z1 - z0) * t
    linha = np.clip(base - o.alto * .235 * arco, L, U)          # fechado: um sorriso deitado
    riso = np.clip(base + o.alto * .30 * arco, L, U)            # rindo: um arco para cima
    olhos['piscar_E'], olhos['piscar_D'] = b.fechar(linha, linha, 1., (1,)), b.fechar(linha, linha, 1., (-1,))
    olhos['olhos_riso'] = b.fechar(riso, riso, 1.)
    reta = base + o.alto * .10 * np.minimum(1, arco * 1.6)
    olhos['olhos_tedio'] = b.fechar(np.minimum(U, reta), None, .75)
    olhos['olhos_brava'] = b.fechar(U - np.minimum(.0200 * (1 - t) ** 1.1, (U - L) * .7), L + .0030 * np.clip(arco * 2, 0, 1), .55)
    olhos['olhos_triste'] = b.fechar(U - np.minimum(.0165 * t, (U - L) * .6), L + .0020 * np.clip(arco * 2, 0, 1), .50)
    olhos['olhos_susto'] = b.mover(sx=1.09, sz=1.13)
    olhos['iris_pequena'] = b.mover(sx=.76, sz=.74)
    olhos['olhar_E'], olhos['olhar_D'] = b.mover(.0046), b.mover(-.0046)
    olhos['olhar_cima'], olhos['olhar_baixo'] = b.mover(0, .0042), b.mover(0, -.0040)
    for n, v in BIGODE.items():
        if n in boca:
            _bigode(m, boca[n], *v)
    _sem_face_sobrando(m)


def _sem_face_sobrando(m):
    """A costura da boca às vezes põe um triângulo a mais entre três pontos quase em linha: fica por cima dos vizinhos e risca o queixo de claro."""
    import bmesh
    bm = bmesh.new()
    bm.from_mesh(m.me)
    sobra = [f for f in bm.faces if sum(len(e.link_faces) > 2 for e in f.edges) >= 2 and all(m.b.papel[v.index] == 0 for v in f.verts)]
    print('faces sobrando na costura da boca:', len(sobra))
    bmesh.ops.delete(bm, geom=sobra, context='FACES_ONLY')
    bm.to_mesh(m.me)
    bm.free()
