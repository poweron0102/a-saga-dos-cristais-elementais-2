#!/usr/bin/env bash
# Filma no jogo, sem mexer no código dele. Dois modelos saem lado a lado, fazendo a mesma coisa.
# filmar.sh corpo <pasta com clipes.json> <saida.mp4> <a.glb> [b.glb]     movimentos
# filmar.sh rosto <pasta com clipes.json> <saida.mp4> <a.glb> [b.glb]     expressões
# SO="correr esquiva"  só estes    GIRO=0.65  lado para onde olha, em radianos    FILMAR=<pasta da cópia do jogo>
# Na primeira vez compila a cópia, cerca de 2 minutos. Depois são segundos.
set -euo pipefail
[ $# -ge 4 ] || { sed -n '2,6s/^# //p' "$0"; exit 2; }
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(cd "$aqui/../../../.." && pwd)
modo=$1; clipes=$(realpath -e "$2/clipes.json"); saida=$(realpath -m "$3"); shift 3
[ "$modo" = corpo ] || [ "$modo" = rosto ] || { echo "modo: corpo ou rosto"; exit 2; }
F=${FILMAR:-${TMPDIR:-/tmp}/filmar-personagem}; J=$F/jogo; A=$F/alvo
mkdir -p "$J" "$A/debug"
# Cópia do código atual. Só os modelos trocam; o resto dos arquivos é atalho para o projeto.
rsync -a --delete "$raiz/src" "$raiz/Cargo.toml" "$raiz/Cargo.lock" "$J/"
[ -d "$raiz/.cargo" ] && rsync -a "$raiz/.cargo" "$J/"
mkdir -p "$J/assets/modelos"
for x in "$raiz"/assets/*; do n=$(basename "$x"); [ "$n" = modelos ] || ln -sfn "$x" "$J/assets/$n"; done
# O jogo lê alguns modelos já na compilação, como o autômato em `modelos/pecas`.
for x in "$raiz"/assets/modelos/*; do ln -sfn "$x" "$J/assets/modelos/$(basename "$x")"; done
patch -d "$J" -p1 -s < "$aqui/filmar.patch" || { echo "filmar.patch não serve mais neste mine/demo.rs: refaça as trocas dele à mão"; exit 1; }
python3 "$raiz/prototipos/tripo/mine/ferramentas/tabela_rust.py" "$clipes" "$J/src/game/visuals/mine/clips.rs"
# Aproveita as bibliotecas já compiladas do projeto.
if [ ! -d "$A/debug/build" ] && [ -d "$raiz/target/debug" ]; then
  for x in build deps .fingerprint; do [ -d "$raiz/target/debug/$x" ] && cp -al "$raiz/target/debug/$x" "$A/debug/" || true; done
fi
(cd "$J" && CARGO_TARGET_DIR="$A" cargo build --features lab 2>&1 | grep -E '^(error|warning: unused)|Finished' -A6) || { echo "não compilou"; exit 1; }
bin=$A/debug/a-saga-dos-cristais-elementais-2
# Roteiro: cada movimento dura o que ele dura, os laços repetem.
readarray -t plano < <(python3 - "$modo" "$clipes" "$J/src/game/visuals/mine/face.rs" "${SO:-}" <<'P'
import json, re, sys
modo, clipes, face, so = sys.argv[1:]
so = so.split()
if modo == 'rosto':
    fonte = open(face).read()
    bloco = fonte[fonte.index('MOODS'):]
    nomes = re.findall(r'^    \(\s*"(\w+)",', bloco[:bloco.index('\n];')], re.M)
    lista = [('cara', n, 1.5) for n in nomes if not so or n in so]
else:
    # Quem não repete volta para a parada, e não para o laço que veio antes.
    lista = [('clipe', c['nome'] if c['laco'] else 'parada | clipe ' + c['nome'], max(1.4, min(c['dura'], 2.4)) if c['laco'] else c['dura'] + .35) for c in json.load(open(clipes)) if not so or c['nome'] in so]
# Vários filmes curtos ao mesmo tempo acabam antes de um comprido.
partes, t = [[]], 0
for x in lista:
    if t > 16:
        partes.append([]); t = 0
    partes[-1].append((t, *x)); t += x[2]
for p in partes:
    print(round((p[-1][0] + p[-1][3]) * 30), ' | '.join(f'{a:.2f} {o} {n}'.replace('| ', f'| {a:.2f} ') for a, o, n, _ in p))
P
)
rm -rf "$F/quadros"; i=0; nomes=()
for g in "$@"; do cp "$(realpath -e "$g")" "$J/assets/modelos/filme$i.glb"; nomes+=("$i"); i=$((i + 1)); done
[ "$modo" = rosto ] && export FILMAR_ROSTO=1
export FILMAR_GIRO=${GIRO:-$([ "$modo" = rosto ] && echo 0 || echo .65)}
filmar() {   # modelo parte
  local n=${plano[$2]%% *} p=${plano[$2]#* } d=$F/quadros/$1-$2; mkdir -p "$d"
  (cd "$J" && FILMAR_MODELO=modelos/filme$1.glb CARGO_MANIFEST_DIR=$J CRISTAIS_MINE=1 CRISTAIS_LAB_SIZE=640x720 \
    CRISTAIS_LAB="wait 60; mine perto; wait 90; mine plano $p; filme $n $d; wait 10" timeout 300 "$bin" > "$d/log" 2>&1) || true
  # Falha de carregar modelo ou movimento que falta no GLB aparece aqui.
  grep -aE 'panicked|ERROR|não existe' -A1 "$d/log" | grep -v rodio | grep -aE 'panicked|ERROR|não existe' -A1 | head -5 || true
  [ "$(ls "$d" | grep -c png)" -ge "$n" ] || { echo "filme $1-$2 incompleto: veja $d/log"; return 1; }
}
export -f filmar; ok=1
for k in "${!plano[@]}"; do for g in "${nomes[@]}"; do echo "$g $k"; done; done > "$F/fila"
# Quatro jogos por vez cabem na placa sem travar a máquina.
declare -a pids=()
while read -r g k; do
  while [ "$(jobs -rp | wc -l)" -ge 4 ]; do sleep .2; done
  filmar "$g" "$k" & pids+=($!)
done < "$F/fila"
for p in "${pids[@]}"; do wait "$p" || ok=0; done
[ $ok = 1 ] || exit 1
: > "$F/lista.txt"
for k in "${!plano[@]}"; do
  e=(); for g in "${nomes[@]}"; do e+=(-framerate 30 -i "$F/quadros/$g-$k/%04d.png"); done
  f=null; [ ${#nomes[@]} -gt 1 ] && f="hstack=inputs=${#nomes[@]}"
  ffmpeg -v error -y "${e[@]}" -filter_complex "$f" -c:v libx264 -crf 20 -pix_fmt yuv420p "$F/parte$k.mp4"
  echo "file $F/parte$k.mp4" >> "$F/lista.txt"
done
mkdir -p "$(dirname "$saida")"
ffmpeg -v error -y -f concat -safe 0 -i "$F/lista.txt" -c copy "$saida"
# Folha para o agente olhar, porque ele não vê vídeo.
seg=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$saida" | cut -d. -f1)
ffmpeg -v error -y -i "$saida" -vf "fps=2,scale=$((170 * ${#nomes[@]})):-1,tile=8x$(((seg * 2 + 8) / 8))" -frames:v 1 "${saida%.mp4}_folha.png"
echo "vídeo: $saida  (${seg}s)   folha: ${saida%.mp4}_folha.png"
