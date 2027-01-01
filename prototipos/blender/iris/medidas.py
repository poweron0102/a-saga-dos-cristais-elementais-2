"""Ponte para as ferramentas de comum/, que procuram `medidas.py` e `partes/` na pasta da personagem.

As medidas e as peças da Íris moram em ferramentas/, de quando ela era a única. Aqui não há medida nenhuma: mude lá.
"""
import os
import sys

_la = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ferramentas')
sys.path.insert(0, _la)                       # é por aqui que `partes.rosto` é achado; o atelie.py de comum/ já foi carregado antes
with open(os.path.join(_la, 'medidas.py')) as _f:
    exec(compile(_f.read(), _f.name, 'exec'))
