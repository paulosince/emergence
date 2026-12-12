"""Regressão do formato com valores exatos, a partir de um registro preexistente."""
import gzip, json, struct, sys
from pathlib import Path

old=json.loads(Path(sys.argv[1]).read_text())
prefix=sys.argv[2]
new=json.loads(Path(prefix+'.json').read_text())
for key in ('ear','step','limit','bands','max_passo_um','pontos_registrados',
            'passos_negados','propostas_rejeitadas_por_outra_faixa','pares_com_penetracao'):
    assert new['metrics'][key]==old['metrics'][key],key
reference={(r['band'],r['id']):r for r in old['rows']}
per_owner=[0]*len(new['rows'])
prior=[None]*len(per_owner)
with gzip.open(prefix+'.upro.gz','rb') as f:
    assert f.read(4)==b'UPRO'
    version,n=struct.unpack('<IQ',f.read(12))
    assert version==1 and n==new['metrics']['pontos_registrados']
    for idx in range(n):
        x,y,z,t,u,prev=struct.unpack('<ddddII',f.read(40))
        row=new['rows'][u]
        sample=per_owner[u]
        assert [t,x,y,z]==reference[row['band'],row['id']]['points'][sample]
        assert prev==(prior[u] if sample else idx)
        per_owner[u]+=1
        prior[u]=idx
    assert not f.read(1)
for u,r in enumerate(new['rows']):
    k=reference[r['band'],r['id']]
    assert len(k['points'])==per_owner[u] and r.get('passou')==k.get('passou')
    assert r['last']==(prior[u] if prior[u] is not None else -1)
print(f'{n} eventos idênticos, com origens, tempos, coordenadas e predecessores preservados')
