"""Recorta as vistas de `imagens/` na mesma escala, com o fundo transparente. Sai `ref_frente`, `ref_lado`, `ref_costas` e, se houver, `ref_esq`.

python3 referencias.py <nome> [nome ...]      (precisa de Pillow e numpy)
Em toda ref_*.png a altura total são 2000 pixels, o chão fica na linha 2120 e o eixo do corpo na coluna 1400:
x (ou -y, na de lado) = (coluna - 1400) / 2000        z = (2120 - linha) / 2000
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

AQUI = os.path.dirname(os.path.abspath(__file__))
ESC, CHAO, EIXO, TELA = 2000, 2120, 1400, (2800, 2240)
VISTAS = {'padrao': ['lado', 'costas'], 'aurelia': ['lado', 'costas', 'esq'], 'faisca': ['frente', '-lado', 'costas']}      # da esquerda para a direita em vistas.png; o menos espelha


def silhueta(im):
    """Verdadeiro no boneco. O fundo é o que se alcança a partir da borda sem atravessar o contorno do desenho."""
    a = np.asarray(im.convert('RGB')).astype(int)
    h, w = a.shape[:2]
    # O fundo tem um degradê leve: compara com a cor da mesma linha nas margens.
    margem = np.concatenate([a[:, :12], a[:, -12:]], 1)
    fundo = np.median(margem, 1)[:, None]
    perto = (np.abs(a - fundo).max(2) < 14).astype(np.uint8) * 255
    m = Image.fromarray(np.pad(perto, 1, constant_values=255)).copy()          # a imagem que vem do numpy é só de leitura
    ImageDraw.floodfill(m, (0, 0), 128)
    r = np.asarray(m)[1:-1, 1:-1] != 128
    chao = np.flatnonzero(r.mean(1) > .85)            # linha de chão desenhada: vira fundo, e o vão entre as pernas abre
    if len(chao):
        perto[chao[0] - 2:chao[-1] + 3] = 255
        m = Image.fromarray(np.pad(perto, 1, constant_values=255)).copy()
        ImageDraw.floodfill(m, (0, 0), 128)
        r = np.asarray(m)[1:-1, 1:-1] != 128
    return r


def blocos(cheio, minimo):
    """Começo e fim de cada trecho com boneco, em colunas."""
    q = np.flatnonzero(np.diff(np.r_[0, cheio.astype(int), 0]))
    return [(a, b) for a, b in zip(q[::2], q[1::2]) if b - a > minimo]


def recorta(im, m, x0, x1, vista, saida, patas=False):
    sub = m[:, x0:x1].copy()
    linhas = np.flatnonzero(sub.sum(1) > max(6, .004 * (x1 - x0)))
    y0, y1 = linhas[0], linhas[-1] + 1
    alt = y1 - y0
    if vista in ('frente', 'costas'):
        c = np.flatnonzero(sub[y0:y1].any(0))
        eixo = (c[0] + c[-1] + 1) / 2
    else:                                    # de lado, o eixo é o meio do cano da bota
        faixa = sub[y1 - int(alt * .10):y1 - int(alt * .075)]
        c = max(blocos(faixa.mean(0) > .5, 0), key=lambda b: b[1] - b[0])            # o bloco mais largo: a ponta de uma capa não conta
        if patas:                            # bicho: o meio entre as patas da frente e as de trás
            q = np.flatnonzero(faixa.mean(0) > .5)
            c = q[0], q[-1] + 1
        eixo = (c[0] + c[1]) / 2
    k = ESC / alt
    q = np.dstack([np.asarray(im.convert('RGB')), m.astype(np.uint8) * 255])[:, x0:x1]
    t = (1 / k, 0, eixo - EIXO / k, 0, 1 / k, y1 - CHAO / k)
    Image.fromarray(q).transform(TELA, Image.AFFINE, t, Image.BICUBIC).save(saida, optimize=False, compress_level=6)
    print(f'{os.path.basename(saida):<16} altura {alt} px no original, eixo {x0 + eixo:.0f}')


def faz(nome):
    d = os.path.join(AQUI, '..', nome, 'imagens')
    print('##', nome)
    if nome != 'faisca':
        im = Image.open(f'{d}/frente.png')
        recorta(im, silhueta(im), 0, im.width, 'frente', f'{d}/ref_frente.png')
    im = Image.open(f'{d}/vistas.png')
    m = silhueta(im)
    vs = VISTAS.get(nome, VISTAS['padrao'])
    bs = sorted(sorted(blocos(m.sum(0) > 3, 60), key=lambda b: b[0] - b[1])[:len(vs)])
    assert len(bs) == len(vs), (nome, bs)
    for (a, b), v in zip(bs, vs):
        i, q, x0, x1 = im, m, max(a - 4, 0), b + 4
        if v[0] == '-':
            i, q, x0, x1, v = im.transpose(Image.FLIP_LEFT_RIGHT), m[:, ::-1], im.width - b - 4, im.width - a + 4, v[1:]
        recorta(i, q, x0, x1, v, f'{d}/ref_{v}.png', nome == 'faisca')


for n in sys.argv[1:]:
    faz(n)
