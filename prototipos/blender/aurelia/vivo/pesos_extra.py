"""Pesos que as regras do corpo.json não fazem: o cabelo comprido em cinco correntes lado a lado, e o manto sobre o ombro D."""
import bmesh
import numpy as np

Z = np.array([.640, .560, .470, .385, .305])           # juntas das correntes, as mesmas do corpo.json
LARG = np.array([.186, .206, .222, .212, .185])
CENTRO = np.array([.006, .034, .076, .096, .090])

FORRO = .112                                            # altura até onde o forro do vestido fica
COXA = .300                                             # e a perna


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ajustar(k, me, pc, nomes):
    x, y, z = k.p.T
    # Cabelo: a volta diz entre quais correntes o ponto fica, e a altura em quais ossos. Direito e avesso dão a mesma conta.
    quem = np.isin(pc, [nomes.index(n) for n in ('cabelo_costas', 'mecha_lado_E', 'mecha_lado_D')])
    h = -z
    W, C = np.interp(h, -Z, LARG), np.interp(h, -Z, CENTRO)
    s = np.clip(np.arctan2(x / W, np.maximum(y - C, 0) / .115) / (np.pi / 2), -1, 1)
    u = (s + 1) * 2
    c0 = np.clip(np.floor(u).astype(int), 0, 3)
    t = suave(u - c0)
    solto = suave((.665 - z) / .060)
    resto = np.ones(len(z))
    ossos = []
    for i in range(3):                                  # passagem macia em volta de cada junta
        p = suave((Z[i + 1] - z) / .050 + .5)
        ossos.append(resto * (1 - p))
        resto = resto * p
    ossos.append(resto)
    for w in k.w.values():
        w[quem] = 0
    k.w['cabeca'][quem] = (1 - solto)[quem]
    for i, f in enumerate(ossos, 1):
        for col, g in ((c0, 1 - t), (c0 + 1, t)):
            for j in range(5):
                a = quem & (col == j)
                n = f'cabelo{"abcde"[j]}{i}'
                k.w.setdefault(n, np.zeros(len(z)))[a] += (solto * f * g)[a]
    # Manto em cima do ombro coberto: acompanha um pouco o ombro e o braço, para a manga não sair sozinha de dentro dele.
    manto = pc == nomes.index('manto')
    f = suave((-x - .060) / .055) * suave((z - .415) / .060) * manto
    for w in k.w.values():
        w[manto] *= (1 - .75 * f)[manto]
    k.w['ombro_D'][manto] += (.50 * f)[manto]
    k.w['braco_D'][manto] += (.25 * f)[manto]
    # A boca da manga larga gira e se inclina um pouco com a mão: presa só ao antebraço, o polegar furava o punho com a palma para cima.
    J = k.cfg['juntas']
    a, b = np.array(J['cotovelo']) * (-1, 1, 1), np.array(J['pulso']) * (-1, 1, 1)
    t = ((k.p - a) @ (b - a)) / ((b - a) @ (b - a))
    f = .70 * suave((t - .30) / .60) * (pc == nomes.index('manto_manga_D'))
    k.w['mao_D'] += k.w['antebraco_D'] * f
    k.w['antebraco_D'] = k.w['antebraco_D'] * (1 - f)
    # O alto do vestido, escondido no peitoral, vai com ele: senão furava a beira de ouro quando ela se curva, e virava do avesso no colo.
    saia = pc == nomes.index('saia')
    beira = np.where(y < 0, .350 + .60 * np.abs(x), .405)
    f = suave((z - beira + .034) / .034) * saia
    for w in k.w.values():
        w[saia] *= (1 - f)[saia]
    k.w['peito'][saia] += f[saia]
    # O forro tem malha grossa e corta por cima das dobras do vestido. As faces dele olham para as pernas: com um material de face
    # única só para ele (o jogo respeita), por fora ele não é desenhado.
    base = me.materials[0]
    so_dentro = base.copy()
    so_dentro.name = base.name + 'Forro'
    so_dentro.use_backface_culling = True
    me.materials.append(so_dentro)
    i = nomes.index('saia_forro')
    for f in me.polygons:
        if pc[f.vertices[0]] == i:
            f.material_index = 1
    # Mesmo sem ser desenhado por fora, o forro que saía do vestido fazia sombra nele: losangos cinza no pano branco.
    # Fica só a faixa junto da bainha; dali para cima ninguém o vê. O alto
    # da coxa sai pelo mesmo motivo: no tranco de `dano` ela aparecia ao lado do quadril. Os pontos continuam, para não mudar a numeração.
    b = bmesh.new()
    b.from_mesh(me)
    b.faces.ensure_lookup_table()
    corte = {i: FORRO, nomes.index('perna_E'): COXA, nomes.index('perna_D'): COXA}
    fora = [f for f in b.faces if max(v.co.z for v in f.verts) > corte.get(pc[f.verts[0].index], 9)]
    bmesh.ops.delete(b, geom=fora, context='FACES_ONLY')
    b.to_mesh(me)
    b.free()
