#!/bin/bash
# Pede o congelamento (arquivo TOCAR) de cada rodada da v0.3 quando a memória dela passa de 6,3 GB.
while pgrep -f sdom-v0.3 >/dev/null; do
  for p in $(pgrep -f sdom-v0.3); do
    rss=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); dir=$(tr '\0' ' ' < /proc/$p/cmdline | awk '{print $NF}')
    if [ -n "$rss" ] && [ "$rss" -gt 6300000 ] && [ ! -e "/home/claude/$dir/TOCAR" ]; then touch "/home/claude/$dir/TOCAR"; echo "$(date -u +%T) TOCAR $dir rss=$rss" >> /home/claude/runs3/vigia.log; fi
  done
  sleep 20
done
