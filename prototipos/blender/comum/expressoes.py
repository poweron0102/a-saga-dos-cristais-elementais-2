"""Dá vida ao rosto de um boneco feito no ateliê: pálpebras, olhar, sobrancelhas e boca de verdade.

expressoes.py -- <personagem> <pasta>   lê <personagem>/<personagem>.blend e grava <pasta>/rosto.blend e as folhas rosto_N.png

O rosto vem de partes/rosto.py, que já sabe onde ficam a borda do olho, o fundo e a pele. Por isso nada aqui é medido à mão:
o que muda de um personagem para outro fica em <personagem>/vivo.py, no dicionário ROSTO (todas as chaves estão em PADRAO).
A malha parada é a boca fechada, sem sorriso pintado.
"""
import os
import sys
QUEM, PASTA = sys.argv[sys.argv.index('--') + 1:][:2]
SO = sys.argv[sys.argv.index('--') + 3:]
ENTRADA = os.environ.get('ENTRADA')            # outro .blend, como um montado sem a boca pintada
COMUM = os.path.dirname(os.path.abspath(__file__))
AQUI = os.path.join(os.path.dirname(COMUM), QUEM)
sys.path[:0] = [AQUI, COMUM, os.path.join(COMUM, '../../../.claude/skills/animar-personagem/scripts')]
import importlib
from atelie import *
import medidas as M
import boca as B
R = importlib.import_module('partes.rosto')
try:
    VIVO = importlib.import_module('vivo')
except ModuleNotFoundError:
    VIVO = None

PADRAO = dict(
    # olho
    canto_dentro=None, canto_fora=None,  # ângulos (graus) dos cantos do olho; sem valor, os pontos extremos do contorno
    fecha=.20,          # altura da linha do olho fechado: 0 na pálpebra de baixo, 1 na de cima
    bojo=.0042,         # quanto a pálpebra fechada salta sobre a íris
    desce=(.62, .34, .12),  # quanto cada anel da pálpebra acompanha a borda, do mais perto ao mais longe
    olhar=1.,           # multiplica o passo da íris para os lados e na altura
    sobr=1.,            # multiplica o passo da sobrancelha
    sobr_folga=0.,      # limite para a sobrancelha descer (0: sem limite)
    # boca
    larg=None,          # meia largura da boca aberta; sem valor, tirada da boca pintada
    sobe=.0110, desce_boca=.0137,   # em proporção a larg/0,0393
    corado=0., brilho=0.,           # decisão do Nathan por personagem. Só a Mine tem
    linha='#5a2a1c', fio='#4a1a14',
    parada=None,        # (meia largura, subida do canto) da boca parada; sem valor, as da boca pintada, que é a cara aprovada
    formas={},          # nome: (larg, canto, cima, baixo, queda, bico, {extras}) nas medidas do Rudeus, no lugar das de FORMAS
    traco=float(os.environ.get('TRACO', .0010)),  # meia espessura da linha da boca fechada: uma fresta escura. Sem ela a linha some de longe e sai tracejada
    boca=True,          # False: não troca a boca (bicho, ou boca coberta)
    queixo_segue=(),    # peças que descem com o queixo, como barba e bigode: {nome: quanto}
)
OP = {**PADRAO, **(getattr(VIVO, 'ROSTO', {}) if VIVO else {})}

bpy.ops.wm.open_mainfile(filepath=ENTRADA or os.path.join(AQUI, QUEM + '.blend'))
ob = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
me = ob.data
NOMES = list(ob['pecas'])
P0 = np.array([v.co[:] for v in me.vertices])
peca0 = np.array([d.value for d in me.attributes['peca'].data])
tem = lambda n: n in NOMES
da = lambda n, pc: pc == NOMES.index(n) if tem(n) else np.zeros(len(pc), bool)
RUD = .0393


# ---------- boca ----------
def trocar_boca():
    """Recorta a boca pintada e costura uma de verdade. Devolve o objeto Boca e de que ponto antigo veio cada um."""
    z0 = float(R.linha_boca(np.array(0.))) if OP.get('z0') is None else OP['z0']
    larg = OP['larg'] or min(.041, max(.031, M.BOCA_MEIA * 1.25))
    k = larg / RUD
    x, y, z = P0.T
    pele = da('rosto', peca0)
    b = B.Boca(ob, pele, np.zeros(len(P0), bool), z0=z0, larg=larg, sobe=OP['sobe'] * k, desce=OP['desce_boca'] * k, nariz_z=M.NARIZ_Z - .5 * getattr(R, 'NARIZ_LARG', .012), y_max=-.09)
    de = b.gravar()
    Q = b.Q
    novo = np.where(de >= 0, peca0[de], NOMES.index('rosto')).astype(np.int32)
    me.attributes['peca'].data.foreach_set('value', novo)
    q_z = P0[pele][:, 2].min()                                  # ponta do queixo
    face = (de >= 0) & da('rosto', novo)
    r_olho = np.minimum(R.no_olho(Q[:, 0], Q[:, 2])[0], 9)
    perto = face & (Q[:, 1] < -.05) & (np.abs(Q[:, 0]) < .098) & (Q[:, 2] < M.NARIZ_Z + .004) & (r_olho > 1.25)
    sv = B.suave
    queixo = sv((.074 - np.abs(Q[:, 0])) / .055) * sv((-.045 - Q[:, 1]) / .05) * sv((z0 + .012 - Q[:, 2]) / .022)
    b.preparar(perto, Rcima=min(.0135 * k, M.NARIZ_Z - z0 - .004), Rbaixo=min(.027 * k, (z0 - q_z) * .85), Rlado=.040 * k, queixo=queixo)
    b.k = k
    return b, de, novo


# Nas medidas do Rudeus: larg, canto, cima, baixo, queda, bico, extras.
FORMAS = {
    'fala_A': (.0240, .0022, .0085, -.0195, .0060, 0, dict(redonda=.8, cheia=.62, dente=-.0018)),
    'fala_E': (.0275, .0032, .0080, -.0120, .0030, 0, dict(redonda=.8, cheia=.7, dente=-.0016)),
    'fala_I': (.0305, .0045, .0076, -.0070, .0010, 0, dict(redonda=.8, cheia=.7, lingua=.3)),
    'fala_O': (.0145, -.0015, .0088, -.0158, .0050, .0025, dict(dente=.0055, lingua=.2)),
    'fala_U': (.0085, -.0013, .0037, -.0073, .0020, .0040, dict(dente=.0060, lingua=.2)),
    'boca_sorriso': (.0310, .0087, .0007, .0007, 0, 0, dict(redonda=1, dc=0)),
    'boca_sorrisao': (.0385, .0108, .0085, -.0140, 0, 0, dict(redonda=1, cheia=.60, dc=0, db=0, lingua=-.2)),
    'boca_riso': (.0350, .0085, .0115, -.0225, .0060, 0, dict(redonda=.9, cheia=.8, dente=-.0042)),
    'boca_triste': (.0225, -.0043, .0027, .0027, 0, 0, dict(redonda=1, dc=0)),
    'boca_grito': (.0280, .0005, .0105, -.0255, .0090, 0, dict(redonda=.7, cheia=.6, dente=-.0012)),
    'boca_dentes': (.0330, .0012, .0105, -.0095, .0010, 0, dict(redonda=.5, dc=0, db=0, lingua=-.2)),
    'boca_bico': (.0120, -.0003, .0022, .0022, 0, .0030, dict(redonda=1, dc=0)),
    'boca_torta': (.0280, -.0003, -.0033, -.0033, 0, 0, dict(redonda=1, torto=.0105, dc=0)),
}


def formas_da_boca(b):
    k = b.k
    dobro = lambda n, v: v * k if n in ('dente', 'torto') else v

    def faz(larg, canto, cima, baixo, queda, bico, ex):
        return b.forma(larg * k, canto * k, cima * k, baixo * k, queda * k, bico * k, **{n: dobro(n, v) for n, v in ex.items()})
    # Boca fechada: os lábios abrem uma fresta fina, com os dentes recolhidos, e a linha se lê de longe como a pintada.
    faz0, e = faz, OP['traco'] / k

    def faz(larg, canto, cima, baixo, queda, bico, ex):
        if e and cima == baixo:
            cima, baixo, ex = cima + e, baixo - e, {**ex, 'dc': .0045, 'lingua': -.2}
        return faz0(larg, canto, cima, baixo, queda, bico, ex)
    larg, sobe = OP['parada'] or (M.BOCA_MEIA, getattr(R, 'SORRISO', .0032 * k))
    cabe = min(1, b.larg * .98 / larg)
    fechada = faz(larg * cabe / k, sobe * cabe / k, 0, 0, 0, 0, dict(redonda=1, dc=0))
    r = {n: faz(*OP['formas'].get(n, f)) for n, f in FORMAS.items()}
    # Dentes fechados: a língua sai de trás deles, senão fura num rosto pequeno.
    for n, f in FORMAS.items():
        if OP['formas'].get(n, f)[6].get('lingua', 1) < 0:
            r[n][b.parte == 4] += (0, .016, -.006)
    # Barba e bigode descem com o queixo.
    for nome, quanto in dict(OP['queixo_segue']).items():
        s = np.isin(PC, [i for i, n in enumerate(NOMES) if n.startswith(nome)])
        for n, f in FORMAS.items():
            queda = max(-(OP['formas'].get(n, f)[3]) * .5, 0) + OP['formas'].get(n, f)[4]
            w = B.suave((b.z0 + .012 - b.Q[s, 2]) / .03) if quanto > 0 else 1.
            r[n][s, 2] -= queda * k * abs(quanto) * w
    return fechada, r


# ---------- olhos ----------
class Olhos:
    """Tudo é calculado no olho E, com |x|. A pálpebra desce como uma veneziana: cada coluna x vai da borda de cima à de baixo."""

    def __init__(self, Q, pc):
        self.Q, self.pc = Q, pc
        # Os cantos são os pontos mais à esquerda e mais à direita do contorno.
        f = np.linspace(-np.pi, np.pi, 1441)
        x, z = R.contorno_olho(f)
        a, c = OP['canto_dentro'], OP['canto_fora']
        self.f0 = np.mod(f[x.argmin()] if a is None else np.radians(a), 2 * np.pi)
        self.f1 = f[x.argmax()] if c is None else np.radians(c)
        n = 241
        xu, zu = R.contorno_olho(np.linspace(self.f0, self.f1, n))
        xl, zl = R.contorno_olho(np.linspace(self.f0, self.f1 + 2 * np.pi, n))
        xu, xl = np.maximum.accumulate(xu), np.maximum.accumulate(xl)
        x0, x1 = max(xu[0], xl[0]), min(xu[-1], xl[-1])
        self.X = np.linspace(x0, x1, 300)
        sobe = lambda x, z: np.interp(self.X, x + np.arange(n) * 1e-9, z)
        self.U, self.L = sobe(xu, zu), sobe(xl, zl)
        self.L = np.minimum(self.U, self.L)
        self.z_cantos = float(zu[0]), float(zu[-1])
        self.alto = float((self.U - self.L).max())
        self.larg = x1 - x0
        self.lado = np.where(Q[:, 0] >= 0, 1, -1)
        self.q = Q * np.array((1, 1, 1.))
        self.q[:, 0] = np.abs(Q[:, 0])
        self.r, self.f = R.no_olho(self.q[:, 0], self.q[:, 2])
        # Anel de cada ponto da pele: 0 na borda do olho, e a fração até o bloco nos outros.
        self.pele = da('rosto', pc) & (self.q[:, 1] < -.02) & (Q[:, 1] < R.fundo_olho(self.q[:, 0], self.q[:, 2]) + .012)
        self.diz = f'olho: {self.larg:.4f} de largura e {self.alto:.4f} de altura'
        self.uz, self.lz = np.interp(self.q[:, 0], self.X, self.U), np.interp(self.q[:, 0], self.X, self.L)
        self.aneis()

    def aneis(self):
        q, r = self.q, self.r
        bx, bz = getattr(R, 'BLOCO_X', None) or R.BLOCO_OLHO[0], getattr(R, 'BLOCO_Z', None) or R.BLOCO_OLHO[1]
        fora = (q[:, 0] < bx[0] - 1e-4) | (q[:, 0] > bx[1] + 1e-4) | (q[:, 2] < bz[0] - .004) | (q[:, 2] > bz[1] + .004)
        self.no_bloco = self.pele & ~fora
        self.borda = self.no_bloco & (r < 1.015)
        # Fração do caminho da borda do olho até a beira do bloco, na direção do ponto.
        cx, cz = M.OLHO['x'], M.OLHO['z']
        d = np.stack([q[:, 0] - cx, q[:, 2] - cz], 1)
        n = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
        u = d / n[:, None]
        with np.errstate(divide='ignore', invalid='ignore'):
            tx = np.where(u[:, 0] > 0, (bx[1] - cx) / u[:, 0], (bx[0] - cx) / u[:, 0])
            tz = np.where(u[:, 1] > 0, (bz[1] - cz) / u[:, 1], (bz[0] - cz) / u[:, 1])
        sai = np.minimum(np.where(np.isfinite(tx), tx, 9), np.where(np.isfinite(tz), tz, 9))
        ro = n / np.maximum(r, 1e-9)
        self.t = np.clip((n - ro) / np.maximum(sai - ro, 1e-6), 0, 1)
        pr = [0, *R.PALPEBRA, 1]
        self.w = np.interp(self.t, pr, [1, *OP['desce'], 0])
        self.w[self.borda] = 1
        # Quem é da pálpebra de cima: entre os dois cantos, pelo alto.
        g = np.mod(self.f - self.f1, 2 * np.pi)
        self.cima = g < self.f0 - self.f1

    def plano(self, x, z):
        """y da beira do olho no plano dele, sem o bojo."""
        y0, sx, sz = R.PLANO
        return y0 + sx * (x - M.OLHO['x']) + sz * (z - M.OLHO['z'])

    def tampa(self, x, z):
        """Superfície da pálpebra: a pele fora do olho; dentro, uma ponte entre as duas bordas, com bojo sobre a íris."""
        u, l = np.interp(x, self.X, self.U), np.interp(x, self.X, self.L)
        fora = R.pele(R.angulo(x, z), z)[..., 1]
        yu, yl = R.pele(R.angulo(x, u), u)[..., 1], R.pele(R.angulo(x, l), l)[..., 1]
        v = np.maximum(u - l, 1e-5)
        s = np.clip((u - z) / v, 0, 1)
        dentro = yu + (yl - yu) * s - OP['bojo'] * np.sin(np.pi * s) ** .8 * np.clip(v / self.alto * 1.4, 0, 1)
        return np.where((z < u) & (z > l) & (x > self.X[0]) & (x < self.X[-1]), dentro, fora)

    def novo(self, x, z, para, d):
        """Quanto anda a borda no ponto (x, z) do contorno. Nos cantos o contorno é quase vertical: o ponto vai para a linha nova, e não anda o mesmo que o vizinho de cima."""
        xb = np.clip(x, self.X[0], self.X[-1])
        velho = np.interp(xb, self.X, para - d)
        mexe = np.clip(np.abs(np.interp(xb, self.X, d)) / 1e-4, 0, 1)
        k = np.clip(np.abs(d).max() / (self.alto * .15), 0, 1)              # forma leve só empurra; forma forte leva até a linha
        return np.interp(xb, self.X, d) + (velho - z) * mexe * k

    def palpebra(self, cima=None, baixo=None, fino=1., lados=(1, -1), recua=0.):
        """cima(x) e baixo(x): a nova altura de cada borda. fino: quanto o cílio afina. recua: quanto o olho entra ao fechar."""
        q, d = self.q, np.zeros_like(self.Q)
        nu = self.U if cima is None else cima(self.X)
        nl = self.L if baixo is None else baixo(self.X)
        nl = np.minimum(nl, nu)
        du, dl = nu - self.U, nl - self.L
        vale = np.isin(self.lado, lados)
        mudou = np.abs(du).max() > 1e-6
        # Pele: anéis em volta do olho. A coluna é a do ponto da borda na mesma direção.
        s = self.no_bloco & vale
        xb, zb = R.contorno_olho(self.f[s])
        sobe = np.where(self.cima[s], self.novo(xb, zb, nu, du), self.novo(xb, zb, nl, dl)) * self.w[s]
        # Perto do olho a parede entra atrás da borda: guarda a distância dela.
        x, z = q[s, 0], q[s, 2]
        d[s, 2] = sobe
        mexeu = np.clip(np.abs(sobe) / .002, 0, 1)
        d[s, 1] = (self.tampa(x, z + sobe) - self.tampa(x, z)) * mexeu
        # Cílio: vai com a borda de cima e, deitado, afina.
        c = (da('cilio_E', self.pc) | da('cilio_D', self.pc)) & vale
        if c.any():
            x, z, f = q[c, 0], q[c, 2], self.f[c]
            quanto = min(1, np.abs(du).max() / (self.alto * .5))
            # O arco é uma fita em cima da borda: segue a posição e a direção dela, e afina.
            def quadro(f, mexe):
                bx, bz = R.contorno_olho(f)
                return bx, bz + (self.novo(bx, bz, nu, du) if mexe else 0)
            e = 1e-2
            (ax, az), (bx, bz) = quadro(f, False), quadro(f, True)
            def tang(mexe):
                (x0, z0), (x1, z1) = quadro(f + e, mexe), quadro(f - e, mexe)
                h = np.maximum(np.hypot(x1 - x0, z1 - z0), 1e-9)
                return (x1 - x0) / h, (z1 - z0) / h
            (tx, tz), (ux, uz) = tang(False), tang(True)
            a, b_ = (x - ax) * tx + (z - az) * tz, -(x - ax) * tz + (z - az) * tx
            b_ = b_ * (1 + (fino - 1) * quanto)
            nx, nz = bx + a * ux - b_ * uz, bz + a * uz + b_ * ux
            # Cada ponta do cílio desce inteira, com a raiz dela: ponto por ponto ela amassava no canto.
            for g in self.pontas_do_cilio(c):
                raiz = np.abs(x[g] - x[g].min()) < np.ptp(x[g]) * .3
                nx[g], nz[g] = x[g], z[g] + (bz - az)[g][raiz].mean() * .9
            if mudou:
                d[c, 0] = (nx - x) * np.sign(self.Q[c, 0])
                d[c, 2] = nz - z
                d[c, 1] = self.tampa(bx, bz) - self.tampa(ax, az) - .0006 * quanto
        # O globo recua um tico, para a íris nunca furar a pálpebra.
        if recua:
            g = np.isin(self.pc, [NOMES.index(n) for n in ('olho_E', 'olho_D', 'iris_E', 'iris_D') if tem(n)]) & vale
            d[g, 1] += recua
        return d

    def pontas_do_cilio(self, c):
        """Pedaços soltos do cílio que não são o arco, como índices dentro de c."""
        if not hasattr(self, '_ilha'):
            pai = np.arange(len(self.Q))

            def raiz(i):
                while pai[i] != i:
                    pai[i] = pai[pai[i]]
                    i = pai[i]
                return i
            for a, b_ in (x.vertices for x in me.edges):
                pai[raiz(a)] = raiz(b_)
            self._ilha = np.array([raiz(i) for i in range(len(pai))])
        r = []
        for n in ('cilio_E', 'cilio_D'):
            s = da(n, self.pc)
            ks, q = np.unique(self._ilha[s], return_counts=True)
            r += [np.flatnonzero(self._ilha[c] == k) for k in ks[np.argsort(-q)][1:]]
        return [g for g in r if len(g)]

    def olhar(self, dx=0., dz=0., escala=1.):
        """dx para o lado E, dz para cima, em meias larguras do olho."""
        d = np.zeros_like(self.Q)
        h = self.larg / 2 * OP['olhar']
        for lado, n in ((1, 'iris_E'), (-1, 'iris_D')):
            s = da(n, self.pc)
            if not s.any():
                continue
            q = self.q[s]
            c = q.mean(0)
            x = c[0] + (q[:, 0] - c[0]) * escala + dx * h * lado
            z = c[2] + (q[:, 2] - c[2]) * escala + dz * h
            d[s, 0] = (x - q[:, 0]) * lado
            d[s, 2] = z - q[:, 2]
            d[s, 1] = R.fundo_olho(x, z) - R.fundo_olho(q[:, 0], q[:, 2]) + (q[:, 1] - c[1]) * (escala - 1) * .3
        return d

    def sobrancelha(self, dentro, fora, arco=0., lados=(1, -1), grossa=1.):
        """Quanto sobe a ponta de dentro e a de fora, em medidas do Rudeus."""
        d = np.zeros_like(self.Q)
        for lado, n in ((1, 'sobrancelha_E'), (-1, 'sobrancelha_D')):
            s = da(n, self.pc)
            if lado not in lados or not s.any():
                continue
            q = self.q[s]
            k = OP['sobr']
            t = (q[:, 0] - q[:, 0].min()) / np.ptp(q[:, 0])
            # Linha do meio: média da altura em cada x.
            o = np.argsort(t)
            meio = np.interp(t, np.linspace(0, 1, 9), [q[np.abs(t - c) < .14][:, 2].mean() for c in np.linspace(0, 1, 9)])
            z = q[:, 2] + (dentro * (1 - t) + fora * t + arco * np.sin(np.pi * t)) * k + (q[:, 2] - meio) * (grossa - 1)
            if OP['sobr_folga']:
                z = np.maximum(z, q[:, 2] - OP['sobr_folga'])
            y = lambda zz: R.pele(R.angulo(q[:, 0], zz), zz)[..., 1]
            d[s, 2] = z - q[:, 2]
            d[s, 1] = y(z) - y(q[:, 2]) - .0010
        return d


def formas_dos_olhos(o):
    k = o.alto / .0547                                          # medidas relativas ao olho do Rudeus
    U, L, X = o.U, o.L, o.X
    tt = np.clip((X - X[0]) / (X[-1] - X[0]), 0, 1)
    meio = (X[0] + X[-1]) / 2
    arco = 1 - ((X - meio) / (o.larg / 2)) ** 2
    z0, z1 = o.z_cantos
    base = z0 + (z1 - z0) * tt
    # Olho fechado: uma curva só, de canto a canto. Seguir a pálpebra de baixo deixava dois degraus nos cantos.
    m = len(X) // 2
    linha = np.clip(base - (base[m] - L[m] - (U[m] - L[m]) * OP['fecha']) * np.clip(arco, 0, 1), L, U)
    riso = np.clip(base + o.alto * .36 * np.clip(arco, 0, 1), L, U)
    c = lambda v: (lambda x: np.interp(x, X, v))
    f = dict(
        piscar_E=o.palpebra(c(linha), c(linha), .62, (1,), .0022), piscar_D=o.palpebra(c(linha), c(linha), .62, (-1,), .0022),
        olhos_riso=o.palpebra(c(riso), c(riso), .62, recua=.0022),
        olhos_susto=o.palpebra(c(U + .0045 * k * np.clip(arco * 2, 0, 1)), c(L - .0025 * k * np.clip(arco * 2, 0, 1))),
        olhos_tedio=o.palpebra(c(U - (U - L) * .42), fino=.85),
        olhos_brava=o.palpebra(c(U - np.minimum(.0165 * k * (1 - tt) ** 1.2, (U - L) * .7)), c(L + .0030 * k * np.clip(arco * 2, 0, 1))),
        olhos_triste=o.palpebra(c(U - np.minimum(.0125 * k * tt, (U - L) * .6)), c(L + .0020 * k * np.clip(arco * 2, 0, 1)), .9),
        olhar_E=o.olhar(.28), olhar_D=o.olhar(-.28), olhar_cima=o.olhar(0, .235), olhar_baixo=o.olhar(0, -.22), iris_pequena=o.olhar(escala=.68))
    s = o.sobrancelha
    f.update(sobr_brava=s(-.0085, .0040, grossa=1.3), sobr_triste=s(.0150, -.0100, grossa=1.2), sobr_alta=s(.0095, .0070, arco=.0025, grossa=1.15),
             sobr_torta=s(.0110, .0090, arco=.002, lados=(1,), grossa=1.2) + s(-.0070, -.0010, lados=(-1,), grossa=1.2))
    return f


ORDEM = ['piscar_E', 'piscar_D', 'olhos_riso', 'olhos_susto', 'olhos_tedio', 'olhos_brava', 'olhos_triste', 'olhar_E', 'olhar_D', 'olhar_cima', 'olhar_baixo', 'iris_pequena',
         'sobr_brava', 'sobr_triste', 'sobr_alta', 'sobr_torta', 'fala_A', 'fala_E', 'fala_I', 'fala_O', 'fala_U', 'boca_sorriso', 'boca_riso', 'boca_triste', 'boca_grito', 'boca_dentes', 'boca_bico', 'boca_torta', 'boca_sorrisao']


def pintar_boca(b):
    """Repinta as texturas em volta da boca com a pele vizinha."""
    nos = {}
    for no in me.materials[0].node_tree.nodes:
        if no.type == 'TEX_IMAGE' and no.image:
            for fim, k in (('_cor', 'basecolor'), ('_relevo', 'normal'), ('_metal', 'rm')):
                if no.image.name.split('.')[0].endswith(fim):
                    nos[k] = no.image
    telas = {}
    for k, im in nos.items():
        a = np.empty(im.size[0] * im.size[1] * 4, np.float32)
        im.pixels.foreach_get(a)
        telas[k] = a.reshape(im.size[1], im.size[0], 4)[:, :, :3].copy()
    h = lambda s: B.hexa(int(s.lstrip('#'), 16))
    b.pintar(telas, linha=h(OP['linha']), fio=h(OP['fio']), corado=(B.hexa(0xe07f82), OP['corado'], .0105), brilho=OP['brilho'])
    for k, im in nos.items():
        a = np.ones((im.size[1], im.size[0], 4), np.float32)
        a[:, :, :3] = np.clip(telas[k], 0, 1)
        im.pixels.foreach_set(a.ravel())
        im.update()
        im.pack()


def limpar_boca_pintada():
    """Antes do recorte: some com a linha pintada que sobraria fora da boca nova. A personagem diz como em vivo.py (`limpar`)."""
    if VIVO and hasattr(VIVO, 'limpar'):
        VIVO.limpar(sys.modules[__name__])


def sem_face_sobrando():
    """A costura de boca.py às vezes põe um triângulo a mais entre três pontos quase em linha: ele fica por cima dos vizinhos e risca o queixo de claro."""
    bm = bmesh.new()
    bm.from_mesh(me)
    sobra = [f for f in bm.faces if sum(len(e.link_faces) > 2 for e in f.edges) >= 2 and all(b.papel[v.index] == 0 for v in f.verts)]
    bmesh.ops.delete(bm, geom=sobra, context='FACES_ONLY')
    bm.to_mesh(me)
    bm.free()
    diz(f'boca: {len(sobra)} faces sobrando na costura, tiradas')


# ---------- monta ----------
limpar_boca_pintada()
if OP['boca']:
    b, DE, PC = trocar_boca()
    fechada, FB = formas_da_boca(b)
    pintar_boca(b)
else:
    b, DE, PC, FB = None, np.arange(len(P0)), peca0, {}
    fechada = P0.copy()
OL = Olhos(np.where((DE >= 0)[:, None], P0[DE], b.Q if b else P0), PC)
diz(OL.diz)
FO = formas_dos_olhos(OL)
if VIVO and hasattr(VIVO, 'formas'):
    VIVO.formas(sys.modules[__name__], FO, FB)                  # ajustes próprios: recebe os deslocamentos dos olhos e as posições da boca
if b:
    sem_face_sobrando()
me.vertices.foreach_set('co', fechada.ravel())
ob.shape_key_add(name='Base')
for n in ORDEM:
    p = fechada + FO[n] if n in FO else FB.get(n)
    if p is None:
        continue
    kb = ob.shape_key_add(name=n)
    kb.data.foreach_set('co', np.asarray(p, float).ravel())
    kb.value = 0
for n in ('parte',):
    if n in me.attributes:
        me.attributes.remove(me.attributes[n])
me.update()


# ---------- conferir ----------
def conferir():
    e = np.array([x.vertices[:] for x in me.edges])
    c0 = np.linalg.norm(fechada[e[:, 0]] - fechada[e[:, 1]], axis=1)
    usa = c0 > .002
    me.calc_loop_triangles()
    tri = np.array([t.vertices[:] for t in me.loop_triangles])
    rosto = tri[da('rosto', PC)[tri].all(1)]
    nor = lambda p, t: np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for n in ORDEM:
        k = me.shape_keys.key_blocks.get(n)
        if not k:
            continue
        p = np.array([d.co[:] for d in k.data])
        r = np.linalg.norm(p[e[:, 0]] - p[e[:, 1]], axis=1)[usa] / c0[usa]
        av = f'estica {r.max():.1f}'
        # Globo e íris na frente da pele, com o olho fechado.
        if n.startswith('piscar') or n == 'olhos_riso':
            arv = BVHTree.FromPolygons(p.tolist(), rosto.tolist())
            lado = -1 if n.endswith('_D') else 1
            fura = 0
            for i in np.flatnonzero(da('iris_E' if lado > 0 else 'iris_D', PC) | da('olho_E' if lado > 0 else 'olho_D', PC)):
                h = arv.ray_cast(Vector((p[i, 0], -1, p[i, 2])), Vector((0, 1, 0)))[0]
                fura = max(fura, (h.y - p[i, 1]) if h is not None and np.interp(abs(p[i, 0]), OL.X, OL.U) - np.interp(abs(p[i, 0]), OL.X, OL.L) > .004 else 0)
            av += f', globo na frente da pálpebra {fura:.4f}' + ('  <- FURA' if fura > 0 else '')
        diz(f'{n:14s} {av}')


conferir()
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(PASTA, 'rosto.blend'), compress=True)
diz(f'rosto.blend: {len(me.vertices)} pontos, {sum(len(f.vertices) - 2 for f in me.polygons)} triângulos, {len(me.shape_keys.key_blocks) - 1} formas')


# ---------- folhas ----------
def folhas():
    sc = bpy.context.scene
    for o in list(bpy.data.objects):
        if o.type in ('CAMERA', 'LIGHT'):
            bpy.data.objects.remove(o)
    sc.render.engine = 'BLENDER_WORKBENCH'
    sc.display.shading.light, sc.display.shading.color_type = 'STUDIO', 'TEXTURE'
    sc.view_settings.view_transform = 'Standard'
    T = 260 if not SO else 480
    sc.render.resolution_x = sc.render.resolution_y = T
    for no in me.materials[0].node_tree.nodes:
        if no.type == 'TEX_IMAGE' and no.image and no.image.name.split('.')[0].endswith('_cor'):
            me.materials[0].node_tree.nodes.active = no
    sc.world = sc.world or bpy.data.worlds.new('w')
    sc.world.color = (.75, .75, .75)
    cam = bpy.data.objects.new('foto', bpy.data.cameras.new('foto'))
    sc.collection.objects.link(cam)
    cam.data.type, cam.data.ortho_scale = 'ORTHO', OP.get('quadro', .30)
    sc.camera = cam
    alvo = Vector((0, -.05, (M.OLHO['z'] + M.BOCA_Z) / 2))
    arq = os.path.join(PASTA, '_f.png')

    def foto(az, el):
        r, t = np.radians(az), np.radians(el)
        f = Vector((math.sin(r) * math.cos(t), -math.cos(r) * math.cos(t), math.sin(t)))
        d = Vector((math.cos(r), math.sin(r), 0))
        from mathutils import Matrix
        m = Matrix((d, f.cross(d), f)).transposed().to_4x4()
        m.translation = alvo + f * 2
        cam.matrix_world = m
        sc.render.filepath = arq
        bpy.ops.render.render(write_still=True)
        im = bpy.data.images.load(arq)
        a = np.empty(T * T * 4, np.float32)
        im.pixels.foreach_get(a)
        bpy.data.images.remove(im)
        return a.reshape(T, T, 4)[::-1]
    kb = me.shape_keys.key_blocks
    # Cada forma: metade de frente, inteira de frente, a 45 graus e de cima.
    casos = [('parada', {})] + [('piscar', dict(piscar_E=1, piscar_D=1))] + [(n, {n: 1}) for n in ORDEM if n in kb and not n.startswith('piscar')]
    casos = [c for c in casos if not SO or c[0] in SO or c[0].split('_')[0] in SO]
    linhas = []
    for n, v in casos:
        q = []
        for forca, az, el in ((.5, 0, 0), (1, 0, 0), (1, 45, 8), (1, 15, 42)):
            for x in kb:
                x.value = v.get(x.name, 0) * forca
            q.append(foto(az, el))
        linhas.append(np.concatenate(q, 1))
    os.remove(arq)
    por = 5
    for i in range(0, len(linhas), por * 2):
        g = linhas[i:i + por * 2]
        g += [np.ones_like(g[0]) * .75] * (-len(g) % (2 * por) if len(g) > por else por - len(g))
        a = np.concatenate([np.concatenate(g[j:j + por]) for j in range(0, len(g), por)], 1)
        img = bpy.data.images.new('s', a.shape[1], a.shape[0])
        img.pixels.foreach_set(np.ascontiguousarray(a[::-1]).ravel())
        img.filepath_raw, img.file_format = os.path.join(PASTA, f'rosto_{i // (por * 2) + 1}.png'), 'PNG'
        img.save()
        diz(f'folha rosto_{i // (por * 2) + 1}.png:', [c[0] for c in casos[i:i + por * 2]])


folhas()
