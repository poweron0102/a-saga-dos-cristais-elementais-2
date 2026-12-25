# /// script
# dependencies = ["numpy", "scipy", "pillow"]
# ///
"""Etapa 3. Pinta a Caldeira com as cores da folha aprovada. Cada ponto da textura sabe onde fica em 3D, então a tinta atravessa a costura da UV.
Uso: uv run 3_pintar.py pasta     (lê malha.npz, pecas.npz e sombra.png; grava cor.png, metal.png e brilho.png)
metal.png: vermelho = onde o ferro fica em brasa, verde = aspereza, azul = metal."""
import sys
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.spatial import cKDTree
from medidas import *

pasta = sys.argv[1]; N = int(sys.argv[2]) if len(sys.argv) > 2 else 2048
TRIPO, COBRE, LATAO, FERRO, ESCURO, EIXO, GLOBO, LISO, DENTE, BRASA = range(10)
hexa = lambda h: np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255
# escuro, médio e claro de cada material, tirados da folha
TINTA = {COBRE: ('64301f', 'a9552f', 'dc8a55'), LATAO: ('6b4a1f', 'b98a38', 'eac874'), FERRO: ('2c3347', '4c5871', '8593ac'), ESCURO: ('120a0b', '1f1312', '33211c'), EIXO: ('3a3534', '635c59', '9a938e'), DENTE: ('3a4258', '66738d', 'a9b5c8'), BRASA: ('1c0f0d', '3a1710', '7a2b12')}
METAL = {COBRE: (.72, .42), LATAO: (.88, .32), FERRO: (.50, .52), ESCURO: (0, .92), EIXO: (.55, .50), DENTE: (.55, .40), BRASA: (0, .95), GLOBO: (0, .12)}      # metal, aspereza
M = np.load(f'{pasta}/malha.npz'); Z = np.load(f'{pasta}/pecas.npz'); PARTES = sorted({k[:-2] for k in M.files})


def ruido(p, escala, semente):
    """Ruído de valor em 3D, de 0 a 1."""
    q = p * escala + semente * 7.31; b = np.floor(q).astype(np.int64); f = (q - b).astype(np.float32); f = f * f * (3 - 2 * f); s = 0
    def h(x, y, z):
        n = (x * 374761393 + y * 668265263 + z * 2147483647 + semente * 144665) & 0xffffffff; n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff; return ((n ^ (n >> 16)) & 0xffff).astype(np.float32) / 65535
    for i in (0, 1):
        for j in (0, 1):
            for k in (0, 1): s = s + h(b[:, 0] + i, b[:, 1] + j, b[:, 2] + k) * (f[:, 0] if i else 1 - f[:, 0]) * (f[:, 1] if j else 1 - f[:, 1]) * (f[:, 2] if k else 1 - f[:, 2])
    return s


suave = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
grao = .0022


def dentro(x, a, b, s=grao): return np.minimum(suave(a - s / 2, a + s / 2, x), 1 - suave(b - s / 2, b + s / 2, x))


def regioes(parte, osso, p):
    """Peso de cada material nas faces da Tripo, pelo lugar delas."""
    x, y, z = p.T; r = np.hypot(x, y); cos = -y / np.maximum(r, 1e-6); w = {COBRE: np.ones(len(p), np.float32)}
    def cobre(m, k):
        for a in w: w[a] = w[a] * (1 - k)
        w[m] = w.get(m, 0) + k
    if parte == 'corpo':
        cobre(LATAO, dentro(z, .212 - .006 * cos, .2925 - .016 * np.maximum(cos, 0)) * suave(.3445, .3475, r) * (z < .5))
        cobre(LATAO, suave(-.001, .001, z - (.7265 + .0105 * cos + .005 * cos * cos)))
        cobre(FERRO, 1 - suave(.0600, .0625, z))
        lado = np.hypot(y, z - .618); cobre(FERRO, (1 - suave(.1015, .1035, lado)) * suave(.2835, .2855, np.abs(x)))
        e = np.hypot(x, z - .245); f = y < 0
        cobre(LATAO, (1 - suave(.1365, .1395, e)) * suave(.001, .004, -y - np.sqrt(np.maximum(.3425 ** 2 - x * x, 0)) + suave(.12, .14, e) * .001) * f)
        cobre(ESCURO, (1 - suave(.0868, .0890, e)) * (1 - suave(.340, .346, -y)) * f)
        cobre(BRASA, (1 - suave(.0800, .0830, e)) * (y > -.300) * f * (z < .45))
        # boca, fresta e olho
        cobre(ESCURO, (1 - suave(.250, .284, r)) * dentro(z, .425, .555, .01) * (cos > .3))
        cobre(ESCURO, (1 - suave(.266, .272, r)) * dentro(z, .600, .668, .004) * (np.abs(x) < .205) * f)
        o = np.hypot(x, z - OLHO[2]); cobre(FERRO, (1 - suave(.0790, .0805, o)) * suave(.284, .287, -y) * (z < .70))
        cobre(FERRO, suave(.3125, .3150, r) * dentro(z, .650, .735, .004) * (np.abs(x) < .115) * f)
        cobre(FERRO, dentro(z, .661, .735) * (np.abs(x) < .100) * suave(.300, .303, -y))
    if parte == 'tampa':
        for s, a, d, topo in ((-1, (-.1692, -.0046, .9332), (-.2764, .0007, .9611), .0517), (1, (.1706, -.0048, .938), (.277, -.0036, .9609), .0470)):
            q = p - np.array(a); t = q @ np.array(d) - topo; R = np.linalg.norm(np.cross(q, np.array(d)), axis=1); k = (x * s > .04).astype(np.float32)
            cobre(LATAO, dentro(t, -.172, .1) * (1 - suave(.0985, .1010, R)) * k); cobre(FERRO, dentro(t, -.1235, -.058) * (1 - suave(.0690, .0715, R)) * k)
            cobre(ESCURO, suave(-.0035, -.0015, t) * (1 - suave(.0500, .0525, R)) * k)
    if parte == 'braco_D':
        w = {FERRO if osso == 'ombro_D' else COBRE: np.ones(len(p), np.float32)}
        if osso == 'antebraco_D':
            zz = z - COTOVELO[2]; R = np.hypot(x - COTOVELO[0], y); cobre(LATAO, 1 - suave(-.1835, -.1815, zz)); cobre(LATAO, suave(-.0832, -.0812, zz)); cobre(ESCURO, 1 - suave(.0620, .0655, R + np.maximum(zz + .2325, 0) * .0))
    return w


def quina_de(parte, osso, tri, mat):
    """Onde é quina (+) e onde é sulco (-), por ponto."""
    a, b, c = tri[:, 0], tri[:, 1], tri[:, 2]; n = np.cross(b - a, c - a); n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]; ce = tri.mean(1); e = {}
    k = np.round(tri * 20000).astype(np.int64); arestas = {}
    for i in range(len(tri)):
        for j in range(3):
            u, v = tuple(k[i, j]), tuple(k[i, (j + 1) % 3]); arestas.setdefault((u, v) if u < v else (v, u), []).append((i, j))
    pts, sinal = [], []
    for l in arestas.values():
        if len(l) != 2: continue
        (i, j), (h, _) = l; g = n[i] @ n[h]
        if g > .90: continue
        s = -np.sign((ce[h] - ce[i]) @ n[i]); u, v = tri[i, j], tri[i, (j + 1) % 3]; m = max(2, int(np.linalg.norm(u - v) / .0015))
        t = np.linspace(0, 1, m)[:, None]; pts.append(u + (v - u) * t); sinal.append(np.full(m, s))
    return (cKDTree(np.concatenate(pts)), np.concatenate(sinal)) if pts else None


def espalha(img, cheio):
    """Estica a tinta para fora de cada ilha, para a borda não vazar."""
    i = distance_transform_edt(~cheio, return_distances=False, return_indices=True); return img[i[0], i[1]]


# ---------- onde fica cada ponto da textura ----------
def risca(parte):
    P, U, NN, mt, os_ = (M[f'{parte}_{k}'] for k in 'punmo'); H = U * N; H[..., 1] = N - H[..., 1]; px, quem, bar = [], [], []
    for i, h in enumerate(H):
        x0, y0 = np.floor(h.min(0) - .5).astype(int); x1, y1 = np.ceil(h.max(0) + .5).astype(int); x0, y0 = max(x0, 0), max(y0, 0); x1, y1 = min(x1, N), min(y1, N)
        d = (h[1, 0] - h[0, 0]) * (h[2, 1] - h[0, 1]) - (h[2, 0] - h[0, 0]) * (h[1, 1] - h[0, 1])
        if abs(d) < 1e-9 or x1 <= x0 or y1 <= y0: continue
        X, Y = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1)); qx, qy = X + .5 - h[0, 0], Y + .5 - h[0, 1]
        b = (qx * (h[2, 1] - h[0, 1]) - (h[2, 0] - h[0, 0]) * qy) / d; c = ((h[1, 0] - h[0, 0]) * qy - qx * (h[1, 1] - h[0, 1])) / d; f = .75 / max(1, np.sqrt(abs(d)))
        k = (b >= -f) & (c >= -f) & (b + c <= 1 + f)
        if k.any(): px.append(Y[k] * N + X[k]); quem.append(np.full(k.sum(), i)); bar.append(np.stack([1 - b[k] - c[k], b[k], c[k]], 1))
    px, quem, bar = np.concatenate(px), np.concatenate(quem), np.concatenate(bar).astype(np.float32); px, i = np.unique(px, return_index=True); quem, bar = quem[i], bar[i]
    p = (P[quem] * bar[..., None]).sum(1); n = (NN[quem] * bar[..., None]).sum(1); n /= np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]
    return parte, px, p, n, mt[quem], os_[quem], P, mt, os_


def pinta(x):
    parte, px, p, n, mat, osso, P, mt, os_ = x; W = np.zeros((10, len(p)), np.float32)
    for m in range(1, 10): W[m][mat == m] = 1
    q = np.zeros(len(p), np.float32)
    # quina e sulco: da malha cheia nas peças da Tripo, das arestas no que foi feito aqui
    for o, nome, lugar in (('corpo', 'corpo', (0, 0, 0)), ('tampa', 'tampa', (0, 0, 0)), ('ombro_D', 'ombro', OMBRO), ('braco_D', 'braco', COTOVELO), ('antebraco_D', 'antebraco', COTOVELO)):
        k = ((osso == o) | (parte == o)) & ((mat == TRIPO) | ((nome == 'braco') & (p[:, 2] > COTOVELO[2] + .045)))
        if not k.any(): continue
        d, i = cKDTree(Z[nome + '_v'] + np.array(lugar, np.float32)).query(p[k], k=3); w = 1 / (d + 1e-5); q[k] = np.clip((Z[nome + '_q'][i] * w).sum(1) / w.sum(1) / .16, -1.4, 1.4)
        t = k & (mat == TRIPO)
        for m, v in regioes(parte, o, p[t]).items(): W[m][t] = v
    k = (mat != TRIPO) & (q == 0)
    if k.any():
        e = quina_de(parte, os_, P[mt != TRIPO], mt)
        if e: d, i = e[0].query(p[k], distance_upper_bound=.02); d = np.minimum(d, .02); s = e[1][np.minimum(i, len(e[1]) - 1)]; q[k] = s * np.exp(-(d / .0030) ** 2) * np.where(s > 0, .85, 1.0)
    # pinceladas: manchas largas, esticadas na vertical, com degrau macio
    v = p * np.array([1, 1, .45]); largo = ruido(v, 9, 1); medio = ruido(v, 26, 2); fino = ruido(p, 90, 3); degrau = lambda t: t + .055 * np.sin(t * 6 * 2 * np.pi) / 1.6
    tom = degrau(np.clip(.44 + (largo - .5) * .62 + (medio - .5) * .40 + n[:, 2] * .05, 0, 1)) + (fino - .5) * .06
    claro = np.clip(q, 0, 1.2) * (.45 + .75 * suave(.25, .65, medio)); sulco = np.clip(-q, 0, 1.2)
    cor = np.zeros((len(p), 3), np.float32); metal, aspero = np.zeros(len(p), np.float32), np.zeros(len(p), np.float32)
    for m, (a, b, c) in TINTA.items():
        if not W[m].any(): continue
        a, b, c = hexa(a), hexa(b), hexa(c); t = np.clip(tom + claro * .62 - sulco * .42, 0, 1.15)[:, None]
        base = np.where(t < .5, a + (b - a) * t / .5, b + (c - b) * (t - .5) / .5); base = base * (1 - .55 * np.minimum(sulco, 1)[:, None])
        if m == FERRO:      # ferrugem nas partes baixas e nos cantos, bem pouca
            fe = suave(.64, .80, ruido(p, 17, 5) * .75 + ruido(p, 60, 6) * .25 + sulco * .10)[:, None] * .55; base = base * (1 - fe) + hexa('7a4a34') * (.7 + .5 * tom[:, None]) * fe
        if m == COBRE:      # um fio de verdete em poucos sulcos
            ve = (suave(.45, 1., sulco) * suave(.58, .72, ruido(p, 12, 7)) * .30)[:, None]; base = base * (1 - ve) + hexa('5f8f7c') * ve
        cor += base * W[m][:, None]; metal += METAL[m][0] * W[m]; aspero += (METAL[m][1] + (.5 - tom) * .16 - claro * .10) * W[m]
    brilho = np.zeros((len(p), 3), np.float32); quente = np.zeros(len(p), np.float32); x_, y_, z_ = p.T
    if parte == 'corpo':
        # Fuligem: em volta da boca e em cima da escotilha.
        fu = (1 - suave(.0, .075, np.abs(z_ - .50))) * (1 - suave(.27, .315, np.hypot(x_, y_))) * (y_ < 0) * .35; cor *= (1 - fu)[:, None]
        br = W[BRASA]; c = ruido(p, 34, 8) * .6 + ruido(p, 80, 9) * .4; vivo = suave(.40, .72, c)[:, None]; perto = (1 - suave(.0, .085, np.hypot(x_, z_ - .245)))[:, None] * .4 + .6
        brilho += (hexa('d43a08') * (.25 + vivo) + hexa('ffb347') * vivo ** 3 * .8) * br[:, None] * np.where((z_ < .45)[:, None], perto, .45)
        quente = np.maximum(br, W[ESCURO] * np.where(z_ < .57, .85, .10)); e = np.sqrt((x_ / .30) ** 2 + ((z_ - .245) / .21) ** 2 + np.maximum(y_ + .1, 0) * 9); quente = np.maximum(quente, (1 - suave(.35, 1., e)) * .62 * (z_ < .5))
    if parte == 'tampa':
        fu = suave(.90, .985, z_) * .30; cor *= (1 - fu)[:, None]; quente = W[ESCURO] * .9
    if parte == 'canudo_D':
        quente = suave(-.20, -.40, z_ - PUNHO[2]) * .8
    if parte == 'olho':
        g = mat == GLOBO; d = p[g] - np.array(OLHO); a = np.degrees(np.arccos(np.clip(-d[:, 1] / np.linalg.norm(d, axis=1), -1, 1))); vz = np.arctan2(d[:, 2], d[:, 0]); s = lambda u, v: suave(u, v, a)[:, None]
        veia = suave(.60, .74, ruido(np.stack([np.cos(vz) * 3, np.sin(vz) * 3, a * .018], 1), 2.6, 11))[:, None] * s(26, 52) * .5
        c = hexa('f6c9c0') * (1 - s(24, 62)) + hexa('d98a82') * s(24, 62); c = c * (1 - veia) + hexa('c04a44') * veia
        raio = (.5 + .5 * np.sin(vz * 17 + np.sin(vz * 5) * 1.5))[:, None]; iris = hexa('d8261c') * (.72 + .38 * raio) * (1 - s(12, 20) * .45); iris = iris + hexa('ff8a3c') * (1 - s(8, 13)) * .55
        c = c * s(20.5, 21.7) + iris * (1 - s(20.5, 21.7)); c = c * (1 - .75 * (1 - np.abs(a - 21.5)[:, None] / 1.6).clip(0, 1)); c = c * s(8.4, 9.4) + hexa('230806') * (1 - s(8.4, 9.4))
        lz = np.hypot(d[:, 0] + .0165, d[:, 2] - .0185); c = c + (1 - suave(.0068, .0082, lz))[:, None] * (1 - c); lz = np.hypot(d[:, 0] - .014, d[:, 2] + .016); c = c + (1 - suave(.0030, .0042, lz))[:, None] * (1 - c) * .7
        cor[g] = c; metal[g], aspero[g] = METAL[GLOBO]; brilho[g] = iris * (1 - s(20, 21.5)) * s(8.4, 9.4) * .55 + c * .06; quente[g] = 0
    return px, np.clip(cor, 0, 1), np.clip(metal, 0, 1), np.clip(aspero, .05, 1), brilho, np.clip(quente, 0, 1)


if __name__ == '__main__':
    with ThreadPoolExecutor(4) as t: linhas = list(t.map(pinta, map(risca, PARTES)))
    cheio = np.zeros(N * N, bool); cor, bri = np.zeros((N * N, 3), np.float32), np.zeros((N * N, 3), np.float32); orm = np.zeros((N * N, 3), np.float32)
    for px, c, m, a, b, q in linhas: cheio[px] = True; cor[px], bri[px] = c, b; orm[px] = np.stack([q, a, m], 1)
    ao = np.asarray(Image.open(f'{pasta}/sombra.png').convert('L').resize((N, N), Image.BICUBIC), np.float32).reshape(-1, 1) / 255
    cheio = cheio.reshape(N, N); s = np.clip(.30 + .78 * ao ** 1.15, 0, 1); frio = np.array([.96, .98, 1.06], np.float32); cor = cor * s * (1 + (frio - 1) * (1 - s))
    for nome, a, lado in (('cor', cor, N), ('metal', orm, N // 2), ('brilho', bri, N // 2)):
        a = espalha(a.reshape(N, N, 3), cheio); im = Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype(np.uint8)); (im if lado == N else im.resize((lado, lado), Image.BOX)).save(f'{pasta}/{nome}.png', optimize=False)
    print(f'folha cheia em {cheio.mean():.0%}, {N}px')
