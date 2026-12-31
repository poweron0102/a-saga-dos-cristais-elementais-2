"""python3 tools/menus.py

Desenha as peças dos menus em `assets/ui/menu`: a faixa do item em foco, a gema que o
marca, a placa com moldura (cortada em nove pelo jogo), o emblema do título e o ornamento.
Usa o mesmo desenhista de `controles.py`.
"""

import math
from pathlib import Path

from PIL import Image

from controles import pinta

SAIDA = Path(__file__).resolve().parents[1] / "assets/ui/menu"
SAIDA.mkdir(parents=True, exist_ok=True)

DEFS = (
    '<linearGradient id="fita"><stop stop-color="#f7c576" stop-opacity=".62"/>'
    '<stop offset=".45" stop-color="#e58a4e" stop-opacity=".3"/>'
    '<stop offset="1" stop-color="#e58a4e" stop-opacity="0"/></linearGradient>'
    '<linearGradient id="fio"><stop stop-color="#ffe6b0"/>'
    '<stop offset="1" stop-color="#ffe6b0" stop-opacity="0"/></linearGradient>'
    '<linearGradient id="noite" x2="0" y2="1"><stop stop-color="#1c2a48"/>'
    '<stop offset="1" stop-color="#0e1730"/></linearGradient>'
    '<linearGradient id="brasa" x2="0" y2="1"><stop stop-color="#4a3b48"/>'
    '<stop offset="1" stop-color="#2a2238"/></linearGradient>'
    '<linearGradient id="ouro" x2="0" y2="1"><stop stop-color="#ffe2a4"/>'
    '<stop offset=".5" stop-color="#d99a52"/><stop offset="1" stop-color="#8a5a34"/></linearGradient>'
    '<linearGradient id="lado"><stop stop-color="#f7c576" stop-opacity="0"/>'
    '<stop offset=".5" stop-color="#f7c576"/><stop offset="1" stop-color="#f7c576" stop-opacity="0"/>'
    "</linearGradient>"
)


def grava(nome, svg, largura, altura, vezes=2):
    """`vezes`: quantos pontos da imagem cabem em cada unidade da interface."""
    img = pinta(f"<defs>{DEFS}</defs>{svg}", largura, altura)
    img.resize((largura * vezes, altura * vezes), Image.LANCZOS).save(SAIDA / f"{nome}.png", optimize=True)


def faixa():
    grava(
        "faixa",
        '<path d="M8 1H300V43H8L0 22Z" fill="url(#fita)"/>'
        '<path d="M300 1.500H8L.8 22L8 42.500H300" fill="none" stroke="url(#fio)" stroke-width="1.600"/>',
        300, 44,
    )


def gema():
    """Branca: a cor vem do jogo."""
    grava(
        "gema",
        '<path d="M12 1L21 13L12 31L3 13Z" fill="#fff" stroke="#10162b" stroke-width="1.800"/>'
        '<path d="M12 1L21 13H3Z" fill="#e8ecf6"/><path d="M12 1L16 13L12 31L8 13Z" fill="#fff"/>'
        '<path d="M16 13L21 13L12 31Z" fill="#a9b2cc"/><path d="M8 13H3L12 31Z" fill="#c9d0e2"/>'
        '<path d="M12 1L21 13L12 31L3 13Z" fill="none" stroke="#10162b" stroke-width="1.800" stroke-linejoin="round"/>',
        24, 32,
    )


def placa(nome, fundo, fio, canto, luz):
    """72 × 72, com 26 de canto para cada lado."""
    d = "M14 3H58L69 14V58L58 69H14L3 58V14Z"
    svg = (
        f'<path d="{d}" fill="url(#{fundo})" stroke="#070d1c" stroke-width="3.600"/>'
        f'<path d="{d}" fill="none" stroke="{fio}" stroke-width="1.500"/>'
        f'<path d="M16.500 7.500H55.500L64.500 16.500V55.500L55.500 64.500H16.500L7.500 55.500V16.500Z" fill="none" '
        f'stroke="{luz}" stroke-width="1" opacity=".55"/>'
    )
    for x, y in ((8.5, 8.5), (63.5, 8.5), (8.5, 63.5), (63.5, 63.5)):
        svg += (
            f'<path d="M{x} {y - 6}L{x + 6} {y}L{x} {y + 6}L{x - 6} {y}Z" fill="{canto}" '
            'stroke="#070d1c" stroke-width="1.600"/>'
        )
    grava(nome, svg, 72, 72)


def emblema():
    """A roda da Forja com os quatro cristais em volta do meio."""
    svg = '<g transform="translate(60 60)">'
    dentes = "".join(
        f'<rect x="-5.500" y="-56" width="11" height="13" rx="2" transform="rotate({k * 30})"/>'
        for k in range(12)
    )
    svg += f'<g fill="url(#ouro)" stroke="#0b1226" stroke-width="2.600">{dentes}<circle r="45"/></g>'
    svg += '<circle r="35" fill="#0e1730" stroke="#0b1226" stroke-width="2.600"/>'
    svg += '<circle r="35" fill="none" stroke="#ffe2a4" stroke-width="1.200" opacity=".7"/>'
    for k, (claro, escuro) in enumerate(
        (("#ff9d82", "#d8463c"), ("#a8d4ff", "#3f86e0"), ("#f4f8ff", "#a9bcd6"), ("#a4ecb0", "#3fa665"))
    ):
        svg += (
            f'<g transform="rotate({k * 90}) translate(0 -18)" stroke="#0b1226" stroke-width="1.800">'
            f'<path d="M0 -14L8 -3L0 14L-8 -3Z" fill="{escuro}"/>'
            f'<path d="M0 -14L0 14L-8 -3Z" fill="{claro}"/></g>'
        )
    for k in range(6):
        a = math.radians(k * 60 + 30)
        svg += f'<circle cx="{40 * math.sin(a):.1f}" cy="{40 * math.cos(a):.1f}" r="2.200" fill="#5c3a22"/>'
    grava("emblema", svg + "</g>", 120, 120)


def ornamento():
    grava(
        "ornamento",
        # Retângulo, e não traço: um traço deitado não tem altura para o degradê.
        '<rect y="7.200" width="320" height="1.700" fill="url(#lado)"/>'
        '<path d="M160 0L168 8L160 16L152 8Z" fill="#f7c576" stroke="#0b1226" stroke-width="1.400"/>'
        '<path d="M142 4L146 8L142 12L138 8ZM178 4L182 8L178 12L174 8Z" fill="#78eddb" stroke="#0b1226"/>',
        320, 16,
    )


if __name__ == "__main__":
    faixa()
    gema()
    placa("placa", "noite", "#4c6288", "#5d7399", "#6f86b0")
    placa("placa_viva", "brasa", "#f7c576", "#ffd890", "#ffe2a4")
    emblema()
    ornamento()
