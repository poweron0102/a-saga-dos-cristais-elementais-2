#!/usr/bin/env bash
# Uso: refazer.sh <pasta de trabalho>. Refaz a malha limpa a partir de ../iris_forma.glb, em cerca de 1 minuto.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../../.."); mkdir -p "$1"; p=$(realpath "$1")
cp "$aqui/pecas.json" "$p/"; touch "$p/sem_foto"
b() { flatpak run --filesystem="$raiz:ro" --filesystem="$p" org.blender.Blender -b --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$aqui/$1" -- "$2" "$p" 2>&1 | grep -E '^\[|rror|line|furo'; }
b 1_reduzir.py "$aqui/../iris_forma.glb"
b 2_axila_rosto.py "$p/media.glb"
b 3_pecas.py "$p/c1.glb"
b 4_separar.py "$p/c1.glb"
b 5_fechar.py "$p/c1.glb"
echo "pronto: $p/c4.glb"
