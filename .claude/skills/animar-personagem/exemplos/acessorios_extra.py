"""Exemplo de acessório: um martelo na mão direita. Copie para a pasta de trabalho e troque.

`acessorios.py` da Mine tem as peças prontas (torno, tubo, caixa) e a paleta de cores.
"""
from mathutils import Matrix, Vector
import acessorios


def montar(arm, prender):
    mat, lugar = acessorios.material()
    f = acessorios.Forma(lugar)
    # Origem no punho, cabo ao longo de Z.
    f.torno([(0, -.050), (.0095, -.048), (.0105, .0), (.0095, .125), (0, .127)], 'madeira', 10)
    f.caixa((0, 0, .130), (.040, .085, .040), 'ouro2', .006)
    m = f.objeto('Martelo', mat)
    # No repouso o cabo cruza a palma apontando para a frente (-Y), que é o lado do polegar.
    z = Vector((0, -1, 0))
    d = Vector((-.33, 0, -.94)).normalized()        # para onde os dedos apontam no repouso
    prender(m, 'pega_D', Matrix((d, z.cross(d), z)).transposed().to_4x4())
