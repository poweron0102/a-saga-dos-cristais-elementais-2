"""Formas do rosto da Mine: pálpebras, olhar, sobrancelhas, boca e fala.

Unidades do modelo do Tripo: 1,0 de altura, frente em -Y, cima em +Z.
Cada forma é um deslocamento por vértice a partir do rosto original.
"""
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import malha as M

# Contorno da abertura do olho (|x|, y, z), de dentro para fora.
CIMA = np.array([
    (.0370, -.1652, .7300), (.0379, -.1659, .7382), (.0408, -.1659, .7445), (.0467, -.1659, .7504),
    (.0535, -.1654, .7543), (.0603, -.1644, .7567), (.0672, -.1624, .7582), (.0745, -.1595, .7587),
    (.0823, -.1556, .7587), (.0911, -.1497, .7567), (.1014, -.1419, .7533), (.1097, -.1341, .7426), (.1115, -.1297, .7357)])
BAIXO = np.array([
    (.0370, -.1652, .7300), (.0374, -.1644, .7225), (.0413, -.1629, .7108), (.0476, -.1605, .7035),
    (.0569, -.1571, .6991), (.0618, -.1551, .6981), (.0706, -.1512, .6976), (.0799, -.1473, .6991), (.0887, -.1424, .7030),
    (.0945, -.1390, .7074), (.0984, -.1365, .7118), (.1048, -.1326, .7220), (.1115, -.1297, .7357)])


def curva(c, x):
    return np.interp(x, c[:, 0], c[:, 1]), np.interp(x, c[:, 0], c[:, 2])


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


class Rosto:
    def __init__(self, ob):
        self.ob = ob
        me = ob.data
        n = len(me.vertices)
        self.p = np.empty(n * 3)
        me.vertices.foreach_get('co', self.p)
        self.p = self.p.reshape(n, 3)
        self.nor = np.empty(n * 3)
        me.vertices.foreach_get('normal', self.nor)
        self.nor = self.nor.reshape(n, 3)
        self.ilha = np.array(M.ilha_de(ob))
        self.lado = np.sign(self.p[:, 0])
        self.ax = np.abs(self.p[:, 0])
        self.pele = self.ilha == M.ROSTO
        self._superficie()
        self._olhos()
        self._boca()
        self.formas = {}

    def e(self, *ids):
        return np.isin(self.ilha, ids)

    def _superficie(self):
        """Pele do rosto sem os buracos, para apoiar sobrancelha e pálpebra."""
        ob = self.ob
        tri = [list(q.vertices) for q in ob.data.polygons if self.pele[q.vertices[0]] and self.nor[q.vertices[0]][1] < -.2]
        self.bvh = BVHTree.FromPolygons([Vector(v) for v in self.p], tri)

    def y_pele(self, x, z):
        achou = self.bvh.ray_cast(Vector((x, -1, z)), Vector((0, 1, 0)))[0]
        return achou.y if achou else None

    # ---------- olhos ----------
    def _olhos(self):
        p, ax = self.p, self.ax
        yc, zc = curva(CIMA, ax)
        yb, zb = curva(BAIXO, ax)
        d_cima = np.hypot(p[:, 1] - yc, p[:, 2] - zc)
        d_baixo = np.hypot(p[:, 1] - yb, p[:, 2] - zb)
        faixa = self.pele & (ax > .036) & (ax < .1125)
        # A borda vira para dentro do olho: só a fileira da frente se mexe.
        self.borda_cima = faixa & (d_cima < .0028) & (d_cima <= d_baixo)
        self.borda_baixo = faixa & (d_baixo < .0028) & (d_baixo < d_cima)
        self.zc, self.zb, self.yc, self.yb = zc, zb, yc, yb
        # Órbita: a concha branca atrás da borda do olho.
        fundo_y = np.interp(ax, [.037, .06, .08, .1, .112], [-.1625, -.1500, -.1440, -.1330, -.1262])
        dentro = self.pele & (ax > .03) & (ax < .115) & (p[:, 2] > .69) & (p[:, 2] < .775) & (p[:, 1] < -.10)
        self.orbita = dentro & ((p[:, 1] > fundo_y) | (self.nor[:, 1] > -.3)) & ~self.borda_cima & ~self.borda_baixo
        frente = self.pele & (self.nor[:, 1] < -.2) & (ax > .02) & (ax < .135) & (p[:, 1] < -.09)
        acima = p[:, 2] - zc
        abaixo = zb - p[:, 2]
        self.sobre = np.where(frente & ~self.borda_cima & (acima > .0005) & (acima < .03), 1 - suave(acima / .026), 0) * suave((ax - .026) / .014) * suave((.128 - ax) / .014)
        self.sob = np.where(frente & ~self.borda_baixo & (abaixo > .0005) & (abaixo < .025), 1 - suave(abaixo / .022), 0) * suave((ax - .026) / .014) * suave((.128 - ax) / .014)

    def palpebras(self, alvo_cima, alvo_baixo, fino=1., dobra=.3, avanco=.002, lados=(-1, 1)):
        """alvo_*(|x|) -> z novo de cada borda. Devolve o deslocamento."""
        d = np.zeros_like(self.p)
        p, ax = self.p, self.ax
        vale = np.isin(self.lado, lados)
        xi = np.clip(ax, .037, .1115)
        zc, zb, yc, yb = self.zc, self.zb, self.yc, self.yb
        novo_c, novo_b = alvo_cima(xi), alvo_baixo(xi)
        vao = np.maximum(zc - zb, 1e-4)

        def y_em(z):
            # A pálpebra anda sobre um plano entre as duas bordas, um pouco à frente da íris.
            t = np.clip((zc - z) / vao, 0, 1)
            return yc + (yb - yc) * t - avanco * np.sin(np.pi * t) * np.clip(vao / .05, 0, 1)

        s = self.borda_cima & vale
        d[s, 2] = (novo_c - p[:, 2])[s]
        d[s, 1] = (y_em(novo_c) - yc)[s]
        s = self.borda_baixo & vale
        d[s, 2] = (novo_b - p[:, 2])[s]
        d[s, 1] = (y_em(novo_b) - yb)[s]
        dc, db = novo_c - zc, novo_b - zb
        # A parede branca do canto de dentro recua, senão aparece com o olho fechado.
        s = self.pele & vale & (ax > .028) & (ax < .050) & (np.abs(p[:, 2] - .730) < .035) & (p[:, 1] < -.13) & ~self.borda_cima & ~self.borda_baixo & (self.nor[:, 1] > -.72)
        d[s, 1] = .014 * np.clip((-dc).max() / .02, 0, 1)
        d[:, 2] += np.where(vale, self.sobre * dc * dobra, 0)
        d[:, 2] += np.where(vale, self.sob * db * .45, 0)
        # Cílio de cima, com a ponta solta: segue a borda e afina.
        s = self.e(*M.CILIOS, *M.PONTAS) & vale
        d[s, 2] = (dc + (p[:, 2] - zc) * (fino - 1))[s]
        d[s, 1] = (y_em(novo_c) - yc)[s]
        s = self.e(*M.VINCOS) & vale
        d[s, 2] = (dc * dobra * .55)[s]
        s = self.e(*M.CILIOS_BAIXO) & vale
        d[s, 2] = (db * .8)[s]
        d[s, 1] = ((y_em(novo_b) - yb) * .8)[s]
        return d

    def fechar(self, curva_z, **k):
        return self.palpebras(curva_z, lambda x: curva_z(x) - .0006, **k)

    def olhar(self, dx, dz):
        d = np.zeros_like(self.p)
        s = self.e(*M.IRIS, *M.BRILHOS)
        d[s, 0] = dx
        # Para fora do rosto o olho também recua, porque a face é curva.
        d[s, 1] = (dx * self.lado * .52)[s]
        d[s, 2] = dz
        return d

    def iris(self, escala):
        d = np.zeros_like(self.p)
        for i, brilhos in zip(M.IRIS, ((29, 37), (30, 38))):
            s = self.e(i)
            c = self.p[s].mean(0)
            t = self.e(i, *brilhos)
            d[t] = (self.p[t] - c) * (escala - 1)
            d[t, 1] *= .3
        return d

    # ---------- sobrancelhas ----------
    def sobrancelha(self, dentro, fora, grossa=1., lados=(-1, 1), arco=0.):
        d = np.zeros_like(self.p)
        s = np.flatnonzero(self.e(*M.SOBRANCELHAS) & np.isin(self.lado, lados))
        t = (self.ax[s] - .032) / .065
        meio = .7935 + .0105 * np.sin(np.pi * np.clip(t * .8 + .12, 0, 1))
        for i, ti, mi in zip(s, t, meio):
            x, y, z = self.p[i]
            nz = z + dentro * (1 - ti) + fora * ti + arco * np.sin(np.pi * ti) + (z - mi) * (grossa - 1)
            a, b = self.y_pele(x, z), self.y_pele(x, nz)
            d[i, 2] = nz - z
            if a is not None and b is not None:
                d[i, 1] = (b - a) - .0040
        return d

    # ---------- boca ----------
    def _boca(self):
        """Diz de que lábio é cada vértice: 1 em cima, -1 embaixo, e o meio-termo nos cantos e no fundo."""
        if 'boca_nova' in self.ob.data:
            self.perto = self.bolsa = np.zeros(len(self.p), bool)
            self.labio = np.zeros(len(self.p))
            return
        p, ax = self.p, self.ax
        x, y, z = p.T
        viz = [[] for _ in p]
        for a, b in (e.vertices for e in self.ob.data.edges):
            viz[a].append(b)
            viz[b].append(a)
        self.perto = self.pele & (ax < .0150) & (z > .640) & (z < .672) & (y < -.15)
        # Sem os cantos e sem o fundo, os dois lábios são pedaços separados.
        # Estreita a faixa até isso ser verdade.
        def espalha(solto, sementes):
            lado = np.zeros(len(p))
            for ini, sinal in sementes:
                pilha = [ini]
                lado[ini] = sinal
                while pilha:
                    a = pilha.pop()
                    for b in viz[a]:
                        if solto[b] and lado[b] == -sinal:
                            return None
                        if solto[b] and lado[b] == 0:
                            lado[b] = sinal
                            pilha.append(b)
            return lado
        for limite in np.arange(.0132, .006, -.0003):
            solto = self.perto & (ax < limite) & (y < -.1605)
            sementes = [(np.argmin(np.where(solto, np.abs(x) + np.hypot(y - a, z - b), 9)), k) for a, b, k in ((-.1805, .6600, 1), (-.1766, .6522, -1))]
            lado = espalha(solto, sementes)
            if lado is not None:
                break
        assert lado is not None, 'lábios não separaram'
        print('lábios separados até |x| <', round(limite, 4), int((lado == 1).sum()), int((lado == -1).sum()))
        # O resto da borda fica com o lábio mais próximo pela malha.
        frente = self.perto & (y < -.1605) & (ax < .0138)
        fila = list(np.flatnonzero(lado))
        while fila:
            prox = []
            for a in fila:
                for b in viz[a]:
                    if frente[b] and lado[b] == 0:
                        lado[b] = lado[a]
                        prox.append(b)
            fila = prox
        # Cantos e fundo recebem a média dos vizinhos.
        livres = np.flatnonzero(self.perto & (lado == 0))
        for _ in range(60):
            for i in livres:
                v = [lado[b] for b in viz[i] if self.perto[b]]
                lado[i] = sum(v) / len(v) if v else 0
        self.labio = lado
        # Por dentro: tudo que se alcança a partir do fundo sem passar pela quina do lábio.
        self.bolsa = self.perto & (y > -.1735) & (z > .6485) & (z < .6655) & ~((self.nor[:, 1] < -.55) & (y < -.1685))

    def boca(self, desce=0., sobe=0., largura=1., canto=0., frente=0., dentes='cima', torto=0., reto=0., curva_baixo=.42, arco=0.):
        """Abre e molda a boca.

        `desce` e `sobe` são o quanto cada lábio anda, `canto` levanta ou baixa
        os cantos, `arco` curva a linha inteira, `frente` faz bico e `reto`
        achata o lábio de cima.
        """
        p, ax = self.p, self.ax
        x, y, z = p.T
        d = np.zeros_like(p)
        W = .0149
        perfil = np.power(np.clip(1 - (ax / W) ** 2, 0, 1), curva_baixo)
        chao = suave((.040 - ax) / .030)
        labio_z = .6552
        # Pele abaixo do lábio até o queixo, que acompanha um pouco.
        q = np.clip((z - .612) / (labio_z - .612), 0, 1)
        baixo = self.pele & (z < labio_z) & (y < -.09) & ~self.perto
        larg = np.clip(1 - (ax / .034) ** 2, 0, 1)
        d[:, 2] -= np.where(baixo, desce * (.14 + .62 * q) * larg, 0)
        cima = self.pele & (z >= labio_z) & (z < .682) & (y < -.13) & ~self.perto
        d[:, 2] += np.where(cima, sobe * .6 * larg * suave((.682 - z) / .024), 0)
        # Lábios e interior: cada vértice segue o lábio a que pertence.
        s = self.perto
        longe = np.clip((.6535 - z) / .012, 0, 1)
        alto = np.clip((z - .657) / .012, 0, 1)
        plano = perfil * (1 - reto) + reto * np.clip(perfil * 3, 0, 1)
        fora = ~self.bolsa
        de_cima = sobe * plano * np.where(fora, 1 - alto * .4, 1)
        de_baixo = -desce * perfil * np.where(fora, 1 - longe * .25, 1.03)
        t = (self.labio + 1) / 2
        d[s, 2] = (de_cima * t + de_baixo * (1 - t))[s]
        g = self.e(M.LINGUA)
        d[g, 2] = (-desce * .80 - .0005)
        # O queixo recua quando desce, seguindo a curva do rosto.
        recuo = np.minimum(d[:, 2], 0) * -.50
        d[:, 1] += recuo
        # Dentes: só a fileira de cima, ou as duas cerradas.
        g = self.e(M.DENTES)
        topo = .6639 + np.clip(ax - .010, 0, 1) * .22
        if dentes == 'cima':
            d[g, 2] = (topo - .0044 + sobe * .55 - (topo - z) * .30 - z)[g]
            d[g, 1] = .0012
        elif dentes == 'dois':
            d[g, 1] = .0004
        else:
            d[g, 2] = (topo + .004 - (topo - z) * .15 - z)[g]
            d[g, 1] = .003
        # Arredonda: o lábio de baixo fecha em U, e o traço pintado além do canto
        # se recolhe para não sobrar como bigode.
        abre = np.clip(desce / .012, 0, 1)
        d[:, 0] -= np.where(self.perto | self.e(M.LINGUA), x * .20 * abre * np.clip((1 - self.labio) / 2, 0, 1) * suave((ax - .003) / .009), 0)
        traco = self.pele & (y < -.15) & (ax > .0128) & (ax < .027) & (z > .645) & (z < .672)
        d[:, 0] -= np.where(traco, self.lado * (ax - .0128) * .80 * np.clip(desce / .005, 0, 1), 0)
        # Largura, cantos e bico valem para tudo em volta, com queda suave.
        raio = np.hypot(ax / .034, (z - .656) / .026)
        peso = 1 - suave((raio - .38) / .62)
        area = (self.pele & (y < -.10)) | self.e(M.LINGUA) | self.e(M.DENTES)
        peso = np.where(area, peso, 0)
        fator = np.where(self.e(M.DENTES), 1 + (largura - 1) * .35, largura)
        d[:, 0] += x * (fator - 1) * peso
        # A boca que alarga acompanha a curva da face.
        d[:, 1] += np.where(self.pele, np.maximum(0, (ax * largura) ** 2 - ax ** 2) * 9 * peso, 0)
        no_canto = suave((ax - .004) / .012) * peso
        lado_t = 1 + torto * self.lado
        d[:, 2] += canto * no_canto * lado_t + arco * (.3 - np.minimum(ax / .0195, 1.1) ** 2) * suave((.037 - ax) / .017) * np.where(area, suave((.030 - np.abs(z - .657)) / .018), 0)
        d[:, 1] -= frente * peso * suave((.020 - ax) / .016)
        return d

    # ---------- registro ----------
    def grava(self, nome, d):
        self.formas[nome] = d

    def aplica(self):
        ob = self.ob
        ob.shape_key_add(name='Base')
        for nome, d in self.formas.items():
            k = ob.shape_key_add(name=nome)
            k.data.foreach_set('co', (self.p + d).ravel())
            k.slider_max = 1
        for k in ob.data.shape_keys.key_blocks[1:]:
            k.value = 0


def montar(ob):
    r = Rosto(ob)
    zc = lambda x: curva(CIMA, x)[1]
    zb = lambda x: curva(BAIXO, x)[1]
    # Olho fechado comum: a linha fica no terço de baixo, em curva para baixo.
    fechado = lambda x: zb(x) + (zc(x) - zb(x)) * .20
    arco = lambda x: .7205 + .0235 * np.clip(1 - ((x - .0742) / .0375) ** 2, 0, 1)
    for nome, l in (('piscar_E', (1,)), ('piscar_D', (-1,))):
        r.grava(nome, r.fechar(fechado, fino=.55, lados=l))
    r.grava('olhos_riso', r.fechar(arco, fino=.6, dobra=.25))
    r.grava('olhos_susto', r.palpebras(lambda x: zc(x) + .0055, lambda x: zb(x) - .003, dobra=.8))
    r.grava('olhos_tedio', r.palpebras(lambda x: np.minimum(zc(x), .7355), zb, fino=.8))
    r.grava('olhos_brava', r.palpebras(lambda x: np.minimum(zc(x), .7335 + (x - .037) * .36), lambda x: zb(x) + .003, fino=.95))
    r.grava('olhos_triste', r.palpebras(lambda x: np.minimum(zc(x), .7600 - (x - .037) * .34), lambda x: zb(x) + .002, fino=.9))
    r.grava('olhar_E', r.olhar(.0125, 0))
    r.grava('olhar_D', r.olhar(-.0125, 0))
    r.grava('olhar_cima', r.olhar(0, .0095))
    r.grava('olhar_baixo', r.olhar(0, -.0085))
    r.grava('iris_pequena', r.iris(.66))
    r.grava('sobr_brava', r.sobrancelha(-.0185, .0015, 2.1))
    r.grava('sobr_triste', r.sobrancelha(.004, -.0125, 1.9))
    r.grava('sobr_alta', r.sobrancelha(.0065, .0045, 1.7, arco=.003))
    r.grava('sobr_torta', r.sobrancelha(.007, .009, 1.8, lados=(1,)) + r.sobrancelha(-.013, -.002, 1.8, lados=(-1,)))
    # Fala: as cinco vogais. Boca fechada (M, B, P) é o rosto parado.
    r.grava('fala_A', r.boca(desce=.0165, sobe=.0030, largura=1.22))
    r.grava('fala_E', r.boca(desce=.0095, sobe=.0028, largura=1.34))
    r.grava('fala_I', r.boca(desce=.0050, sobe=.0030, largura=1.42, dentes='dois'))
    r.grava('fala_O', r.boca(desce=.0125, sobe=.0035, largura=.86, frente=.003, dentes='nada'))
    r.grava('fala_U', r.boca(desce=.0055, sobe=.0020, largura=.58, frente=.0045, dentes='nada'))
    # Bocas de emoção.
    r.grava('boca_sorriso', r.boca(largura=1.24, arco=-.0055))
    r.grava('boca_riso', r.boca(desce=.0175, sobe=.0012, largura=1.52, canto=.0050, reto=.8))
    r.grava('boca_triste', r.boca(largura=.95, arco=.0125))
    r.grava('boca_grito', r.boca(desce=.0260, sobe=.0062, largura=1.36, canto=-.002, reto=.4))
    r.grava('boca_dentes', r.boca(desce=.0058, sobe=.0040, largura=1.38, canto=-.0025, dentes='dois', reto=.6, curva_baixo=.35))
    r.grava('boca_bico', r.boca(largura=.62, arco=.0075, frente=.0035))
    r.grava('boca_torta', r.boca(largura=1.12, canto=.0040, torto=1.1))
    r.aplica()
    return r
