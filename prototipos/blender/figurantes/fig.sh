#!/usr/bin/env bash
# fig.sh montar  <pasta> [opções de ferramentas/montar.py]      malha, pintura e formas: <pasta>/rosto.blend
# fig.sh corpo   <pasta> [mov ...]                              esqueleto, pesos e movimentos: <pasta>/animado.blend
# fig.sh poses   <pasta> <saida.png> [opções de ferramentas/poses.py]    pessoas do combos.json em poses dos movimentos, no ateliê
# fig.sh conferir <pasta> <pessoa> [mov ...]                    números e folhas de quadros de uma pessoa: <pasta>/<pessoa>/movimentos_N.png
# fig.sh atravessa <pasta> [mov:fração ...]                     pontos de uma peça que furam a que devia cobrir, em todas as pessoas prontas
# fig.sh folga <pasta> <pessoa,...|todas> <mov,...|todos>      distância da mão ao corpo, em milésimos da altura
# fig.sh exporta <pasta>                                        <pasta>/figurantes_animado.glb, figurantes.blend, clipes.json
# fig.sh pessoa  <pasta> <pessoa> [...]                         <pasta>/glb/<pessoa>.glb: uma pessoa tirada do arquivo completo, para vitrine.sh e filmar.sh
# Usa a fila de comum/vaga.sh: no máximo 2 Blender por vez na máquina toda.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../.."); [ $# -ge 2 ] || { sed -n '2,10s/^# //p' "$0"; exit 2; }
passo=$1; mkdir -p "$2"; pasta=$(realpath "$2"); shift 2
. "$aqui/../comum/vaga.sh"
bl() {
  set +e
  timeout "${LIMITE:-500}" nice -n 10 flatpak run --filesystem="$raiz:ro" --filesystem="$pasta" --env=OMP_NUM_THREADS=2 --env=OPENBLAS_NUM_THREADS=2 org.blender.Blender -b -t 3 --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$1" -- "${@:2}" 2>&1 \
    | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Info: Saved|Saved: |Read blend|DeprecationWarning|use_nodes|More than one|blend file'
  local c=${PIPESTATUS[0]}; set -e; return "$c"
}
f=$aqui/ferramentas
skill=$raiz/.claude/skills/animar-personagem/scripts
pega_vaga
case $passo in
  montar) bl "$f/montar.py" "$pasta" "$@";;
  corpo) cp "$aqui"/vivo/* "$pasta/"; bl "$aqui/../comum/vivo_ossos.py" "$pasta/rosto.blend" "$pasta"; bl "$aqui/../comum/vivo_animar.py" "$pasta" - "$@";;
  poses) s=$1; shift; bl "$f/poses.py" "$pasta" "$pasta/$s" "$@";;
  conferir) q=$1; shift; bl "$f/separar.py" "$pasta" "$q"; bl "$skill/conferir.py" "$pasta/$q" "$@";;
  atravessa) bl "$f/atravessa.py" "$pasta" "$@";;
  folga) bl "$f/folga.py" "$pasta" "$@";;
  exporta) bl "$f/exportar.py" "$pasta";;
  pessoa) bl "$f/pessoa.py" "$pasta" "$@";;
  *) sed -n '2,10s/^# //p' "$0"; exit 2;;
esac
