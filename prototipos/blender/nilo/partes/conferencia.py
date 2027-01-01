"""Não é parte do modelo: mede se a cabeça e o cabelo cabem no chapéu e se a vara cabe na mão.

comum/rodar.sh nilo <pasta> --partes conferencia --barro --vistas ""
"""
from atelie import *
import medidas as M
from partes import bigode, cabelo, chapeu as C, maos, rosto, vara


def construir():
    c = C.CONTORNO
    copa = curva(c[:10, 1], c[:10, 0])
    for p in rosto.construir()[:1] + cabelo.construir():
        r, w, _ = C.local(p.V)
        dentro = w > .0195
        print(f'  {p.nome}: {dentro.sum()} pontos acima da aba; folga menor até a copa', f'{(copa(np.clip(w, .0195, .1755)) - r)[dentro].min():.4f}' if dentro.any() else '-')
        na_aba = np.abs(w) <= .0195
        print(f'    na grossura da aba: raio maior {r[na_aba].max():.4f}; a faixa vai a {C.FAIXA[:, 0].max():.4f} e a aba a {c[:, 0].max():.4f}')
    # Quanto a aba deixa ver, para uma câmera de frente: ângulo em que ela encobre o alto, o meio e o pé do olho.
    centro, frente, cima = M.eixos_do_chapeu()
    beira = centro + frente * .3205 - cima * .0170
    for nome, dz in (('alto', 1), ('meio', 0), ('pé', -1)):
        z = M.OLHO['z'] + dz * M.OLHO['rz']
        y = float(rosto.fundo_olho(np.array(M.OLHO['x']), np.array(z)))
        print(f'  {nome} do olho some com a câmera a {np.degrees(np.arctan2(beira[2] - z, y - beira[1])):.0f} graus')
    q = [np.linalg.norm(np.array(d['eixo'][1]) - d['eixo'][3]) + 2 * d['raio'][2] for d in maos.DEDOS]
    print('  comprimento dos dedos', np.round(q, 4), '; volta da vara na mão', round(float(2 * np.pi * vara.RAIO(0.)), 4))
    return []
