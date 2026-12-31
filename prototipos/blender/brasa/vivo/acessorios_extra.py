"""Martelo de forja da Brasa. Fica num encaixe só dele (`pega_martelo`) e aparece só em `martelar` (veja `mostra` no corpo.json)."""
from mathutils import Matrix, Vector
import acessorios

acessorios.PALETA.update({'cristal': (0x5d6470, .85, .42, 0), 'cristal2': (0x9aa3ad, .9, .30, 0), 'cristal3': (0x3b414b, .8, .5, 0)})      # aço, face gasta e aço escuro, no lugar do cristal da Mine


def montar(arm, prender):
    mat, lugar = acessorios.material()
    f = acessorios.Forma(lugar)
    # Origem no punho, cabo ao longo de Z. O cabo engrossa no fim, para não escapar da luva.
    f.torno([(0, -.066), (.0115, -.063), (.0125, -.050), (.0098, -.030), (.0092, .040), (.0100, .118), (0, .120)], 'madeira', 10)
    f.torno([(.0128, -.034), (.0132, -.030), (.0132, -.022), (.0128, -.018)], 'couro', 10)
    # Cabeça: miolo de aço, boca quadrada na frente e pena atrás.
    f.caixa((0, -.004, .130), (.040, .056, .040), 'cristal', .006)
    f.caixa((0, -.046, .130), (.050, .034, .050), 'cristal3', .008)
    f.caixa((0, -.0645, .130), (.042, .005, .042), 'cristal2', .002)
    f.caixa((0, .036, .130), (.034, .030, .030), 'cristal3', .006)
    f.caixa((0, .057, .130), (.036, .016, .014), 'cristal2', .004)
    f.torno([(0, .149), (.0085, .149), (.0070, .157), (0, .158)], 'madeira2', 8)
    m = f.objeto('BrasaMartelo', mat)
    # No repouso o cabo cruza a palma apontando para a frente (-Y), o lado do polegar.
    z = Vector((0, -1, 0))
    d = Vector((-.66, 0, -.75)).normalized()        # para onde os dedos apontam no repouso
    # A boca do martelo olha para onde os dedos apontam: é para lá que o golpe vai.
    prender(m, "pega_martelo", Matrix((z.cross(d), -d, z)).transposed().to_4x4())
