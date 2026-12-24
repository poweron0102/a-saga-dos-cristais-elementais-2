"""Troca a boca de um rosto por uma nova, seja qual for a que veio: fechada, colada ou só pintada.

Recorta uma elipse na pele, costura dois lábios em anéis regulares e põe cavidade, dentes e língua.
"""
import math
import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


hexa = lambda h: np.array((h >> 16 & 255, h >> 8 & 255, h & 255), np.float32) / 255


class Boca:
    """z0 é a altura da linha da boca; larg, sobe e desce são a boca aberta de referência."""

    def __init__(self, ob, pele, apagar, z0, larg, sobe, desce, nariz_z, N=36, y_max=-.13):
        self.ob, self.z0, self.larg, self.sobe, self.desce, self.N = ob, z0, larg, sobe, desce, N
        self.EL, self.EA = larg / .0393, (sobe + desce) / .0235          # medidas relativas ao Rudeus
        me = ob.data
        P = np.array([v.co[:] for v in me.vertices])
        x, z = P[:, 0], P[:, 2] - z0
        raio = np.hypot(x / (larg + .0065), z / np.where(z > 0, sobe + .0055, desce + .0060))
        frente = pele & (P[:, 1] < y_max)
        nor = np.array([v.normal[:] for v in me.vertices])
        volta = frente & (raio > 1) & (raio < 2.4) & (nor[:, 1] < -.35) & (P[:, 2] < nariz_z) & (P[:, 2] > z0 - desce - .022)
        b = lambda q: np.stack([np.ones(len(q)), q[:, 0] ** 2, q[:, 2] - z0, (q[:, 2] - z0) ** 2, q[:, 0] ** 2 * (q[:, 2] - z0)], 1)
        K = np.linalg.lstsq(b(P[volta]), P[volta][:, 1], rcond=None)[0]
        self.pele_y = lambda q: b(np.atleast_2d(q)) @ K
        print(f'boca: superfície ajustada em {volta.sum()} pontos, erro máximo {np.abs(self.pele_y(P[volta]) - P[volta][:, 1]).max():.4f}')
        # Some a boca velha: pele dentro da elipse e o interior ligado a ela.
        # O interior é tudo que está bem atrás da superfície, na janela da boca.
        dentro = pele & (raio < 1) & (P[:, 1] < y_max)
        bm = bmesh.new()
        bm.from_mesh(me)
        self.UV = bm.loops.layers.uv.active
        self.orig = bm.verts.layers.int.new('orig')
        self.PARTE = bm.verts.layers.int.new('parte')
        self.PROF = bm.verts.layers.float.new('prof')
        for v in bm.verts:
            v[self.orig] = v.index
        bm.verts.ensure_lookup_table()
        # UV da pele: polinômio ajustado no retalho em volta, para a costura não dar salto.
        us, qs = [], []
        for f in bm.faces:
            if all(volta[v.index] for v in f.verts):
                for l in f.loops:
                    us.append(l[self.UV].uv[:])
                    qs.append(l.vert.co[:])
        us, qs = np.array(us), np.array(qs)
        bu = lambda q: np.stack([np.ones(len(q)), q[:, 0], q[:, 2] - z0, q[:, 0] ** 2, q[:, 0] * (q[:, 2] - z0), (q[:, 2] - z0) ** 2, q[:, 0] ** 3, q[:, 0] ** 2 * (q[:, 2] - z0), q[:, 0] * (q[:, 2] - z0) ** 2, (q[:, 2] - z0) ** 3], 1)
        med = np.median(us, 0)
        ok = np.abs(us - med).max(1) < .2
        KU = np.linalg.lstsq(bu(qs[ok]), us[ok], rcond=None)[0]
        self.uv_de = lambda q: bu(np.atleast_2d(q)) @ KU
        print(f'boca: UV ajustada, erro máximo {np.abs(self.uv_de(qs[ok]) - us[ok]).max() * 4096:.1f} px, {(~ok).sum()} fora do retalho')
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if dentro[v.index] or apagar[v.index]], context='VERTS')
        self.bm = bm
        self._costurar()

    def _anel_da_borda(self):
        bs = [e for e in self.bm.edges if e.is_boundary]
        prox = {}
        for e in bs:
            for a, b in (tuple(e.verts), tuple(e.verts)[::-1]):
                prox.setdefault(a, []).append(b)
        melhor, visto = [], set()
        for ini in prox:
            if ini in visto:
                continue
            anel, ant, at = [ini], None, ini
            visto.add(ini)
            while True:
                n = next((b for b in prox[at] if b is not ant and (b not in visto or (b is ini and len(anel) > 2))), None)
                if n is None or n is ini:
                    break
                ant, at = at, n
                anel.append(n)
                visto.add(n)
            c = sum((v.co for v in anel), Vector()) / len(anel)
            if len(anel) > len(melhor) and abs(c.x) < .01 and abs(c.z - self.z0) < .012 and c.y < -.12:
                melhor = anel
        return melhor

    def _novo(self, co, parte=0, prof=0.):
        v = self.bm.verts.new(co)
        v[self.orig], v[self.PARTE], v[self.PROF] = -1, parte, prof
        return v

    def _face(self, vs, uvs, olho):
        co = [v.co for v in vs]
        if (co[1] - co[0]).cross(co[2] - co[0]).dot(Vector(olho) - sum(co, Vector()) / len(co)) < 0:
            vs, uvs = vs[::-1], uvs[::-1]
        f = self.bm.faces.new(vs)
        f.smooth = True
        for l, u in zip(f.loops, uvs):
            l[self.UV].uv = u
        return f

    def _costurar(self):
        N, larg, z0 = self.N, self.larg, self.z0
        th = np.arange(N) / N * 2 * math.pi
        c, s = np.cos(th), np.sin(th)
        e = np.sign(s) * np.abs(s) ** .85

        def elipse(fora, fundo):
            x = c * (larg + fora)
            z = z0 + np.where(s > 0, self.sobe + fora, self.desce + fora) * e
            q = np.column_stack([x, x * 0, z])
            q[:, 1] = self.pele_y(q) + fundo
            return q
        borda = self._anel_da_borda()
        print('boca: borda do recorte com', len(borda), 'pontos')
        centro_olho = (0, -1, z0)
        aneis = []
        for fora, fundo in ((.0034, 0), (0, .0002), (-.0010, .0032), (-.0036, .0105)):
            q = elipse(fora, fundo)
            aneis.append(([self._novo(p) for p in q], [tuple(u) for u in self.uv_de(q)], q))
        self.S, self.E, self.R1, self.B = [a[0] for a in aneis]
        # Entre o recorte e o primeiro anel: triangulação plana com as duas bordas presas.
        vs = borda + self.S
        pts = [Vector((v.co.x, v.co.z)) for v in vs]
        nb = len(borda)
        ar = [(i, (i + 1) % nb) for i in range(nb)] + [(nb + i, nb + (i + 1) % N) for i in range(N)]
        _, _, fs, vo, *_ = delaunay_2d_cdt(pts, ar, [], 0, 1e-7)
        pol = lambda q: np.array([(v.co.x, v.co.z) for v in q])

        def em(p, poly):
            d = False
            for (x0, y0), (x1, y1) in zip(poly, np.roll(poly, -1, 0)):
                if (y0 > p[1]) != (y1 > p[1]) and p[0] < (x1 - x0) * (p[1] - y0) / (y1 - y0) + x0:
                    d = not d
            return d
        fora, dentro = pol(borda), pol(self.S)
        uvb = {}
        for v in borda:
            uvb[v] = v.link_loops[0][self.UV].uv.copy() if v.link_loops else self.uv_de(np.array(v.co))[0]
        uvs = [tuple(uvb[v]) for v in borda] + aneis[0][1]
        for f in fs:
            o = [vo[i][0] for i in f if vo[i]]
            if len(o) != 3:
                continue
            m = np.mean([pts[i] for i in o], 0)
            if em(m, fora) and not em(m, dentro):
                self._face([vs[i] for i in o], [uvs[i] for i in o], centro_olho)
        for (a, ua, _), (b, ub, _) in zip(aneis, aneis[1:]):
            for i in range(N):
                j = (i + 1) % N
                self._face([a[i], a[j], b[j], b[i]], [ua[i], ua[j], ub[j], ub[i]], centro_olho)
        self.pq = aneis[1][2]
        self._interior(aneis[3][2])

    def _interior(self, B):
        N, EL, EA, z0 = self.N, self.EL, self.EA, self.z0
        u = self.uv_de(self.B_uv if hasattr(self, 'B_uv') else B)
        # Colunas dentro do miolo livre da textura, alinhadas com o rosto.
        cx = self.uv_de(np.array((0, 0, z0 + (self.sobe - self.desce) / 2)))[0]
        meio = np.array((0, 0, z0 + (self.sobe - self.desce) / 2))
        ex = (self.uv_de(meio + (self.larg - .0036, 0, 0))[0] - cx) * .74
        ez = (self.uv_de(meio + (0, 0, (self.sobe + self.desce) / 2 - .0036))[0] - cx) * .66
        self.ret = (cx, ex, ez)
        # Três colunas: dentes (as duas fileiras usam a mesma), cavidade e língua.
        self.tira = lambda i, k, t: tuple(cx + ex * (-1 + 2 * ((0, 0, 1, 2)[i] + .12 + .76 * k) / 3) + ez * (-1 + 2 * (.10 + .80 * t)))
        alto = np.clip((B[:, 2] - z0) / (.0055 * EA), -1, 1)
        y0 = B[:, 1].max()
        aneis = [self.B]
        for y, dz, sx in ((.004, .0080, 1.), (.020, .0110, .96), (.042, .0080, .74)):
            aneis.append([self._novo((p[0] * sx, (y0 if y > .01 else p[1]) + y, p[2] + dz * EA * h), 1, y / .055) for p, h in zip(B, alto)])
        fim = self._novo((0, y0 + .050, z0), 1, 1)
        pr = [0, .15, .5, .8]
        for k in range(3):
            for i in range(N):
                j = (i + 1) % N
                ui, uj = i / N, (i + 1) / N
                self._face([aneis[k][i], aneis[k][j], aneis[k + 1][j], aneis[k + 1][i]],
                           [self.tira(2, ui, pr[k]), self.tira(2, uj, pr[k]), self.tira(2, uj, pr[k + 1]), self.tira(2, ui, pr[k + 1])], (0, y0 + (.002 if k == 0 else .02), z0))
        for i in range(N):
            self._face([aneis[-1][i], aneis[-1][(i + 1) % N], fim], [self.tira(2, i / N, .8), self.tira(2, (i + 1) / N, .8), self.tira(2, (i + .5) / N, .93)], (0, y0 - .05, z0))
        # Dentes: arco que acompanha o rosto, atrás dos lábios.
        larg = self.larg * .92
        q = np.array([(0, 0, z0), (larg, 0, z0)])
        y = self.pele_y(q)
        self.enc = z0 - .0004
        self.raiz = z0 - self.desce - .0020
        for parte, zb, zr, t in ((2, self.enc, z0 + self.sobe + .0060, 0), (3, self.enc, self.raiz, 1)):
            xs, linhas = np.linspace(-1, 1, 13), []
            for dy, z, s in ((0., zr, 0), (0., zb + (zr - zb) * .12, .85), (.0008, zb, 1), (.0032, zb, 1), (.0036, zr, .9)):
                linhas.append([(self._novo((k * larg, y[0] + .0150 + (y[1] - y[0]) * .85 * k * k + dy, z), parte), self.tira(t, (k + 1) / 2, s)) for k in xs])
            sg = np.sign(zb - zr)
            for k, (la, lb) in enumerate(zip(linhas, linhas[1:])):
                for i in range(12):
                    qd = [la[i], la[i + 1], lb[i + 1], lb[i]]
                    m = sum((p.co for p, _ in qd), Vector()) / 4
                    self._face([p for p, _ in qd], [a for _, a in qd], m + Vector(((0, -1, 0), (0, -1, .6 * sg), (0, 0, sg), (0, 1, 0))[k]))
        # Língua.
        self.topo = z0 - self.desce + .0020
        grade = []
        for s in np.linspace(0, 1, 6):
            l = []
            for k in np.linspace(-1, 1, 7):
                w = .017 * EL * math.sqrt(max(1 - (1 - min(s / .45, 1)) ** 2 * .75, 0))
                z = self.topo - .0065 * abs(k) ** 2.6 - .006 * (1 - min(s / .3, 1)) ** 2 - .001 * (1 - abs(k)) ** 2
                l.append((self._novo((k * w, y[0] + .0205 + .032 * s, z), 4, s), self.tira(3, (k + 1) / 2, s)))
            grade.append(l)
        for la, lb in zip(grade, grade[1:]):
            for i in range(6):
                qd = [la[i], la[i + 1], lb[i + 1], lb[i]]
                self._face([p for p, _ in qd], [a for _, a in qd], (0, y[0], z0 + .06))
        bmesh.ops.triangulate(self.bm, faces=[f for f in self.bm.faces if len(f.verts) > 3])

    def gravar(self):
        """Passa para a malha e devolve o índice antigo de cada ponto (-1 se for novo)."""
        bm, me = self.bm, self.ob.data
        bm.verts.index_update()
        papel = {**{v.index: 1 for v in self.S}, **{v.index: 2 for v in self.E}, **{v.index: 3 for v in self.R1 + self.B}}
        self.de = np.array([v[self.orig] for v in bm.verts])
        self.parte = np.array([v[self.PARTE] for v in bm.verts])
        self.prof = np.array([v[self.PROF] for v in bm.verts])
        self.Q = np.array([v.co[:] for v in bm.verts])
        self.papel = np.array([papel.get(i, 0) for i in range(len(self.Q))])
        bm.to_mesh(me)
        bm.free()
        for n in ('orig', 'prof'):
            me.attributes.remove(me.attributes[n])
        return self.de

    def preparar(self, mexe, Rcima=.0125, Rbaixo=.024, Rlado=.034, queixo=None):
        """`mexe`: pele que pode acompanhar a boca. `queixo`: peso de 0 a 1 do que desce com ela."""
        Q, pq = self.Q, self.pq
        d = Q[:, None][:, :, [0, 2]] - pq[None][:, :, [0, 2]]
        d2 = (d ** 2).sum(2)
        w = 1 / (d2 + 1e-10) ** 2
        self.W = w / w.sum(1, keepdims=True)
        dx, dz = d[np.arange(len(Q)), d2.argmin(1)].T
        self.interno = (self.papel == 3) | (self.parte == 1)
        self.peso = np.where(mexe | (self.papel == 1), 1 - suave(np.sqrt((dx / Rlado) ** 2 + (dz / np.where(dz > 0, Rcima, Rbaixo)) ** 2)), 0)
        self.peso[(self.papel == 2) | self.interno] = 1
        self.pele = (mexe | (self.papel == 1)) & ~self.interno & (self.papel != 2)
        self.queixo = np.where(self.pele, queixo, 0) if queixo is not None else np.zeros(len(Q))

    def forma(self, larg, canto, cima, baixo, queda=0., bico=0., dc=None, db=None, lingua=None, redonda=.5, torto=0.):
        """Alturas em relação a z0. Devolve as posições."""
        Q, pq, z0 = self.Q, self.pq, self.z0
        canto, cima, baixo = canto + z0, cima + z0, baixo + z0
        t = np.clip(np.abs(pq[:, 0]) / self.larg, 0, 1)
        em_cima = pq[:, 2] > z0
        arco = np.clip(1 - t ** 2, 0, 1) ** redonda
        alvo = pq.copy()
        alvo[:, 0] = pq[:, 0] / self.larg * larg
        alvo[:, 2] = canto + np.where(em_cima, cima - canto, baixo - canto) * arco + torto * np.clip(pq[:, 0] / self.larg * .6 + .4, 0, 1) ** 1.8
        alvo[:, 1] = self.pele_y(alvo) - bico - np.where(em_cima, .0004, 0)
        d = (self.W @ (alvo - pq)) * self.peso[:, None]
        baixa = self.queixo * (1 - self.peso)
        d += np.array((0, 0, -queda)) * baixa[:, None]
        s = self.pele & (self.peso > 0)
        d[s, 1] = (self.pele_y(Q + d) - self.pele_y(Q))[s] - (bico * self.peso)[s]
        d[:, 1] += baixa * queda * .35
        s = self.parte == 1
        d[s] *= (1 - .75 * self.prof[s])[:, None]
        dc = max(0, cima - .0078 * self.EA - self.enc) if dc is None else dc
        db = min(0, baixo + .0032 - self.enc) if db is None else db
        d[self.parte == 2] = (0, 0, dc)
        s = self.parte == 3
        raiz = self.raiz - queda * .5
        d[s] = np.stack([Q[s, 0] * 0, Q[s, 0] * 0, raiz + (Q[s, 2] - self.raiz) * max(self.enc + db - raiz, .001) / (self.enc - self.raiz) - Q[s, 2]], 1)
        d[self.parte == 4] = (0, 0, min(0, baixo + .0085 - self.topo) if lingua is None else lingua)
        return Q + d

    def pintar(self, telas, linha=hexa(0x5a2a1c), aspero=(1., .85, 0.)):
        """`telas`: matrizes de cor, normal e rm (linha 0 embaixo), alteradas no lugar."""
        me, Q, pq = self.ob.data, self.Q, self.pq
        cor = telas['basecolor']
        N = cor.shape[0]
        me.calc_loop_triangles()
        uv = np.empty(len(me.loops) * 2)
        me.uv_layers.active.data.foreach_get('uv', uv)
        uv = uv.reshape(-1, 2)
        tl = np.array([t.loops[:] for t in me.loop_triangles])
        tv = np.array([t.vertices[:] for t in me.loop_triangles])
        h = np.sqrt(((Q[:, None] - pq[None]) ** 2).sum(2)).min(1)
        h[self.interno] *= -1
        h[self.papel == 2] = 0
        h[self.parte >= 2] = -.02
        cima = suave((Q[:, 2] - self.z0 + .002) / .006 + .5)
        novo_v = self.de < 0
        perto = np.zeros(len(Q), bool)
        novas = novo_v[tv].any(1)
        borda = np.unique(tv[novas][~novo_v[tv[novas]]])
        cv = np.zeros((len(Q), 3))
        cv[tv[~novas].ravel()] = cor[np.clip((uv[tl[~novas].ravel(), 1] * N).astype(int), 0, N - 1), np.clip((uv[tl[~novas].ravel(), 0] * N).astype(int), 0, N - 1)]
        # Pele boa: a moda da borda. O traço velho, que passava do canto, fica de fora.
        med = np.median(cv[borda], 0)
        bons = borda[np.abs(cv[borda] - med).max(1) < .06]
        w = 1 / (((Q[:, None] - Q[bons][None]) ** 2).sum(2) + 1e-8) ** 1.5
        pc = (w @ cv[bons]) / w.sum(1, keepdims=True)
        print(f'boca: pele copiada de {len(bons)} dos {len(borda)} pontos da borda')
        # Vizinhas do recorte também: ali podem ter sobrado restos do traço velho.
        viz = np.zeros(len(Q), bool)
        viz[borda] = True
        restos = viz[tv].any(1) & ~novas
        cx, ex, ez = self.ret
        px, py = np.meshgrid((np.arange(N) + .5) / N, (np.arange(N) + .5) / N) if N <= 1024 else (None, None)
        feito = np.zeros((N, N), bool)
        c0 = np.floor((cx - np.abs(ex) - np.abs(ez)) * N - 6).astype(int)
        c1 = np.ceil((cx + np.abs(ex) + np.abs(ez)) * N + 6).astype(int)
        cor[c0[1]:c1[1], c0[0]:c1[0]] = hexa(0x3a1019)
        for t in np.concatenate([np.flatnonzero(restos), np.flatnonzero(novas)]):
            vs, q = tv[t], uv[tl[t]] * N - .5
            nova = novas[t]
            fg = 2.5 if nova else 0.
            a, b = np.floor(q.min(0) - fg).astype(int), np.ceil(q.max(0) + fg).astype(int)
            gx, gy = np.meshgrid(np.arange(a[0], b[0] + 1), np.arange(a[1], b[1] + 1))
            (xa, ya), (xb, yb), (xc, yc) = q
            det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
            if abs(det) < 1e-9:
                continue
            u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
            v = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
            r = 1 - u - v
            al = abs(det) / np.maximum([np.hypot(xb - xc, yb - yc), np.hypot(xc - xa, yc - ya), np.hypot(xa - xb, ya - yb)], 1e-9)
            den = (u >= -1e-6) & (v >= -1e-6) & (r >= -1e-6)
            ok = (u * al[0] >= -fg) & (v * al[1] >= -fg) & (r * al[2] >= -fg) & (den | ~feito[gy, gx])
            if not ok.any():
                continue
            k = np.clip(np.stack([u, v, r], -1)[ok], 0, 1)
            k /= k.sum(1, keepdims=True)
            iy, ix = gy[ok], gx[ok]
            if not nova:
                at = cor[iy, ix]
                p = k @ pc[vs]
                m = suave((np.abs(at - p).max(1) - .03) / .05)[:, None]
                cor[iy, ix] = at * (1 - m) + p * m
                continue
            pt = self.parte[vs]
            if (pt == 0).any():
                hh, cc = k @ h[vs], k @ cima[vs]
                c = k @ pc[vs]
                onde = -.0050 + .0057 * cc
                l = np.clip((onde - hh) / .0004 + .5, 0, 1)[:, None]
                c = c * (1 - l) + linha * l
                f = suave((onde - .0014 - hh) / .002)[:, None]
                c = c * (1 - f) + hexa(0x7a3036) * f
            else:
                f = (k @ self.prof[vs])[:, None]
                if pt.max() == 1:
                    c = hexa(0x6a2a30) * (1 - suave(f * 9)) + hexa(0x3a1019) * suave(f * 9)
                elif pt.max() < 4:
                    s = suave(1 - np.abs(k @ Q[vs][:, 2] - self.enc) / .0011)[:, None] * .06
                    c = hexa(0xf6efe8) * (1 - s)
                else:
                    c = hexa(0xdd7b80) * (1 - .35 * f)
            cor[iy, ix] = c
            for n, val in (('normal', (.5, .5, 1.)), ('rm', aspero)):
                if n in telas:
                    M = telas[n].shape[0]
                    e = N // M
                    telas[n][iy // e, ix // e] = val
            feito[gy[den & ok], gx[den & ok]] = True
