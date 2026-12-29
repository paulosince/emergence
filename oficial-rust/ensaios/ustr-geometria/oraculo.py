import hashlib,json,sys
from pathlib import Path
from collections import Counter
p=Path(sys.argv[1]); bases=(p/'registro.tsv').read_text().split('---\n')
assert bases[-1]==''; bases=bases[:-1]
js=[json.loads(l) for l in (p/'observacao.jsonl').read_text().splitlines()]
assert len(bases)==len(js)==1024
counts=Counter(); octants=Counter()
for i,(rec,j) in enumerate(zip(bases,js)):
    header,*rows=[l.split('\t') for l in rec.splitlines()]
    assert header[0]=='USTR_GEOMETRIA/1'
    ident,x,y,z,soma,territorio,seed=map(int,header[1:])
    assert seed==i and soma==8_000_000 and territorio==50_000_000
    assert j['schema']=='ustr-geometria/1'
    assert j['ustr_id']==str(ident) and j['centro_pm']==list(map(str,(x,y,z)))
    assert j['soma_diam_pm']==str(soma) and j['territorio_diam_pm']==str(territorio)
    assert 'seed' not in j and len(rows)==len(j['protuberancias']) and 5<=len(rows)<=10
    counts[len(rows)]+=1;seen=set()
    for k,(r,b) in enumerate(zip(rows,j['protuberancias'])):
        assert r[0]=='P'
        pid,a,c,d,ba,ti=map(int,r[1:]);assert pid==k and ba==1_600_000 and ti==250_000
        assert b=={'id':str(k),'ponta_pm':list(map(str,(a,c,d))),'base_diam_pm':str(ba),'ponta_diam_pm':str(ti)}
        assert (a,c,d) not in seen;seen.add((a,c,d))
        delta=(a-x,c-y,d-z); dist2=sum(v*v for v in delta)
        assert (10_000_000)**2<=dist2 and dist2+(ti//2)**2<=(territorio//2)**2
        octants[tuple(int(v>=0) for v in delta)]+=1
assert set(counts)==set(range(5,11)) and len(octants)==8
print('USTR_ORACLE units=1024 tips='+str(sum(k*v for k,v in counts.items()))+' counts='+str(dict(sorted(counts.items())))+' octants='+str(dict(sorted(octants.items())))+' mismatches=0')
for name in ('registro.tsv','observacao.jsonl'):
    print('USTR_SHA256',name,hashlib.sha256((p/name).read_bytes()).hexdigest())
