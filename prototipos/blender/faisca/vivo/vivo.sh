#!/usr/bin/env bash
# vivo.sh rosto <pasta> [formas ...]     expressões e boca: grava <pasta>/rosto.blend e as folhas rosto_N.png
# vivo.sh ossos <pasta>                  esqueleto de quatro patas e pesos: lê rosto.blend, grava ossos.blend
# vivo.sh corpo <pasta> [mov ...]        ossos + movimentos + conferir (folhas movimentos_N.png), sem GLB
# vivo.sh mover <pasta> [mov ...]        movimentos + conferir, com os ossos já prontos
# vivo.sh glb   <pasta>                  todos os movimentos, <pasta>/faisca_animado.glb e conferir
# vivo.sh ver   <pasta> <quadros> <az,el;az,el> <mov[:de-até] ...>    folha grande <pasta>/ver.png
# Entra na mesma fila dos outros bonecos (comum/vaga.sh). Filmar: comum/filmar.sh.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../../.."); [ $# -ge 2 ] || { sed -n '2,8s/^# //p' "$0"; exit 2; }
passo=$1; mkdir -p "$2"; pasta=$(realpath "$2"); shift 2
cp "$aqui/corpo.json" "$pasta/"
. "$aqui/../../comum/vaga.sh"
bl() {
  local b; if command -v blender >/dev/null; then b=(blender); else b=(flatpak run --filesystem="$raiz:ro" --filesystem="$pasta" --env=OMP_NUM_THREADS=1 --env=OPENBLAS_NUM_THREADS=1 org.blender.Blender); fi
  set +e
  timeout "${LIMITE:-500}" nice -n 10 "${b[@]}" -b -t 3 --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$1" -- "${@:2}" 2>&1 \
    | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Info: Saved|Saved: |Read blend|DeprecationWarning|use_nodes|More than one'
  local c=${PIPESTATUS[0]}; set -e; return "$c"
}
conferir() { rm -f "$pasta"/movimentos_*.png; bl "$raiz/.claude/skills/animar-personagem/scripts/conferir.py" "$pasta" "$@"; }
pega_vaga
case $passo in
  rosto) bl "$aqui/rosto_faisca.py" "$pasta" "$@";;
  ossos) bl "$aqui/ossos_faisca.py" "$pasta";;
  mover) bl "$aqui/mover_faisca.py" "$pasta" - "$@" && conferir "$@";;
  corpo) bl "$aqui/ossos_faisca.py" "$pasta" && bl "$aqui/mover_faisca.py" "$pasta" - "$@" && conferir "$@";;
  glb) bl "$aqui/mover_faisca.py" "$pasta" "$pasta/faisca_animado.glb" && conferir;;
  ver) bl "$aqui/ver_faisca.py" "$pasta" "$@";;
  *) sed -n '2,8s/^# //p' "$0"; exit 2;;
esac
