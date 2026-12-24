"""Passo 3: corta cada peça, junta os retalhos que abrem bem, encaixa e exporta.

Um retalho nunca mistura duas peças. Começa com muitos retalhos e junta vizinhos
enquanto a peça aberta não se sobrepõe, não estica demais e não fica espalhada.
Peças com "par" são resolvidas do lado x>0 e repetidas no lado x<0.
"""
import collections
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *
from mathutils.geometry import convex_hull_2d

DIRECOES = dict(frente=(0, -1, 0), costas=(0, 1, 0), cima=(0, 0, 1), baixo=(0, 0, -1), direita=(1, 0, 0), esquerda=(-1, 0, 0))
PADRAO = dict(direcoes=['frente', 'costas'], angulo=80, distorcao=1.38, esticado=.09, preenchimento=.52, textura=1.)

cfg = ler_config()
ob = carregar(MODELO, cfg)
m = Malha(ob)
me, n, viz, P, T, LT = ob.data, m.n, m.viz, m.P, m.T, m.LT
nomes, lab, sementes = separar_pecas(m, cfg)
desconhecidas = set(cfg.get('pecas', {})) - set(nomes)
if desconhecidas:
    sys.exit(f'Opções para peças sem semente: {sorted(desconhecidas)}')
opc = [{**PADRAO, **cfg.get('pecas', {}).get(x, {})} for x in nomes]
# Rosto: o que fica atrás, debaixo do cabelo, vira outra peça e não rouba nitidez da frente.
for i, o in enumerate(list(opc)):
    b = o.get('frente_inteira')
    if b and b.get('separar_atras'):
        x, y, z = m.cen.T
        frente = (lab == i) & (y < b['y_max']) & (z < b['z_max'])
        if 'queixo_z' in b:
            frente &= ~((z < b['queixo_z']) & (m.nor[:, 2] < -.75) & (y > b['y_max'] - .075))
        principal, pilha = np.zeros(n, bool), [f for f in sementes[i] if frente[f]]
        principal[pilha] = True
        while pilha:
            for t in viz[pilha.pop()]:
                if frente[t[0]] and not principal[t[0]]:
                    principal[t[0]] = True
                    pilha.append(t[0])
        ligado, pilha = principal.copy(), list(np.flatnonzero(principal))
        while pilha:        # só o que é da mesma superfície; cílio e dente soltos continuam com o rosto
            for t in viz[pilha.pop()]:
                if lab[t[0]] == i and not ligado[t[0]]:
                    ligado[t[0]] = True
                    pilha.append(t[0])
        lab[ligado & ~principal] = len(nomes)
        nomes.append(nomes[i] + '_atras')
        opc.append({**PADRAO, 'textura': b.get('textura_atras', .8)})
# Cabelo comprido: separa o lado de fora do lado de dentro, para o corte cair na borda das mechas.
for i, o in enumerate(list(opc)):
    b = o.get('fora_e_dentro')
    if not b:
        continue
    peca = np.flatnonzero(lab == i)
    r = m.cen - np.array([0, b.get('eixo_y', 0), b.get('eixo_z', .75)])
    r[:, 2] = np.maximum(r[:, 2], 0)        # abaixo do centro da cabeça vale só a distância ao eixo
    r /= np.maximum(np.linalg.norm(r, axis=1), 1e-9)[:, None]
    dentro = np.zeros(n, bool)
    dentro[peca] = (m.nor[peca] * r[peca]).sum(1) < b.get('corte', -.1)
    for _ in range(12):
        for f in peca:
            t = sum(L * (1 - .6 * min(c, 1)) * (1 if dentro[g] else -1) for g, L, _, c in viz[f] if lab[g] == i)
            tot = sum(L * (1 - .6 * min(c, 1)) for g, L, _, c in viz[f] if lab[g] == i)
            if abs(t) > .3 * tot:
                dentro[f] = t > 0
    for _ in range(3):                      # ilha pequena troca de lado
        visto = np.zeros(n, bool)
        for f in peca:
            if visto[f]:
                continue
            g, pilha = [], [f]
            visto[f] = True
            while pilha:
                a = pilha.pop()
                g.append(a)
                for t in viz[a]:
                    if lab[t[0]] == i and not visto[t[0]] and dentro[t[0]] == dentro[f]:
                        visto[t[0]] = True
                        pilha.append(t[0])
            if len(g) < b.get('minimo', 40):
                dentro[g] = ~dentro[g]
    lab[dentro] = len(nomes)
    nomes.append(nomes[i] + '_dentro')
    opc.append({**o, 'distorcao': o['distorcao'] + .15, 'esticado': o['esticado'] + .08, 'textura': b.get('textura_dentro', .8)})
antigas = [u.name for u in me.uv_layers]
CAMADA = 'UVNova' if antigas else 'UVMap'
me.uv_layers.new(name=CAMADA)
me.uv_layers.active = me.uv_layers[CAMADA]
chart = np.full(n, -1)
fix = set()         # arestas que seguem como costura dentro de um retalho só
comp = {}
for i in range(n):
    for g, L, _, conc in viz[i]:
        comp[i, g] = (L, conc)
do = lambda k: opc[lab[np.argmax(chart == k)]]


# ---------- corte inicial ----------
def crescer(s, limite, onde):
    cos, media, fila, visto, r = math.cos(math.radians(limite)), m.nor[s] * m.area[s], [(0., s)], {s}, []
    while fila:
        _, f = heapq.heappop(fila)
        u = media / max(np.linalg.norm(media), 1e-20)
        if r and m.nor[f] @ u < cos:
            visto.discard(f)
            continue
        r.append(f)
        media = media + m.nor[f] * m.area[f]
        for g, _, _, conc in viz[f]:
            if g not in visto and onde[g] and chart[g] < 0:
                visto.add(g)
                heapq.heappush(fila, (1 - m.nor[g] @ u + .6 * max(0, conc - .3), g))
    return r


def cortar(faces, dirs, limite):
    onde = np.zeros(n, bool)
    onde[faces] = True
    dirs = list(dirs)
    while True:
        l = np.flatnonzero(onde & (chart < 0))
        if not len(l):
            return
        if dirs:
            x = m.nor[l] @ np.array(DIRECOES[dirs.pop(0)], float)
            if x.max() < .8:
                continue
            s = l[np.argmax(x * np.sqrt(m.area[l]))]
        else:
            s = l[np.argmax(m.area[l])]
        chart[crescer(int(s), limite, onde)] = chart.max() + 1


def separar():
    novo, k = np.full(n, -1), 0
    for s in range(n):
        if novo[s] >= 0:
            continue
        pilha = [s]
        novo[s] = k
        while pilha:
            a = pilha.pop()
            for t in viz[a]:
                if novo[t[0]] < 0 and chart[t[0]] == chart[a]:
                    novo[t[0]] = k
                    pilha.append(t[0])
        k += 1
    chart[:] = novo


def alisar_borda(voltas):
    presos = {v for k in fix for v in k}
    for _ in range(voltas):
        mexeu = 0
        for f in range(n):
            if presos and any(int(v) in presos for v in T[f]):
                continue
            v = {}
            for g, L, _, conc in viz[f]:
                if lab[g] == lab[f]:
                    v[chart[g]] = v.get(chart[g], 0) + L * (1 - .5 * min(conc, 1))
            if v:
                k = max(v, key=v.get)
                if k != chart[f] and v[k] > 1.02 * v.get(chart[f], 0):
                    chart[f] = k
                    mexeu += 1
        if not mexeu:
            break


def juntar_miudos(minimo):
    for _ in range(12):
        conta, area, troca = np.bincount(chart), np.bincount(chart, m.area), {}
        for k in np.flatnonzero((conta > 0) & ((conta < minimo) | (area < 2e-5))):
            v = {}
            for f in np.flatnonzero(chart == k):
                for g, L, _, conc in viz[f]:
                    if chart[g] != k and lab[g] == lab[f]:
                        v[chart[g]] = v.get(chart[g], 0) + L * (1.2 - min(conc, 1))
            if v:
                p = max(v, key=v.get)
                if k not in troca.values() and p not in troca:
                    troca[k] = p
        if not troca:
            break
        for a, b in troca.items():
            chart[chart == a] = b
    separar()


def frente_inteira(i, o):
    """Rosto: a parte da frente nasce como um retalho só."""
    b = o['frente_inteira']
    x, y, z = m.cen.T
    onde = (lab == i) & (y < b['y_max']) & (z < b['z_max'])
    if 'queixo_z' in b:     # a parte de baixo do queixo fica de fora
        onde &= ~((z < b['queixo_z']) & (m.nor[:, 2] < -.75) & (y > b['y_max'] - .075))
    pilha = [f for f in sementes[i] if onde[f]]
    if not pilha:
        sys.exit(f'Nenhuma semente de {nomes[i]} dentro de frente_inteira.')
    k = chart.max() + 1
    chart[pilha] = k
    while pilha:
        for t in viz[pilha.pop()]:
            if onde[t[0]] and chart[t[0]] < 0:
                chart[t[0]] = k
                pilha.append(t[0])


def palma_e_dorso(i, o):
    """Mão: divide em duas metades pelo plano da mão."""
    for lado in (1, -1):
        mao = (lab == i) & (m.cen[:, 0] * lado > 0) & (m.cen[:, 2] < o['palma_abaixo_de'])
        if not mao.any():
            continue
        w = m.area[mao]
        x = m.cen[mao] - np.average(m.cen[mao], 0, w)
        d = np.linalg.eigh((x * w[:, None]).T @ x)[1][:, 0]
        a = m.nor @ d > 0
        for _ in range(10):
            for f in np.flatnonzero(mao):
                c, t = sum((1 if a[g] else -1) * L for g, L, _, _ in viz[f]), sum(q[1] for q in viz[f])
                if abs(c) > .2 * t:
                    a[f] = c > 0
        for q in (a, ~a):
            if (mao & q).any():
                chart[mao & q] = chart.max() + 1


for i, o in enumerate(opc):
    if o.get('frente_inteira'):
        frente_inteira(i, o)
    if o.get('palma_abaixo_de'):
        palma_e_dorso(i, o)
    cortar(np.flatnonzero((lab == i) & (chart < 0)), o['direcoes'], o['angulo'])
separar()
juntar_miudos(8)
alisar_borda(6)
separar()
juntar_miudos(8)
diz('retalhos iniciais', chart.max() + 1)

# ---------- abrir e medir ----------
bpy.context.view_layer.objects.active = ob
ob.select_set(True)
chaves = [tuple(sorted(e.vertices)) for e in me.edges]


def marcar():
    s = {k: bool(chart[a] != chart[b] or k in fix) for k, a, b in m.arestas}
    me.edges.foreach_set('use_seam', np.array([s.get(k, True) for k in chaves]))


def abrir(quais=None, voltas=0):
    marcar()
    me.polygons.foreach_set('select', np.ones(n, bool) if quais is None else quais)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_mode(type='FACE')
    if quais is None:
        bpy.ops.mesh.select_all(action='SELECT')
    como = dict(method='MINIMUM_STRETCH', iterations=voltas, no_flip=True) if voltas else dict(method='ANGLE_BASED')
    bpy.ops.uv.unwrap(fill_holes=True, margin=.001, **como)
    bpy.ops.object.mode_set(mode='OBJECT')
    u = np.empty(len(me.loops) * 2)
    me.uv_layers[CAMADA].data.foreach_get('uv', u)
    return u.reshape(-1, 2)


def qualidade(k, uv):
    """Esticamento médio (1 é perfeito), fração da área muito esticada e fração sobreposta."""
    f = np.flatnonzero(chart == k)
    q, w, a3 = uv[LT[f]], P[T[f]], m.area[f]
    ok = a3 > 1e-9
    if not ok.any():
        return 1., 0., 0.
    e1, e2 = w[:, 1] - w[:, 0], w[:, 2] - w[:, 0]
    l = np.linalg.norm(e1, axis=1) + 1e-12
    x2 = (e1 * e2).sum(1) / l
    y2 = np.sqrt(np.maximum((e2 ** 2).sum(1) - x2 ** 2, 1e-18))
    jx = (q[:, 1] - q[:, 0]) / l[:, None]
    jy = (q[:, 2] - q[:, 0] - jx * x2[:, None]) / y2[:, None]
    d = jx[:, 0] * jy[:, 1] - jx[:, 1] * jy[:, 0]
    if (d * a3).sum() < 0:
        d = -d
    A = (d * a3)[ok].sum()
    if A <= 0:
        return 99., 1., 1.
    esc, e = math.sqrt(A / a3[ok].sum()), (jx ** 2).sum(1) + (jy ** 2).sum(1)
    r = np.sqrt(np.maximum(e * e - 4 * d * d, 0))
    s1, s2 = np.sqrt((e + r) / 2) / esc, np.sqrt(np.maximum((e - r) / 2, 1e-12)) / esc
    st = np.maximum(s1, 1 / np.maximum(s2, 1e-3))
    med = float((np.minimum(st, 10) * a3)[ok].sum() / a3[ok].sum())
    ruim = float(a3[ok & (st > 2.2)].sum() / a3[ok].sum())
    lo, tam = q.reshape(-1, 2).min(0), max(np.ptp(q.reshape(-1, 2), axis=0).max(), 1e-12)
    R = 200 if len(f) > 60 else 120
    conta = np.zeros((R + 1, R + 1), np.int16)
    for t in (q - lo) / tam * R:
        a, b = np.ceil(t.min(0)).astype(int), np.floor(t.max(0)).astype(int)
        (xa, ya), (xb, yb), (xc, yc) = t
        det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
        if (b < a).any() or abs(det) < 1e-9:
            continue
        gx, gy = np.arange(a[0], b[0] + 1)[None], np.arange(a[1], b[1] + 1)[:, None]
        u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
        v = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
        conta[a[1]:b[1] + 1, a[0]:b[0] + 1] += (u > .01) & (v > .01) & (u + v < .99)
    return med, ruim, float((conta > 1).sum() / max((conta > 0).sum(), 1))


def compacto(k, uv, o):
    """Retalho espalhado em braços desperdiça textura. Faixa comprida é exceção."""
    if o.get('comprida'):
        return True
    q = uv[LT[chart == k]]
    a, b = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]
    p = q.reshape(-1, 2)
    x, y = p[convex_hull_2d([Vector(v) for v in p])].T
    casco = abs((x * np.roll(y, -1) - y * np.roll(x, -1)).sum()) / 2
    return abs((a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]).sum()) / 2 > o['preenchimento'] * max(casco, 1e-12)


def bom(q, o):
    return q[0] < o['distorcao'] and q[1] < o['esticado'] and q[2] < .003


def partir(faces):
    x = np.column_stack([m.nor[faces], 1.5 * (m.cen[faces] - m.cen[faces].mean(0)) / max(np.ptp(m.cen[faces], axis=0).max(), 1e-9)])
    a = np.argmax(((x - np.average(x, 0, m.area[faces] + 1e-12)) ** 2).sum(1))
    b = np.argmax(((x - x[a]) ** 2).sum(1))
    dentro = np.zeros(n, bool)
    dentro[faces] = True
    chart[faces] = chart.max() + 1 + np.maximum(m.rotular([(0, faces[a]), (1, faces[b])], .15, dentro)[faces], 0)


sujo = np.ones(n, bool)
for volta in range(8):
    uv = abrir(sujo)
    ruins = [k for k in np.unique(chart[sujo]) if (chart == k).sum() > 3 and not bom(qualidade(k, uv), do(k))]
    diz(f'conserto {volta}: {len(np.unique(chart))} retalhos, {len(ruins)} ruins')
    if not ruins:
        break
    antes = np.isin(chart, ruins)
    for k in ruins:
        partir(np.flatnonzero(chart == k))
    separar()
    juntar_miudos(5)
    sujo = np.isin(chart, np.unique(chart[antes]))


# ---------- peças pares ----------
def componentes(es):
    por, visto, r = collections.defaultdict(list), set(), []
    for e in es:
        for v in e[0]:
            por[v].append(e)
    for e in es:
        if e[0] in visto:
            continue
        pilha, c = [e], []
        visto.add(e[0])
        while pilha:
            x = pilha.pop()
            c.append(x)
            for v in x[0]:
                for y in por[v]:
                    if y[0] not in visto:
                        visto.add(y[0])
                        pilha.append(y)
        r.append(c)
    return r


gemea = np.full(n, -1)      # face do lado x<0 -> face correspondente do lado x>0
for i, o in enumerate(opc):
    if not o.get('par'):
        continue
    a, b = np.flatnonzero((lab == i) & (m.cen[:, 0] > 0)), np.flatnonzero((lab == i) & (m.cen[:, 0] <= 0))
    if not len(a) or not len(b):
        sys.exit(f'{nomes[i]} tem "par", mas só existe de um lado.')
    kd = KDTree(len(a))
    for f in a:
        kd.insert(m.cen[f], int(f))
    kd.balance()
    achou = [kd.find(m.cen[f] * (-1, 1, 1)) for f in b]
    longe = max(x[2] for x in achou)
    if longe > .02 or abs(len(a) - len(b)) > .1 * len(a):
        diz(f'AVISO {nomes[i]}: os lados não são espelhados (diferença {longe:.3f}); cada um será cortado sozinho')
        continue
    gemea[b] = [x[1] for x in achou]
eq = gemea >= 0
gem = {}                    # retalho do lado x>0 -> retalho do lado x<0
if eq.any():
    base = int(chart.max()) + 1
    chart[eq] = base + chart[gemea[eq]]
    for _ in range(4):
        for f in np.flatnonzero(eq):
            v = {}
            for g, L, _, _ in viz[f]:
                if lab[g] == lab[f]:
                    v[chart[g]] = v.get(chart[g], 0) + L
            if v:
                k = max(v, key=v.get)
                if v[k] > 1.5 * v.get(chart[f], 0):
                    chart[f] = k
    velho = chart.copy()
    separar()
    novo = chart.copy()
    chart[:] = velho
    for k in np.unique(velho[eq]):
        c = np.bincount(novo[velho == k])
        for r in np.flatnonzero(c):
            if r == c.argmax():
                continue
            fs, v = np.flatnonzero(novo == r), {}
            for f in fs:
                for g, L, _, _ in viz[f]:
                    if novo[g] != r and lab[g] == lab[f]:
                        v[velho[g]] = v.get(velho[g], 0) + L
            chart[fs] = max(v, key=v.get) if v else chart.max() + 1
    gem = {int(k): base + int(k) for k in np.unique(chart[gemea[eq]]) if (chart == base + k).any()}


def repetir_no_gemeo(fica, some, c):
    if some not in gem or fica not in gem:
        return
    a_, b_ = gem.pop(some), gem[fica]
    es = [e for e in m.arestas if {chart[e[1]], chart[e[2]]} == {a_, b_}]
    if not es:
        return
    meio = lambda q: np.mean([P[list(e[0])].mean(0) for e in q], 0)
    alvo = meio(c) * (-1, 1, 1)
    abre = min(componentes(es), key=lambda q: np.linalg.norm(meio(q) - alvo) - .01 * len(q) / len(es))
    fix.update({e[0] for e in es} - {e[0] for e in abre})
    chart[chart == a_] = b_


# ---------- juntar ----------
visivel = np.zeros(n)
for a in np.arange(-1.6, 1.7, .4):
    for e in (0, .6):
        d = np.array((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
        w = np.maximum(m.nor @ d, 0) * (1.5 if d[1] < -.6 else 1)
        for f in np.flatnonzero(w > .1):
            if m.bvh.ray_cast(Vector(m.cen[f] + m.nor[f] * .001), Vector(d))[0] is None:
                visivel[f] += w[f]
visivel /= max(visivel.max(), 1e-9)


def juntar(nome, voltas, slim, aceita):
    """Costura que aparece de frente e em superfície lisa é a primeira a sumir."""
    recusado, secas = set(), 0
    for volta in range(voltas):
        div = collections.defaultdict(list)
        for e in m.arestas:
            a, b = chart[e[1]], chart[e[2]]
            if a != b and lab[e[1]] == lab[e[2]] and not eq[e[1]] and not eq[e[2]]:
                div[min(a, b), max(a, b)].append(e)
        area, volta_de, op = np.bincount(chart, m.area), collections.Counter(), []
        for (i, j), es in div.items():
            t = sum(comp[a, b][0] for _, a, b in es)
            volta_de[i] += t
            volta_de[j] += t
        for (i, j), es in div.items():
            if (i, j) in recusado:
                continue
            valor = lambda c: sum(comp[a, b][0] * (.15 + 1.5 * (visivel[a] + visivel[b])) * (1 - .6 * min(comp[a, b][1], 1)) for _, a, b in c)
            c = max(componentes(es), key=valor)
            parte = sum(comp[a, b][0] for _, a, b in c) / max(min(volta_de[i], volta_de[j]), 1e-9)
            g, p = (i, j) if area[i] >= area[j] else (j, i)
            op.append((parte - .3 * area[p] / area[g] if slim else valor(c) * (1 + parte), int(g), int(p), c, es))
        op.sort(key=lambda x: -x[0])
        uso, feitos = set(), []
        for _, g, p, c, es in op:
            if g in uso or p in uso:
                continue
            uso |= {g, p}
            novas = {e[0] for e in es} - {e[0] for e in c} - fix
            fp = np.flatnonzero(chart == p)
            chart[fp] = g
            fix.update(novas)
            feitos.append((g, p, fp, novas, c))
        if not feitos:
            break
        uv, sim = abrir(np.isin(chart, [x[0] for x in feitos]), slim), 0
        for g, p, fp, novas, c in feitos:
            o = do(g)
            if aceita(qualidade(g, uv), o, area[p] < .2 * area[g]) and compacto(g, uv, o):
                sim += 1
                repetir_no_gemeo(g, p, c)
                recusado = {r for r in recusado if g not in r and p not in r}
            else:
                chart[fp] = p
                fix.difference_update(novas)
                recusado.add((min(g, p), max(g, p)))
        diz(f'{nome} {volta}: {sim} de {len(feitos)} aceitas, {len(np.unique(chart))} retalhos')
        secas = 0 if sim else secas + 1
        if secas == 5:
            break


juntar('juntar', 30, 0, lambda q, o, peq: bom(q, o))
guarda = chart.copy()
alisar_borda(4)
uv = abrir()
for k in np.unique(guarda):
    if not (chart == k).any() or not bom(qualidade(k, uv), opc[lab[np.argmax(guarda == k)]]):
        perto = {int(x) for x in guarda[chart == k]} | {int(x) for x in chart[guarda == k]} | {int(k)}
        q = np.isin(guarda, list(perto)) | np.isin(chart, list(perto))
        chart[q] = guarda[q]
juntar('absorver', 14, 12, lambda q, o, peq: q[0] < o['distorcao'] + (.17 if peq else .07) and q[1] < o['esticado'] + .06 and q[2] < .002)

sujo = np.ones(n, bool)
for volta in range(5):
    uv = abrir(sujo, 25)
    ruins = {}
    for k in np.unique(chart[sujo]):
        q = qualidade(k, uv)
        if q[0] > max(1.6, do(k)['distorcao'] + .2) or q[1] > .2 or q[2] > .004:
            ruins[int(k)] = q
    grandes = [k for k in ruins if (chart == k).sum() > 3]
    diz(f'conferência {volta}: {len(np.unique(chart))} retalhos, {len(grandes)} para partir')
    if not grandes or volta == 4:
        break
    sujo = np.isin(chart, grandes)
    for k in grandes:
        partir(np.flatnonzero(chart == k))
chart[:] = np.unique(chart, return_inverse=True)[1]
marcar()

# ---------- escala, orientação e encaixe ----------
for k in range(chart.max() + 1):
    f = np.flatnonzero(chart == k)
    q, w, a3 = uv[LT[f]], P[T[f]], np.maximum(m.area[f], 1e-12)
    M = np.stack([q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]], 1)
    det, ang = np.linalg.det(M), 0
    esc = math.sqrt(a3.sum() / max(abs(det.sum()) / 2, 1e-12))
    ok = np.abs(det) > 1e-14
    for eixo, s in ((2, 1), (1, -1)):       # em pé; peça deitada usa a frente como "cima"
        if not ok.any():
            break
        dz = np.stack([w[:, 1, eixo] - w[:, 0, eixo], w[:, 2, eixo] - w[:, 0, eixo]], 1) * s
        g = (np.linalg.solve(M[ok], dz[ok][:, :, None])[:, :, 0] * a3[ok][:, None]).sum(0) / a3[ok].sum()
        ang = math.pi / 2 - math.atan2(g[1], g[0])
        if np.linalg.norm(g) / esc > .25:
            break
    v = np.average(visivel[f], weights=a3)
    peso = .6 if v < .03 else opc[lab[f[0]]]['textura'] if v > .08 else 1
    c, s = math.cos(ang), math.sin(ang)
    uv[LT[f]] = (q @ np.array([[c, s], [-s, c]])) * esc * peso
me.uv_layers[CAMADA].data.foreach_set('uv', uv.ravel())
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.select_all(action='SELECT')
bpy.ops.uv.pack_islands(shape_method='CONCAVE', rotate=True, rotate_method='CARDINAL', scale=True, margin_method='SCALED', margin=cfg.get('margem', .0018))
bpy.ops.object.mode_set(mode='OBJECT')
diz('encaixado')

for i, x in enumerate(nomes):
    print(f'  {x}: {len(np.unique(chart[lab == i]))} retalhos')
np.savez(arq('retalhos.npz'), chart=chart, lab=lab)
devolver(ob)
bpy.ops.wm.save_as_mainfile(filepath=arq('modelo_uv.blend'), compress=True)
bpy.ops.export_scene.gltf(filepath=arq('modelo_uv.glb'), export_format='GLB')
# FBX para a Tripo, que estraga a UV do GLB, e OBJ de reserva: só esta malha e só a UV nova.
for x in antigas:
    me.uv_layers.remove(me.uv_layers[x])
bpy.ops.object.select_all(action='DESELECT')
ob.select_set(True)
bpy.ops.export_scene.fbx(filepath=arq('modelo_uv.fbx'), use_selection=True, object_types={'MESH'}, mesh_smooth_type='OFF')
bpy.ops.wm.obj_export(filepath=arq('modelo_uv.obj'), export_selected_objects=True, export_materials=False)
if antigas:
    diz(f'AVISO: o modelo já tinha UV {antigas}. No GLB e no .blend a nova entrou como segunda camada e as texturas ainda usam a antiga; FBX e OBJ só levam a nova.')
diz('pronto:', arq('modelo_uv.glb'), '(e .fbx, .obj, .blend)')
