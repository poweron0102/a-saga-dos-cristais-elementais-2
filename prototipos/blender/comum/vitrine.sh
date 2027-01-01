#!/usr/bin/env bash
# Fotografa um modelo dentro do jogo, sem janela, com o binário de teste que já está compilado. Não compila nem muda o projeto.
# vitrine.sh <pasta de saída> <nome.glb|mine|rudeus> [frente lado lado_D costas rosto rosto_lado rosto_costas pes jogo ...]
# Outra vista: nome:giro em graus,aproximação de 0 a 8,câmera mais alta em graus
# vitrine.sh <pasta> <modelo> giro    volta completa em 48 fotos, para montar vídeo
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../..")
mkdir -p "$1"; saida=$(realpath "$1"); modelo=$2; shift 2; [ $# -gt 0 ] || set -- frente costas rosto
bin=$raiz/target/debug/a-saga-dos-cristais-elementais-2
[ -x "$bin" ] || { echo "falta compilar: cargo build --features dev,lab"; exit 1; }
sys=$(rustc --print sysroot); export LD_LIBRARY_PATH=$sys/lib:$sys/lib/rustlib/x86_64-unknown-linux-gnu/lib:$raiz/target/debug:$raiz/target/debug/deps
j=$saida/.jogo; mkdir -p "$j/save"; ln -sfn "$raiz/assets" "$j/assets"
# O nome do arquivo é o nome do boneco na vitrine: brasa.glb vira `brasa`.
if [ -f "$modelo" ]; then quem=$(basename "$modelo" .glb); mkdir -p "$j/prototipos/tripo/$quem"; python3 "$aqui/para_vitrine.py" "$modelo" "$j/prototipos/tripo/$quem/${quem}_animado.glb"; else quem=$modelo; fi
. "$aqui/vaga.sh"
uma() {
  local n=${1%%:*} v
  case $1 in
    *:*) v=${1#*:} ;; frente) v=-20,0,0 ;; lado) v=70,0,0 ;; lado_D) v=-110,0,0 ;; costas) v=160,0,0 ;; rosto) v=-20,7,0 ;; rosto_lado) v=35,7,0 ;;
    rosto_costas) v=160,6,0 ;; pes) v=0,2,0 ;; jogo) v=0,-4,40 ;; *) echo "vista desconhecida: $1"; return 1 ;;
  esac
  IFS=, read -r giro perto alto <<<"$v"
  local dx dy; dx=$(python3 -c "print(round($giro*3.14159/180/.011))"); dy=$(python3 -c "print(round($alto*3.14159/180/.006))")
  (cd "$j" && CARGO_MANIFEST_DIR=$j CRISTAIS_ELENCO=1 CRISTAIS_LAB_SIZE=${T:-900x900} CRISTAIS_LAB="wait 50; elenco boneco $quem; wait 30; tecla tab; wait 4; arrasta 450 400 $((450 + dx)) $((400 + dy)); wait 3; rola 450 400 $perto; wait 40; shot $saida/${quem}_$n.png; wait 5" \
    timeout 60 nice -n 10 "$bin" >"$saida/${quem}_$n.log" 2>&1) || true
  [ -f "$saida/${quem}_$n.png" ] || { echo "não saiu a foto $n:"; tail -5 "$saida/${quem}_$n.log"; return 1; }
  rm "$saida/${quem}_$n.log"
}
rm -f "$saida/${quem}"_*.png
pega_vaga          # uma foto por vez
if [ "$1" = giro ]; then
  passos=; for i in $(seq -w 0 47); do passos+="shot $saida/${quem}_$i.png; arrasta 300 400 312 400; "; done
  cd "$j"; CARGO_MANIFEST_DIR=$j CRISTAIS_ELENCO=1 CRISTAIS_LAB_SIZE=${T:-600x800} CRISTAIS_LAB="wait 50; elenco boneco $quem; wait 30; tecla tab; wait 4; arrasta 300 400 268 400; rola 300 400 ${P:-1}; wait 40; $passos wait 5" \
    timeout 150 nice -n 10 "$bin" >"$saida/$quem.log" 2>&1 || true
  exit
fi
for x in "$@"; do uma "$x"; done
ls "$saida/${quem}"_*.png
