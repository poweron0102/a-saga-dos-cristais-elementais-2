"""O que os panos dividem: pintura do roxo e do ouro e a malha de anéis ligados."""
from atelie import *
import medidas as M


def roxo(c, luz=.35, sombra=.65, fundo=0., crista=0.):
    """fundo e crista, de 0 a 1 por ponto: dobra escura e alto claro."""
    k = M.COR
    r = pintura_base(c, k['roxo'], k['roxo_claro'], k['roxo_escuro'], luz=luz, sombra=sombra, mancha=.025, freq=9)
    r = mistura(r, hexa(k['roxo_claro']), .60 * np.clip(crista, 0, 1))
    return mistura(r, hexa(k['roxo_escuro']), .75 * np.clip(fundo, 0, 1))


def ouro(c, beira, fundo=0.):
    """beira: distância até a beira da faixa, em alturas do modelo. Um sulco de costura corre perto de cada beira."""
    k = M.COR
    r = pintura_base(c, k['ouro'], k['ouro_claro'], k['ouro_escuro'], luz=.50, sombra=.70, mancha=.02)
    r = mistura(r, hexa(k['ouro_escuro']), .65 * suave(.0030, .0, beira) + .60 * np.clip(fundo, 0, 1))
    return r


def junto(c, na_faixa, cor_ouro, cor_roxo, alt=0.):
    f = np.asarray(na_faixa, bool)
    return dict(cor=np.where(f[:, None], cor_ouro, cor_roxo), rug=np.where(f, M.RUG['ouro'], M.RUG['pano']), metal=np.where(f, M.OURO_METAL, M.PANO_METAL), alt=alt)


def avesso(c):
    return dict(cor=pintura_base(c, M.COR['avesso'], M.COR['roxo_escuro'], M.COR['avesso_escuro'], luz=.2, sombra=.8), rug=.9, metal=M.PANO_METAL)


def alivia_axila(c):
    """A linha em que a manga entra na túnica, nas costas, pega menos sombra de contato."""
    k = suave(.0, .03, c.y) * suave(.47, .50, c.z) * suave(.625, .60, c.z)
    c.ao = 1 - (1 - c.ao) * (1 - .75 * k)


def aneis(nome, A, tampas=(False, False), cortes=(), corte=0, **k):
    """loft com st = (coluna, número do anel) e a UV cortada também em volta dos anéis `cortes`."""
    A = np.asarray(A, float)
    m, n = A.shape[:2]
    p = loft(nome, A, tampas, corte=corte, **k)
    # O canto de cada face sabe em que anel está; a coluna da volta conta até n.
    st, i = np.zeros((len(p.L), 2)), 0
    for f in p.F:
        cols = [q % n for q in f if q < m * n]
        volta = max(cols) - min(cols) > n / 2
        for q in f:
            if q < m * n:
                st[i] = (q % n + (n if volta and q % n < n / 2 else 0), q // n)
            else:
                st[i] = (np.mean(cols), 0 if q == m * n and tampas[0] else m - 1)
            i += 1
    p.st = st
    p.costura |= {tuple(sorted((r * n + j, r * n + (j + 1) % n))) for r in cortes for j in range(n)}
    return p
