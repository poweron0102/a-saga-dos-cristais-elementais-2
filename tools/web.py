#!/usr/bin/env python3
"""Monta a versão web: compila, encolhe e põe tudo na pasta da página.

    python3 tools/web.py <pasta do index.html> [--sem-compilar]

Precisa do alvo wasm32-unknown-unknown, do wasm-bindgen da mesma versão do Cargo.lock, do
wasm-opt (binaryen) e do Pillow. A página (`index.html`) não é tocada.
"""

import io
import json
import shutil
import struct
import subprocess
import sys
from pathlib import Path

from PIL import Image

RAIZ = Path(__file__).resolve().parent.parent
NOME = "a-saga-dos-cristais-elementais-2"
# Quase metade do download era textura de 2048 em personagem que ocupa um palmo da tela.
LADO = 1024
# Só o que todo navegador atual entende e o Rust já usa. Com `--all-features` o wasm-opt
# grava num formato experimental, que nenhum deles abre.
RECURSOS = [
    "bulk-memory",
    "bulk-memory-opt",
    "multivalue",
    "mutable-globals",
    "nontrapping-float-to-int",
    "reference-types",
    "sign-ext",
]


def roda(*args):
    print("$", *args, flush=True)
    subprocess.run([str(a) for a in args], cwd=RAIZ, check=True)


def encolhe(glb: bytes) -> bytes:
    """O mesmo modelo, com as texturas em até LADO pontos de lado."""
    tamanho = struct.unpack_from("<I", glb, 12)[0]
    cena = json.loads(glb[20 : 20 + tamanho])
    dados = glb[20 + tamanho + 8 :]
    imagens = {i["bufferView"] for i in cena.get("images", []) if "bufferView" in i}
    saida = bytearray()
    for n, vista in enumerate(cena["bufferViews"]):
        inicio = vista.get("byteOffset", 0)
        pedaco = dados[inicio : inicio + vista["byteLength"]]
        if n in imagens:
            imagem = Image.open(io.BytesIO(pedaco))
            if max(imagem.size) > LADO:
                imagem.thumbnail((LADO, LADO), Image.LANCZOS)
                novo = io.BytesIO()
                imagem.save(novo, "PNG", optimize=True)
                pedaco = novo.getvalue()
        # Cada pedaço começa num múltiplo de 4, como o formato pede.
        saida += bytes(-len(saida) % 4)
        vista["byteOffset"], vista["byteLength"] = len(saida), len(pedaco)
        saida += pedaco
    saida += bytes(-len(saida) % 4)
    cena["buffers"][0]["byteLength"] = len(saida)
    texto = json.dumps(cena, ensure_ascii=False, separators=(",", ":")).encode()
    texto += b" " * (-len(texto) % 4)
    total = 12 + 8 + len(texto) + 8 + len(saida)
    return b"".join(
        [
            struct.pack("<4sII", b"glTF", 2, total),
            struct.pack("<I4s", len(texto), b"JSON"),
            texto,
            struct.pack("<I4s", len(saida), b"BIN\0"),
            bytes(saida),
        ]
    )


def main():
    argumentos = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(argumentos) != 1:
        sys.exit(__doc__)
    destino = Path(argumentos[0]).resolve()
    if not (destino / "index.html").exists():
        sys.exit(f"{destino} não tem index.html: a pasta é essa mesmo?")
    alvo = "wasm32-unknown-unknown"
    if "--sem-compilar" not in sys.argv:
        roda("cargo", "build", "--profile", "web", "--target", alvo)
    feito = RAIZ / "target/dist/web"
    programa = RAIZ / f"target/{alvo}/web/{NOME}.wasm"
    roda("wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", feito, programa)
    grande = feito / f"{NOME}_bg.wasm"
    pequeno = feito / "pequeno.wasm"
    roda("wasm-opt", "-Os", *(f"--enable-{r}" for r in RECURSOS), grande, "-o", pequeno)
    pequeno.replace(grande)
    for arquivo in (f"{NOME}.js", f"{NOME}_bg.wasm"):
        shutil.copy2(feito / arquivo, destino / arquivo)
    recursos = destino / "assets"
    if recursos.exists():
        shutil.rmtree(recursos)
    shutil.copytree(RAIZ / "assets", recursos)
    for modelo in recursos.glob("modelos/*.glb"):
        antes = modelo.read_bytes()
        depois = encolhe(antes)
        if len(depois) < len(antes) * 0.95:
            modelo.write_bytes(depois)
            print(f"{modelo.name}: {len(antes) // 1000} -> {len(depois) // 1000} kB")


if __name__ == "__main__":
    main()
