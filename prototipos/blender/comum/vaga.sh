# Fila da máquina: `pega_vaga` espera uma de 2 vagas e pelo menos 3 GB de memória livre. A vaga se solta quando o processo acaba.
# A pasta é a mesma do ateliê da Íris, para as duas filas contarem juntas.
pega_vaga() {
  local d=${TMPDIR:-/tmp}/atelie-iris i; mkdir -p "$d"
  while :; do
    if [ "$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)" -gt 3000 ]; then
      for i in 1 2; do exec 9>"$d/$i"; flock -n 9 && return; done
    fi
    sleep .5
  done
}
