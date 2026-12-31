"""Dois ajustes. A cintura da calça sobe com o peitoral, senão abre um vão quando ela se curva. E o indicador da mão E sai do pacote dos dedos e ganha osso próprio, para `apontar` e `ordenar`. Quem o move é duras.py."""
import numpy as np


def ajustar(k, me, pc, nomes):
    J = k.cfg['juntas']
    a, b = np.array(J['pulso']), np.array(J['ponta'])
    u = (b - a) / np.linalg.norm(b - a)
    p = k.p - a
    alto, lado = p @ u, -p[:, 1]                                   # da mão para a ponta; do mínimo para o polegar
    meio = np.interp(alto, (.058, .107), (.0190, .0268)) + .002     # o vão entre o indicador e o médio
    s = np.clip((lado - meio) / .003 + .5, 0, 1) * (pc == nomes.index('mao_E'))
    for de, para in (('dedos_E', 'indicador1'), ('dedos2_E', 'indicador2')):
        k.w[para] = k.w.get(para, 0) + k.w[de] * s
        k.w[de] = k.w[de] * (1 - s)
    # Cintura: abaixo do cinto manda o quadril; dentro do peitoral, a coluna e o peito.
    calca = pc == nomes.index('calca')
    t = np.clip((k.p[:, 2] - .398) / .040, 0, 1)
    t = t * t * (3 - 2 * t) * calca
    q = k.w['quadril'].copy()
    for osso, parte in (('coluna', .4), ('peito', .6)):
        k.w[osso] = k.w[osso] + q * t * parte
    k.w['quadril'] = q * (1 - t)
