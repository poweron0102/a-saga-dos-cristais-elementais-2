"""Depois da Tripo: conserta a pintura e as sobras de malha, conforme correcoes.json.

Só mexe na textura de cor e nos vértices citados. UV, normais, relevo e metal saem iguais, byte a byte.
"""
import os
import struct
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uvlib import *

cfg = ler_config()
with open(arq('correcoes.json')) as f:
    ACOES = json.load(f)
# "peca" pode ser uma lista: vira uma ação por peça.
ACOES = [{**a, 'peca': p} for a in ACOES for p in (a['peca'] if isinstance(a.get('peca'), list) else [a.get('peca')])]
ACOES = [{k: v for k, v in a.items() if v is not None} for a in ACOES]
CONHECIDAS = ('tom', 'igualar', 'traco', 'tirar_cor', 'recolorir', 'mancha', 'desenho', 'apagar_solto', 'recolher_bico')
for a in ACOES:
    if a.get('acao') not in CONHECIDAS:
        sys.exit(f'Ação desconhecida: {a.get("acao")}. Existem: {", ".join(CONHECIDAS)}')
# Pinturas antigas da mesma malha, para a ação `traco`. São lidas antes, porque carregar limpa a cena.
ANTIGAS = {}
for a in ACOES:
    if a['acao'] == 'traco' and a['glb'] not in ANTIGAS:
        o = carregar(arq(a['glb']), cfg)
        ANTIGAS[a['glb']] = (ler_pixels(imagem_de_cor(o)).copy(), *ler_uv(o))
ob = carregar(MODELO, cfg)
m = Malha(ob)
nomes, lab, _ = separar_pecas(m, cfg)
t, uv = ler_uv(ob)
VS = vistas(cfg)
img = imagem_de_cor(ob)
antes = ler_pixels(img).copy()
cor = antes.copy()
N, NX = cor.shape[:2]
if N != NX:
    sys.exit('A textura não é quadrada.')


def peca(nome):
    if nome not in nomes:
        sys.exit(f'Peça desconhecida: {nome}. Existem: {", ".join(nomes)}')
    return nomes.index(nome)


def vista(nome):
    if nome not in VS:
        sys.exit(f'Vista desconhecida: {nome}. Existem: {", ".join(VS)}')
    return VS[nome]


# ---------- de quem é cada pixel ----------
alvo = np.isin(lab, [peca(a['peca']) for a in ACOES if 'peca' in a])
dono, bar, falta = np.full((N, N), -1, np.int32), np.zeros((N, N, 2), np.float32), np.full((N, N), 1e9, np.float32)
for f in range(m.n):
    q, fg = uv[f] * N - .5, 6 if alvo[f] else 0       # folga de 6 pixels, só onde ninguém é dono
    a, b = np.maximum(np.floor(q.min(0) - fg).astype(int), 0), np.minimum(np.ceil(q.max(0) + fg).astype(int), N - 1)
    (xa, ya), (xb, yb), (xc, yc) = q
    det = (yb - yc) * (xa - xc) + (xc - xb) * (ya - yc)
    if abs(det) < 1e-9 or (b < a).any():
        continue
    gx, gy = np.arange(a[0], b[0] + 1)[None], np.arange(a[1], b[1] + 1)[:, None]
    u = ((yb - yc) * (gx - xc) + (xc - xb) * (gy - yc)) / det
    v = ((yc - ya) * (gx - xc) + (xa - xc) * (gy - yc)) / det
    h = abs(det) / np.maximum([np.hypot(xb - xc, yb - yc), np.hypot(xc - xa, yc - ya), np.hypot(xa - xb, ya - yb)], 1e-9)
    fora = np.maximum(np.maximum(-u * h[0], -v * h[1]), np.maximum(-(1 - u - v) * h[2], 0))
    s = np.s_[a[1]:b[1] + 1, a[0]:b[0] + 1]
    k = (fora <= fg + 1e-6) & (fora < falta[s])
    falta[s][k], dono[s][k] = fora[k], f
    bar[s][k] = np.stack([u, v], -1)[k]
diz('pixels mapeados')


def pixels(nome):
    return np.nonzero((dono >= 0) & (lab[dono] == peca(nome)))


def mundo(px):
    f, b = dono[px], bar[px]
    return t[f, 0] * b[:, :1] + t[f, 1] * b[:, 1:] + t[f, 2] * (1 - b.sum(1))[:, None]


def campo(pos, val, consulta, k=24):
    """Média suave das amostras boas mais próximas de cada ponto."""
    if not len(pos):
        sys.exit('Não sobrou cor boa para copiar. Confira "certa" e "de".')
    if len(pos) > 40000:
        e = np.random.default_rng(0).choice(len(pos), 40000, False)
        pos, val = pos[e], val[e]
    kd = KDTree(len(pos))
    for i, p in enumerate(pos):
        kd.insert(p, i)
    kd.balance()
    mem, r = {}, np.empty((len(consulta), val.shape[1]))
    for j, c in enumerate(consulta):
        ch = tuple(np.round(c, 5))
        if ch not in mem:
            a = kd.find_n(c, k)
            w = np.array([1 / (x[2] + .002) for x in a])
            mem[ch] = (val[[x[1] for x in a]] * w[:, None]).sum(0) / w.sum()
        r[j] = mem[ch]
    return r


def nos_cantos(px, pos, val):
    """Calcula nos cantos dos triângulos e interpola: rápido e sem emenda."""
    fs, inv = np.unique(dono[px], return_inverse=True)
    c = campo(pos, val, t[fs].reshape(-1, 3)).reshape(len(fs), 3, -1)
    b = np.clip(bar[px], 0, 1)
    b = np.concatenate([b, np.clip(1 - b.sum(1, keepdims=True), 0, 1)], 1)
    return (c[inv] * (b / b.sum(1, keepdims=True))[:, :, None]).sum(1)


def borrar(a, r):
    a = a.astype(np.float32)
    for e in (0, 1):
        c = np.cumsum(np.pad(a, [(r + 1, r) if x == e else (0, 0) for x in (0, 1)], mode='edge'), axis=e, dtype=np.float64)
        a = ((c[2 * r + 1:] - c[:-2 * r - 1]) if e == 0 else (c[:, 2 * r + 1:] - c[:, :-2 * r - 1])).astype(np.float32) / (2 * r + 1)
    return a


def macio(px, ruim, r=5):
    z = np.zeros((N, N), bool)
    z[px] = ruim
    return np.clip(borrar(z, r) * 2.4, 0, 1)[px][:, None]


tinta = {x: np.median(antes[pixels(x)], 0) for x in {q for a in ACOES for q in [a.get('peca'), a.get('certa'), *(a.get('de', []) if a['acao'] != 'tom' else [])] if q}}


def longe(c, ref):
    """Diferença de tinta: o tom pesa mais que o claro e escuro."""
    x, y = c / np.maximum(c.sum(1, keepdims=True), .05), ref / max(ref.sum(), .05)
    return np.linalg.norm(x - y, axis=1) * 2 + np.abs(c.mean(1) - ref.mean()) * .5


def invadido(c, certa, de):
    d = longe(c, tinta[certa])
    return np.min([longe(c, tinta[x]) for x in de], 0) < d if de else np.zeros(len(c), bool)


# ---------- ações ----------
def tirar_cor(a):
    """Tinta de outra peça que vazou para esta."""
    px = pixels(a['peca'])
    c, p, certa = cor[px], mundo(px), a.get('certa', a['peca'])
    ruim = invadido(c, certa, a['de'])
    for i, e in enumerate('xyz'):
        ruim &= (p[:, i] >= a.get(e + '_min', -9)) & (p[:, i] <= a.get(e + '_max', 9))
    fonte, fc, fp = (px, c, p) if certa == a['peca'] else (lambda q: (q, cor[q], mundo(q)))(pixels(certa))
    bom = ~invadido(fc, certa, a['de']) & (longe(fc, tinta[certa]) < .25)
    if ruim.any():
        w = macio(px, ruim)
        cor[px] = c * (1 - w) + nos_cantos(px, fp[bom], fc[bom]) * w
    return f'{100 * ruim.mean():.1f}% da peça'


def recolorir(a):
    """Troca a tinta da peça inteira e guarda o claro e escuro da pintura."""
    px = pixels(a['peca'])
    c, p = cor[px], mundo(px)
    ruim = invadido(c, a['peca'], a.get('de', []))
    l = c.max(1)
    l = np.clip(l / np.median(l[~ruim]), .8, 1.25)[:, None]
    if ruim.any():
        w = macio(px, ruim)
        l = l * (1 - w) + nos_cantos(px, p[~ruim], l[~ruim]) * w
    cor[px] = np.array(a['cor']) / 255 * l
    return f'{100 * ruim.mean():.0f}% estava com tinta de outra peça'


def tom(a):
    """Muda uma tinta da peça e guarda o desenho: o que é da cor `de` vai para `para`. `fora` são as tintas que ficam."""
    px = pixels(a['peca'])
    c, de, para = cor[px], np.array(a['de']) / 255, np.array(a['para']) / 255
    w = np.ones(len(c))
    if a.get('fora'):
        d, f = longe(c, de), np.min([longe(c, np.array(x) / 255) for x in a['fora']], 0)
        w = np.clip((f / np.maximum(d + f, 1e-6) - .35) / .3, 0, 1)
        w = w * w * (3 - 2 * w)
    if any(e + l in a for e in 'xyz' for l in ('_min', '_max')):
        p = mundo(px)
        for i, e in enumerate('xyz'):
            w = w * ((p[:, i] >= a.get(e + '_min', -9)) & (p[:, i] <= a.get(e + '_max', 9)))
    cor[px] = np.clip(c * (1 + (para / de - 1) * w[:, None]), 0, 1)
    return f'{100 * w.mean():.0f}% da peça'


def igualar(a):
    """Tira mancha larga de cor, como um lado mais lilás que o outro, sem mexer no desenho fino."""
    px, i = pixels(a['peca']), peca(a['peca'])
    fs = np.flatnonzero(lab == i)
    c, ar, r = cor_das_faces(cor, uv[fs]), np.maximum(m.area[fs], 1e-9), a.get('raio', .06)
    vs, inv = np.unique(m.T[fs], return_inverse=True)
    inv = inv.ravel()
    media, nv = np.empty((len(vs), 3)), np.zeros((len(vs), 3))
    np.add.at(nv, inv, np.repeat(m.nor[fs] * ar[:, None], 3, 0))
    nv /= np.maximum(np.linalg.norm(nv, axis=1, keepdims=True), 1e-9)
    for k in range(0, len(vs), 400):
        d = np.linalg.norm(m.P[vs[k:k + 400], None] - m.cen[fs][None], axis=2)
        # O lado de dentro da peça não conta para o de fora.
        w = np.exp(-(d / r) ** 2) * ar * np.clip(nv[k:k + 400] @ m.nor[fs].T, .001, 1)
        media[k:k + 400] = (w @ c) / w.sum(1, keepdims=True)
    ref = np.average(c, 0, ar)
    tomv, luz = media / media.sum(1, keepdims=True), media.sum(1, keepdims=True) / ref.sum()
    fator = ((ref / ref.sum()) / tomv) ** a.get('forca', .9) * luz ** -a.get('luz', .3)
    onde = np.full(m.n, -1)
    onde[fs] = np.arange(len(fs))
    b = np.clip(np.concatenate([bar[px], 1 - bar[px].sum(1, keepdims=True)], 1), 0, 1)
    f = (fator[inv.reshape(-1, 3)[onde[dono[px]]]] * (b / b.sum(1, keepdims=True))[:, :, None]).sum(1)
    cor[px] = np.clip(cor[px] * f, 0, 1)
    return f'correção de até {100 * np.abs(fator - 1).max():.0f}%'


def traco(a):
    """Traz só o risco fino de uma pintura antiga da mesma malha: fios do cabelo, pregas. A sombra larga fica de fora."""
    px, i = pixels(a['peca']), peca(a['peca'])
    tela, tv, uvv = ANTIGAS[a['glb']]
    fs, inv = np.unique(dono[px], return_inverse=True)
    kd = KDTree(len(tv))
    for k, c in enumerate(tv.mean(1)):
        kd.insert(c, k)
    kd.balance()
    ordens = [(0, 1, 2), (1, 2, 0), (2, 0, 1), (0, 2, 1), (2, 1, 0), (1, 0, 2)]
    q = np.empty((len(fs), 3, 2))
    for j, f in enumerate(fs):
        d, k, o = min((np.linalg.norm(tv[k][list(o)] - t[f], axis=1).max(), k, o) for _, k, _ in kd.find_n(t[f].mean(0), 6) for o in ordens)
        if d > 1e-3:
            sys.exit('traco: a pintura antiga não é da mesma malha.')
        q[j] = uvv[k][list(o)]
    b = np.clip(np.concatenate([bar[px], 1 - bar[px].sum(1, keepdims=True)], 1), 0, 1)
    p = (q[inv] * (b / b.sum(1, keepdims=True))[:, :, None]).sum(1)
    H, L = tela.shape[:2]
    # Média de 2x2 amostras: a antiga costuma ter mais resolução.
    v = np.mean([tela[np.clip((p[:, 1] * H + dy).astype(int), 0, H - 1), np.clip((p[:, 0] * L + dx).astype(int), 0, L - 1)] @ (.299, .587, .114) for dx in (-.7, .7) for dy in (-.7, .7)], 0)
    luz, tem = np.zeros((N, N), np.float32), np.zeros((N, N), np.float32)
    luz[px], tem[px] = v, 1
    rr = a.get('raio', 22)
    larga = borrar(luz, rr) / np.maximum(borrar(tem, rr), 1e-3)
    fino = np.clip(luz[px] / np.maximum(larga[px], 1e-3), a.get('min', .7), a.get('max', 1.2))
    cor[px] = np.clip(cor[px] * fino[:, None] ** a.get('forca', .5), 0, 1)
    return f'escurece até {100 * (1 - np.percentile(fino ** a.get("forca", .5), 1)):.0f}%'


def na_foto(px, v, espelho):
    """Posição de cada pixel da textura na foto da vista, e se ele aparece nela."""
    c, f, d, u = eixos(v)
    k, s = v[4] / LADO, np.array((-1 if espelho else 1, 1, 1))
    p = mundo(px) * s - np.array(c)
    fs, inv = np.unique(dono[px], return_inverse=True)
    lado = Vector(np.array(f) * s)
    ve = np.array([m.nor[i] @ np.array(lado) > .05 and m.bvh.ray_cast(Vector(m.cen[i] + m.nor[i] * .001), lado)[0] is None for i in fs])
    return LADO / 2 + p @ np.array(d) / k, LADO / 2 - p @ np.array(u) / k, ve[inv]


def mancha(a):
    """Sujeira pequena: preenche o círculo com a cor em volta."""
    px, r = pixels(a['peca']), a['raio']
    x, y, ve = na_foto(px, vista(a['vista']), False)
    d = np.hypot(x - a['px'][0], y - a['px'][1])
    dentro, anel = ve & (d < r), ve & (d >= r) & (d < 2.2 * r)
    if not dentro.any() or not anel.any():
        sys.exit(f'Mancha fora da peça {a["peca"]}: {a["px"]} em {a["vista"]}')
    c, p = cor[px], mundo(px)
    med = np.median(c[anel], 0)
    bom = anel & (np.abs(c - med).max(1) < .1)
    i = np.flatnonzero(dentro)
    w = np.clip((r - d[i]) / (.25 * r), 0, 1)[:, None]
    c[i] = c[i] * (1 - w) + campo(p[bom], c[bom], p[i], 60) * w
    cor[px] = c
    return f'{len(i)} pixels'


def desenho(a):
    """Bolso, costura, botão: formas desenhadas sobre a foto e projetadas na peça."""
    px, v = pixels(a['peca']), vista(a['vista'])
    base, total = cor[px].copy(), 0
    c = base.copy()
    for esp in ((False, True) if a.get('espelhar') else (False,)):
        x, y, ve = na_foto(px, v, esp)
        i = np.flatnonzero(ve & (x > -20) & (x < LADO + 20) & (y > -20) & (y < LADO + 20))
        x, y, z, b = x[i], y[i], c[i], base[i]
        fs = np.unique(dono[px][i])
        e1, e2 = uv[fs, 1] - uv[fs, 0], uv[fs, 2] - uv[fs, 0]
        au = np.abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2 * N * N
        aa = max(.6, .8 * math.sqrt(m.area[fs].sum() / max(au.sum(), 1e-9)) / (v[4] / LADO))
        cobre = lambda sd: np.clip(.5 - sd / aa / 2, 0, 1)[:, None]

        def segmentos(pts):
            r = np.full(len(x), 1e9)
            for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
                vx, vy = x1 - x0, y1 - y0
                k = np.clip(((x - x0) * vx + (y - y0) * vy) / max(vx * vx + vy * vy, 1e-9), 0, 1)
                r = np.minimum(r, np.hypot(x - x0 - k * vx, y - y0 - k * vy))
            return r
        for g in a['formas']:
            if g.get('so') and (g['so'] == 'espelho') != esp:
                continue
            if 'poligono' in g:
                pts, d = g['poligono'], np.zeros(len(x), bool)
                for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                    d ^= ((y0 > y) != (y1 > y)) & (x < (x1 - x0) * (y - y0) / (y1 - y0 + 1e-12) + x0)
                w = cobre(np.where(d, -1, 1) * segmentos(pts + pts[:1]))
                z = z * (1 - w) + (np.array(g['cor']) / 255 if 'cor' in g else b * g.get('tom', 1)) * w
            elif 'linha' in g:
                pts = g['linha'] + (g['linha'][:1] if g.get('fechada') else [])
                w = cobre(segmentos(pts) - g.get('grossura', 3))
                z = z * (1 - w) + (np.array(g['cor']) / 255 if 'cor' in g else b * g.get('tom', .5)) * w
            elif 'botao' in g:
                (bx, by), r = g['botao'], g['raio']
                h = np.hypot(x - bx, y - by)
                w = cobre(h - 1.22 * r)
                z = z * (1 - w) + b * .5 * w
                w = cobre(h - r)
                z = z * (1 - w) + np.array(g['cor']) / 255 * (1 + .12 * np.clip((bx - x + by - y) / r, -1, 1))[:, None] * w
            else:
                sys.exit(f'Forma desconhecida: {g}')
        c[i] = z
        total += len(i)
    cor[px] = c
    return f'{len(a["formas"])} formas'


for a in ACOES:
    if a['acao'] in ('tom', 'igualar', 'traco', 'tirar_cor', 'recolorir', 'mancha', 'desenho'):
        diz(a['acao'], a['peca'], '->', globals()[a['acao']](a))

# ---------- grava só o que mudou ----------
with open(MODELO, 'rb') as f:
    d = f.read()
n = struct.unpack('<I', d[12:16])[0]
j, corpo = json.loads(d[20:20 + n]), d[28 + n:]
pr = [p for x in j['meshes'] for p in x['primitives']]
if len(pr) != 1 or 'KHR_draco_mesh_compression' in j.get('extensionsUsed', []):
    sys.exit('Só sei gravar GLB com uma malha e sem compressão.')
V = [bytearray(corpo[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']]) for v in j['bufferViews']]
im = j['images'][j['textures'][j['materials'][pr[0]['material']]['pbrMetallicRoughness']['baseColorTexture']['index']]['source']]
nova = bpy.data.images.new('nova', N, N)
z = np.ones((N, N, 4), np.float32)
z[:, :, :3] = np.clip(cor, 0, 1)
nova.pixels.foreach_set(z.ravel())
jpg = im['mimeType'] == 'image/jpeg'
nova.file_format = 'JPEG' if jpg else 'PNG'
sai = arq('_cor.jpg' if jpg else '_cor.png')
nova.save(filepath=sai, quality=96)
with open(sai, 'rb') as f:
    V[im['bufferView']] = bytearray(f.read())
os.remove(sai)

A = j['accessors']
ap, ai = A[pr[0]['attributes']['POSITION']], A[pr[0]['indices']]
vp, op, passo = V[ap['bufferView']], ap.get('byteOffset', 0), j['bufferViews'][ap['bufferView']].get('byteStride', 12)
fmt, tam = {5125: ('<I', 4), 5123: ('<H', 2)}[ai['componentType']]
vi, oi = V[ai['bufferView']], ai.get('byteOffset', 0)
P = np.array([struct.unpack_from('<3f', vp, op + i * passo) for i in range(ap['count'])])
T = np.array([struct.unpack_from(fmt, vi, oi + k * tam)[0] for k in range(ai['count'])]).reshape(-1, 3)
# Do espaço padronizado para as coordenadas do arquivo: o Blender guarda (x, -z, y).
volta = np.array(ob.matrix_world.inverted())
arquivo = lambda p: (lambda q: np.array((q[0], q[2], -q[1])))(volta[:3, :3] @ np.asarray(p, float) + volta[:3, 3])
esc = np.linalg.norm(volta[:3, 0])
geo = [a for a in ACOES if a['acao'] in ('apagar_solto', 'recolher_bico')]
lista = sobras(m) if geo else []
for a in geo:
    tipo = 'solto' if a['acao'] == 'apagar_solto' else 'bico'
    perto = [x for x in lista if x[0] == tipo and np.linalg.norm(x[1] - np.array(a['em'])) < .02]
    if len(perto) != 1:
        sys.exit(f'{a["acao"]} em {a["em"]}: achei {len(perto)}. As sobras são {[(x[0], x[1].round(3).tolist()) for x in lista]}')
    if tipo == 'solto':
        g = min((g for g in m.soltos() if len(g) <= 4), key=lambda g: np.linalg.norm(m.P[m.T[g]].reshape(-1, 3).mean(0) - perto[0][1]))
        for w in m.P[m.T[g]]:
            q = np.array([arquivo(x) for x in w])
            dist = np.linalg.norm(P[T][:, :, None] - q[None, None], axis=3).min(2).max(1)
            ok = dist > 2e-5 * esc
            if len(T) - ok.sum() != 1:
                sys.exit(f'{a["acao"]}: esperava apagar 1 triângulo e seriam {len(T) - ok.sum()}. Nada foi gravado.')
            T = T[ok]
    else:
        pt = np.linalg.norm(P - arquivo(perto[0][1]), axis=1) < 2e-5 * esc
        base = np.unique(P[np.setdiff1d(T[pt[T].any(1)], np.flatnonzero(pt))].round(6), axis=0)
        P[pt] = base.mean(0)
        for i in np.flatnonzero(pt):
            struct.pack_into('<3f', vp, op + i * passo, *P[i])
    diz(a['acao'], perto[0][1].round(3).tolist())
if geo:
    ap['min'], ap['max'] = P.min(0).astype(np.float32).tolist(), P.max(0).astype(np.float32).tolist()
    vi[oi:oi + ai['count'] * tam] = b''.join(struct.pack(fmt, i) for i in T.ravel())
    ai['count'] = int(T.size)
B = bytearray()
for v, x in zip(j['bufferViews'], V):
    B += b'\0' * (-len(B) % 4)
    v['byteOffset'], v['byteLength'] = len(B), len(x)
    B += x
B += b'\0' * (-len(B) % 4)
j['buffers'][0]['byteLength'] = len(B)
J = json.dumps(j, separators=(',', ':')).encode()
J += b' ' * (-len(J) % 4)
with open(arq('modelo_corrigido.glb'), 'wb') as f:
    f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(J) + len(B)) + struct.pack('<I4s', len(J), b'JSON') + J + struct.pack('<I4s', len(B), b'BIN\0') + B)

# ---------- prova ----------
mexidas = np.isin(lab, [peca(a['peca']) for a in ACOES if 'peca' in a])
muda = np.abs(cor - antes).max(2) > .004
fora = int((muda & (dono >= 0) & ~mexidas[dono]).sum())
quais = ['corpo_frente', 'corpo_costas', 'alto_3q_dir'] + sorted({a['vista'] for a in ACOES if 'vista' in a})
fs = []
for caminho, s in ((MODELO, 'a'), (arq('modelo_corrigido.glb'), 'd')):
    o = carregar(caminho, cfg)
    imagem_de_cor(o)
    if s == 'd':
        diz(f'reaberto: {len(o.data.polygons)} triângulos (eram {m.n}); pixels alterados fora das peças citadas: {fora}')
    cena('TEXTURE', 'FLAT')
    for v in quais:
        fs.append(arq(f'_{s}_{v}.png'))
        foto(fs[-1], VS[v])
mosaico(fs, len(quais), arq('antes_depois.png'))
for f in fs:
    os.remove(f)
diz('pronto:', arq('modelo_corrigido.glb'), 'e antes_depois.png (em cima, antes)')
if fora:
    sys.exit(1)
