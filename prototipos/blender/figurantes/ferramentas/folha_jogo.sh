#!/usr/bin/env bash
# folha_jogo.sh <pasta com glb/> <saida.png> <colunas> <giro,aproximação,altura da câmera> <pessoa> [...]
# Uma foto por pessoa dentro do jogo, com o nome embaixo. MOV movimento, QUADRO quantos quadros depois de ele começar, T tamanho de cada foto.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../../.."); p=$(realpath "$1"); saida=$(realpath -m "$2"); col=$3; IFS=, read -r giro perto alto <<<"$4"; shift 4
bin=$raiz/target/debug/a-saga-dos-cristais-elementais-2
sys=$(rustc --print sysroot); export LD_LIBRARY_PATH=$sys/lib:$sys/lib/rustlib/x86_64-unknown-linux-gnu/lib:$raiz/target/debug:$raiz/target/debug/deps
# O giro vai em arrastos curtos, porque um só sairia da janela.
arrastos=$(python3 -c "
dx, dy = round($giro*3.14159/180/.011), round($alto*3.14159/180/.006)
n = max(1, -(-max(abs(dx), abs(dy)) // 120))
print('; '.join(f'arrasta 220 280 {220 + round(dx*(i+1)/n) - round(dx*i/n)} {280 + round(dy*(i+1)/n) - round(dy*i/n)}; wait 3' for i in range(n)))")
. "$aqui/../../comum/vaga.sh"
f=$(mktemp -d "$p/folha.XXXXXX")
# Até 4 pessoas por sessão do jogo: abrir para cada uma é lento, e 26 de uma vez acabaram com a memória da máquina.
pega_vaga
leva() {
  local j=$f/s_$1 ordens= q; mkdir -p "$j/save"; ln -sfn "$raiz/assets" "$j/assets"
  for q in "$@"; do
    mkdir -p "$j/prototipos/tripo/$q"; cp "$p/glb/$q.glb" "$j/prototipos/tripo/$q/${q}_animado.glb"
    ordens+="elenco boneco $q; wait 10; rola 220 280 $perto; wait ${ESPERA:-35}; elenco movimento ${MOV:-parada}; wait ${QUADRO:-20}; shot $f/$q.png; wait 3; "
  done
  ( cd "$j"; CARGO_MANIFEST_DIR=$j CRISTAIS_ELENCO=1 CRISTAIS_LAB_SIZE=${T:-480x560} CRISTAIS_LAB="wait 50; elenco boneco $1; wait 30; tecla tab; wait 4; $arrastos; wait 10; $ordens wait 5" timeout 90 nice -n 10 "$bin" >"$f/jogo.log" 2>&1 ) || true
  for q in "$@"; do [ -f "$f/$q.png" ] || { echo "não saiu: $q"; tail -3 "$f/jogo.log"; exit 1; }; done
}
todos=("$@")
for ((i = 0; i < ${#todos[@]}; i += 4)); do leva "${todos[@]:i:4}"; done
letra=$(fc-match -f '%{file}' sans:bold); e=(); n=0; filtro=; lay=
for q in "$@"; do
  e+=(-i "$f/$q.png"); filtro+="[$n]${RECORTE:+crop=$RECORTE,}drawtext=fontfile=$letra:text='${q//_/ }':x=(w-tw)/2:y=h-34:fontsize=22:fontcolor=white:box=1:boxcolor=black@0.5:boxborderw=6[v$n];"; n=$((n + 1))
done
l=$(seq 0 $((n - 1)) | sed 's/.*/[v&]/' | tr -d '\n')
IFS=x read -r w h <<<"${T:-480x560}"; [ -z "${RECORTE:-}" ] || IFS=: read -r w h _ <<<"$RECORTE"
lay=$(python3 -c "print('|'.join(f'{i % $col * $w}_{i // $col * $h}' for i in range($n)))")
ffmpeg -nostdin -v error -y "${e[@]}" -filter_complex "$filtro${l}xstack=inputs=$n:layout=$lay:fill=0x3a3a42" -frames:v 1 "$saida"
echo "folha: $saida"
