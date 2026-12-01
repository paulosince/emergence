#!/bin/bash
# Extensão da V0.19, rodada 7 (correção Tiamat). Mesmo formato da principal; V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat.
cd /home/claude/emergence/toy-experiments/v19/motor
E=$(realpath ../estimulos)
G="$E/satie-gymnopedie1-alciatore.ogg $E/satie-gymnopedie1-baiocchi.mp3 $E/satie-gymnopedie1-kolodin.m4a $E/satie-gymnopedie1-coleman.mp3 $E/bach-chaconne-goldstein.ogg"
export V19_BORDA=continua V19_BLOCO=5 V19_MAXDUR=184 V19_PREFIXO=ext7 V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat V19_LOGF=32000000 V19_LOGF32=1 V19_LOGS=12000000 V19_SALVAR=300
braco() { for k in 1 2 3 4 5 6; do python3 teste_c.py $1 esq $G >> dados/ext7-$1-run.out 2>&1; rc=$?; echo "$1 tentativa $k rc=$rc $(date +%T)" >> dados/ext7-rc.txt; [ $rc -eq 0 ] && return 0; sleep 5; done; return 1; }
echo "início $(date +%T)" >> dados/ext7-rc.txt
( while true; do echo "$(date +%T) $(free -m | awk 'NR==2{print $3}') MB" >> dados/ext7-mem.txt; sleep 15; done ) & MON=$!
braco compacta263 & A=$!
braco compacta790 & B=$!
wait $A $B          # só os braços; o monitor não entra no wait (na principal ficou preso)
echo "fim $(date +%T)" >> dados/ext7-rc.txt
kill $MON
