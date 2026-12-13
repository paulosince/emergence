#!/usr/bin/env bash
# Primeira etapa da execução: mantém o estímulo, as Utrds e o atlas.
set -euo pipefail
if [ "$#" -ne 3 ]; then echo "Uso: $0 MIC_PA.npy DIRETORIO_NOVO PASSO_MAX_UM" >&2; exit 2; fi
self=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$self/../../../.." && pwd)
audio=$(realpath "$1")
dest="$2"
passo="$3"
mkdir "$dest"
# Só ler as pressões calibradas entregues pelo protocolo; não é MP3/PCM normalizado.
python "$self/alistar.py" "$root/toy-experiments/v18/borda" "$audio" "$dest/alistamento.json.gz" --taxa 48000
node "$self/../cpros/autorizar-todas.mjs" "$root/bancada-v20" "$dest/alistamento.json.gz" "$dest/casos-atlas.json"
node "$self/../cpros/rodar.mjs" "$dest/casos-atlas.json" "$dest/esquerda" 0 -1 todas "$passo"
node "$self/../cpros/rodar.mjs" "$dest/casos-atlas.json" "$dest/direita" 1 -1 todas "$passo"
PYTHONPATH="$self" python - "$dest" <<'PY'
from pathlib import Path
import json
import sys
from rotas_cpro import saidas_cpro
d=Path(sys.argv[1])
out=[]
for i,side in enumerate(('esquerda','direita')):
    f=d/side
    r=saidas_cpro(f,lado_esperado=i)
    m=json.loads(f.with_suffix('.json').read_text())['metrics']
    registrados=sum(b['cruzaram'] for b in m['bands'])
    if registrados!=len(r):raise ValueError('Contagem de saídas físicas não confere')
    out.append(dict(lado=side,alistadas=sum(b['origens'] for b in m['bands']),
                    nascidas=sum(b['nascidas'] for b in m['bands']),
                    sairam=len(r),penetracoes=m['pares_com_penetracao']))
(d/'saidas-auditadas.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out))
PY
