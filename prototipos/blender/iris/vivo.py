"""O rosto da Íris no expressoes.py: o que é só dela."""
import numpy as np
import medidas as M

M.NARIZ_Z = .6850                   # só para o recorte da boca: a pele é medida abaixo do nariz, que fica perto e estragava o ajuste

ROSTO = dict(desce=(.86, .50, .17))  # o anel junto da beira desce quase inteiro: a tinta escura da beira não estica em pelos


def limpar(m):
    """Ajusta boca.py a um rosto raso, de boca pequena e sorriso que sobe muito."""
    B = m.B

    class Boca(B.Boca):
        def _anel_da_borda(s):
            # boca.py procura a beira do recorte em y < -0,12; aqui ela passa em -0,115.
            prox = {}
            for e in s.bm.edges:
                if e.is_boundary and all(abs(v.co.x) < s.larg + .03 and abs(v.co.z - s.z0) < .035 and v.co.y < -.09 for v in e.verts):
                    a, b = e.verts
                    prox.setdefault(a, []).append(b)
                    prox.setdefault(b, []).append(a)
            anel = [next(iter(prox))]
            while len(anel) < len(prox):
                anel.append(next(v for v in prox[anel[-1]] if v not in anel[-2:] and v is not anel[0]))
            return anel

        def preparar(s, mexe, **k):
            # Acima do canto a pele sobe junto até mais longe, senão o sorriso a espreme num vinco. Na ponta do nariz ela não mexe.
            k['Rcima'] = .0200
            super().preparar(mexe, **k)
            x, z = np.abs(s.Q[:, 0]), s.Q[:, 2]
            nariz = B.suave((z - .6740) / .0100) * (1 - B.suave((x - .0070) / .0120))
            s.peso = np.where(s.pele & (s.papel == 0), s.peso * (1 - nariz), s.peso)
    B.Boca = Boca


def formas(m, olhos, boca):
    asa_do_cilio(m, olhos)
    fim_do_cilio(m, olhos)
    iris_por_dentro(m, olhos)


# Olho fechado: até onde vai cada ponta do cílio, a partir do fim da linha (x para fora, z para cima), a comprida e a curta.
PONTAS = (.0125, .0040), (.0070, .0100)


def asa_do_cilio(m, olhos):
    """Olho fechado: as duas pontas nascem no fim da linha e continuam a curva dela. Só descendo junto, elas cruzavam a linha."""
    o, Q = m.OL, m.OL.Q
    c = m.da('cilio_E', m.PC) | m.da('cilio_D', m.PC)
    onde = np.flatnonzero(c)
    pontas = [onde[g] for g in o.pontas_do_cilio(c)]
    for nome, lado in (('piscar_E', 1), ('piscar_D', -1)):
        d, E = olhos[nome], np.array((lado, 1, 1))
        meus = sorted((g for g in pontas if np.sign(Q[g[0], 0]) == lado), key=lambda g: -np.ptp(np.abs(Q[g, 0])))
        solto = np.zeros(len(Q), bool)
        solto[np.concatenate(meus)] = True
        arco = (Q + d)[c & ~solto & (np.sign(Q[:, 0]) == lado)] * E
        # A ponta de dentro vai até o canto do olho: ali sobrava um risco claro entre ela e o nariz.
        qual = np.flatnonzero(c & ~solto & (np.sign(Q[:, 0]) == lado))
        k = np.clip(1 - (arco[:, 0] - arco[:, 0].min()) / .0130, 0, 1)[:, None]
        d[qual] += k * np.array((-.0042 * lado, 0, .0030))
        fim = arco[arco[:, 0] > arco[:, 0].max() - .0015].mean(0)
        base = arco[np.abs(arco[:, 0] - (fim[0] - .0120)) < .0030].mean(0)
        for g, (dx, dz) in zip(meus, PONTAS):
            q = Q[g] * E
            t = (q[:, 0] - q[:, 0].min()) / np.ptp(q[:, 0])
            k = np.linspace(0, 1, 6)
            meio = np.array([q[np.abs(t - v) < .16].mean(0) for v in k])
            meio = np.stack([np.interp(t, k, meio[:, i]) for i in range(3)], 1)
            alvo = fim + (dx, .0035, dz)
            u = t[:, None]
            vai = (1 - u) ** 2 * base + 2 * u * (1 - u) * fim + u ** 2 * alvo
            p = vai + (q - meio) * (.6, .8, .60)
            p[:, 1] = np.minimum(p[:, 1], m.R.pele(m.R.angulo(p[:, 0], p[:, 2]), p[:, 2])[:, 1] - .0002)
            d[g] = (p - q) * E


def iris_por_dentro(m, olhos):
    """Olhando de lado, a íris passa do canto do olho: o que passa entra atrás da pele, em vez de furá-la perto do nariz."""
    for nome in ('olhar_E', 'olhar_D', 'olhar_cima', 'olhar_baixo'):
        s = m.da('iris_E', m.PC) | m.da('iris_D', m.PC)
        p = m.OL.Q[s] + olhos[nome][s]
        x, z = np.abs(p[:, 0]), p[:, 2]
        fora = np.clip((m.R.no_olho(x, z)[0] - 1.) / .03, 0, 1)
        olhos[nome][s, 1] += np.maximum(m.R.pele(m.R.angulo(x, z), z)[:, 1] + .0012 - p[:, 1], 0) * fora


def fim_do_cilio(m, olhos):
    """O arco passa do canto de fora e desce um pouco. Com a pálpebra brava ou triste, essa sobra vai inteira: ponto por ponto ela amassava."""
    o = m.OL
    c = m.da('cilio_E', m.PC) | m.da('cilio_D', m.PC)
    arco = np.flatnonzero(c)
    arco = np.setdiff1d(arco, arco[np.concatenate(o.pontas_do_cilio(c))])
    f = np.degrees(o.f[arco])
    for nome in ('olhos_brava', 'olhos_triste', 'olhos_susto'):
        d = olhos[nome]
        for lado in (1, -1):
            meu = np.sign(o.Q[arco, 0]) == lado
            fim = meu & (f < 18)
            d[arco[fim]] = d[arco[meu & (f >= 18) & (f < 30)]].mean(0) * np.interp(f[fim], (-24, 12), (.3, 1))[:, None]
