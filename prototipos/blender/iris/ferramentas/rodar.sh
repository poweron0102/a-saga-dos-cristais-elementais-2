#!/usr/bin/env bash
# rodar.sh <pasta de saída> [opções do montar.py]. No máximo 3 por vez na máquina toda: os outros esperam a vez.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../../.."); mkdir -p "$1"; saida=$(realpath "$1"); shift
vaga=${TMPDIR:-/tmp}/atelie-iris; mkdir -p "$vaga"
while :; do for i in 1 2 3; do exec 9>"$vaga/$i"; flock -n 9 && break 2; done; sleep .3; done
set +e
if command -v blender >/dev/null; then b=(blender); else b=(flatpak run --filesystem="$raiz:ro" --filesystem="$saida" org.blender.Blender); fi
timeout 240 "${b[@]}" -b --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$aqui/montar.py" -- "$saida" "$@" 2>&1 \
  | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Saved: |Read blend|DeprecationWarning|use_nodes'
exit "${PIPESTATUS[0]}"
