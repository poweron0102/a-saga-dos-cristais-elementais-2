#!/usr/bin/env bash
# Abre a vitrine dos bonecos (a mesma do `cargo elenco`) com todos os personagens feitos em código, para girar e olhar de perto.
# Usa o jogo já compilado em target/debug; não compila nem muda o projeto. Os modelos ganham um movimento parado, que a vitrine exige.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); raiz=$(realpath "$aqui/../../..")
bin=$raiz/target/debug/a-saga-dos-cristais-elementais-2
[ -x "$bin" ] || { echo "falta compilar: cargo build --features dev,lab"; exit 1; }
j=${TMPDIR:-/tmp}/elenco-em-codigo; mkdir -p "$j/save"; ln -sfn "$raiz/assets" "$j/assets"
for m in "$aqui"/../*/*.glb; do
  n=$(basename "$m" .glb); [ "$n" = "$(basename "$(dirname "$m")")" ] || continue          # acessório de mão fica de fora
  mkdir -p "$j/prototipos/tripo/$n"
  # Quem já tem esqueleto entra animado; os outros, parados.
  pronto=$raiz/prototipos/tripo/$n/${n}_animado.glb
  if [ -f "$pronto" ]; then cp "$pronto" "$j/prototipos/tripo/$n/"; continue; fi
  python3 "$aqui/para_vitrine.py" "$m" "$j/prototipos/tripo/$n/${n}_animado.glb"
done
sys=$(rustc --print sysroot); export LD_LIBRARY_PATH=$sys/lib:$sys/lib/rustlib/x86_64-unknown-linux-gnu/lib:$raiz/target/debug:$raiz/target/debug/deps
cd "$j"; CARGO_MANIFEST_DIR=$j CRISTAIS_ELENCO=1 exec "$bin"
