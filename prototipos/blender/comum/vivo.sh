#!/usr/bin/env bash
# vivo.sh rosto    <personagem> <pasta> [formas ...]     expressões: grava <pasta>/rosto.blend e as folhas rosto_N.png
# vivo.sh ossos    <personagem> <pasta>                  esqueleto e pesos: lê <pasta>/rosto.blend e <pasta>/corpo.json
# vivo.sh animar   <personagem> <pasta> [mov ...]        movimentos. Sem nomes faz todos e exporta <pasta>/<personagem>_animado.glb; com nomes, só esses e sem GLB
# vivo.sh glb      <personagem> <pasta> [mov ...]        o mesmo que animar, mas sempre exporta o GLB
# vivo.sh conferir <personagem> <pasta> [mov ...]        números e folhas movimentos_N.png
# vivo.sh corpo    <personagem> <pasta> [mov ...]        ossos + animar + conferir, na mesma vaga
# vivo.sh atravessa <personagem> <pasta> <peça do pano> <ossos de dentro> <ossos do pano> [mov ...]   conta pontos do corpo fora da roupa, por movimento
# vivo.sh mao      <personagem> <pasta> [mov ...]        quanto a mão entra na cabeça e no tronco
# corpo.json, clipes_extra.py, acessorios_extra.py e pesos_extra.py vêm de <personagem>/vivo/ e são copiados para a pasta a cada vez.
# Usa a mesma fila do rodar.sh: no máximo 2 Blender por vez na máquina toda, com prioridade baixa.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../.."); [ $# -ge 3 ] || { sed -n '2,11s/^# //p' "$0"; exit 2; }
passo=$1; quem=$2; mkdir -p "$3"; pasta=$(realpath "$3"); shift 3
. "$aqui/vaga.sh"
if [ -d "$aqui/../$quem/vivo" ]; then cp "$aqui/../$quem/vivo"/*.{json,py} "$pasta/" 2>/dev/null || true; fi
bl() {
  local b; if command -v blender >/dev/null; then b=(blender); else b=(flatpak run --filesystem="$raiz:ro" --filesystem="$pasta" --env=OMP_NUM_THREADS=1 --env=OPENBLAS_NUM_THREADS=1 org.blender.Blender); fi
  set +e
  timeout "${LIMITE:-500}" nice -n 10 "${b[@]}" -b -t 3 --factory-startup --python-exit-code 1 --python-expr "import sys; sys.dont_write_bytecode = True" -P "$1" -- "${@:2}" 2>&1 \
    | grep -vE '^(Fra:|Time:|Blender |$)|INFO|Info: Saved|Saved: |Read blend|DeprecationWarning|use_nodes|More than one'
  local c=${PIPESTATUS[0]}; set -e; return "$c"
}
skill=$raiz/.claude/skills/animar-personagem/scripts
ossos() { bl "$aqui/vivo_ossos.py" "$pasta/rosto.blend" "$pasta"; }
animar() { local g=-; [ $# -gt 0 ] || g=$pasta/${quem}_animado.glb; bl "$aqui/vivo_animar.py" "$pasta" "$g" "$@"; }
conferir() { rm -f "$pasta"/movimentos_*.png; bl "$skill/conferir.py" "$pasta" "$@"; }
pega_vaga
case $passo in
  rosto) bl "$aqui/expressoes.py" "$quem" "$pasta" "$@";;
  ossos) ossos;;
  animar) animar "$@";;
  glb) bl "$aqui/vivo_animar.py" "$pasta" "$pasta/${quem}_animado.glb" "$@";;
  conferir) conferir "$@";;
  mao) bl "$aqui/vivo_mao.py" "$pasta/animado.blend" "$@";;
  atravessa) bl "$skill/pano.py" "$pasta/animado.blend" "$@";;
  corpo) ossos && animar "$@" && conferir "$@";;
  *) sed -n '2,11s/^# //p' "$0"; exit 2;;
esac
