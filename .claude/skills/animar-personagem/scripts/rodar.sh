#!/usr/bin/env bash
# rodar.sh separar  <modelo.glb> <pasta>              marca as peças (só para quem não tem etapa de rosto)
# rodar.sh ossos    <modelo.blend> <pasta>            esqueleto, pesos e acessórios
# rodar.sh animar   <pasta> <saida.glb|-> [mov ...]   movimentos e GLB. Com nomes, refaz só esses
# rodar.sh conferir <pasta> [mov ...]                 mede e gera as folhas de quadros
# rodar.sh pano     <animado.blend> <peça> <ossos de dentro> <ossos do pano> [mov ...]   roupa que o corpo atravessa
# rodar.sh tudo     <modelo.blend> <pasta> <saida.glb>
# A pasta precisa do corpo.json. Use uma pasta temporária.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(cd "$aqui/../../../.." && pwd)
uso() { sed -n '2,8s/^# //p' "$0"; exit 2; }
[ $# -ge 2 ] || uso
passo=$1; shift
rodar() {   # script, argumentos já absolutos
  local s=$1 a; shift
  local b=(blender)
  if ! command -v blender >/dev/null; then
    b=(flatpak run --filesystem="$raiz")
    for a in "$@"; do case $a in /*) b+=(--filesystem="$([ -d "$a" ] && echo "$a" || dirname "$a")");; esac; done
    b+=(org.blender.Blender)
  fi
  set +e      # o código de saída que vale é o do Blender, não o do grep
  "${b[@]}" -b --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$aqui/$s.py" -- "$@" 2>&1 \
    | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Saved: |Read blend|DeprecationWarning|use_nodes|More than one'
  local c=${PIPESTATUS[0]}; set -e; return "$c"
}
novo() { [ "$1" = - ] && echo - || { mkdir -p "$(dirname "$1")"; realpath -m "$1"; }; }
case $passo in
  separar) [ $# -eq 2 ] || uso; rodar separar "$(realpath -e "$1")" "$(realpath -e "$2")";;
  ossos) [ $# -eq 2 ] || uso; rodar esqueleto "$(realpath -e "$1")" "$(realpath -e "$2")";;
  animar) p=$(realpath -e "$1"); g=$(novo "$2"); shift 2; rodar animar "$p" "$g" "$@";;
  conferir) p=$(realpath -e "$1"); shift; rodar conferir "$p" "$@";;
  pano) [ $# -ge 4 ] || uso; p=$(realpath -e "$1"); shift; rodar pano "$p" "$@";;
  tudo) [ $# -eq 3 ] || uso; p=$(realpath -e "$2")
    rodar esqueleto "$(realpath -e "$1")" "$p" && rodar animar "$p" "$(novo "$3")" && rodar conferir "$p";;
  *) uso;;
esac
