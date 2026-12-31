"""O indicador da mão E sai do pacote dos dedos e ganha osso próprio: é o dedo em riste de `ralhar` e `apontar`.

Nos outros movimentos ele repete os dedos: veja `Indicador` em clipes_extra.py.
"""
import numpy as np


def ajustar(k, me, pc, nomes):
    J = k.cfg['juntas']
    a, b = np.array(J['pulso']), np.array(J['ponta'])
    u = (b - a) / np.linalg.norm(b - a)
    p = k.p - a
    alto, lado = p @ u, -p[:, 1]                                   # da mão para a ponta; do mínimo para o polegar
    meio = np.interp(alto, (.050, .097), (.0192, .0270)) + .001     # o vão entre o indicador e o médio
    quem = np.isin(pc, [nomes.index('mao_E'), nomes.index('unha_E')])
    s = np.clip((lado - meio) / .003 + .5, 0, 1) * quem
    for de, para in (('dedos_E', 'indicador1'), ('dedos2_E', 'indicador2')):
        k.w[para] = k.w.get(para, 0) + k.w[de] * s
        k.w[de] = k.w[de] * (1 - s)
