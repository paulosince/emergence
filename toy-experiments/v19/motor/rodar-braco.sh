#!/bin/bash
# roda um braço até terminar (retoma depois de pausa ou de morte por memória)
cd /home/claude/emergence/toy-experiments/v19/motor
source <(sed -n '/^E=/,/^}/p' rodar-campanha.sh)
mkdir -p dados/trava-esp-$1-$2
for k in $(seq 1 30); do [ -f dados/esp-$1-$2-esq.json ] && break; V19_LIMITE=6700 um $1 $2; done
rmdir dados/trava-esp-$1-$2
