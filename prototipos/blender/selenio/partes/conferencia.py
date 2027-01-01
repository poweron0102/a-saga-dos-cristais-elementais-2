"""Mede folgas em vez de montar peças: `rodar.sh selenio <pasta> --partes conferencia --barro --vistas ""`.

Menos quer dizer que atravessa. A barba também é medida com a cabeça girada e inclinada, presa à cabeça como vai ficar no esqueleto.
"""
from atelie import *
import medidas as M
from partes import barba, capuz, mangas, maos, pernas, tunica

EIXO = np.array((0, .010, .640))          # onde a cabeça gira


def folga(V, alvo, so=None):
    """Menor distância com sinal até a superfície de `alvo`, e onde."""
    b, r = alvo.bvh(), []
    V = V if so is None else V[so]
    for v in V:
        co, n, _, d = b.find_nearest(Vector(v))
        r.append(d if (Vector(v) - co).dot(n) >= 0 else -d)
    r = np.array(r)
    k = r.argmin()
    return f'{r[k]:+.4f} em ({V[k][0]:.3f}, {V[k][1]:.3f}, {V[k][2]:.3f}); {(r < .003).sum()} de {len(r)} pontos abaixo de 0,003'


def gira(V, z=0., x=0.):
    a, b = np.radians(z), np.radians(x)
    Rz = np.array([(np.cos(a), -np.sin(a), 0), (np.sin(a), np.cos(a), 0), (0, 0, 1)])
    Rx = np.array([(1, 0, 0), (0, np.cos(b), -np.sin(b)), (0, np.sin(b), np.cos(b))])
    return (V - EIXO) @ (Rz @ Rx).T + EIXO


def construir():
    t, f = tunica.tunica()
    b, m, mao = barba.barba(), mangas.manga(), maos.malha()
    solta = b.V[:, 2] < .600                   # abaixo da gola e da boca do capuz
    for nome, z, x in (('parada', 0, 0), ('girada 20', 20, 0), ('girada 35', 35, 0), ('para baixo 8', 0, 8), ('para baixo 15', 0, 15), ('para cima 15', 0, -15)):
        V = gira(b.V, z, x)
        print(f'  barba {nome}: túnica {folga(V, t, solta)}')
        print(f'  barba {nome}: manga {folga(V, m, solta)}')
    braco = np.linalg.norm(mao.V - np.array(M.BRACO['pulso']), axis=1) < .075
    print('  braço e manga:', folga(mao.V, m, braco & (mao.V[:, 0] > .235)))
    for p in (pernas.perna(), pernas.bota()):
        d = [folga(p.V, junta('pano', [t, f]), (p.V[:, 2] < .36) & (p.V[:, 2] > .10))]
        print(f'  {p.nome} e túnica:', *d)
    return [b]
