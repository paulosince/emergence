#!/bin/bash
# V0.19, campanha de especificidade: mesma fila e mesmos braços de rodar-campanha.sh,
# mas com 2 trabalhadores independentes (um braço que termina libera o processador na hora).
# Cada trabalhador pega o próximo braço sem .json e sem trava; roda em pedaços de V19_LIMITE s
# até o prazo PRAZO (s desde agora). Chamar de novo até imprimir "fila vazia".
cd /home/claude/emergence/toy-experiments/v19/motor
source <(sed -n '/^E=/,/^}/p' rodar-campanha.sh)   # E, G, R7, A, corr(), um()
FIM=$(( $(date +%s) + ${PRAZO:-3300} ))
trab() {
  while [ $(date +%s) -lt $FIM ]; do
    pego=""
    for c in r7 a b c d e; do for g in compacta263 compacta790; do
      [ -n "$pego" ] && break
      [ -f dados/esp-$c-$g-esq.json ] && continue
      mkdir dados/trava-esp-$c-$g 2>/dev/null && pego="$c $g"
    done; done
    [ -z "$pego" ] && return
    resto=$(( FIM - $(date +%s) - 120 )); [ $resto -lt 900 ] && { rmdir dados/trava-esp-${pego/ /-}; return; }
    V19_LIMITE=$(( resto < ${V19_LIMITE:-3000} ? resto : ${V19_LIMITE:-3000} )) um $pego
    rmdir dados/trava-esp-${pego/ /-}
  done
}
F=0; for c in r7 a b c d e; do for g in compacta263 compacta790; do [ -f dados/esp-$c-$g-esq.json ] || F=1; done; done
[ $F -eq 0 ] && { echo "fila vazia"; exit 0; }
trab & P1=$!; sleep 2; trab & P2=$!
wait $P1 $P2
