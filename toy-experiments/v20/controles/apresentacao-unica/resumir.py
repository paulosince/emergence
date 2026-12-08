"""Gera resumo de bancada, verificando controles e pareamento das emissões."""
import hashlib,json,sys
from pathlib import Path
p=Path(sys.argv[1]); raw=p.read_bytes(); d=json.loads(raw)
out={k:v for k,v in d.items() if k!='conditions'}
out['raw_sha256']=hashlib.sha256(raw).hexdigest()
out['conditions']=[]
for x in d['conditions']:
    g=lambda k:x['counts'].get(k,0)
    curr={k:x[k] for k in ('seed','mode','preexisting','responded_pre','responded_new','deposits','sensor_checks')}
    curr.update(nasceram=g('nasceu Uint'),episodios_com_resposta=g('resposta'),episodios_sem_espaco=g('ocupado'),pontas_detectaram_its=sum(y['first_its_probe_ms'] is not None for y in x['upros']))
    if x['mode']=='origem':
        b=next(c for c in d['conditions'] if c['mode']=='ponta' and c['seed']==x['seed'] and c['preexisting']==x['preexisting'])
        a1,b1=(sorted(z['glut'],key=lambda i:(i[1],i[2])) for z in (x,b))
        assert [(i[1],i[2],i[4]) for i in a1]==[(i[1],i[2],i[4]) for i in b1]
        delta=[round(i[0]-j[0],4) for i,j in zip(a1,b1)]
        assert min(delta)>0
        positions=lambda z:sorted(tuple(i[3]) for i in z['events'] if i[1]=='nasceu Uint')
        curr.update(atraso_origem_vs_ponta_ms=[min(delta),max(delta)],mesmas_posicoes_de_nascimento_vs_ponta=positions(x)==positions(b))
    out['conditions'].append(curr)
print(json.dumps(out,indent=2,ensure_ascii=False))
