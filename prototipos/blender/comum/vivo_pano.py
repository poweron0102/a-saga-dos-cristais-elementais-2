"""Saia, túnica, manto e capa como pano simulado, para qualquer personagem. É a conta de tecido.py da Mine, com as medidas tiradas da malha.

No corpo.json:
"panos": [{"nome": "saia",            # "saia" ou "capa": o jogo separa as pernas do resto pelo nome do osso
           "preso": "quadril",        # osso que segura a borda de cima
           "medir": ["saia"],         # peças que dão a forma da grade (a camada de fora)
           "topo": 0.375,             # altura da linha presa
           "eixo": [0, -0.01],        # centro do pano visto de cima
           "abre": [40, 320],         # só para pano aberto (capa): começo e fim em graus. 0 é a frente, 90 o lado E, 180 as costas
           "espelha": true,           # os dois lados iguais
           "pernas": ["perna", "sapato"], "bracos": [], "tronco": ["vestido"],   # peças do corpo que empurram o pano (começo do nome)
           "pes": ["bota"],                # opcional: pano comprido, que o pé fura ao ajoelhar; "folga_pe" vale só para ele
           "bacia": ["calca"], "bacia_z": 0.29,   # opcional: quadril e barriga dessas peças, de bacia_z até o topo, também empurram (avental sobre calça)
           "folga": 0.012, "linhas": 7, "colunas": 32, "pula": 2, "nos": [2, 4, 6],
           "mola": [520, 220], "freio": [30, 20], "peso": [0.30, 0.75], "colo": true}]
Na peça: {"regra": "pano", "pano": "saia", "base": {"regra": "tronco"}}. Acima do topo vale a regra de `base`.
"""
import json
import math
import os
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

CIMA = np.array((0, 0, 1.))
PADRAO = dict(preso='quadril', eixo=(0, 0), abre=None, espelha=True, pernas=(), bracos=(), pes=(), tronco=(), bacia=(), bacia_z=0, folga=.012, linhas=7, colunas=32, pula=2, nos=(2, 4, 6),
              mola=(520, 220), freio=(30, 20), peso=(.30, .75), colo=None, teto=None)


def completo(p):
    r = {**PADRAO, **p}
    if r['abre'] and 'colunas' not in p:
        r['colunas'], r['pula'] = 25, 3
        r.setdefault('nos', (2, 4, 6))
    if r['colo'] is None:
        r['colo'] = not r['abre']
    r['fecha'] = not r['abre']
    return r


def nomes(f):
    return [(f'{f["nome"]}_{i}{chr(97 + k)}', l, c) for i, l in enumerate(f['nos'], 1) for k, c in enumerate(range(0, f['colunas'], f['pula']))]


def np4(m):
    return np.array([list(l) for l in m])


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


# ---------- medir ----------
def medir(f, P, faces, pc, NOMES, J):
    """Devolve a grade (linhas x colunas x 3) e os contornos do corpo, tirados da malha."""
    das = lambda ns: np.isin(pc, [i for i, n in enumerate(NOMES) if any(n == x or n.startswith(x) for x in ns)])
    quem = np.isin(pc, [NOMES.index(n) for n in f['medir']])
    arv = BVHTree.FromPolygons(P.tolist(), [t for t in faces if all(quem[i] for i in t)])
    ex, ey = f['eixo']
    L, C = f['linhas'], f['colunas']

    def raio(ang, z):
        """Superfície do pano saindo do eixo: a camada de fora."""
        o, d = Vector((ex, ey, z)), Vector((math.sin(ang), -math.cos(ang), 0))
        h = arv.ray_cast(o + d * .6, -d, .6)[0]
        return (h - o).length if h is not None and (h - o).dot(d) > 0 else None
    zs = np.arange(max(0, P[quem][:, 2].min() - .004), f['topo'], .002)
    R, Z, A = np.zeros((L, C)), np.zeros((L, C)), np.zeros((L, C))
    a0, a1 = np.radians(f['abre'] or (0, 360))
    for c in range(C):
        ang = a0 + (a1 - a0) * c / (C if f['fecha'] else C - 1)
        achou = [z for z in zs if raio(ang, z)]
        if not achou:
            raise SystemExit(f'pano {f["nome"]}: nada na direção {math.degrees(ang):.0f} graus. Confira `eixo`, `abre` e `medir`.')
        z1 = achou[0] + .002
        for l in range(L):
            z = f['topo'] + (z1 - f['topo']) * l / (L - 1)
            r = raio(ang, z) or raio(ang, z - .005) or raio(ang, z + .005) or raio(ang, z - .012) or (R[l - 1, c] if l else None)
            if r is None:
                raise SystemExit(f'pano {f["nome"]}: a borda de cima (topo {f["topo"]}) não tem pano na direção {math.degrees(ang):.0f} graus')
            R[l, c], Z[l, c], A[l, c] = r, z, ang
    # As pregas saem da grade: ela passa pelo meio delas.
    for M_ in (R, Z):
        for _ in range(3 if f['fecha'] else 1):
            if f['fecha']:
                M_[:] = (np.roll(M_, 1, 1) + 2 * M_ + np.roll(M_, -1, 1)) / 4
            else:
                M_[:, 1:-1] = (M_[:, 2:] + 2 * M_[:, 1:-1] + M_[:, :-2]) / 4
    if f['espelha']:
        e = (-np.arange(C)) % C if f['fecha'] else np.arange(C)[::-1]
        R, Z = (R + R[:, e]) / 2, (Z + Z[:, e]) / 2
    G = np.stack((ex + R * np.sin(A), ey - R * np.cos(A), Z), -1)
    # Contorno do corpo: seções ao longo de cada osso, só do lado E.
    corpo = {}
    for lista, pares in ((f['pernas'], (('coxa', 'coxa', 'joelho'), ('canela', 'joelho', 'tornozelo'))), (f['bracos'], (('braco', 'braco', 'cotovelo'), ('antebraco', 'cotovelo', 'pulso'))), (f.get('pes', ()), (('pe', 'tornozelo', 'pe_ponta'),))):
        if not lista:
            continue
        q = P[das(lista) & (P[:, 0] > .001)]
        for osso, a, b in pares:
            ini, fim = np.array(J[a]), np.array(J[b])
            comp = np.linalg.norm(fim - ini)
            u = (fim - ini) / comp
            e1 = unit(np.array((0, 1., 0)) - u * u[1])
            e2 = np.cross(u, e1)
            m = np.stack(((q - ini) @ u, (q - ini) @ e1, (q - ini) @ e2), 1)
            tab = []
            for h in np.linspace(-.045 if osso == 'pe' else -.01, comp + .01, 5):
                s = m[(np.abs(m[:, 0] - h) < .022) & (np.hypot(m[:, 1], m[:, 2]) < .11)]
                if len(s) > 5:
                    (p1, p2), (l1, l2) = np.percentile(s[:, 1], (3, 97)), np.percentile(s[:, 2], (3, 97))
                    tab.append((h, (p1 + p2) / 2, (p2 - p1) / 2, (l1 + l2) / 2, (l2 - l1) / 2))
            if tab:
                corpo[osso] = tab if len(tab) > 1 else [tab[0], (tab[0][0] + .01, *tab[0][1:])]
    q, oval = P[das(f['tronco'])] if f['tronco'] else np.zeros((0, 3)), []
    if len(q):
        for z in np.linspace(q[:, 2].min() + .01, q[:, 2].max() - .01, 6):
            s = q[np.abs(q[:, 2] - z) < .016]
            if len(s) > 5:
                oval.append((z, (s[:, 1].min() + s[:, 1].max()) / 2, np.ptp(s[:, 1]) / 2, np.abs(s[:, 0]).max()))
    bacia = []
    if f['bacia']:
        q = P[das(f['bacia'])]
        for z in np.linspace(f['bacia_z'], f['topo'], 6):
            s = q[np.abs(q[:, 2] - z) < .012]
            if len(s) > 5:
                bacia.append((z, (s[:, 1].min() + s[:, 1].max()) / 2, np.ptp(s[:, 1]) / 2, np.abs(s[:, 0]).max()))
    print(f'pano {f["nome"]}: raio na barra {R[-1].min():.3f} a {R[-1].max():.3f}, barra em z {Z[-1].min():.3f} a {Z[-1].max():.3f}, corpo medido: {list(corpo)} e {len(oval)} fatias do tronco')
    return dict(grade=G.round(5).tolist(), corpo={k: np.round(v, 5).tolist() for k, v in corpo.items()}, oval=np.round(oval, 5).tolist(), **({'bacia': np.round(bacia, 5).tolist()} if bacia else {}))


def lugar_na_grade(q, f, G):
    """(coluna, linha) de cada ponto da malha, medida no triângulo mais perto da grade."""
    L, C = f['linhas'], f['colunas']
    P, tri, uv = G.reshape(-1, 3), [], []
    i = lambda a, b: a * C + b % C
    for l in range(L - 1):
        for c in range(C if f['fecha'] else C - 1):
            tri += [(i(l, c), i(l, c + 1), i(l + 1, c)), (i(l, c + 1), i(l + 1, c + 1), i(l + 1, c))]
            uv += [((c, l), (c + 1, l), (c, l + 1)), ((c + 1, l), (c + 1, l + 1), (c, l + 1))]
    arv = BVHTree.FromPolygons(P.tolist(), tri)
    u, v = np.zeros(len(q)), np.zeros(len(q))
    for k, x in enumerate(q):
        h, _, j, _ = arv.find_nearest(Vector(x))
        a, b, c = (P[n] for n in tri[j])
        s, t = np.linalg.lstsq(np.stack((b - a, c - a), 1), np.array(h) - a, rcond=None)[0]
        e = np.array(uv[j], float)
        u[k], v[k] = e[0] + (e[1] - e[0]) * s + (e[2] - e[0]) * t
    return u, v


def pesos(k, quem, f, G):
    """Divide cada ponto entre os quatro nós mais perto. O que cabe à linha presa fica com a regra de base, já posta em k.w."""
    onde = np.flatnonzero(quem & (k.p[:, 2] < f['topo'] + .002))
    u, v = lugar_na_grade(k.p[onde], f, G)
    nos = [0, *f['nos']]
    i = np.clip(np.searchsorted(nos, v, side='right') - 1, 0, len(nos) - 2)
    a, b = np.array(nos)[i], np.array(nos)[i + 1]
    t = np.clip((v - a) / (b - a), 0, 1)
    n = -(-f['colunas'] // f['pula'])
    c = u / f['pula']
    c0 = np.floor(c).astype(int)
    s = c - c0
    preso = np.where(i == 0, 1 - t, 0)
    for w in k.w.values():
        w[onde] *= preso
    for l, pl in ((i, 1 - t), (i + 1, t)):
        for col, pc in ((c0, 1 - s), (c0 + 1, s)):
            col = col % n if f['fecha'] else np.clip(col, 0, n - 1)
            for q, li, co, pe in zip(onde, l, col, pl * pc):
                if li and pe > 0:
                    k.w.setdefault(f'{f["nome"]}_{li}{chr(97 + co)}', np.zeros(len(k.p)))[q] += pe


# ---------- simular ----------
class Osso:
    """Volume em volta de um osso, com seção oval. Empurra pontos para fora por um lado escolhido."""

    def __init__(self, b, nome, tabela, lado, folga):
        ini = np.array(b.ini[nome])
        fim = np.array(b.fim[nome] if nome[:-2] == 'pe' else b.ini[{'coxa': 'canela', 'canela': 'pe', 'braco': 'antebraco', 'antebraco': 'mao'}[nome[:-2]] + lado])
        self.nome, self.t, self.folga = nome, np.array(tabela), folga
        self.L = np.linalg.norm(fim - ini)
        u = (fim - ini) / self.L
        e1 = np.array((0, 1., 0)) - u * u[1]
        e1 /= np.linalg.norm(e1)
        e2 = np.cross(u, e1) * (1 if lado == '_E' else -1)
        self.ini, self.B = ini, np.stack((u, e1, e2))

    def posar(self, b):
        G = np4(b.G[self.nome])
        self.R = self.B @ G[:3, :3].T
        self.c = G[:3, :3] @ self.ini + G[:3, 3]
        self.eixo = self.R[0]

    def empurrar(self, x, para):
        q = (x - self.c) @ self.R.T
        t = self.t
        if not ((np.abs(q[:, 1]) < .12) & (np.abs(q[:, 2]) < .10) & (q[:, 0] > t[0, 0] - .05) & (q[:, 0] < self.L + .03)).any():
            return None
        h = np.clip(q[:, 0], t[0, 0], t[-1, 0])
        c1, a1, c2, a2 = (np.interp(h, t[:, 0], t[:, i]) for i in (1, 2, 3, 4))
        fecha = np.sqrt(np.clip(1 - (np.abs(q[:, 0] - h) / .03) ** 2, 0, 1))
        a1, a2 = (a1 + self.folga) * fecha + 1e-6, (a2 + self.folga) * fecha + 1e-6
        p = np.stack(((q[:, 1] - c1) / a1, (q[:, 2] - c2) / a2), 1)
        r2 = (p * p).sum(1)
        dentro = (r2 < 1) & (fecha > .05)
        if not dentro.any():
            return None
        d = para @ self.R.T
        d = np.stack((d[:, 1], d[:, 2]), 1)
        d = unit(d) + unit(p * np.stack((a1, a2), 1)) * .35        # um pouco da direção mais curta, para não escorregar de lado
        e = d / np.stack((a1, a2), 1)
        A, B, C = (e * e).sum(1), (p * e).sum(1), r2 - 1
        s = (-B + np.sqrt(np.maximum(B * B - A * C, 0))) / np.maximum(A, 1e-9)
        s = np.where(dentro, s, 0)[:, None]
        return (self.R[1] * d[:, :1] + self.R[2] * d[:, 1:]) * s


def oval(x, G, tabela, folga):
    """Tronco: anel oval por altura, sempre para fora do eixo."""
    R, o = G[:3, :3], G[:3, 3]
    q = (x - o) @ R
    z = q[:, 2]
    cy, ay, ax = (np.interp(z, tabela[:, 0], tabela[:, i]) for i in (1, 2, 3))
    p = np.stack((q[:, 0] / (ax + folga), (q[:, 1] - cy) / (ay + folga)), 1)
    r = np.maximum(np.linalg.norm(p, axis=1), 1e-6)
    k = np.where((r < 1) & (z > tabela[0, 0]) & (z < tabela[-1, 0]), 1 / r - 1, 0)
    return np.stack((q[:, 0] * k, (q[:, 1] - cy) * k, np.zeros(len(q))), 1) @ R.T


class Grade:
    def __init__(self, f, medidas, b, rajada, assento=None):
        self.f, self.b, self.rajada, self.assento = f, b, rajada, assento if f['fecha'] else None
        L, C = f['linhas'], f['colunas']
        self.P0 = np.array(medidas['grade']).reshape(L * C, 3)
        id_ = np.arange(L * C).reshape(L, C)
        self.linha = np.repeat(np.arange(L), C)
        self.solto = (self.linha > 0).astype(float)
        self.topo = np.tile(np.arange(C), L)
        self.fio = []

        def liga(a, c, duro):
            a, c = a.ravel(), c.ravel()
            d = np.linalg.norm(self.P0[a] - self.P0[c], axis=1)
            wa, wc = self.solto[a], self.solto[c]
            self.fio.append((a, c, d, duro / np.maximum(wa + wc, 1), wa[:, None], wc[:, None]))
        for k, duro in ((1, 1.), (2, .25)):
            m, n = id_[1:], np.roll(id_, -k, 1)[1:]
            for cor in range(k * 2):
                quais = [c for c in range(C) if (c // k) % 2 * k + c % k == cor and (f['fecha'] or c + k < C)]
                if quais:
                    liga(m[:, quais], n[:, quais], duro)
            for cor in range(k * 2):
                quais = [l for l in range(L - k) if (l // k) % 2 * k + l % k == cor]
                if quais:
                    liga(id_[quais], id_[[l + k for l in quais]], duro)
        for s in (1, -1):
            n = np.roll(id_, -s, 1)
            cols = range(C) if f['fecha'] else range(max(0, -s), C - max(0, s))
            for cor in (0, 1):
                quais = [l for l in range(L - 1) if l % 2 == cor]
                liga(id_[quais][:, cols], n[[l + 1 for l in quais]][:, cols], .5)
        t = self.t = self.linha / (L - 1)
        n = self.P0 - np.array((*f['eixo'], 0))
        n[:, 2] = 0
        self.fora0 = unit(n)
        faixa = lambda p: p[0] + (p[1] - p[0]) * t
        self.rig, self.freio, self.peso = faixa(f['mola']), faixa(f['freio']), faixa(f['peso'])
        self.empurra = [Osso(b, o + s, T, s, f.get('folga_pe', f['folga']) if o == 'pe' else f['folga']) for o, T in medidas['corpo'].items() for s in ('_E', '_D')]
        self.oval = np.array(medidas['oval'])
        self.bacia = np.array(medidas.get('bacia', []))
        self.x = None

    def sopro(self, t):
        f = self.f
        a = 2 * math.pi * self.topo / (f['colunas'] - (0 if f['fecha'] else 1))
        v = self.rajada.em_varios(t, 2 * np.sin(a) + 1.3 * np.cos(2 * a), self.t)
        v[:, 2] *= .12 if f['fecha'] else .45                   # a saia não levanta; a capa abre, mas não cobre o rosto
        return v

    def do_corpo(self):
        G = np.linalg.inv(self.G)
        return self.x @ G[:3, :3].T + G[:3, 3]

    def alvo(self):
        """Onde o pano ficaria sem ninguém encostar nele."""
        b, f = self.b, self.f
        G = np4(b.G[f['preso']])
        x = self.P0 @ G[:3, :3].T + G[:3, 3]
        fora = self.fora0 @ G[:3, :3].T
        q = b.G[f['preso']].to_quaternion()
        frente = q @ Vector((0, -1, 0))
        Q = Matrix.Rotation(math.atan2(frente.x, -frente.y), 3, 'Z').to_quaternion()
        meio = np.array([list(l) for l in q.slerp(Q, .55 if f['fecha'] else .45).to_matrix()])      # o pano pende: embaixo segue só metade da inclinação
        solto = x[self.topo] + (self.P0 - self.P0[self.topo]) @ meio.T
        k = self.t[:, None]
        x = x * (1 - k) + solto * k
        return (self.no_colo(x) if f['colo'] else x), fora

    def no_colo(self, x):
        """Coxa bem erguida: o pano daquele lado deita em cima dela, em vez de cair por dentro."""
        b, soma, peso = self.b, np.zeros_like(x), np.zeros(len(x))
        Q = b.G['quadril'].to_quaternion().inverted()
        for s, lado in (('_E', 1), ('_D', -1)):
            o = next((o for o in self.empurra if o.nome == 'coxa' + s), None)
            if o is None:
                continue
            v = Q @ (b.ponto('canela' + s) - b.ponto('coxa' + s))
            ang = math.degrees(math.atan2(-v.y, -v.z))
            k = min(1., max(0., (abs(ang) - 18) / 50))
            if k <= 0:
                continue
            k = k * k * (3 - 2 * k)
            frente = np.clip(-self.fora0[:, 1] * (1 if ang > 0 else -1) * 1.3 + .25, 0, 1)
            w = np.clip((self.P0[:, 0] - self.f['eixo'][0]) * lado / .05 + .5, 0, 1) * frente * k * np.minimum(1, self.t * 2.5)
            q0 = (x[self.topo] - o.c) @ o.R.T
            l0 = (self.P0 - o.ini) @ o.B.T
            lat = q0[:, 2] + (l0[:, 2] - l0[self.topo, 2]) * .7
            h = q0[:, 0] + np.linalg.norm(self.P0 - self.P0[self.topo], axis=1) * .96
            c1, a1, c2, a2 = (np.interp(h, o.t[:, 0], o.t[:, i]) for i in (1, 2, 3, 4))
            alto = a1 * np.sqrt(np.maximum(.60, 1 - ((lat - c2) / (a2 + .012)) ** 2)) + .012 - np.maximum(0, h - o.L)
            q = np.stack((h, c1 - alto * (1 if ang > 0 else -1), lat), 1)
            soma += (q @ o.R + o.c) * w[:, None]
            peso += w
        f = np.maximum(peso, 1)
        return x * (1 - peso / f)[:, None] + soma / f[:, None]

    def saida(self, o, fora):
        """Para que lado o ponto sai do corpo. Pelo caminho mais curto o pano iria para dentro das pernas."""
        a = o.eixo
        h = np.array((a[0], a[1], 0))
        if o.nome[0] in 'cp':                                   # coxa, canela e pé
            return fora + CIMA * .9 * np.maximum(0, fora @ h)[:, None]
        w = np.clip(-a[2] * 1.4, 0, 1)                          # braço caído: para fora. Erguido: o pano fica por cima
        n = fora - np.outer(fora @ unit(h), unit(h)) * (1 - w)
        return n * .9 + CIMA * (.50 + (.55 - .50 * w) * np.abs(fora @ unit(h))[:, None])

    def bater(self, x, fora):
        s = self.solto[:, None]
        if len(self.oval) > 1:
            x = x + oval(x, self.Gt, self.oval, .008) * s
        if len(self.bacia) > 1:
            x = x + oval(x, self.G, self.bacia, self.f['folga'] / 2) * s
        if self.f['teto']:                                      # a frente da capa nunca sobe até o rosto
            G = np4(self.b.G['peito'])
            sobra = np.maximum(0, (x - G[:3, 3]) @ G[:3, 2] - (self.f['teto'] + .055 * self.fora0[:, 0] ** 2))
            x = x - np.outer(sobra, G[:3, 2]) * s
        for o in self.empurra:
            d = o.empurrar(x, self.saida(o, fora))
            if d is not None:
                x = x + d * s
        z = np.full(len(x), .004)
        if self.assento is not None:
            z = np.maximum(z, self.assento + .004)
        x[:, 2] = np.where(s[:, 0] > 0, np.maximum(x[:, 2], z), x[:, 2])
        return x

    def passo(self, dt, t, voltas=6):
        b, f = self.b, self.f
        self.Gt = np4(b.G['quadril' if f['fecha'] else 'coluna'])
        for o in self.empurra:
            o.posar(b)
        rep, fora = self.alvo()
        G = np4(b.G[f['preso']])
        if self.x is None:
            self.x, self.v, self.G = rep.copy(), np.zeros_like(rep), G
        M = G @ np.linalg.inv(self.G)
        leva = self.x @ M[:3, :3].T + M[:3, 3]
        k = (.75 - .55 * self.t)[:, None]
        x = self.x + (leva - self.x) * k                        # perto da borda presa o pano vai junto, sem atraso
        self.G = G
        antes = x.copy()
        s = self.solto[:, None]
        ac = (rep - x) * self.rig[:, None] - (self.v - self.sopro(t) * self.peso[:, None]) * self.freio[:, None]
        x = x + (self.v + ac * dt) * dt
        x = np.where(s > 0, x, rep)
        for i in range(voltas):
            for a, c, d0, puxa, ka, kc in self.fio:
                xa, xc = x.take(a, 0), x.take(c, 0)
                e = xc - xa
                d = np.sqrt(np.einsum('ij,ij->i', e, e)) + 1e-9
                g = 1 - d0 / d
                e *= (np.where(g < 0, g * .35, g) * puxa)[:, None]      # encolher é fácil, esticar não
                x[a] = xa + e * ka
                x[c] = xc - e * kc
            if i % 2 == 0 or i == voltas - 1:
                x = self.bater(x, fora)
        v = (x - antes) / dt
        r = np.linalg.norm(v, axis=1, keepdims=True)
        self.v = v * np.minimum(1, 3.5 / np.maximum(r, 1e-6)) * s
        self.x = x


class Leitor:
    """Transforma a grade em matrizes dos ossos do pano, vistas do osso que o prende."""

    def __init__(self, f, medidas):
        self.f, self.nos = f, nomes(f)
        self.forma = f['linhas'], f['colunas'], 3
        self.P0 = np.array(medidas['grade']).reshape(self.forma)
        self.F0 = self.quadros(self.P0)

    def quadros(self, P):
        d = np.empty_like(P)
        d[1:-1] = P[2:] - P[:-2]
        d[0], d[-1] = P[1] - P[0], P[-1] - P[-2]
        k, C = self.f['pula'], self.f['colunas']
        if self.f['fecha']:
            h = np.roll(P, -k, 1) - np.roll(P, k, 1)
        else:
            i = np.arange(C)
            h = P[:, np.minimum(i + k, C - 1)] - P[:, np.maximum(i - k, 0)]
        n = unit(np.cross(d, h))
        m = unit(unit(d) + np.cross(unit(h), n))
        return np.stack((m, np.cross(n, m), n), -1)

    def matrizes(self, x):
        P = x.reshape(self.forma)
        F, r = self.quadros(P), {}
        for n, l, c in self.nos:
            R, m = F[l, c] @ self.F0[l, c].T, np.eye(4)
            m[:3, :3], m[:3, 3] = R, P[l, c] - R @ self.P0[l, c]
            r[n] = m
        return r


def ossos(cfg):
    """[(nome, cabeça, cauda, pai)] dos nós de todos os panos já medidos."""
    r = []
    for p in cfg.get('_panos', []):
        f, G = p['f'], np.array(p['medidas']['grade']).reshape(p['f']['linhas'], p['f']['colunas'], 3)
        for n, l, c in nomes(f):
            a = G[l, c]
            d = unit(G[l, c] - G[l - 1, c]) * .03
            r.append((n, tuple(a), tuple(a + d), f['preso']))
    return r


def guardar(pasta, cfg):
    with open(os.path.join(pasta, 'panos.json'), 'w') as f:
        json.dump(cfg['_panos'], f)


def ler(pasta, cfg):
    a = os.path.join(pasta, 'panos.json')
    cfg['_panos'] = json.load(open(a)) if cfg.get('panos') and os.path.exists(a) else []
    return cfg
