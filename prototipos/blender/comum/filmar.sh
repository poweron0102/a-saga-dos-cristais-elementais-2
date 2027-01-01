#!/usr/bin/env bash
# Filma movimentos ou expressões dentro do jogo, pela vitrine, com o binário já compilado. Não compila nem muda o projeto.
# filmar.sh corpo <pasta com clipes.json> <saida.mp4> <a.glb|mine|rudeus> [b.glb|mine|rudeus]    SO="correr conversa" escolhe movimentos
# filmar.sh rosto <pasta com clipes.json> <saida.mp4> <a.glb|mine|rudeus> [b ...]                SO="alegre brava" escolhe expressões
# GIRO graus (-20), PERTO aproximação (0 no corpo, 7 no rosto), ALTO câmera mais alta em graus (0), TAM 480x640, POSE do corpo no filme do rosto (parada). Sai também <saida>_folha.png, com FPS (2) quadros por segundo.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../.."); [ $# -ge 4 ] || { sed -n '2,5s/^# //p' "$0"; exit 2; }
modo=$1; pasta=$(realpath "$2"); mkdir -p "$(dirname "$3")"; saida=$(realpath -m "$3"); shift 3
bin=$raiz/target/debug/a-saga-dos-cristais-elementais-2; [ -x "$bin" ] || { echo "falta compilar: cargo build --features dev,lab"; exit 1; }
sys=$(rustc --print sysroot); export LD_LIBRARY_PATH=$sys/lib:$sys/lib/rustlib/x86_64-unknown-linux-gnu/lib:$raiz/target/debug:$raiz/target/debug/deps
f=$(mktemp -d "${TMPDIR:-/tmp}/filme.XXXXXX"); trap 'rm -rf "$f"' EXIT
mkdir -p "$f/save"; ln -sfn "$raiz/assets" "$f/assets"
tam=${TAM:-480x640}; l=${tam%x*}; a=${tam#*x}; cx=$((l / 2)); cy=$((a / 2))
# plano: uma linha por trecho, "quadros<TAB>ordem<TAB>legenda"
SO=${SO:-} python3 - "$modo" "$pasta" > "$f/plano" <<'P'
import json, os, re, sys
modo, pasta = sys.argv[1:]
so = os.environ['SO'].split()
if modo == 'rosto':
    fs = 'neutra alegre sorrisao riso confiante ironica tedio pensativa brava grito esforco medo espanto triste dor serena piscadela sono corada emburrada terna'.split()
    for n in so or fs:
        print(36, f'elenco rosto {n}', n, sep='\t')
else:
    proprios = set()
    if os.path.exists(pasta + '/clipes_extra.py'):
        proprios = set(re.findall(r"Clipe\('(\w+)'", open(pasta + '/clipes_extra.py').read()))
    cs = {c['nome']: c for c in json.load(open(pasta + '/clipes.json'))}
    for n in so or cs:
        c = cs[n]
        voltas = max(1, min(4, round(2.2 / c['dura']))) if c['laco'] else 1
        print(max(20, round(c['dura'] * 30 * voltas) + (0 if c['laco'] else 8)), f'elenco movimento {n}', n.replace('_', ' ') + (' *' if n in proprios else ''), sep='\t')
P
quem=()
for m in "$@"; do
  if [ -f "$m" ]; then n=$(basename "$m" .glb); n=${n%_animado}; mkdir -p "$f/prototipos/tripo/$n"; cp "$(realpath "$m")" "$f/prototipos/tripo/$n/${n}_animado.glb"; quem+=("$n"); else quem+=("$m"); fi
done
. "$aqui/vaga.sh"; pega_vaga
[ "$modo" = rosto ] && p=${PERTO:-7} || p=${PERTO:-0}
# O giro vai em arrastos curtos, porque um só sairia da tela.
arrastos=$(python3 -c "
import math
dx, dy = round(${GIRO:--20} * math.pi / 180 / .011), round(${ALTO:-0} * math.pi / 180 / .006)
n = max(1, math.ceil(max(abs(dx), abs(dy)) / 150))
print('; '.join(f'arrasta $cx $cy {$cx + round(dx * (i + 1) / n) - round(dx * i / n)} {$cy + round(dy * (i + 1) / n) - round(dy * i / n)}; wait 3' for i in range(n)))")
for q in "${quem[@]}"; do
  s="wait 50; elenco boneco $q; wait 40; elenco movimento ${POSE:-parada}; tecla tab; wait 4; $arrastos; rola $cx $cy $p; wait 40"; i=0
  while IFS=$'\t' read -r n o t; do mkdir -p "$f/$q/$i"; s+="; $o; filme $n $f/$q/$i"; i=$((i + 1)); done < "$f/plano"
  (cd "$f" && CARGO_MANIFEST_DIR=$f CRISTAIS_ELENCO=1 CRISTAIS_LAB_SIZE=$tam CRISTAIS_LAB="$s; wait 12" timeout "${LIMITE:-560}" nice -n 10 "$bin" >"$f/$q.log" 2>&1) || true
  grep -aE 'panicked|ordem desconhecida' "$f/$q.log" | head -5 || true
done
letra=$(fc-match -f '%{file}' sans:bold); : > "$f/lista"; i=0
while IFS=$'\t' read -r n o t; do
  e=(); for q in "${quem[@]}"; do [ "$(ls "$f/$q/$i" | wc -l)" -ge "$n" ] || { echo "faltou quadro de $q em: $t"; tail -5 "$f/$q.log"; exit 1; }; e+=(-framerate 30 -i "$f/$q/$i/%04d.png"); done
  v=; [ ${#quem[@]} -gt 1 ] && v="hstack=inputs=${#quem[@]},"
  ffmpeg -nostdin -v error -y "${e[@]}" -filter_complex "${v}drawtext=fontfile=$letra:text='$t':x=(w-tw)/2:y=h-46:fontsize=24:fontcolor=white:box=1:boxcolor=black@0.45:boxborderw=8" -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p "$f/p$i.mp4"
  echo "file $f/p$i.mp4" >> "$f/lista"; i=$((i + 1))
done < "$f/plano"
ffmpeg -nostdin -v error -y -f concat -safe 0 -i "$f/lista" -c copy "$saida"
seg=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$saida" | cut -d. -f1)
c=$((8 / ${#quem[@]})); [ $c -gt 0 ] || c=1; fps=${FPS:-2}
ffmpeg -nostdin -v error -y -i "$saida" -vf "fps=$fps,scale=$((200 * ${#quem[@]})):-1,tile=${c}x$((((seg + 1) * fps + c - 1) / c))" -frames:v 1 "${saida%.mp4}_folha.png"
echo "vídeo: $saida (${seg}s)  folha: ${saida%.mp4}_folha.png"
