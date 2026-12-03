#!/bin/bash
# V0.19, campanha de especificidade (protocolo-diagnostico-especificidade.md + adendo-especificidade-malha-percorrida.md).
# Fila de 12 braços (R7, A, B, C, D, E × compacta263 e compacta790), no máximo 2 por vez, em pedaços (V19_LIMITE).
# Chamar de novo até imprimir "fila vazia".
cd /home/claude/emergence/toy-experiments/v19/motor
E=$(realpath ../estimulos)
G="$E/satie-gymnopedie1-alciatore.ogg $E/satie-gymnopedie1-baiocchi.mp3 $E/satie-gymnopedie1-kolodin.m4a $E/satie-gymnopedie1-coleman.mp3 $E/bach-chaconne-goldstein.ogg"
R7=territorio,integracao,marca,ocupacao,glia,tiamat; A=$R7,estabilidade,poda_ramos,poda_uint,poda_glia
corr() { case $1 in r7) echo $R7;; a) echo $A;; b) echo $A,sem_deriva;; c) echo $A,pf1;; d) echo $A,sem_deriva,pf1;; e) echo $A,sem_dia;; esac; }
um() {  # $1 condição, $2 configuração
  NUMBA_CACHE_DIR=/tmp/nb V19_BORDA=continua V19_BLOCO=5 V19_MAXDUR=184 V19_PREFIXO=esp-$1 V19_CORR=$(corr $1) V19_LOGP=3000000 \
  V19_LOGF=32000000 V19_LOGF32=1 V19_LOGS=12000000 V19_SALVAR=${V19_SALVAR:-1800} V19_PAUSA=${V19_PAUSA-3,0} V19_LIMITE=${V19_LIMITE:-470} \
    python3 teste_c.py $2 esq $G >> dados/esp-$1-$2-run.out 2>&1
  echo "$1 $2 rc=$? $(date +%T)" | tee -a dados/esp-rc.txt
}
F=(); for c in r7 a b c d e; do for g in compacta263 compacta790; do [ -f dados/esp-$c-$g-esq.json ] || F+=("$c $g"); done; done
[ ${#F[@]} -eq 0 ] && { echo "fila vazia"; exit 0; }
P=(); for b in "${F[@]:0:2}"; do um $b & P+=($!); done
wait "${P[@]}"
