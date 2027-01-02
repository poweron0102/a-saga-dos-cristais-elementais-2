#!/usr/bin/env python3
"""Recorta os desenhos do quadro de desafios e os ícones dele.

As folhas de `prototipos/quadro/` foram feitas no Nano Banana Pro. Cada desenho vira um papel
de 4 por 3 em `assets/ui/quadro/`, com o nome da façanha em `prologue/feats.rs`, e os quatro
ícones vão para `assets/ui/hud/`. As fotos `peca_*.png` são do protótipo do arsenal: as peças
dos setores ainda não têm modelo no jogo, e aqui viram o ícone do prêmio. A última camada de
`superficies.png` é o quadro do pátio, com os papéis pregados.

    python3 tools/quadro.py
"""
from pathlib import Path
from random import Random

from PIL import Image, ImageChops, ImageDraw, ImageFilter

RAIZ = Path(__file__).resolve().parent.parent
FOLHAS = RAIZ / "prototipos/quadro"
SAIDA = RAIZ / "assets/ui/quadro"
HUD = RAIZ / "assets/ui/hud"
TIRA = RAIZ / "assets/textures/superficies.png"
LADO = 256
# Camadas da tira antes desta: as pintadas e os estandartes.
ANTES = 19
PAPEL = (236, 217, 174)
TAMANHO = (384, 288)
# Folha, façanha e recorte: esquerda, alto, direita e baixo, em partes da folha.
DESENHOS = [
    ("pancadas", "abismo", (0.006, 0.05, 0.328, 0.44)),
    ("pancadas", "espeto", (0.345, 0.05, 0.662, 0.45)),
    ("pancadas", "queda", (0.7, 0.02, 0.985, 0.47)),
    ("pancadas", "boliche", (0.012, 0.56, 0.326, 0.95)),
    ("pancadas", "cadeia", (0.34, 0.58, 0.658, 0.92)),
    ("pancadas", "devolvida", (0.678, 0.56, 0.99, 0.95)),
    ("maquinas", "estilhaco", (0.02, 0.03, 0.452, 0.5)),
    ("maquinas", "labareda", (0.478, 0.02, 0.975, 0.31)),
    ("maquinas", "fatiador", (0.468, 0.33, 0.965, 0.58)),
    ("maquinas", "triz", (0.025, 0.53, 0.327, 0.965)),
    ("maquinas", "viagem", (0.333, 0.6, 0.664, 0.975)),
    ("maquinas", "repeteco", (0.666, 0.6, 0.985, 0.975)),
    ("setores", "bafo", (0.01, 0.1, 0.352, 0.45)),
    ("setores", "cerca", (0.358, 0.08, 0.662, 0.44)),
    ("setores", "curto", (0.68, 0.09, 0.995, 0.44)),
    ("setores", "bigorna", (0.02, 0.53, 0.335, 0.95)),
    ("setores", "carona", (0.355, 0.58, 0.662, 0.94)),
    ("setores", "treino", (0.68, 0.56, 0.995, 0.95)),
]
ICONES = ["s_dano", "i_quadro", "i_selo", "i_cadeado"]


def fundo(im: Image.Image) -> tuple[int, int, int]:
    """A cor do papel desta folha: a mais comum nela."""
    pequena = im.resize((200, 134)).quantize(24).convert("RGB")
    return max(pequena.getcolors(4096), key=lambda c: c[0])[1]


def tinta(im: Image.Image, cor: tuple[int, int, int]) -> Image.Image:
    """Só o desenho: o que se afasta da cor do papel."""
    longe = ImageChops.difference(im, Image.new("RGB", im.size, cor))
    r, g, b = longe.split()
    longe = ImageChops.lighter(ImageChops.lighter(r, g), b)
    fora = im.convert("RGBA")
    fora.putalpha(longe.point(lambda v: max(0, min(255, (v - 9) * 14))))
    return fora


def papel(tamanho: tuple[int, int], sorte: Random) -> Image.Image:
    """Papel velho, mais escuro nas beiradas."""
    w, h = tamanho
    grao = Image.effect_noise((w // 3, h // 3), 26).resize((w, h), Image.BICUBIC)
    im = Image.new("RGB", (w, h), PAPEL)
    im = Image.blend(im, Image.merge("RGB", [grao] * 3), 0.045)
    beira = Image.new("L", (w, h), 0)
    ImageDraw.Draw(beira).rectangle((9, 9, w - 10, h - 10), fill=255)
    for _ in range(5):
        x, y = sorte.randrange(w), sorte.randrange(h)
        ImageDraw.Draw(beira).ellipse((x - 16, y - 11, x + 16, y + 11), fill=224)
    beira = beira.filter(ImageFilter.GaussianBlur(13))
    return Image.composite(im, Image.new("RGB", (w, h), (196, 163, 108)), beira)


def desenhos() -> dict[str, Image.Image]:
    SAIDA.mkdir(parents=True, exist_ok=True)
    todos, folhas, sorte = {}, {}, Random(7)
    for folha, nome, (a, b, c, d) in DESENHOS:
        if folha not in folhas:
            im = Image.open(FOLHAS / f"{folha}.jpg").convert("RGB")
            folhas[folha] = (im, fundo(im))
        im, cor = folhas[folha]
        w, h = im.size
        corte = tinta(im.crop((int(a * w), int(b * h), int(c * w), int(d * h))), cor)
        largo, alto = TAMANHO[0] - 30, TAMANHO[1] - 26
        k = min(largo / corte.width, alto / corte.height)
        corte = corte.resize((int(corte.width * k), int(corte.height * k)), Image.LANCZOS)
        fora = papel(TAMANHO, sorte)
        canto = ((TAMANHO[0] - corte.width) // 2, (TAMANHO[1] - corte.height) // 2)
        fora.paste(corte, canto, corte)
        fora.save(SAIDA / f"{nome}.png", optimize=True)
        todos[nome] = fora
    return todos


def icones() -> None:
    im = Image.open(FOLHAS / "icones.png").convert("RGB")
    meio = im.width // 2
    for k, nome in enumerate(ICONES):
        x, y = k % 2 * meio, k // 2 * meio
        c = im.crop((x, y, x + meio, y + meio))
        o = Image.new("RGBA", c.size)
        de, para = c.load(), o.load()
        for j in range(c.height):
            for i in range(c.width):
                r, g, b = de[i, j]
                # O fundo é magenta: o que sobra dele na borda sai da cor.
                chave = max(0.0, (min(r, b) - g) / 255)
                a = 0.0 if chave > 0.72 else 1 - min(1.0, max(0.0, (chave - 0.14) / 0.58))
                if a > 0.02:
                    limpa = lambda v, f: max(0, min(255, int((v - f * (1 - a)) / a)))
                    para[i, j] = (limpa(r, 255), limpa(g, 0), limpa(b, 255), int(a * 255))
        o = o.crop(o.getchannel("A").point(lambda v: 255 if v > 80 else 0).getbbox())
        s = int(max(o.size) * 1.08)
        z = Image.new("RGBA", (s, s))
        z.paste(o, ((s - o.width) // 2, (s - o.height) // 2))
        z.resize((128, 128), Image.LANCZOS).save(HUD / f"{nome}.png", optimize=True)
    for foto in FOLHAS.glob("peca_*.png"):
        peca = Image.open(foto).convert("RGBA").resize((128, 128), Image.LANCZOS)
        peca.save(HUD / foto.name.replace("peca", "p"), optimize=True)


def quadro(todos: dict[str, Image.Image]) -> None:
    """A face do quadro do pátio, com os papéis pregados meio tortos."""
    sorte = Random(3)
    w, h = LADO * 2, LADO * 2
    im = Image.new("RGB", (w, h), (104, 74, 52))
    tinta_ = ImageDraw.Draw(im)
    for k in range(6):
        y = k * h // 6
        tom = sorte.randrange(-9, 10)
        tinta_.rectangle((0, y, w, y + h // 6), fill=(112 + tom, 80 + tom, 56 + tom))
        for _ in range(7):
            x, z = sorte.randrange(w), y + sorte.randrange(6, h // 6 - 4)
            tinta_.line((x, z, x + sorte.randrange(40, 170), z), fill=(92 + tom, 65 + tom, 45 + tom), width=2)
        tinta_.rectangle((0, y, w, y + 3), fill=(62, 43, 31))
    # O quadro é quase duas vezes mais largo do que alto, e a camada é quadrada: aqui tudo fica
    # espremido na largura.
    nomes = [d[1] for d in DESENHOS]
    for k, nome in enumerate(nomes):
        col, lin = k % 6, k // 6
        folha = todos[nome].convert("RGBA").resize((74, 124), Image.LANCZOS)
        folha = folha.rotate(sorte.uniform(-3.4, 3.4), expand=True, resample=Image.BICUBIC)
        x = int((col + 0.5) * w / 6) - folha.width // 2 + sorte.randrange(-2, 3)
        y = int((lin + 0.5) * (h - 20) / 3) + 10 - folha.height // 2 + sorte.randrange(-7, 8)
        sombra = Image.new("RGBA", folha.size, (30, 20, 14, 130))
        im.paste(sombra, (x + 3, y + 6), folha.getchannel("A").point(lambda v: v // 2))
        im.paste(folha, (x, y), folha)
        px, py = x + folha.width // 2, y + 11
        ImageDraw.Draw(im).ellipse((px - 4, py - 6, px + 4, py + 6), fill=(190, 62, 48))
    im = im.resize((LADO, LADO), Image.LANCZOS).filter(ImageFilter.UnsharpMask(1.0, 70, 2))
    tira = Image.open(TIRA).convert("RGB")
    nova = Image.new("RGB", (LADO, LADO * (ANTES + 1)))
    nova.paste(tira.crop((0, 0, LADO, LADO * ANTES)))
    nova.paste(im, (0, LADO * ANTES))
    nova.save(TIRA, optimize=True)


def main() -> None:
    todos = desenhos()
    icones()
    quadro(todos)
    print(f"{len(todos)} desenhos, {len(ICONES)} ícones e o quadro")


if __name__ == "__main__":
    main()
