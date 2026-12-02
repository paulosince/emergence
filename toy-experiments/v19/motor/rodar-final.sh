#!/bin/bash
# V0.19, rodada final (podas). Uso: rodar-final.sh <tudo|ramos>  — roda as duas configurações em paralelo, em pedaços
# (V19_LIMITE): cada chamada avança e salva; chamar de novo até os dois braços terminarem (rc = 0).
cd /home/claude/emergence/toy-experiments/v19/motor
E=$(realpath ../estimulos)
G="$E/satie-gymnopedie1-alciatore.ogg $E/satie-gymnopedie1-baiocchi.mp3 $E/satie-gymnopedie1-kolodin.m4a $E/satie-gymnopedie1-coleman.mp3 $E/bach-chaconne-goldstein.ogg"
R7=territorio,integracao,marca,ocupacao,glia,tiamat
case "$1" in
  tudo)  C=$R7,estabilidade,poda_ramos,poda_uint,poda_glia ;;
  ramos) C=$R7,estabilidade,poda_ramos ;;
  *) echo "condição?"; exit 1 ;;
esac
export NUMBA_CACHE_DIR=/tmp/nb V19_BORDA=continua V19_BLOCO=5 V19_MAXDUR=184 V19_PREFIXO=final-$1 V19_CORR=$C \
  V19_LOGF=32000000 V19_LOGF32=1 V19_LOGS=12000000 V19_SALVAR=100000 V19_LIMITE=${V19_LIMITE:-470}
braco() { [ -f dados/final-$1-$2-esq.json ] && { echo "$2 já terminou"; return; }
          python3 teste_c.py $2 esq $G >> dados/final-$1-$2-run.out 2>&1; echo "$2 rc=$? $(date +%T)" | tee -a dados/final-$1-rc.txt; }
braco $1 compacta263 & A=$!
braco $1 compacta790 & B=$!
wait $A $B
