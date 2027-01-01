"""O indicador da mão E sai do pacote dos dedos e ganha osso próprio, para `apontar` e `conversa_brava`. Quem o estica é clipes_extra.py; nos outros movimentos ele repete os dedos."""
import numpy as np


def ajustar(k, me, pc, nomes):
    J = k.cfg['juntas']
    a, b = np.array(J['pulso']), np.array(J['ponta'])
    u = (b - a) / np.linalg.norm(b - a)
    alto, lado = (k.p - a) @ u, -k.p[:, 1]                          # da mão para a ponta; do mínimo para o polegar
    meio = np.interp(alto, (.060, .110), (.0130, .0165))            # o vão entre o indicador e o médio
    s = np.clip((lado - meio) / .003 + .5, 0, 1) * (pc == nomes.index('mao_E'))
    for de, para in (('dedos_E', 'indicador1'), ('dedos2_E', 'indicador2')):
        k.w[para] = k.w.get(para, 0) + k.w[de] * s
        k.w[de] = k.w[de] * (1 - s)
