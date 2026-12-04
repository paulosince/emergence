#!/bin/bash
cd /home/claude/emergence/toy-experiments/v19/motor
vivo() { for p in $(pgrep -f teste_c.py); do tr '\0' '\n' < /proc/$p/environ 2>/dev/null | grep -qx "V19_PREFIXO=$1" && tr "\0" " " < /proc/$p/cmdline | grep -q "$2" && return 0; done; return 1; }
while [ ! -f dados/esp-d-compacta263-esq.json ]; do
  sleep 20
  if [ ! -f dados/esp-d-compacta263-esq.json ] && ! vivo esp-d compacta263; then
    sleep 5; [ -f dados/esp-d-compacta263-esq.json ] && break
    rmdir dados/trava-esp-d-compacta263 2>/dev/null; /tmp/braco.sh d compacta263
  fi
done
rmdir dados/trava-esp-d-compacta263 2>/dev/null
/tmp/braco.sh d compacta790
/tmp/braco.sh e compacta790
