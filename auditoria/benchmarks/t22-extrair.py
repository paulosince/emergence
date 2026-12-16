"""T22: extrai mecanicamente um heredoc <<'PY' de um workflow anterior, sem editar o conteúdo.
Uso: python3 t22-extrair.py WORKFLOW MARCADOR OCORRENCIA SAIDA
MARCADOR é um trecho da linha que abre o heredoc; OCORRENCIA conta a partir de 1."""
import sys
from pathlib import Path
wf,marker,occ,out=sys.argv[1],sys.argv[2],int(sys.argv[3]),sys.argv[4]
lines=Path(wf).read_text().split("\n")
hits=[i for i,l in enumerate(lines) if marker in l and "<<'PY'" in l]
i=hits[occ-1];indent=len(lines[i])-len(lines[i].lstrip())
body=[]
for l in lines[i+1:]:
    if l.strip()=="PY":break
    body.append(l[indent:] if l[:indent].strip()=="" else l)
else:raise SystemExit("fim do heredoc não encontrado")
Path(out).write_text("\n".join(body)+"\n")
print(f"{out}: {len(body)} linhas extraídas de {wf} (linha {i+1})")
