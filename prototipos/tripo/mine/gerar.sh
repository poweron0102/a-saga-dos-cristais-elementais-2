#!/bin/bash
# Refaz a Mine do zero, do GLB do Tripo ao modelo pronto do jogo. Precisa do Blender 5.3 (Flatpak).
# Uso: gerar.sh [etapa]   1 malha, UV e pintura (1 min)   2 rosto e boca   3 ossos e acessórios   4 movimentos
# A malha vem de original.glb. A UV e a pintura vêm de texturizada.glb (retextura/LEIA.md conta como foi feita).
# Mudou só uma animação? `gerar.sh 4` refaz em meio minuto.
set -e
AQUI=$(cd "$(dirname "$0")" && pwd)
RAIZ=$(cd "$AQUI/../../.." && pwd)
MEIO="$AQUI/etapas"
mkdir -p "$MEIO" "$RAIZ/assets/modelos"
blender() {
  local s=$1; shift
  flatpak run --filesystem="$RAIZ" org.blender.Blender -b --factory-startup --python-exit-code 1 -P "$AQUI/ferramentas/$s" -- "$@" 2>&1 | { grep -v 'INFO\|^$\|Read blend\|Blender quit\|WARNING: More than one' || true; }
  return "${PIPESTATUS[0]}"
}
DE=${1:-1}
[ "$DE" -le 1 ] && blender etapa1_uv.py "$AQUI/original.glb" "$MEIO/1-uv.blend"
[ "$DE" -le 1 ] && blender etapa1b_textura.py "$MEIO/1-uv.blend" "$AQUI/texturizada.glb" "$MEIO/1b-textura.blend"
[ "$DE" -le 2 ] && blender etapa2_rosto.py "$MEIO/1b-textura.blend" "$MEIO/2-rosto.blend"
[ "$DE" -le 2 ] && blender etapa2b_boca.py "$MEIO/2-rosto.blend" "$MEIO/2b-boca.blend"
[ "$DE" -le 3 ] && blender etapa3_ossos.py "$MEIO/2b-boca.blend" "$MEIO/3-ossos.blend"
blender etapa4_animar.py "$MEIO/3-ossos.blend" "$MEIO/mine.blend" "$RAIZ/assets/modelos/mine.glb"
# Os golpes do Rudeus moram na mesma tabela; sem o segundo arquivo eles sumiam do jogo.
python3 "$AQUI/ferramentas/tabela_rust.py" "$MEIO/mine.json" "$RAIZ/src/game/visuals/mine/clips.rs" "$AQUI/../rudeus/clipes.json"
