#!/usr/bin/env bash
# rodar.sh <personagem> <pasta de saída> [opções do montar.py]
# No máximo 2 por vez na máquina toda, com 3 threads e prioridade baixa; os outros esperam a vez.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../.."); quem=$1; mkdir -p "$2"; saida=$(realpath "$2"); shift 2
. "$aqui/vaga.sh"; pega_vaga
set +e
if command -v blender >/dev/null; then b=(blender); else b=(flatpak run --filesystem="$raiz:ro" --filesystem="$saida" --env=OMP_NUM_THREADS=3 --env=OPENBLAS_NUM_THREADS=3 org.blender.Blender); fi
timeout "${LIMITE:-300}" nice -n 10 "${b[@]}" -b -t 3 --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$aqui/montar.py" -- "$quem" "$saida" "$@" 2>&1 \
  | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Saved: |Read blend|DeprecationWarning|use_nodes'
exit "${PIPESTATUS[0]}"
