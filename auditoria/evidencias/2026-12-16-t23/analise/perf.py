import json,sys,os,re,collections
rows=collections.defaultdict(dict); cpus={}
for base in sys.argv[1:]:
  for j in sorted(os.listdir(base)):
    p=os.path.join(base,j)
    if not os.path.exists(os.path.join(p,'desempenho.jsonl')): continue
    amb=open(os.path.join(p,'ambiente.txt')).read()
    m=re.search(r'Model name:\s*(.+)',amb); cpu=(m.group(1).strip() if m else '?')
    tag=('t1' if base.endswith('t23') else 't2')+':'+j.split('t23-')[-1]
    cpus[tag]=cpu
    for l in open(os.path.join(p,'desempenho.jsonl')):
      d=json.loads(l)
      if d['kind']!='perf': continue
      rows[(d['tipo'],d['grupo'],d['modo'])][tag]=(round(d['mediana_ns'],1),d.get('alocacoes_max_por_lote'))
tags=sorted(cpus)
for t in tags: print(t,cpus[t])
print('tipo|grupo|modo|'+'|'.join(tags))
for k in sorted(rows):
  print('|'.join(k)+'|'+'|'.join(str(rows[k].get(t,('-',))[0]) for t in tags), 'aloc', {rows[k][t][1] for t in rows[k]})
