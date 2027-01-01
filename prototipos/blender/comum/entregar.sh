#!/usr/bin/env bash
# Refaz um personagem inteiro a partir dos fontes e põe tudo no lugar: rosto, ossos, movimentos, números, GLB e os dois vídeos.
# entregar.sh <nome> <pasta temporária> [entrada.blend]     entrada: só para quem parte de outro modelo (o Tico, montado com SEM_BOCA=1)
# SO_MODELO=1 não regrava os vídeos. Para antes de copiar se `conferir` reprovar.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../.."); [ $# -ge 2 ] || { sed -n '2,5s/^# //p' "$0"; exit 2; }
n=$1; mkdir -p "$2"; p=$(realpath "$2"); v=$aqui/vivo.sh; destino=$raiz/prototipos/tripo/$n; fotos=$raiz/prototipos/blender/$n/fotos
if [ $# -gt 2 ]; then cp "$3" "$p/entrada.blend"; export ENTRADA=$p/entrada.blend; fi
"$v" rosto "$n" "$p" > "$p/rosto.log" 2>&1 || { tail -5 "$p/rosto.log"; exit 1; }
"$v" corpo "$n" "$p" > "$p/corpo.log" 2>&1 || { grep -E 'FALHOU|OLHE|rror' "$p/corpo.log" || tail -5 "$p/corpo.log"; exit 1; }
grep -E 'FURA' "$p/rosto.log" || true
grep -E 'glb:' "$p/corpo.log"
mkdir -p "$destino"; cp "$p/${n}_animado.glb" "$p/clipes.json" "$destino/"
# O Tico parado olha em volta e baixa a cabeça: o rosto dele se filma na conversa e de mais longe.
if [ "$n" = tico ]; then export POSE=conversa perto=5; fi
[ -n "${SO_MODELO:-}" ] || { TAM=480x640 "$aqui/filmar.sh" corpo "$p" "$fotos/movimentos.mp4" "$p/${n}_animado.glb" mine; PERTO=${perto:-7} "$aqui/filmar.sh" rosto "$p" "$fotos/expressoes.mp4" "$p/${n}_animado.glb" mine; rm -f "$fotos"/{movimentos,expressoes}_folha.png; }
echo "$n entregue"
