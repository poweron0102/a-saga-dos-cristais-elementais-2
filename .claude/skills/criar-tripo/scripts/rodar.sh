#!/usr/bin/env bash
# Uso: rodar.sh <olhar|pecas|cortar|conferir|voltou|corrigir> <modelo.glb> <pasta de trabalho>
set -euo pipefail
[ $# -eq 3 ] || { echo "uso: rodar.sh <olhar|pecas|cortar|conferir|voltou|corrigir> <modelo.glb> <pasta>"; exit 2; }
aqui=$(cd "$(dirname "$0")" && pwd)
passo=$1; [ -f "$aqui/$passo.py" ] || { echo "passo desconhecido: $passo"; exit 2; }
modelo=$(realpath -e "$2"); mkdir -p "$3"; pasta=$(realpath -e "$3")
if command -v blender >/dev/null; then b=(blender)
else b=(flatpak run --filesystem="$aqui:ro" --filesystem="$(dirname "$modelo")" --filesystem="$pasta" org.blender.Blender); fi
set +e      # o código de saída que vale é o do Blender, não o do grep
"${b[@]}" -b --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$aqui/$passo.py" -- "$modelo" "$pasta" 2>&1 \
  | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Saved: |Read blend|DeprecationWarning|use_nodes'
exit "${PIPESTATUS[0]}"
