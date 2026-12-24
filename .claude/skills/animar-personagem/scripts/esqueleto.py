"""Esqueleto e pesos de qualquer personagem, a partir do corpo.json. Uso: -- modelo.blend pasta

O modelo tem altura 1, pés em z=0, frente em -Y. Lado E é o esquerdo do personagem, +X.
O objeto traz o atributo inteiro `peca` por ponto e a lista de nomes em ob['pecas'].
Os nomes dos ossos principais são os da Mine: é isso que deixa os movimentos dela servirem.
"""
import importlib
import json
import os
import sys
import bpy
import numpy as np
from mathutils import Matrix, Vector

LADO = {'E': 1, 'D': -1}


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ler(pasta):
    with open(os.path.join(pasta, 'corpo.json')) as f:
        return json.load(f)


def lista(cfg):
    """[(nome, cabeça, cauda, pai)], com os dois lados."""
    j = cfg['juntas']
    r = [('raiz', (0, 0, 0), (0, 0, .08), None)]
    tronco = ['quadril', 'coluna', 'peito', 'pescoco', 'cabeca']
    for a, b, pai in zip(tronco, tronco[1:] + ['topo'], ['raiz'] + tronco):
        r.append((a, j[a], j[b], pai))
    pares = [('ombro', 'ombro', 'braco', 'peito'), ('braco', 'braco', 'cotovelo', 'ombro'), ('antebraco', 'cotovelo', 'pulso', 'braco'), ('mao', 'pulso', 'dedos', 'antebraco'),
             ('dedos', 'dedos', 'dedos2', 'mao'), ('dedos2', 'dedos2', 'ponta', 'dedos'), ('polegar', 'polegar', 'polegar_ponta', 'mao'),
             ('coxa', 'coxa', 'joelho', 'quadril'), ('canela', 'joelho', 'tornozelo', 'coxa'), ('pe', 'tornozelo', 'pe_ponta', 'canela')]
    for n, a, b, pai in pares:
        for s, k in LADO.items():
            v = lambda p: (p[0] * k, p[1], p[2])
            r.append((f'{n}_{s}', v(j[a]), v(j[b]), pai if pai in ('peito', 'quadril') else f'{pai}_{s}'))
    # Peças soltas (cabelo, lenço, capa): correntes que balançam sozinhas.
    for c in cfg.get('soltas', []):
        lados = LADO if c.get('par') else {'': 1}
        for s, k in lados.items():
            pai, fim = c['pai'], '_' + s if s else ''
            for i, (a, b) in enumerate(zip(c['pontos'], c['pontos'][1:]), 1):
                n = f'{c["nome"]}{i}{fim}'
                r.append((n, (a[0] * k, a[1], a[2]), (b[0] * k, b[1], b[2]), pai))
                pai = n
    return r


def criar(cfg):
    arm = bpy.data.armatures.new(cfg['nome'] + 'Ossos')
    ob = bpy.data.objects.new(cfg['nome'], arm)
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode='EDIT')
    for nome, a, b, pai in lista(cfg):
        o = arm.edit_bones.new(nome)
        o.head, o.tail = a, b
        o.parent = arm.edit_bones[pai] if pai else None
    for o in arm.edit_bones:
        d = (o.tail - o.head).normalized()
        o.align_roll(Vector((0, 0, 1)) if abs(d.y) > .75 else Vector((0, -1, 0)))
    # Encaixes de ferramenta e acessório. Não deformam nada.
    for nome, (pai, a, b) in cfg.get('encaixes', {}).items():
        o = arm.edit_bones.new(nome)
        o.head, o.tail = a, b
        o.parent = arm.edit_bones[pai]
        o.use_deform = False
    bpy.ops.object.mode_set(mode='OBJECT')
    return ob


# ---------- pesos ----------
def dist_segmento(p, a, b):
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    t = np.clip(((p - a) @ d) / (d @ d), 0, 1)
    return np.linalg.norm(p - (a + t[:, None] * d), axis=1), t


class Pesos:
    def __init__(self, ob, cfg):
        me = ob.data
        self.ob, self.cfg = ob, cfg
        self.p = np.array([v.co[:] for v in me.vertices])
        self.pos = {n: (np.array(a, float), np.array(b, float)) for n, a, b, _ in lista(cfg)}
        self.e = np.array([x.vertices[:] for x in me.edges])
        self.w = {}

    def soma(self, osso, quem, valor):
        if osso not in self.pos:
            sys.exit(f'Osso desconhecido: {osso}')
        w = self.w.setdefault(osso, np.zeros(len(self.p)))
        w[quem] += np.broadcast_to(valor, quem.shape)[quem]

    def corrente(self, quem, ossos, passagem, fator=1.):
        """Distribui ao longo de ossos em fila. Cada junta mistura numa faixa de largura `passagem`."""
        resto = np.ones(len(self.p)) * fator
        for i in range(len(ossos) - 1):
            (a, b), (c, d) = self.pos[ossos[i]], self.pos[ossos[i + 1]]
            n = (b - a) / np.linalg.norm(b - a) + (d - c) / np.linalg.norm(d - c)
            n /= np.linalg.norm(n)
            t = suave(((self.p - c) @ n) / passagem[i] + .5)
            self.soma(ossos[i], quem, resto * (1 - t))
            resto = resto * t
        self.soma(ossos[-1], quem, resto)

    def alisar(self, quem, vezes):
        """Média com os vizinhos da malha, para a dobra não marcar."""
        nomes, e = list(self.w), self.e
        W = np.stack([self.w[n] for n in nomes], 1)
        # A peça rígida não muda, mas puxa a mole que encosta nela: a calça acompanha o cinto.
        g = np.zeros(len(self.p))
        np.add.at(g, e.ravel(), 1)
        for _ in range(vezes):
            S = np.zeros_like(W)
            np.add.at(S, e[:, 0], W[e[:, 1]])
            np.add.at(S, e[:, 1], W[e[:, 0]])
            tem = quem & (g > 0)
            W[tem] = W[tem] * .5 + (S[tem] / g[tem][:, None]) * .5
        for i, n in enumerate(nomes):
            self.w[n] = W[:, i]

    def gravar(self, arm):
        nomes = list(self.w)
        W = np.stack([self.w[n] for n in nomes], 1)
        corte = np.sort(W, 1)[:, -min(4, W.shape[1])][:, None]      # o jogo aceita quatro ossos por ponto
        W = np.where(W >= np.maximum(corte, .004), W, 0)
        soma = W.sum(1)
        if (soma <= .01).any():
            sys.exit(f'{(soma <= .01).sum()} pontos sem osso, perto de {self.p[soma <= .01][:3].round(3).tolist()}')
        W /= soma[:, None]
        for i, n in enumerate(nomes):
            g = self.ob.vertex_groups.new(name=n)
            for v in np.flatnonzero(W[:, i] > 0):
                g.add([int(v)], float(W[v, i]), 'REPLACE')
        self.ob.parent = arm
        m = self.ob.modifiers.new('Ossos', 'ARMATURE')
        m.object = arm


def pesar(ob, arm, cfg):
    k = Pesos(ob, cfg)
    p, J = k.p, cfg['juntas']
    x, y, z = p.T
    ax, lado = np.abs(x), np.where(x >= 0, 'E', 'D')
    q = np.column_stack([ax, y, z])
    pc = np.empty(len(p), int)
    ob.data.attributes['peca'].data.foreach_get('value', pc)
    nomes = list(ob['pecas'])
    regras = cfg['pecas']
    falta = [n for i, n in enumerate(nomes) if n not in regras and (pc == i).any()]
    if falta:
        sys.exit(f'Peças sem regra no corpo.json: {falta}')
    TRONCO, PT = ['quadril', 'coluna', 'peito', 'pescoco'], cfg.get('passagem_tronco', [.05, .05, .03])
    PB = cfg.get('passagem_braco', [.05, .05, .03, .015, .012])
    BR = ['ombro', 'braco', 'antebraco', 'mao', 'dedos', 'dedos2']
    mole = np.zeros(len(p), bool)
    for i, nome in enumerate(nomes):
        if nome not in regras:
            continue
        g, r = pc == i, regras[nome]
        tipo = r['regra']
        if tipo == 'rigida':                    # tudo num osso; {s} vira o lado
            for s in LADO:
                k.soma(r['osso'].replace('{s}', s), g & (lado == s), 1.)
        elif tipo == 'tronco':
            k.corrente(g, TRONCO, PT)
            mole |= g
        elif tipo == 'cabeca':                  # rosto: o pescoço, que some na gola, segue o pescoço
            t = suave((J['cabeca'][2] + r.get('margem', .015) - z) / .025) * (y > r.get('atras_de', -9))
            k.soma('cabeca', g, 1 - t)
            k.soma('pescoco', g, t)
        elif tipo == 'perna':                   # calça: bacia no quadril, cada lado na sua coxa
            meio = suave((ax - .004) / r.get('meio', .020))
            if 'fundo' in r:                    # abaixo do fundo da calça as pernas já estão separadas
                meio = np.maximum(meio, suave((r['fundo'] - z) / .025))
            coxa = suave((r.get('topo', J['coxa'][2] + .005) - z) / r.get('virilha', .07)) * meio
            joelho = suave((J['joelho'][2] - z) / r.get('joelho', .05) + .5)
            pe = suave((J['tornozelo'][2] - z) / .04 + .5)
            for s in LADO:
                b = g & (lado == s)
                k.soma('quadril', b, 1 - coxa)
                k.soma(f'coxa_{s}', b, coxa * (1 - joelho))
                k.soma(f'canela_{s}', b, coxa * joelho * (1 - pe))
                k.soma(f'pe_{s}', b, coxa * joelho * pe)
            mole |= g
        elif tipo in ('braco', 'manga'):        # manga: tronco e braço na mesma peça, como jaqueta
            eh = g.copy()
            if tipo == 'manga':
                d = np.min([dist_segmento(q, J[a], J[b])[0] for a, b in (('braco', 'cotovelo'), ('cotovelo', 'pulso'))], 0)
                perto = g & (d < r['raio']) & ((ax > r['tronco_x']) | (z > r['axila_z'])) & (ax > J['braco'][0] - .005)
                # Só o que está ligado ao braço pela malha: a lateral do tronco também passa perto.
                eh = perto & (ax > r['tronco_x'] + .012)
                while True:
                    n = eh.copy()
                    a, b = k.e.T
                    n[b[eh[a]]] = n[a[eh[b]]] = True
                    n &= perto
                    if (n == eh).all():
                        break
                    eh = n
                k.corrente(g & ~eh, TRONCO, PT)
            for s in LADO:
                b = eh & (lado == s)
                pol = np.zeros(len(p), bool)
                if r.get('polegar'):
                    dp, tp = dist_segmento(q, J['polegar'], J['polegar_ponta'])
                    dm = np.min([dist_segmento(q, J[a], J[c])[0] for a, c in (('pulso', 'dedos'), ('dedos', 'dedos2'), ('dedos2', 'ponta'))], 0)
                    pol = b & (dp < dm) & (tp > 0)
                    k.soma(f'polegar_{s}', pol, suave(tp / .45))
                    k.soma(f'mao_{s}', pol, 1 - suave(tp / .45))
                usa = r.get('ossos', BR)
                ini = BR.index(usa[0])
                k.corrente(b & ~pol, [f'{n}_{s}' for n in usa], PB[ini:ini + len(usa) - 1])
            mole |= g
        elif tipo == 'fixa_e_solta':            # lenço, cabelo: base presa, ponta na corrente
            base = r['base']
            livre = np.zeros(len(p))
            for c in [c for c in cfg['soltas'] if c['nome'] in r['correntes']]:
                n = len(c['pontos']) - 1
                for s in (LADO if c.get('par') else ('',)):
                    os_ = [f'{c["nome"]}{i}' + ('_' + s if s else '') for i in range(1, n + 1)]
                    d = np.min([dist_segmento(p, *k.pos[o])[0] for o in os_], 0)
                    a, fim = k.pos[os_[0]]
                    t = suave(((p - a) @ (fim - a)) / ((fim - a) @ (fim - a)) / c.get('solta_em', .5)) * suave((c['raio'] - d) / (c['raio'] * .4)) * g
                    t = np.minimum(t, 1 - livre)
                    k.corrente(g, os_, [c.get('passagem', .05)] * (n - 1), t)
                    livre += t
            if base == 'tronco':
                k.corrente(g, TRONCO, PT, 1 - livre)
            else:
                k.soma(base, g, 1 - livre)
            mole |= g
        else:
            sys.exit(f'Regra desconhecida em {nome}: {tipo}')
    k.alisar(mole, cfg.get('alisar', 3))
    # Axila e virilha juntam ossos que se afastam muito: ali a passagem precisa ser mais longa.
    for junta, raio, vezes in cfg.get('alisar_mais', []):
        perto = np.linalg.norm(q - np.array(junta), axis=1) < raio
        k.alisar(mole & perto, vezes)
    k.gravar(arm)
    return k


def prender(arm, ob, osso, base=Matrix()):
    """Objeto rígido num osso, com a origem na cabeça dele e os eixos do modelo parado."""
    ob.parent, ob.parent_type, ob.parent_bone = arm, 'BONE', osso
    b = arm.data.bones[osso]
    ob.matrix_parent_inverse = Matrix()
    # O Blender prende na cauda do osso. Volta para a cabeça e desfaz o giro dele.
    ob.matrix_basis = Matrix.Translation((0, -b.length, 0)) @ b.matrix_local.to_3x3().inverted().to_4x4() @ base


if __name__ == '__main__':
    entrada, pasta = sys.argv[sys.argv.index('--') + 1:][:2]
    cfg = ler(pasta)
    bpy.ops.wm.open_mainfile(filepath=entrada)
    ob = next(o for o in bpy.data.objects if o.type == 'MESH' and 'pecas' in o)
    ob.name = ob.data.name = cfg['nome'] + 'Corpo'      # o nome puro fica para o esqueleto
    arm = criar(cfg)
    pesar(ob, arm, cfg)
    print(f'{len(arm.data.bones)} ossos, {len(ob.data.vertices)} pontos com peso')
    if os.path.exists(os.path.join(pasta, 'acessorios_extra.py')):
        sys.path[:0] = [pasta, os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../prototipos/tripo/mine/ferramentas')]
        importlib.import_module('acessorios_extra').montar(arm, lambda o, osso, base=Matrix(): prender(arm, o, osso, base))
        print('acessórios:', [o.name for o in arm.children if o.parent_type == 'BONE'])
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(pasta, 'ossos.blend'), compress=True)
