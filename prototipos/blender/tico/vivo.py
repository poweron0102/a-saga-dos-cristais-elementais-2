"""O rosto do Tico em movimento: o que muda de ../comum/expressoes.py.

A boca aprovada é pintada aberta e bem mais larga que o recorte padrão. O modelo que entra aqui é montado sem ela:
SEM_BOCA=1 comum/rodar.sh tico <pasta> --tam 2048 --final      e depois ENTRADA=<pasta>/tico.blend
A malha parada é um sorriso fechado; `boca_sorrisao` devolve o sorriso aprovado, ponto por ponto da curva pintada.
"""
from atelie import *
import medidas as M

M.NARIZ_Z = .6345                   # só para o recorte: a pele de cima da boca é medida abaixo do nariz, que é arrebitado e estragava o ajuste

ROSTO = dict(
    z0=.5965, larg=.0615, sobr=.62, bojo=.0050,
    parada=(.0400, .0072),
    linha='#7a3b2e', fio='#4a2420',
    formas={  # nas medidas do Rudeus; aqui já saem 1,56 vez maiores por causa de larg. São maiores que as dos adultos
        'fala_A': (.0240, .0030, .0070, -.0210, .0036, 0, dict(redonda=.8, cheia=.62, dente=-.0022)),
        'fala_E': (.0265, .0040, .0062, -.0140, .0020, 0, dict(redonda=.8, cheia=.7, dente=-.0022)),
        'fala_I': (.0290, .0052, .0060, -.0094, .0007, 0, dict(redonda=.8, cheia=.7, lingua=.3, dente=-.0034)),
        'fala_O': (.0165, -.0020, .0062, -.0180, .0034, .0025, dict(dente=.0050, lingua=.2)),
        'fala_U': (.0125, -.0020, .0022, -.0098, .0014, .0040, dict(dente=.0060, lingua=.2)),
        'boca_sorriso': (.0340, .0100, -.0006, -.0006, 0, 0, dict(redonda=1, dc=0)),
        'boca_riso': (.0375, .0092, .0080, -.0215, .0036, 0, dict(redonda=.9, cheia=.70, dente=-.0050)),
        'boca_triste': (.0220, -.0050, .0010, .0010, 0, 0, dict(redonda=1, dc=0)),
        'boca_grito': (.0265, -.0004, .0076, -.0235, .0060, 0, dict(redonda=.7, cheia=.6, dente=-.0012)),
        'boca_dentes': (.0300, .0000, .0074, -.0105, .0008, 0, dict(redonda=.5, dc=0, db=0, lingua=-.2)),
        'boca_bico': (.0150, -.0010, .0006, .0006, 0, .0030, dict(redonda=1, dc=0)),
        'boca_torta': (.0265, -.0010, -.0036, -.0036, 0, 0, dict(redonda=1, torto=.0088, dc=0)),
    },
)
DENTE = .0590                      # meia largura das arcadas: acabam aqui também no sorriso pintado, e o canto fica escuro
FOLGA = .0018                      # o que se mexe no rosto passa a pelo menos isso dos óculos


def limpar(m):
    """Ajusta a boca de comum/ a um rosto pequeno com boca larga, antes do recorte."""
    B = m.B

    class Boca(B.Boca):
        def gravar(s):
            # As arcadas de fábrica são 1,22 vez a boca e passariam para fora do queixo. O pescoço sobe por dentro da cabeça e a cavidade batia nele.
            y0, y1 = s.pele_y(np.array([(0, 0, s.z0), (s.larg * 1.22, 0, s.z0)]))
            pesc = [i for i, n in enumerate(m.NOMES) if n == 'colo']
            q = m.P0[np.isin(m.peca0, pesc)]
            q = q[(np.abs(q[:, 0]) < .05) & (np.abs(q[:, 2] - s.z0) < .03)]
            fundo = q[:, 1].min() - .004 if len(q) else 9.
            funda = max(v.co.y for v in s.bm.verts if v[s.PARTE] == 1)
            borda = min(v.co.y for v in s.bm.verts if v[s.PARTE] == 1)
            for v in s.bm.verts:
                k = v[s.PARTE]
                if k in (2, 3):
                    u = v.co.x / (s.larg * 1.22)
                    resto = v.co.y - (y0 + (y1 - y0) * .85 * u * u)
                    v.co.x = u * DENTE
                elif k == 4:
                    u = v.co.x / (s.larg * (.86 + .14 * min(v[s.PROF] / .4, 1)))
                    resto = v.co.y - (y0 + (y1 - y0) * .85 * u * u)
                    v.co.x *= .86
                    resto = min(resto, fundo - .004 - s.pele_y((v.co.x, 0, s.z0))[0])
                elif k == 1:
                    v.co.y = borda + (v.co.y - borda) * min(1, (fundo - borda) / (funda - borda))
                    continue
                else:
                    continue
                v.co.y = s.pele_y((v.co.x, 0, s.z0))[0] + resto
            diz(f'boca: pescoço em y {fundo + .004:.4f}; cavidade de {borda:.4f} a {min(funda, fundo):.4f}')
            return super().gravar()

        def preparar(s, mexe, **k):
            # O canto do sorriso aprovado sobe muito: com o alcance de fábrica a bochecha dobrava. Perto do nariz o alcance some.
            k['Rcima'] = .031
            super().preparar(mexe, **k)
            z = s.Q[:, 2]
            s.peso = np.where(s.pele & (s.papel == 0), s.peso * (1 - suave(.6250, .6380, z)), s.peso)
            rosto = (s.de < 0) | (m.peca0[s.de] == m.NOMES.index('rosto'))
            s.tri_pele = [t for t in s.tri_pele if rosto[list(t)].all()]     # sem o pescoço de dentro da cabeça, que empurrava os dentes do meio
    B.Boca = Boca


def sorrisao(m, p):
    """Leva a boca à curva pintada de partes/rosto.py, com uma fileira só de dentes que acaba antes do canto."""
    b, R = m.b, m.R
    meia = R.BOCA_LINHA                          # a borda da malha fica do lado de dentro do contorno pintado
    larg = .0668 - meia
    pq = b.pq
    x = pq[:, 0] / b.larg * larg
    em_cima = pq[:, 2] > b.z0
    q = np.minimum(np.abs(x) * .0668 / larg, .0668)
    alvo = np.stack([x, 0 * x, np.where(em_cima, R.BOCA_CIMA(q) - meia, R.BOCA_BAIXO(q) + meia)], 1)
    canto = float(R.BOCA_CIMA(.0668)) - .0006
    fim = suave(.0560, .0668, q)                 # no canto as duas bordas se encontram
    alvo[:, 2] = np.where(em_cima, np.maximum(alvo[:, 2], canto * fim + alvo[:, 2] * (1 - fim)), np.minimum(alvo[:, 2], canto))
    alvo[:, 1] = b.pele_y(alvo)
    Q = b.Q
    d = (b.W @ (alvo - pq)) * b.peso[:, None]
    s = b.pele & (b.peso > 0)
    d[s, 1] = ((b.pele_y(Q + d) - b.pele_y(Q)) * suave(0, .4, b.peso))[s]
    s = b.parte == 1
    d[s] *= (1 - .75 * b.prof[s])[:, None]
    p = p.copy()
    usa = b.parte < 2
    p[usa] = (Q + d)[usa]
    # Dentes: a fileira de cima cobre a boca toda; a de baixo e a língua ficam escondidas atrás dela.
    y0 = lambda s: b.pele_y(np.stack([Q[s, 0], 0 * Q[s, 0], 0 * Q[s, 0] + b.z0], 1))
    for k, z0, z1, estreita, recua in ((2, .5690, .6200, 1., 0), (3, .5800, .5980, .85, .004), (4, .5800, .5900, .8, .006)):
        s = b.parte == k
        z = Q[s, 2]
        p[s, 0] = Q[s, 0] * estreita
        p[s, 2] = z0 + (z1 - z0) * (z - z.min()) / np.ptp(z)
        alt = p[s] if k == 2 else np.stack([p[s, 0], 0 * z, 0 * z + b.z0], 1)
        p[s, 1] = b.pele_y(alt) + (Q[s, 1] - y0(s)) + recua
    return b._recolher(p, .0022)


def formas(m, olhos, boca):
    boca['boca_sorrisao'] = sorrisao(m, boca['boca_sorrisao'])
    conferir_oculos(m, olhos, boca)


def conferir_oculos(m, olhos, boca):
    """Nada do rosto encosta nos óculos em nenhuma forma. Quem passaria da folga recua para dentro."""
    nomes = lambda *q: np.isin(m.PC, [i for i, n in enumerate(m.NOMES) if n.split('_')[0] in q])
    aro, cara = nomes('aro', 'ponte'), nomes('rosto', 'cilio', 'sobrancelha')
    Q = m.b.Q
    faces = [tuple(f.vertices) for f in m.me.polygons if aro[f.vertices[0]]]
    arv = BVHTree.FromPolygons(Q.tolist(), faces)
    perto = np.flatnonzero(cara & (Q[:, 1] < -.10) & (Q[:, 2] > .60) & (Q[:, 2] < .79))

    def distancia(p):
        r = np.full(len(perto), .05)
        for k, i in enumerate(perto):
            co, n, _, d = arv.find_nearest(Vector(p[i]), .02)
            if co is not None:
                r[k] = d if (Vector(p[i]) - co).dot(n) > 0 else -d
        return r
    base = distancia(m.fechada)
    pior = []
    for n, v in [*olhos.items(), *boca.items()]:
        p = m.fechada + v if n in olhos else v
        d = distancia(p)
        k = int(d.argmin())
        antes = d[k]
        for _ in range(4):
            falta = np.minimum(FOLGA, base) - d
            if falta.max() < 1e-4:
                break
            p[perto, 1] += np.clip(falta, 0, None) * 1.1
            d = distancia(p)
        if n in olhos:
            olhos[n] = p - m.fechada
        pior.append((antes, d.min(), n, m.NOMES[m.PC[perto[k]]]))
    diz(f'óculos: folga parada {base.min():.4f}; nas formas, antes e depois de recuar:', '; '.join(f'{n} {a:.4f}>{b:.4f} ({q})' for a, b, n, q in sorted(pior)[:6]))
