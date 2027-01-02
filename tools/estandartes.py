#!/usr/bin/env python3
"""Costura os estandartes da cidade e os põe na tira `superficies.png`, depois das pintadas.

Cada brasão de `prototipos/estandartes/` vira um pano com barra dourada e ponta em V. Cabem
dois por camada de 256 × 256, lado a lado. A ponta tem de ser a mesma de `Painter::cloth`.
Rode de novo sempre que trocar um brasão: as camadas antigas dos panos são refeitas.

    python3 tools/estandartes.py
"""
from math import cos, pi, sin
from pathlib import Path

from PIL import Image, ImageFilter

RAIZ = Path(__file__).resolve().parent.parent
TIRA = RAIZ / "assets/textures/superficies.png"
LADO = 256
# Camadas pintadas que vêm antes dos panos.
ANTES = 17
# Quanto a ponta do meio desce além das beiradas, em partes da altura.
PONTA = 0.14
BARRA = 0.055
OURO = (219, 168, 84)
# Brasão e o recorte dele: esquerda, alto, direita e baixo, em partes da imagem.
PANOS = [
    ("ordem-fogo", (0.0, 0.0, 1.0, 1.0)),
    ("ordem-aco", (0.0, 0.0, 1.0, 1.0)),
    ("conclave", (0.03, 0.02, 0.97, 0.96)),
    ("cidade", (0.12, 0.1, 0.88, 0.86)),
]


def pano(nome: str, corte: tuple[float, float, float, float]) -> Image.Image:
    # Duas vezes maior, para a barra sair lisa depois de encolher.
    w, h = LADO, LADO * 2
    im = Image.open(RAIZ / f"prototipos/estandartes/{nome}.png").convert("RGB")
    a, b, c, d = corte
    im = im.crop((int(a * im.width), int(b * im.height), int(c * im.width), int(d * im.height)))
    im = im.resize((w, h), Image.LANCZOS)
    tela = im.load()
    for j in range(h):
        y = (j + 0.5) / h
        for i in range(w):
            x = (i + 0.5) / w
            # Distância até a beirada, em partes da largura. O pano tem quase o dobro de altura.
            fim = 1 - PONTA * abs(2 * x - 1)
            beira = min(x, 1 - x, (fim - y) * 1.65)
            # As dobras do pano, de leve.
            luz = 1.1 + 0.09 * cos(x * pi * 5)
            cor = tela[i, j]
            if beira < BARRA:
                cor, luz = OURO, 0.94 + 0.12 * sin((x + y * 1.85) * 150)
            # Um risco escuro dos dois lados da barra a separa do pano e da parede.
            if BARRA <= beira < BARRA + 0.018:
                luz *= 0.5
            elif beira < 0.012:
                luz *= 0.62
            if y < 0.03:
                luz *= 0.55
            tela[i, j] = tuple(min(255, int(k * luz)) for k in cor)
    fora = im.resize((LADO // 2, LADO), Image.LANCZOS)
    return fora.filter(ImageFilter.UnsharpMask(1.2, 60, 2))


def main() -> None:
    tira = Image.open(TIRA).convert("RGB")
    camadas = (len(PANOS) + 1) // 2
    # Depois dos panos vem o quadro do pátio, de `tools/quadro.py`.
    resto = tira.crop((0, LADO * (ANTES + camadas), LADO, max(tira.height, LADO * (ANTES + camadas))))
    nova = Image.new("RGB", (LADO, LADO * (ANTES + camadas) + resto.height))
    nova.paste(tira.crop((0, 0, LADO, LADO * ANTES)))
    if resto.height:
        nova.paste(resto, (0, LADO * (ANTES + camadas)))
    for n, (nome, corte) in enumerate(PANOS):
        nova.paste(pano(nome, corte), (n % 2 * LADO // 2, LADO * (ANTES + n // 2)))
    nova.save(TIRA, optimize=True)
    print(f"{TIRA.name}: {nova.height // LADO} camadas")


if __name__ == "__main__":
    main()
