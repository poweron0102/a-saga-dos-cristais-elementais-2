"""O indicador da mão E sai do pacote dos dedos e ganha osso próprio: é ele que empurra os óculos em `ajeitar_oculos` e que aponta.

Nos outros movimentos ele repete os dedos: veja `_passo` em clipes_extra.py.
"""
import numpy as np

PULSO = np.array((.2165, .0170, .3520))
PONTA, LADO = np.array((.70076, .01659, -.71320)), np.array((-.05853, -.99502, -.08065))     # eixos da mão em ../partes/maos.py: para os dedos e para o indicador


def ajustar(k, me, pc, nomes):
    p = k.p - PULSO
    alto, lado = p @ PONTA, p @ LADO
    meio = np.interp(alto, (.0567, .1000), (.0200, .0282))         # o vão entre o indicador e o médio
    s = np.clip((lado - meio) / .003 + .5, 0, 1) * (pc == nomes.index('mao_E'))
    for de, para in (('dedos_E', 'indicador1'), ('dedos2_E', 'indicador2')):
        k.w[para] = k.w.get(para, 0) + k.w[de] * s
        k.w[de] = k.w[de] * (1 - s)
