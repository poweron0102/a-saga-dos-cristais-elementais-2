"""Vara de pescar do Nilo: acessório à parte, fora de medidas.PARTES.

comum/rodar.sh nilo <pasta> --partes vara --tam 1024 --final --nome nilo_vara

A origem é onde a mão segura, logo abaixo do carretel, com a vara em pé e o carretel virado para a frente (-Y).
A linha pendurada e a boia são um objeto só (`Linha`), para balançar à parte: o gancho dela é PONTA.
"""
from atelie import *
import medidas as M

COR = dict(madeira='#8E4B26', madeira_clara='#B0683A', madeira_escura='#552A14', anel='#D8B47E', anel_claro='#EBD0A2', anel_escuro='#957044', aro='#5E3420', face='#E4D3B2', face_escura='#B79F78',
           linha='#E3D8C2', vermelho='#C22F25', vermelho_claro='#DE5A48', vermelho_escuro='#7A1814', branco='#EFE8DC')
PE, TOPO = -.2350, .9150          # comprimento 1,15
RAIO = curva([PE, 0, .30, .62, TOPO], [.0188, .0176, .0154, .0127, .0098])
ANEIS = (-.1900, .2350, .5650, .8960)
CARRETEL = dict(z=.0860, y=-.0345, raio=.0440, meia=.0150)
PONTA = np.array((0, -.0262, .9000))           # o passador da ponta, de onde a linha cai
BOIA = dict(c=(0, -.0920, .4300), raio=.0350)


def torno(nome, perfil, base, eixo, lado, n, tampas=(True, True), **k):
    """Peça de torno: perfil de (raio, posição no eixo). lado: de onde a volta começa."""
    base, eixo = np.asarray(base, float), normaliza(eixo)
    u = normaliza(np.asarray(lado, float) - eixo * eixo.dot(lado))
    v = np.cross(eixo, u)
    a = np.arange(n) * 2 * np.pi / n
    roda = u * np.cos(a)[:, None] + v * np.sin(a)[:, None]
    p = loft(nome, [base + eixo * h + roda * r for r, h in perfil], tampas, corte=n // 2, **k)
    p.st[:, 1] = np.r_[np.repeat(np.arange(len(perfil)), n), [0] * bool(tampas[0]), [len(perfil) - 1] * bool(tampas[1])][p.L]
    return p if p.volume() > 0 else p.virar()


def vareta():
    z = np.array([PE, PE + .004, -.12, -.02, .10, .24, .38, .52, .66, .80, TOPO - .003, TOPO])
    r = RAIO(z)
    r[0] *= .72
    r[-1] *= .70
    # Madeira de verdade não é cano: engrossa e afina de leve, com um nó ou outro.
    r = r * (1 + .035 * np.sin(z * 23 + 1))
    return torno('vareta', np.column_stack([r, z]), (0, 0, 0), (0, 0, 1), (0, -1, 0), 14, tinta=tinta_madeira, cor=COR['madeira'])


def aneis():
    r = []
    for z in ANEIS:
        R = float(RAIO(z))
        h = .0135 if z > 0 else .0150
        perfil = [(R - .002, -h), (R + .0030, -h * .92), (R + .0050, -h * .45), (R + .0050, h * .45), (R + .0030, h * .92), (R - .002, h)]
        r.append(torno('anel', perfil, (0, 0, z), (0, 0, 1), (0, -1, 0), 14, (False, False), tinta=tinta_anel, dens=1., cor=COR['anel']))
    return junta('aneis', r)


def passador(z, sai, raio, grosso):
    """Argola por onde a linha corre, presa ao anel."""
    a = np.arange(12) * 2 * np.pi / 12
    b = np.arange(6) * 2 * np.pi / 6
    C = np.stack([raio * np.cos(a), np.full(12, -sai), z + raio * np.sin(a)], 1)
    fora = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    V = C[:, None] + grosso * (np.cos(b)[None, :, None] * fora[:, None] + np.sin(b)[None, :, None] * np.array((0, 1., 0)))
    F = [(i * 6 + j, i * 6 + (j + 1) % 6, (i + 1) % 12 * 6 + (j + 1) % 6, (i + 1) % 12 * 6 + j) for i in range(12) for j in range(6)]
    cost = [(i * 6 + 3, (i + 1) % 12 * 6 + 3) for i in range(12)] + [(k * 6 + j, k * 6 + (j + 1) % 6) for k in (0, 6) for j in range(6)]
    p = Peca('passador', V.reshape(-1, 3), F, None, cost, tinta=tinta_anel, cor=COR['anel']).para_fora()
    pe = mecha('pe', [(0, -float(RAIO(z)) + .002, z), (0, -sai + raio * .2, z - raio * .9)], .0034, .0034, (1, 0, 0), n=3, volta=6, forma=2, ponta=(False, False), tinta=tinta_anel, cor=COR['anel'])
    return [p, pe]


def carretel():
    c, R, h = CARRETEL, CARRETEL['raio'], CARRETEL['meia']
    base = (0, c['y'], c['z'])
    corpo = torno('carretel', [(R * .86, -h * 1.05), (R, -h * .80), (R, -h * .30), (R * .90, -h * .20), (R * .90, h * .20), (R, h * .30), (R, h * .85), (R * .955, h * 1.08), (R * .84, h * 1.08), (R * .80, h * .78), (R * .40, h * .84), (R * .20, h * .92)],
                  base, (0, -1, 0), (0, 0, 1), 32, tinta=tinta_carretel, dens=1.2, cor=COR['face'])
    pe = mecha('carretel_pe', [(0, -.004, c['z']), (0, c['y'] + h * .6, c['z'])], .0095, .0150, (0, 0, 1), n=3, volta=10, forma=2.4, ponta=(False, False), tinta=tinta_aro, cor=COR['aro'])
    y = c['y'] - h
    miolo = torno('miolo', [(.0090, -.004), (.0090, .0040), (.0062, .0062)], (0, y, c['z']), (0, -1, 0), (0, 0, 1), 16, (False, True), tinta=tinta_aro, cor=COR['aro'])
    braco = mecha('manivela', [(0, y - .0035, c['z']), (.0140, y - .0045, c['z'] - .0100), (.0260, y - .0050, c['z'] - .0180)], .0046, .0026, (0, -1, 0), n=4, volta=8, forma=2.4, ponta=(False, False), tinta=tinta_aro, cor=COR['aro'])
    puxa = torno('puxador', [(.0050, -.002), (.0060, .006), (.0084, .0125), (.0072, .0180)], (.0245, y - .0040, c['z'] - .0170), (0, -1, 0), (0, 0, 1), 12, tinta=tinta_anel, cor=COR['anel'])
    return [corpo, pe, junta('manivela', [miolo, braco]), puxa]


def fio(nome, pts, n, **k):
    return mecha(nome, pts, .0030, .0030, (1, 0, 0), n=n, volta=6, forma=2, ponta=(False, False), tinta=tinta_linha, dens=.8, cor=COR['linha'], **k)


def linha():
    c = CARRETEL
    s = lambda z: -float(RAIO(z)) - .0105
    ao_longo = fio('linha', [(0, c['y'] - .002, c['z'] + c['raio'] * .86), (0, s(.235), .2350), (0, s(.565), .5650), PONTA + (0, -.0004, -.002)], 10)
    x, y, z = BOIA['c']
    cai = fio('linha_solta', [PONTA + (0, .0020, .0010), PONTA + (0, -.0150, -.0040), PONTA + (0, -.0340, -.0500), (0, y + .012, .720), (0, y + .001, .560), (0, y, z + BOIA['raio'] * 1.15)], 16)
    return ao_longo, cai


def boia():
    R = BOIA['raio']
    g = np.radians([-78, -58, -36, -14, 0, 14, 36, 58, 78])
    bola = [(R * np.cos(t), R * 1.06 * np.sin(t)) for t in g]
    perfil = [(.0040, -R * 1.42), (.0052, -R * 1.38), (.0056, -R * 1.02)] + bola + [(.0068, R * 1.02), (.0062, R * 1.30), (.0040, R * 1.36)]
    return torno('boia', perfil, BOIA['c'], (0, 0, 1), (0, 1, 0), 18, tinta=tinta_boia, dens=1.3, cor=COR['vermelho'])


# ---------- pintura ----------
def tinta_madeira(c):
    r = pintura_base(c, COR['madeira'], COR['madeira_clara'], COR['madeira_escura'], luz=.45, sombra=.70, mancha=.05, freq=30)
    veio = ruido(c.P * (3.0, 3.0, .22), 60, 2)
    r = mistura(r, hexa(COR['madeira_escura']), .35 * suave(.15, .75, veio))
    r = mistura(r, hexa(COR['madeira_clara']), .30 * suave(-.15, -.75, veio) + .25 * suave(.75, .92, c.z))
    pega = suave(-.150, -.138, c.z) * suave(.030, .018, c.z)          # onde a mão segura a madeira escureceu de uso
    return dict(cor=mistura(r, hexa(COR['madeira_escura']), .30 * pega), rug=.62 - .10 * pega, alt=-.0004 * suave(.15, .75, veio))


def tinta_anel(c):
    return dict(cor=pintura_base(c, COR['anel'], COR['anel_claro'], COR['anel_escuro'], luz=.5, sombra=.7), rug=.60)


def tinta_aro(c):
    return dict(cor=pintura_base(c, COR['aro'], '#83513A', '#331A0F', luz=.5, sombra=.7), rug=.52)


def tinta_carretel(c):
    t = c.t
    aro = pintura_base(c, COR['aro'], '#83513A', '#331A0F', luz=.5, sombra=.7)
    face = pintura_base(c, COR['face'], '#F3E7CD', COR['face_escura'], luz=.4, sombra=.7)
    d = np.hypot(c.x, c.z - CARRETEL['z']) / CARRETEL['raio']
    face = mistura(face, hexa(COR['face_escura']), .55 * np.exp(-((d - .52) / .035) ** 2))
    enrolada = pintura_base(c, COR['linha'], '#F3EBDA', '#A3937A', luz=.4, sombra=.7)
    na_face = suave(8.30, 8.55, t)
    no_meio = suave(2.6, 3., t) * suave(4.4, 4., t)
    r = mistura(mistura(aro, enrolada, no_meio), face, na_face)
    return dict(cor=r, rug=.55)


def tinta_linha(c):
    return dict(cor=pintura_base(c, COR['linha'], '#F3EBDA', '#A3937A', luz=.3, sombra=.4), rug=.7)


def tinta_boia(c):
    d = (c.z - BOIA['c'][2]) / BOIA['raio']
    v = pintura_base(c, COR['vermelho'], COR['vermelho_claro'], COR['vermelho_escuro'], luz=.40, sombra=.5)
    b = pintura_base(c, COR['branco'], '#FFFDF8', '#B7A99C', luz=.4, sombra=.5)
    r = mistura(v, b, suave(.26, .22, d) * suave(-.34, -.30, d))
    r = mistura(r, hexa(COR['madeira_escura']), suave(1.03, 1.06, np.abs(d)) * .85)
    faixa = np.exp(-((d - .24) / .03) ** 2) + np.exp(-((d + .32) / .03) ** 2)
    return dict(cor=mistura(r, hexa(COR['vermelho_escuro']), .30 * faixa), rug=.40)


def construir():
    ao_longo, cai = linha()
    b = boia()
    for p in (cai, b):
        p.objeto = 'Linha'
    corpo = [vareta(), aneis(), *passador(.2350, .0268, .0080, .0026), *passador(.5650, .0238, .0074, .0025), *passador(.8960, .0246, .0070, .0025), *carretel(), ao_longo]
    for p in corpo:
        p.objeto = 'Vara'
    return corpo + [cai, b]
