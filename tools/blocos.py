"""Monta a tira de blocos 16 × 16 do protótipo de relevo.

    git clone https://github.com/Athemis/PixelPerfectionCE.git /tmp/pp
    python3 -I tools/blocos.py /tmp/pp

Grava `assets/textures/blocos.png` e a lista de camadas em
`src/game/visuals/relief/tiles.rs`. As texturas são da Pixel Perfection
(CC BY-SA 4.0). Créditos em `assets/textures/CREDITOS.md`.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

RAIZ = Path(__file__).resolve().parent.parent
FONTE = Path(sys.argv[1]) / "assets/minecraft/textures/block"
L = 16
GRAMA = (0x9A, 0xD0, 0x52)


def abre(nome):
    """Primeiro quadro da textura, em RGBA."""
    return Image.open(FONTE / f"{nome}.png").convert("RGBA").crop((0, 0, L, L))


def muda(img, f):
    out = img.copy()
    out.putdata([f(*p) for p in img.getdata()])
    return out


def luz(img, k):
    """Clareia sem estourar. A arte original é escura para a luz do jogo."""
    return muda(img, lambda r, g, b, a: (*(min(255, round(c * k)) for c in (r, g, b)), a))


def neutra(img, alvo=0.7):
    """Tons de cinza com média `alvo`, para receber a cor da fase."""
    cinza = muda(img, lambda r, g, b, a: (round(r * 0.3 + g * 0.55 + b * 0.15),) * 3 + (a,))
    fortes = [p[0] for p in cinza.getdata() if p[3] > 127]
    return luz(cinza, alvo * 255 * len(fortes) / max(1, sum(fortes)))


def tinge(img, cor):
    return muda(img, lambda r, g, b, a: (*(round(c * t / 255) for c, t in zip((r, g, b), cor)), a))


def fria(img, quanto=0.6):
    """Tira o rosado da pedra, que o sol quente do jogo exagera."""
    def f(r, g, b, a):
        c = r * 0.3 + g * 0.55 + b * 0.15
        mistura = lambda x, k: min(255, round((x + (c - x) * quanto) * k))
        return mistura(r, 0.95), mistura(g, 1.0), mistura(b, 1.02), a
    return muda(img, f)


def cobre(baixo, cima):
    out = baixo.copy()
    out.alpha_composite(cima)
    return out


def cheia(img, k=0.42):
    """Preenche os furos com a sombra da própria folha."""
    fortes = [p[:3] for p in img.getdata() if p[3] > 127]
    media = [sum(c) / len(fortes) * k for c in zip(*fortes)]
    return cobre(Image.new("RGBA", (L, L), (*map(round, media), 255)), img)


def recorte(img):
    """Pixel vazio guarda a cor média, para a borda não escurecer de longe."""
    fortes = [p[:3] for p in img.getdata() if p[3] > 127]
    media = tuple(round(sum(c) / len(fortes)) for c in zip(*fortes))
    return muda(img, lambda r, g, b, a: (r, g, b, 255) if a > 127 else (*media, 0))


def antigas():
    """As 17 camadas do jogo de hoje, na mesma ordem e em cinza. Assim portão,
    ponte e braseiros trocam de textura sem trocar de modelo."""
    lisa = Image.new("RGBA", (L, L), (255, 255, 255, 255))
    nomes = ("stone stone_bricks oak_planks cobblestone grass_block_top oak_leaves stone bricks "
             "lava_still water_still ice basalt_side iron_block andesite polished_andesite prismarine_bricks")
    out = [lisa]
    for nome in nomes.split():
        img = abre(nome)
        if nome == "lava_still":
            out.append(img)
        elif nome == "water_still":
            # Mais contraste: o shader procura as cristas para acender o brilho.
            img = neutra(img, 0.6)
            out.append(muda(img, lambda r, g, b, a: (*(max(0, min(255, round(153 + (c - 153) * 1.8))) for c in (r, g, b)), 255)))
        else:
            out.append(neutra(cheia(img) if "leaves" in nome else img))
    return out


def blocos():
    verde = lambda nome: luz(tinge(neutra(abre(nome), 0.86), GRAMA), 1.0)
    terra = luz(abre("dirt"), 1.45)
    franja = tinge(neutra(abre("grass_block_side_overlay"), 0.86), GRAMA)
    yield "GRASS_TOP", verde("grass_block_top")
    yield "GRASS_TOP_1", verde("grass_block_top1")
    yield "GRASS_TOP_2", verde("grass_block_top2")
    yield "GRASS_TOP_3", verde("grass_block_top3")
    yield "GRASS_SIDE", cobre(terra, franja)
    ganho = {
        "dirt": 1.45, "dirt1": 1.45, "coarse_dirt": 1.4, "gravel": 1.3, "sand": 1.12, "podzol_top": 1.5,
        "stone": 1.3, "stone1": 1.3, "stone3": 1.3, "andesite": 1.35,
        "cobblestone": 1.4, "cobblestone1": 1.4, "mossy_cobblestone": 1.4,
        "stone_bricks": 1.5, "stone_bricks2": 1.5, "stone_bricks4": 1.5,
        "mossy_stone_bricks": 1.5, "cracked_stone_bricks": 1.5, "chiseled_stone_bricks": 1.5,
        "stone_slab_top": 1.3, "stone_slab_side": 1.35, "polished_andesite": 1.35,
        "prismarine_bricks": 1.45, "dark_prismarine": 1.6,
        "oak_log": 1.5, "oak_log_top": 1.3,
        "barrel_side": 1.4, "barrel_top": 1.4, "crafting_table_top": 1.25, "crafting_table_front": 1.25,
        "hay_block_side": 1.2, "hay_block_top": 1.2, "iron_ore": 1.35,
    }
    pedra = ("stone", "andesite", "cobble", "chiseled", "iron_ore")
    for nome, k in ganho.items():
        img = cheia(abre(nome), 1.0)
        if any(p in nome for p in pedra):
            img = fria(img)
        elif nome == "sand":
            img = fria(img, 0.35)
        yield nome.upper(), luz(img, k)
    # Gelo frágil: claro e trincado. Gelo duro: azul fechado, sem trinca.
    fina = luz(abre("ice"), 1.18)
    risco = ImageDraw.Draw(fina)
    # Entra e sai pelo meio de cada lado: em qualquer giro emenda no vizinho.
    for caminho in (
        [(0, 8), (3, 6), (7, 9), (11, 7), (15, 8)],
        [(7, 9), (6, 12), (8, 15)],
        [(11, 7), (12, 3)],
        [(3, 6), (4, 3)],
    ):
        risco.line([(x, y + 1) for x, y in caminho], fill=(0xF2, 0xFF, 0xFF, 255))
        risco.line(caminho, fill=(0x4A, 0x8E, 0xBC, 255))
    yield "ICE_THIN", fina
    yield "ICE_THICK", tinge(abre("blue_ice"), (0xA6, 0xC6, 0xFF))
    yield "LEAVES", neutra(cheia(abre("oak_leaves")), 0.74)


def recortes():
    """Camadas com furos. Só valem para faces soltas, nunca para blocos."""
    for nome in ("grass fern tall_grass_bottom tall_grass_top large_fern_bottom large_fern_top "
                 "lily_pad vine oak_leaves").split():
        yield f"CUT_{nome.upper()}", recorte(neutra(abre(nome), 0.86))
    for nome in ("poppy dandelion oxeye_daisy cornflower azure_bluet allium blue_orchid sugar_cane "
                 "red_mushroom brown_mushroom sweet_berry_bush_stage3 rail rail_corner ladder chain iron_bars").split():
        yield f"CUT_{nome.upper()}", recorte(luz(abre(nome), 1.25))


camadas = antigas()
nomes = []
for nome, img in [*blocos(), *recortes()]:
    nomes.append((nome, len(camadas)))
    camadas.append(img)
tira = Image.new("RGBA", (L, L * len(camadas)))
for i, img in enumerate(camadas):
    tira.paste(img, (0, i * L))
tira.save(RAIZ / "assets/textures/blocos.png", optimize=True)
with open(RAIZ / "src/game/visuals/relief/tiles.rs", "w") as f:
    f.write("//! Camadas de `blocos.png`. Gerado por `tools/blocos.py`, não edite à mão.\n")
    f.write("//! As que começam com `CUT` têm furos e só servem para faces soltas.\n")
    f.writelines(f"pub const {nome}: u32 = {i};\n" for nome, i in nomes)
    f.write(f"#[cfg(test)]\npub const COUNT: u32 = {len(camadas)};\n")
print(len(camadas), "camadas")
