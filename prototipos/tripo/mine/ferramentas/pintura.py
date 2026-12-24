"""Corrige a textura onde a animação revelaria pintura escondida e reduz o tamanho."""
import bpy
import numpy as np
import malha as M
from rosto import curva, CIMA, BAIXO, suave


class Tela:
    def __init__(self, img):
        self.img = img
        self.w, self.h = img.size
        a = np.empty(self.w * self.h * 4, np.float32)
        img.pixels.foreach_get(a)
        self.a = a.reshape(self.h, self.w, 4)

    def triangulos(self, ob, quais, cor, folga=2.5):
        """Pinta triângulos no espaço da textura. `cor(pos, atual)` recebe a posição 3D."""
        me = ob.data
        uv = me.uv_layers[0].data
        me.calc_loop_triangles()
        for t in me.loop_triangles:
            if not quais[t.vertices[0]] or not quais[t.vertices[1]] or not quais[t.vertices[2]]:
                continue
            q = np.array([uv[l].uv[:] for l in t.loops]) * (self.w, self.h) - .5
            p = np.array([me.vertices[v].co[:] for v in t.vertices])
            lo = np.maximum(np.floor(q.min(0) - folga).astype(int), 0)
            hi = np.minimum(np.ceil(q.max(0) + folga).astype(int), (self.w - 1, self.h - 1))
            gx, gy = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
            (x0, y0), (x1, y1), (x2, y2) = q
            det = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
            if abs(det) < 1e-9 or not gx.size:
                continue
            a = ((y1 - y2) * (gx - x2) + (x2 - x1) * (gy - y2)) / det
            b = ((y2 - y0) * (gx - x2) + (x0 - x2) * (gy - y2)) / det
            c = 1 - a - b
            # Folga em pixels além da borda, para a redução não puxar cor vizinha.
            lados = [np.hypot(x1 - x2, y1 - y2), np.hypot(x2 - x0, y2 - y0), np.hypot(x0 - x1, y0 - y1)]
            alt = [abs(det) / max(l, 1e-6) for l in lados]
            dentro = (a * alt[0] > -folga) & (b * alt[1] > -folga) & (c * alt[2] > -folga)
            if not dentro.any():
                continue
            k = np.clip(np.stack([a, b, c], -1)[dentro], 0, 1)
            k /= k.sum(1, keepdims=True)
            iy, ix = gy[dentro], gx[dentro]
            self.a[iy, ix, :3] = cor(k @ p, self.a[iy, ix, :3])

    def reduz(self, nome, lado):
        k = self.w // lado
        a = self.a.reshape(lado, k, lado, k, 4).mean((1, 3)) if k > 1 else self.a
        img = bpy.data.images.new(nome, lado, lado, alpha=False)
        img.colorspace_settings.name = self.img.colorspace_settings.name
        img.pixels.foreach_set(a.astype(np.float32).ravel())
        img.update()
        return img


def hexa(h):
    # Os pixels da imagem de cor são sRGB, sem conversão.
    return np.array([(h >> 16 & 255), (h >> 8 & 255), (h & 255)], np.float32) / 255


def corrigir(ob, r, lado=2048):
    nos = {n.image.name.rsplit('_', 1)[-1].split('.')[0]: n for n in ob.data.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE'}
    cor, rm, normal = (Tela(nos[k].image) for k in ('basecolor', 'rm', 'normal'))
    p, ax = r.p, r.ax
    pele = r.pele

    # Branco do olho: tudo que está dentro da órbita, atrás da borda.
    fundo = r.orbita
    # A fileira da borda entra na conta, senão os triângulos do contorno ficam de fora.
    conta = fundo | r.borda_cima | r.borda_baixo

    def branco(q, atual):
        x = np.abs(q[:, 0])
        alto = suave((q[:, 2] - .728) / .032)[:, None]
        c = hexa(0xf4f1f8) * (1 - alto) + hexa(0xb9abd2) * alto
        return c

    me = ob.data
    # Só faces com pelo menos um vértice no fundo: a pele da frente não entra.
    faces_ok = np.array([any(fundo[v] for v in f.vertices) and all(conta[v] for v in f.vertices) for f in me.polygons])
    for tela, f in ((cor, branco), (normal, lambda q, a: np.tile((.5, .5, 1.), (len(q), 1))), (rm, lambda q, a: np.tile((0, .55, 0.), (len(q), 1)))):
        pintar_faces(tela, ob, faces_ok, f)

    # Pele em volta do olho: some o borrão escuro que ficava atrás do cílio e o
    # respingo roxo embaixo da íris. Só troca pixel que não é cor de pele.
    amostra = cor_da_pele(cor, ob, r)
    luz = np.array([.3, .59, .11], np.float32)
    volta = pele & (ax > .022) & (ax < .128) & (p[:, 2] > .682) & (p[:, 2] < .7815) & (p[:, 1] < -.105) & ~fundo
    faces_ok = np.array([all(volta[v] or r.borda_cima[v] or r.borda_baixo[v] for v in f.vertices) for f in me.polygons])
    ref = float(amostra @ luz)

    def limpa(q, atual):
        x = np.abs(q[:, 0])
        d = q[:, 2] - np.interp(x, CIMA[:, 0], CIMA[:, 2])
        escuro = suave((ref - atual @ luz - .05) / .07)
        roxo = suave((atual[:, 2] - atual[:, 0] + .10) / .08)
        tampa = (1 - suave((d - .011) / .006)) * suave((d + .004) / .003) * suave((x - .030) / .006)
        perto = 1 - suave((np.hypot((x - .0745) / .050, (q[:, 2] - .730) / .046) - .88) / .22)
        k = (np.maximum(np.maximum(escuro, roxo), tampa) * perto)[:, None]
        tom = (.10 * (1 - suave(d / .012)) * suave((d + .004) / .003))[:, None]
        c = amostra * (1 - tom) + hexa(0xe09a92) * tom
        return atual * (1 - k) + c * k
    pintar_faces(cor, ob, faces_ok, limpa)

    # Sobrancelha: a pele tinha uma cópia pintada, que ficaria no lugar quando a de verdade se mexe.
    testa = pele & (ax > .018) & (ax < .125) & (p[:, 2] > .778) & (p[:, 2] < .825) & (r.nor[:, 1] < -.2) & (p[:, 1] < -.10)
    faces_ok = np.array([all(testa[v] for v in f.vertices) for f in me.polygons])

    def sem_copia(q, atual):
        x = np.abs(q[:, 0])
        linha = .7935 + .0105 * np.sin(np.pi * np.clip((x - .032) / .065 * .8 + .12, 0, 1))
        k = ((1 - suave((np.abs(q[:, 2] - linha) - .0045) / .003)) * suave((x - .024) / .006) * suave((.108 - x) / .006))[:, None]
        return atual * (1 - k) + amostra * np.array([.985, .955, .95]) * k
    pintar_faces(cor, ob, faces_ok, sem_copia)
    fio = r.e(M.SOBRANCELHAS)
    pintar_faces(cor, ob, np.array([fio[f.vertices[0]] for f in me.polygons]), lambda q, a: np.tile(hexa(0xb95f78), (len(q), 1)))

    # Dentes limpos, com a linha do meio leve. Fundo da boca escuro.
    dentes = r.e(M.DENTES)
    faces_ok = np.array([dentes[f.vertices[0]] for f in me.polygons])
    pintar_faces(cor, ob, faces_ok, lambda q, a: np.tile(hexa(0xfbf6f2), (len(q), 1)) * (1 - .07 * np.exp(-((q[:, 2] - .6556 - np.abs(q[:, 0]) * .05) / .0006) ** 2))[:, None])
    faces_ok = np.array([all(r.bolsa[v] for v in f.vertices) for f in me.polygons])
    pintar_faces(cor, ob, faces_ok, lambda q, a: hexa(0xa8424f) * (1 - (k := suave((q[:, 1] + .172) / .010))[:, None]) + hexa(0x571526) * k[:, None])
    lingua = r.e(M.LINGUA)
    faces_ok = np.array([lingua[f.vertices[0]] for f in me.polygons])
    pintar_faces(cor, ob, faces_ok, lambda q, a: np.tile(hexa(0xe8828a), (len(q), 1)))

    novas = {'basecolor': cor.reduz('mine_cor', lado), 'rm': rm.reduz('mine_metal', lado // 2), 'normal': normal.reduz('mine_relevo', lado)}
    for k, n in nos.items():
        velha = n.image
        n.image = novas[k]
        novas[k].pack()
        bpy.data.images.remove(velha)
    return novas


def pintar_faces(tela, ob, faces_ok, cor):
    me = ob.data
    me.calc_loop_triangles()
    guarda = me.loop_triangles
    uv = me.uv_layers[0].data

    class Falso:
        pass
    # Reaproveita `triangulos` com um filtro por face.
    usados = [t for t in guarda if faces_ok[t.polygon_index]]
    f = Falso()
    f.data = Falso()
    f.data.uv_layers = me.uv_layers
    f.data.vertices = me.vertices
    f.data.calc_loop_triangles = lambda: None
    f.data.loop_triangles = usados
    tela.triangulos(f, np.ones(len(me.vertices), bool), cor)


def cor_da_pele(tela, ob, r):
    """Cor média da pele entre a sobrancelha e o vinco."""
    me = ob.data
    uv = me.uv_layers[0].data
    pega = []
    for f in me.polygons:
        c = f.center
        if r.pele[f.vertices[0]] and .02 < abs(c.x) < .045 and .70 < c.z < .73 and c.y < -.165 and f.normal.y < -.5:
            u = sum((uv[l].uv for l in f.loop_indices), uv[f.loop_indices[0]].uv * 0) / len(f.loop_indices)
            pega.append(tela.a[int(u.y * tela.h), int(u.x * tela.w), :3])
    return np.median(np.array(pega), 0)
