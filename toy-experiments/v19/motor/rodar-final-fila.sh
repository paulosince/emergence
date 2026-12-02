#!/bin/bash
# V0.19, rodada final: fila dos 4 braços (tudo e ramos × compacta263 e compacta790), no máximo 2 por vez, em pedaços (V19_LIMITE).
# Chamar de novo até imprimir "fila vazia".
cd /home/claude/emergence/toy-experiments/v19/motor
E=$(realpath ../estimulos)
G="$E/satie-gymnopedie1-alciatore.ogg $E/satie-gymnopedie1-baiocchi.mp3 $E/satie-gymnopedie1-kolodin.m4a $E/satie-gymnopedie1-coleman.mp3 $E/bach-chaconne-goldstein.ogg"
R7=territorio,integracao,marca,ocupacao,glia,tiamat
um() {  # $1 condição, $2 configuração
  local C; [ "$1" = tudo ] && C=$R7,estabilidade,poda_ramos,poda_uint,poda_glia || C=$R7,estabilidade,poda_ramos
  NUMBA_CACHE_DIR=/tmp/nb V19_BORDA=continua V19_BLOCO=5 V19_MAXDUR=184 V19_PREFIXO=final-$1 V19_CORR=$C \
  V19_LOGF=32000000 V19_LOGF32=1 V19_LOGS=12000000 V19_SALVAR=100000 V19_LIMITE=${V19_LIMITE:-470} \
    python3 teste_c.py $2 esq $G >> dados/final-$1-$2-run.out 2>&1
  echo "$1 $2 rc=$? $(date +%T)" | tee -a dados/final-$1-rc.txt
}
F=(); for b in "tudo compacta263" "tudo compacta790" "ramos compacta263" "ramos compacta790"; do
  set -- $b; [ -f dados/final-$1-$2-esq.json ] || F+=("$b"); done
[ ${#F[@]} -eq 0 ] && { echo "fila vazia"; exit 0; }
P=(); for b in "${F[@]:0:2}"; do um $b & P+=($!); done
wait "${P[@]}"
