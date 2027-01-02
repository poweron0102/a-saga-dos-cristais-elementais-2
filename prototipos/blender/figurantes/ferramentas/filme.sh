#!/usr/bin/env bash
# filme.sh <pasta> <saida.mp4> <pessoa magra> <pessoa larga>    todos os movimentos, lado a lado, dentro do jogo; a sopa só aparece em sentada_comer
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); p=$(realpath "$1"); saida=$(realpath -m "$2"); a=$3; b=$4
so=$(python3 -c "import json; print(' '.join(c['nome'] for c in json.load(open('$p/clipes.json')) if c['nome'] != 'sentada_comer'))")
export TAM=${TAM:-480x640}
SO=$so "$aqui/../../comum/filmar.sh" corpo "$p" "$p/f1.mp4" "$p/glb/$a.glb" "$p/glb/$b.glb"
SO=sentada_comer "$aqui/../../comum/filmar.sh" corpo "$p" "$p/f2.mp4" "$p/glb/${a}_sopa.glb" "$p/glb/${b}_sopa.glb"
printf "file %s\n" "$p/f1.mp4" "$p/f2.mp4" > "$p/lista.txt"
ffmpeg -nostdin -v error -y -f concat -safe 0 -i "$p/lista.txt" -c copy "$saida"
echo "vídeo: $saida"
