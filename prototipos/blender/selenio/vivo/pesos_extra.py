"""O que as regras do corpo.json não fazem no Selênio: a ponta do capuz, a boca das mangas e o indicador da mão E."""
import numpy as np


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ajustar(k, me, pc, nomes):
    p, J = k.p, {n: np.array(v) for n, v in k.cfg['juntas'].items()}
    osso = lambda n: k.w.setdefault(n, np.zeros(len(p)))

    def passa(de, para, t):
        v = osso(de) * t
        k.w[de] = k.w[de] - v
        osso(para)[:] += v
    # A ponta mole de trás do capuz balança.
    a, b = (np.array(v) for v in next(c for c in k.cfg['soltas'] if c['nome'] == 'ponta')['pontos'])
    d = (b - a) / np.linalg.norm(b - a)
    t = suave(((p - a) @ d) / np.linalg.norm(b - a) * .9 - .05) * (pc == nomes.index('capuz')) * suave((p[:, 1] - .100) / .05) * suave((p[:, 2] - .800) / .02)
    passa('cabeca', 'ponta1', t)
    # Manga: do cotovelo à boca o pano passa do antebraço para as quatro varetas em volta dele.
    for s, lado in (('E', 1), ('D', -1)):
        g = pc == nomes.index('manga_' + s)
        X = np.array((lado, 1, 1.))
        co, pu = J['cotovelo'] * X, J['pulso'] * X
        u = (pu - co) / np.linalg.norm(pu - co)
        q = p - co
        ao_longo = q @ u / np.linalg.norm(pu - co)
        frente = np.array((0, -1., 0)) - u * (u @ (0, -1., 0))
        frente /= np.linalg.norm(frente)
        cima = np.cross(frente, u)
        cima *= np.sign(cima[2])
        passa(f'antebraco_{s}', f'punho_{s}1', g * 1.)
        r = suave((ao_longo - .06) / .74) * g
        ang = np.degrees(np.arctan2(q @ frente, q @ cima)) % 360          # 0 em cima, 90 na frente
        for i, n in enumerate(('alto', 'frente', 'baixo', 'tras')):
            perto = np.clip(1 - np.abs((ang - 90 * i + 180) % 360 - 180) / 90, 0, 1)
            osso(f'{n}_{s}1')[:] += osso(f'punho_{s}1') * r * suave(perto)
        k.w[f'punho_{s}1'] = k.w[f'punho_{s}1'] * (1 - r)
    # O indicador sai do pacote dos dedos.
    a, b = J['pulso'], J['ponta']
    u = (b - a) / np.linalg.norm(b - a)
    q = p - a
    alto, lado = q @ u, -q[:, 1]
    meio = np.interp(alto, (.073, .132), (.0302, .0313))
    quem = np.isin(pc, [nomes.index('mao_E'), nomes.index('unha_E')])
    t = np.clip((lado - meio) / .004 + .5, 0, 1) * quem
    for de, para in (('dedos_E', 'indicador1'), ('dedos2_E', 'indicador2')):
        passa(de, para, t)
