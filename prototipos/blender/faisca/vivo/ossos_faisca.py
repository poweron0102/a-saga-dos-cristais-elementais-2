"""Esqueleto de quatro patas da Faísca e os pesos. Uso: -- pasta    lê pasta/rosto.blend, grava pasta/ossos.blend

Nomes como os dos outros: as pernas de trás são coxa, canela e pe_; as da frente, braco, antebraco e mao.
"""
import json
import os
import sys
AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [AQUI, os.path.join(AQUI, '../comum'), os.path.join(AQUI, '../../../.claude/skills/animar-personagem/scripts'), os.path.join(AQUI, 'vivo')]
import esqueleto
import juntas
esqueleto.lista = juntas.lista

if __name__ == '__main__':
    from atelie import *
    from partes import cabeca as K, corpo as C
    pasta = sys.argv[sys.argv.index('--') + 1]
    cfg = esqueleto.ler(pasta)
    bpy.ops.wm.open_mainfile(filepath=os.path.join(pasta, 'rosto.blend'))
    ob = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
    ob.name = ob.data.name = cfg['nome'] + 'Corpo'
    arm = esqueleto.criar(cfg)
    k = esqueleto.Pesos(ob, cfg)
    p = k.p
    x, y, z = p.T
    pc = np.array([d.value for d in ob.data.attributes['peca'].data])
    nomes = list(ob['pecas'])
    da = lambda *ns: np.isin(pc, [i for i, n in enumerate(nomes) if n.startswith(ns)])
    lado = np.where(x >= 0, 'E', 'D')
    ESPINHA = ['quadril', 'coluna', 'peito', 'pescoco']
    PASSA = [.10, .10, .06]
    # Cabeça e tudo o que está preso nela.
    k.soma('cabeca', da('cabeca', 'nariz', 'olho', 'sobrancelha', 'boca', 'lingua', 'cristal_testa'), 1.)
    # Orelha: a aba fica na cabeça; o giro começa acima dela.
    o = da('orelha')
    alto = K.sdf(p[o])
    w = np.zeros(len(p))
    w[o] = suave(.022, .085, alto)
    k.soma('cabeca', o, 1 - w)
    for s in 'ED':
        k.corrente(o & (lado == s), [f'orelha1_{s}', f'orelha2_{s}'], [.11], w)
    # Cauda: a raiz mistura com o quadril.
    c = da('cauda')
    a, b = k.pos['cauda1']
    t = suave(-.045, .055, (p - a) @ ((b - a) / np.linalg.norm(b - a)))
    k.soma('quadril', c, 1 - t)
    k.corrente(c, [f'cauda{i}' for i in range(1, 6)], [.09, .10, .10, .10], t)
    # Cada cristal da cauda vai inteiro no osso mais perto da raiz dele.
    for n in ('cristal_cauda_alto', 'cristal_cauda_E', 'cristal_cauda_D'):
        g = da(n)
        raiz = p[g][np.argsort(np.abs(p[g][:, 0]) if n != 'cristal_cauda_alto' else p[g][:, 2])[:6]].mean(0)
        osso = min((f'cauda{i}' for i in range(1, 6)), key=lambda q: esqueleto.dist_segmento(raiz[None], *k.pos[q])[0][0])
        diz(n, 'em', osso)
        k.soma(osso, g, 1.)
    # Corpo: a espinha manda no tronco, cada perna na sua região.
    g = da('corpo')
    Q = C._abs(p)
    tr, pf, pt = C.tronco(Q), C.perna_f(Q), C.perna_t(Q)
    livre = np.ones(len(p))
    for dist, ossos, topo, passa in ((np.minimum(pf, C.pata(Q, C.PATA_F, .068)), ('braco', 'antebraco', 'mao'), .275, [.070, .040]), (np.minimum(pt, C.pata(Q, C.PATA_T, .062)), ('coxa', 'canela', 'pe'), .285, [.060, .040])):
        m = suave(-.022, .030, tr - dist) * suave(topo, topo - .115, z)
        m = np.maximum(m, suave(.140, .112, z)) * suave(.004, .034, np.abs(x) + .25 * np.maximum(.13 - z, 0))
        m = m * ((y < -.02) if ossos[0] == 'braco' else (y >= -.02))
        for s in 'ED':
            k.corrente(g & (lado == s), [f'{n}_{s}' for n in ossos], passa, m)
        livre = np.minimum(livre, 1 - m * g)
    k.corrente(g, ESPINHA, PASSA, livre)
    # Peito: a gola acompanha o pescoço; as pontas de baixo balançam.
    g = da('peito')
    a = k.pos['tufo1'][0]
    solta = suave(.285, .205, z) * suave(-.165, -.215, y) * .85
    k.corrente(g, ['tufo1', 'tufo2'], [.06], solta)
    k.corrente(g, ESPINHA, PASSA, 1 - solta)
    mole = da('corpo', 'peito', 'cauda', 'orelha')
    k.alisar(mole, 4)
    q = np.column_stack([np.abs(x), y, z])
    for junta, raio, vezes in [((.075, -.118, .215), .085, 14), ((.075, .080, .215), .095, 16), ((.0, .0, .14), .10, 10), ((.083, -.100, .135), .045, 5), ((.095, .070, .125), .050, 5), ((0, .11, .28), .10, 8)]:
        k.alisar(da('corpo', 'cauda') & (np.linalg.norm(q - np.array(junta), axis=1) < raio), vezes)
    # Cada lado só puxa o seu.
    for n in list(k.w):
        if n[-2:] in ('_E', '_D'):
            k.w[n] *= suave(-.012, .012, x * (1 if n[-1] == 'E' else -1))
    k.gravar(arm)
    diz(f'{len(arm.data.bones)} ossos, {len(p)} pontos com peso')
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'ossos.blend'), compress=True)
