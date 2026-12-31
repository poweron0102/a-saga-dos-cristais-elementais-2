"""Manequim com as medidas cruas, para conferir proporção. Não entra no modelo."""
from atelie import *
import medidas as M


def construir():
    c = M.COR
    r = [loft('cranio', M.anel_cranio(np.linspace(.62, .949, 20)), (True, True), cor=c['pele'])]
    r.append(loft('tronco', M.anel_tronco(np.linspace(.386, .572, 14)), (True, True), cor=c['couro']))
    r.append(loft('saia', M.anel_saia(np.linspace(.116, .41, 14)), (True, True), cor=c['vestido']))
    h = M.anel_cabelo(np.linspace(.60, .995, 24))
    h[:, :, 1] = np.where(h[:, :, 2] < .80, np.maximum(h[:, :, 1], -.03), h[:, :, 1])
    r.append(loft('cabelo', h, (True, True), cor=c['cabelo']))
    b = M.BRACO
    m = mecha('manga_E', [b['ombro'], b['cotovelo'], b['pulso']], [(0, .04), (.5, .054), (1, .028)], [(0, .04), (.5, .054), (1, .028)], (0, -1, 0), forma=2, ponta=(False, False), cor=c['vestido'])
    d = mecha('mao_E', [b['pulso'], b['ponta']], [(0, .022), (.5, .030), (1, .012)], .015, (.6, 0, .8), n=8, forma=2.4, ponta=(False, False), cor=c['pele'])
    p = M.PERNA
    g = mecha('perna_E', [p['quadril'], p['joelho'], p['tornozelo']], [(0, .054), (.5, .044), (1, .032)], [(0, .054), (.5, .044), (1, .032)], (0, -1, 0), forma=2, ponta=(False, False), cor=c['pele'])
    for q in (m, d, g):
        r += [q, q.espelho()]
    return r
