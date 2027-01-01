"""Pesos que as regras do corpo.json não fazem: o cabelo em cinco correntes lado a lado, as mechas do rosto, a manga que termina no manguito e os dedos."""
import numpy as np

VOLTA = ((-100, 'cabeloa'), (-140, 'cabelob'), (-180, 'cabeloc'), (-220, 'cabelod'), (-260, 'cabeloe'))      # graus em volta da cabeça: 0 é a frente, -90 o lado D

DOBRA = .050, .084                 # da manga: quanto antes do cotovelo ela começa a dobrar, e em que comprimento


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ajustar(k, me, pc, nomes):
    p, J = k.p, {n: np.array(v) for n, v in k.cfg['juntas'].items()}
    x, y, z = p.T
    osso = lambda n: k.w.setdefault(n, np.zeros(len(p)))
    da = lambda *ns: np.isin(pc, [nomes.index(n) for n in ns])

    def passa(de, para, t):
        v = osso(de) * t
        k.w[de] = k.w[de] - v
        osso(para)[:] += v
    # Cabelo: solta-se de z 0,72 para baixo, menos perto do pescoço, onde a parede de dentro fecha.
    cab = da('cabelo_calota')
    ang = np.degrees(np.arctan2(x, -(y - .03)))
    tras = suave((np.abs(ang) - 62) / 22)
    f = suave((.725 - z) / .110) * suave((np.hypot(x, y - .02) - .045) / .070) * tras * cab
    a = np.clip(np.where(ang > 0, ang - 360, ang), -260, -100)
    baixo = suave((.640 - z) / .040 + .5)
    for c, n in VOLTA:
        w = np.clip(1 - np.abs(a - c) / 40, 0, 1)
        osso(n + '1')[:] += f * w * (1 - baixo)
        osso(n + '2')[:] += f * w * baixo
    osso('cabeca')[:] -= f
    # As duas mechas que emolduram o rosto: só a ponta mexe.
    f = suave((.785 - z) / .090) * (1 - tras) * suave((np.abs(x) - .078) / .020) * cab
    for s, lado in (('E', 1), ('D', -1)):
        passa('cabeca', f'mecha1_{s}', f * (x * lado > 0))
    for s, lado in (('E', 1), ('D', -1)):
        X = np.array((lado, 1, 1.))
        # A manga é fofa e curta depois do cotovelo: a dobra começa antes dele, e os três últimos anéis vão inteiros com o manguito.
        om, co, pu = J['braco'] * X, J['cotovelo'] * X, J['pulso'] * X
        n = (co - om) / np.linalg.norm(co - om) + (pu - co) / np.linalg.norm(pu - co)
        ao_longo = (p - co) @ (n / np.linalg.norm(n))
        m = da(f'manga_{s}')
        junto = osso(f'braco_{s}') + osso(f'antebraco_{s}')
        t = suave((ao_longo + DOBRA[0]) / DOBRA[1])
        k.w[f'braco_{s}'] = np.where(m, junto * (1 - t), k.w[f'braco_{s}'])
        k.w[f'antebraco_{s}'] = np.where(m, junto * t, k.w[f'antebraco_{s}'])
        # Dedos: o indicador das duas mãos e o médio da mão que dedilha têm osso próprio.
        a, b = J['pulso'] * X, J['ponta'] * X
        u = (b - a) / np.linalg.norm(b - a)
        alto, ao_lado = (p - a) @ u, -p[:, 1] - .010                 # da mão para a ponta; do mínimo para o polegar
        meio = np.interp(alto, (.054, .072, .086, .100), (.0190, .0220, .0245, .0262)) + .0018 * alto / .1
        mao = da(f'mao_{s}')
        quem = np.clip((ao_lado - meio) / .003 + .5, 0, 1) * mao
        dois = (('indicador', quem),) if s == 'E' else (('dedilhai', quem), ('dedilham', np.clip((ao_lado - .0015) / .003 + .5, 0, 1) * mao))
        for n, t in dois:
            for de, para in ((f'dedos_{s}', n + '1'), (f'dedos2_{s}', n + '2')):
                passa(de, para, t)
        # Cada unha vai inteira no osso da ponta do seu dedo.
        un = np.flatnonzero(da(f'unha_{s}'))
        for w in k.w.values():
            w[un] = 0
        for g in np.split(un, len(un) // 25):
            c = p[g].mean(0)
            h, v = (c - a) @ u, -c[1] - .010
            if h < .070:
                n = f'polegar_{s}'
            elif v > .024:
                n = 'indicador2' if s == 'E' else 'dedilhai2'
            elif v > .0015 and s == 'D':
                n = 'dedilham2'
            else:
                n = f'dedos2_{s}'
            osso(n)[g] = 1
