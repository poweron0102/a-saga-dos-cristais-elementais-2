"""Capa e saia como pano de verdade: uma grade de pontos com fio que não estica,
que o corpo empurra para fora. Os ossos do pano são pontos dessa grade.

A grade nasce da própria malha (`medir`, em ossos.py) e fica em `medidas.json`.
"""
import json
import math
import os
import numpy as np
from mathutils import Matrix, Vector

AQUI = os.path.dirname(os.path.abspath(__file__))
# linhas e colunas da grade; ossos a cada `pula` colunas, nas linhas `nos`. A linha 0 é presa.
FORMA = {
    'saia': dict(linhas=7, colunas=32, fecha=True, pula=2, nos=(2, 4, 6), preso='quadril'),
    'capa': dict(linhas=7, colunas=25, fecha=False, pula=3, nos=(1, 3, 6), preso='peito'),
}
CIMA = np.array((0, 0, 1.))
EIXO_Y = -.055

# Contorno do corpo no repouso, por altura no osso: (h, centro frente-trás, meio, centro lado, meio).
COXA = np.array([(-.03, -.002, .050, 0, .034), (.013, -.002, .071, 0, .045), (.065, -.002, .068, 0, .052), (.117, 0, .058, -.002, .054), (.182, 0, .051, 0, .049)])
CANELA = np.array([(0, 0, .050, 0, .048), (.034, -.001, .046, -.003, .043), (.079, .009, .050, .001, .049), (.158, .005, .046, .002, .042)])
BRACO = np.array([(-.006, -.002, .031, .004, .022), (.03, -.002, .033, -.002, .024), (.069, -.002, .030, -.010, .027), (.139, -.001, .029, -.009, .029)])
ANTE = np.array([(0, -.001, .029, -.006, .029), (.030, -.001, .036, -.001, .035), (.108, -.004, .042, -.002, .033)])
# Tronco: (z, centro y, meio y, meio x)
BACIA = np.array([(.33, -.058, .060, .070), (.37, -.058, .073, .098), (.42, -.066, .066, .090), (.46, -.072, .074, .105)])
TRONCO = np.array([(.40, -.064, .066, .090), (.46, -.072, .074, .104), (.52, -.066, .062, .104), (.56, -.058, .052, .090), (.60, -.050, .040, .056)])


def nomes(tipo):
    f = FORMA[tipo]
    return [(f'{tipo}_{i}{chr(97 + k)}', l, c) for i, l in enumerate(f['nos'], 1) for k, c in enumerate(range(0, f['colunas'], f['pula']))]


def carregar():
    with open(os.path.join(AQUI, 'medidas.json')) as f:
        return {k: np.array(v).reshape(-1, 3) for k, v in json.load(f).items()}


def np4(m):
    return np.array([list(l) for l in m])


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


class Osso:
    """Volume em volta de um osso, com seção oval. Empurra pontos para fora por um lado escolhido."""

    def __init__(self, b, nome, tabela, lado, folga):
        ini, fim = np.array(b.ini[nome]), np.array(b.fim[nome])
        if nome.startswith(('coxa', 'braco')):
            fim = np.array(b.ini[('canela' if nome[0] == 'c' else 'antebraco') + lado])
        self.nome, self.t, self.folga = nome, tabela, folga
        self.L = np.linalg.norm(fim - ini)
        u = (fim - ini) / self.L
        e1 = np.array((0, 1., 0)) - u * u[1]
        e1 /= np.linalg.norm(e1)
        # A tabela é do lado E. No D o lado é espelhado.
        e2 = np.cross(u, e1) * (1 if lado == '_E' else -1)
        self.ini, self.B = ini, np.stack((u, e1, e2))

    def posar(self, b):
        G = np4(b.G[self.nome])
        self.R = self.B @ G[:3, :3].T                 # mundo -> (ao longo, frente-trás, lado)
        self.c = G[:3, :3] @ self.ini + G[:3, 3]
        self.eixo = self.R[0]

    def empurrar(self, x, para, pontas=(0., 0.)):
        """`para`: lado de saída preferido de cada ponto. Devolve quanto somar."""
        q = (x - self.c) @ self.R.T
        t = self.t
        # Nada por perto: poupa a conta.
        if not ((np.abs(q[:, 1]) < .09) & (np.abs(q[:, 2]) < .075) & (q[:, 0] > -.06) & (q[:, 0] < self.L + .03)).any():
            return None
        h = np.clip(q[:, 0], t[0, 0], t[-1, 0])
        c1, a1, c2, a2 = (np.interp(h, t[:, 0], t[:, i]) for i in (1, 2, 3, 4))
        # Pontas arredondadas.
        fora = np.abs(q[:, 0] - h)
        fecha = np.sqrt(np.clip(1 - (fora / .03) ** 2, 0, 1))
        a1, a2 = (a1 + self.folga) * fecha + 1e-6, (a2 + self.folga) * fecha + 1e-6
        p = np.stack(((q[:, 1] - c1) / a1, (q[:, 2] - c2) / a2), 1)
        r2 = (p * p).sum(1)
        dentro = (r2 < 1) & (fecha > .05)
        if not dentro.any():
            return None
        d = para @ self.R.T
        d = np.stack((d[:, 1], d[:, 2]), 1)
        # Um pouco da direção mais curta, para o ponto não escorregar de lado.
        radial = p * np.stack((a1, a2), 1)
        d = unit(d) + unit(radial) * .35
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
    dentro = (r < 1) & (z > tabela[0, 0]) & (z < tabela[-1, 0])
    k = np.where(dentro, 1 / r - 1, 0)
    d = np.stack((q[:, 0] * k, (q[:, 1] - cy) * k, np.zeros(len(q))), 1)
    return d @ R.T


class Grade:
    def __init__(self, tipo, b, rajada, piso=0., assento=None):
        f = self.f = FORMA[tipo]
        self.tipo, self.b, self.rajada, self.piso, self.assento = tipo, b, rajada, piso, assento
        L, C = f['linhas'], f['colunas']
        self.P0 = MEDIDAS[tipo].reshape(L * C, 3)
        id_ = np.arange(L * C).reshape(L, C)
        self.linha = np.repeat(np.arange(L), C)
        self.solto = (self.linha > 0).astype(float)
        fio = []

        def liga(a, c, duro):
            a, c = a.ravel(), c.ravel()
            d = np.linalg.norm(self.P0[a] - self.P0[c], axis=1)
            wa, wc = self.solto[a], self.solto[c]
            fio.append((a, c, d, duro / np.maximum(wa + wc, 1), wa[:, None], wc[:, None]))
        gira = lambda m, k: np.roll(m, -k, 1)
        for k, duro in ((1, 1.), (2, .25)):
            # Na horizontal, em cores: nenhum ponto aparece duas vezes na mesma leva.
            m, n = id_[1:], gira(id_, k)[1:]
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
        self.fio = fio
        t = self.linha / (L - 1)
        self.t = t
        # Lado de fora de cada ponto, no repouso.
        n = self.P0 - np.array((0, EIXO_Y, 0))
        n[:, 2] = 0
        self.fora0 = unit(n)
        if tipo == 'saia':
            self.rig, self.freio = 520 - 300 * t, 30 - 10 * t
            self.peso = .30 + .45 * t
            self.empurra = [Osso(b, o + s, T, s, .0125) for s in ('_E', '_D') for o, T in (('coxa', COXA), ('canela', CANELA))]
        else:
            self.rig, self.freio = 330 - 190 * t, 24 - 9 * t
            self.peso = .25 + .45 * t
            self.empurra = [Osso(b, o + s, T, s, .0110) for s in ('_E', '_D') for o, T in (('braco', BRACO), ('antebraco', ANTE))]
        self.x = None

    # ---------- um passo ----------
    def sopro(self, t):
        """Vento em cada ponto, variando em volta e para baixo."""
        f = self.f
        a = 2 * math.pi * np.tile(np.arange(f['colunas']), f['linhas']) / (f['colunas'] - (0 if f['fecha'] else 1))
        v = self.rajada.em_varios(t, 2 * np.sin(a) + 1.3 * np.cos(2 * a), self.t)
        if self.tipo == 'saia':
            v[:, 2] *= .12                            # pregas pesadas: a barra balança, a saia não levanta
        else:
            v[:, 2] *= .45                            # a capa abre com o vento, mas não cobre o rosto
        return v

    def do_corpo(self):
        """A grade vista do osso que a prende."""
        G = np.linalg.inv(self.G)
        return self.x @ G[:3, :3].T + G[:3, 3]

    def alvo(self):
        """Onde o pano ficaria sem ninguém encostar nele."""
        b = self.b
        G = np4(b.G[self.f['preso']])
        x = self.P0 @ G[:3, :3].T + G[:3, 3]
        fora = self.fora0 @ G[:3, :3].T
        # O pano pende: a parte de baixo segue só metade da inclinação do corpo.
        q = b.G[self.f['preso']].to_quaternion()
        frente = q @ Vector((0, -1, 0))
        giro = math.atan2(frente.x, -frente.y)
        Q = Matrix.Rotation(giro, 3, 'Z').to_quaternion()
        meio = np.array([list(l) for l in q.slerp(Q, .55 if self.tipo == 'saia' else .45).to_matrix()])
        C = self.f['colunas']
        topo = np.tile(np.arange(C), self.f['linhas'])
        solto = x[topo] + (self.P0 - self.P0[topo]) @ meio.T
        k = self.t[:, None]
        x = x * (1 - k) + solto * k
        if self.tipo == 'saia':
            x = self.no_colo(x)
        return x, fora

    def no_colo(self, x):
        """Coxa bem erguida: o pano daquele lado deita em cima dela, em vez de querer cair por dentro."""
        b, soma, peso = self.b, np.zeros_like(x), np.zeros(len(x))
        Q = b.G['quadril'].to_quaternion().inverted()
        for s, lado in (('_E', 1), ('_D', -1)):
            G = np4(b.G['coxa' + s])
            v = Q @ (b.ponto('canela' + s) - b.ponto('coxa' + s))
            ang = math.degrees(math.atan2(-v.y, -v.z))
            k = min(1., max(0., (abs(ang) - 18) / 50))
            if k <= 0:
                continue
            k = k * k * (3 - 2 * k)
            # Frente ou costas da saia, conforme a coxa vai para a frente ou para trás.
            frente = np.clip(-self.fora0[:, 1] * (1 if ang > 0 else -1) * 1.3 + .25, 0, 1)
            w = np.clip(self.P0[:, 0] * lado / .05 + .5, 0, 1) * frente * k * np.minimum(1, self.t * 2.5)
            o = self.empurra[0 if s == '_E' else 2]
            topo = np.tile(np.arange(self.f['colunas']), self.f['linhas'])
            # Da cintura para a ponta do joelho, no comprimento do próprio pano, rente à coxa.
            q0 = (x[topo] - o.c) @ o.R.T
            l0 = (self.P0 - o.ini) @ o.B.T
            lat = q0[:, 2] + (l0[:, 2] - l0[topo, 2]) * .7
            h = q0[:, 0] + np.linalg.norm(self.P0 - self.P0[topo], axis=1) * .96
            c1, a1, c2, a2 = (np.interp(h, o.t[:, 0], o.t[:, i]) for i in (1, 2, 3, 4))
            alto = a1 * np.sqrt(np.maximum(.60, 1 - ((lat - c2) / (a2 + .012)) ** 2)) + .012 - np.maximum(0, h - o.L)
            q = np.stack((h, c1 - alto * (1 if ang > 0 else -1), lat), 1)
            soma += (q @ o.R + o.c) * w[:, None]
            peso += w
        f = np.maximum(peso, 1)
        return x * (1 - peso / f)[:, None] + soma / f[:, None]

    def saida(self, o, fora):
        a = o.eixo
        h = np.array((a[0], a[1], 0))
        if self.tipo == 'saia':
            return fora + CIMA * .9 * np.maximum(0, fora @ h)[:, None]
        # Braço caído: o pano sai para fora. Braço erguido: o pano fica por cima.
        w = np.clip(-a[2] * 1.4, 0, 1)
        n = fora - np.outer(fora @ unit(h), unit(h)) * (1 - w)
        # Só o pano que está em cima do braço sobe com ele. O da frente e o das costas passam por fora.
        ao_lado = np.abs(fora @ unit(h))[:, None]
        return n * .9 + CIMA * (.50 + (.55 - .50 * w) * ao_lado)

    def bater(self, x, fora):
        s = self.solto[:, None]
        if self.tipo == 'saia':
            d = oval(x, self.Gq, BACIA, .008)
            x = x + d * s
        else:
            d = oval(x, self.Gc, TRONCO, .008)
            x = x + d * s
            # A frente da capa nunca passa da gola: em cima dela está o rosto. No ombro ela pode subir.
            G = np4(self.b.G['peito'])
            sobra = np.maximum(0, (x - G[:3, 3]) @ G[:3, 2] - (.598 + .055 * self.fora0[:, 0] ** 2))
            x = x - np.outer(sobra, G[:3, 2]) * s
        for o in self.empurra:
            d = o.empurrar(x, self.saida(o, fora))
            if d is not None:
                x = x + d * s
        z = np.full(len(x), self.piso + .004)
        if self.assento is not None:
            z = np.maximum(z, self.assento + .004)
        x[:, 2] = np.where(s[:, 0] > 0, np.maximum(x[:, 2], z), x[:, 2])
        return x

    def passo(self, dt, t, voltas=6):
        b = self.b
        self.Gq, self.Gc = np4(b.G['quadril']), np4(b.G['coluna']) if self.tipo == 'capa' else None
        for o in self.empurra:
            o.posar(b)
        rep, fora = self.alvo()
        G = np4(b.G[self.f['preso']])
        if self.x is None:
            self.x, self.v = rep.copy(), np.zeros_like(rep)
            self.G = G
        # O ponto preso ao corpo leva junto o que está perto: é a parte do movimento sem atraso.
        M = G @ np.linalg.inv(self.G)
        leva = self.x @ M[:3, :3].T + M[:3, 3]
        k = (.75 - .55 * self.t)[:, None]
        x = self.x + (leva - self.x) * k
        self.G = G
        antes = x.copy()
        s = self.solto[:, None]
        ac = (rep - x) * self.rig[:, None] - (self.v - self.sopro(t) * self.peso[:, None]) * self.freio[:, None]
        v = self.v + ac * dt
        x = x + v * dt
        x = np.where(s > 0, x, rep)
        for i in range(voltas):
            for a, c, d0, puxa, ka, kc in self.fio:
                xa, xc = x.take(a, 0), x.take(c, 0)
                e = xc - xa
                d = np.sqrt(np.einsum('ij,ij->i', e, e)) + 1e-9
                f = 1 - d0 / d
                # Encolher é fácil, esticar não.
                e *= (np.where(f < 0, f * .35, f) * puxa)[:, None]
                x[a] = xa + e * ka
                x[c] = xc - e * kc
            if i % 2 == 0 or i == voltas - 1:
                x = self.bater(x, fora)
        v = (x - antes) / dt
        r = np.linalg.norm(v, axis=1, keepdims=True)
        self.v = v * np.minimum(1, 3.5 / np.maximum(r, 1e-6)) * s
        self.x = x


class Leitor:
    """Transforma a grade em matrizes dos ossos do pano."""

    def __init__(self, tipo):
        f = self.f = FORMA[tipo]
        self.nos = nomes(tipo)
        self.L, self.C = f['linhas'], f['colunas']
        self.P0 = MEDIDAS[tipo]
        self.F0 = self.quadros(self.P0)

    def quadros(self, P):
        """Eixos (para baixo, em volta, para fora) em cada nó."""
        P = P.reshape(self.L, self.C, 3)
        d = np.empty_like(P)
        d[1:-1] = P[2:] - P[:-2]
        d[0], d[-1] = P[1] - P[0], P[-1] - P[-2]
        k = self.f['pula']
        if self.f['fecha']:
            h = np.roll(P, -k, 1) - np.roll(P, k, 1)
        else:
            i = np.arange(self.C)
            h = P[:, np.minimum(i + k, self.C - 1)] - P[:, np.maximum(i - k, 0)]
        n = unit(np.cross(d, h))
        d = unit(d)
        # A dobra se divide entre as duas direções.
        h = unit(h)
        m = unit(d + np.cross(h, n))
        return np.stack((m, np.cross(n, m), n), -1)

    def matrizes(self, x):
        P, F = x.reshape(self.L, self.C, 3), self.quadros(x)
        r = {}
        for n, l, c in self.nos:
            R = F[l, c] @ self.F0[l, c].T
            m = np.eye(4)
            m[:3, :3] = R
            m[:3, 3] = P[l, c] - R @ self.P0.reshape(self.L, self.C, 3)[l, c]
            r[n] = m
        return r


MEDIDAS = carregar() if os.path.exists(os.path.join(AQUI, 'medidas.json')) else {}
