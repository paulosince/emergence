import json,sys,collections,os
D=sys.argv[1]
def L(f): return [json.loads(l) for l in open(os.path.join(D,f))]
G=['1um','100nm','10nm','1nm','100pm','10pm','1pm']
a=L('verifica-a.jsonl')
print('## A por grade (politica ne)')
for g in G:
    fid={r['familia']:r for r in a if r['kind']=='A-fidelidade' and r['grade']==g and r['politica']=='ne'}
    cr=[r for r in a if r['kind']=='A-crescimento' and r['grade']==g]
    tr=[r for r in a if r['kind']=='A-translacao-fora-da-grade' and r['grade']==g]
    er=[r for r in a if r['kind']=='A-erro-espacial' and r['grade']==g and r['politica']=='ne']
    rot=[r for r in a if r['kind']=='A-rotas' and r['grade']==g and r['familia']=='envelope-v204']
    print(g,{k:(v.get('binaria_difere',0),v.get('colisao_omitida',0),v.get('colisao_indevida',0),v.get('ternaria_difere',0)) for k,v in fid.items()},
      'cresc',[r['escolha_difere'] for r in cr],'trans',[r['difere_da_base'] for r in tr],'err',[(r['max_pm'],r['casos']) for r in er],
      'rotas',[(r['rotas'],r['D_um']) for r in rot])
print('politicas A:',sorted({r['politica'] for r in a if r['kind']=='A-fidelidade'}))
for r in a:
    if r['kind'] in('A-fronteira-por-delta','A-convergencia','A-aabb'): print(r)
sub=collections.defaultdict(list)
for r in a:
    if r['kind']=='A-subcelula': sub[(r['grade'],r['politica'])].append(r)
for k,v in sorted(sub.items()): print('sub',k,[(x['deslocamento'],{kk:vv for kk,vv in x.items() if kk not in('kind','grade','politica','deslocamento')}) for x in v][:20])
b=L('verifica-b.jsonl')
print('## B')
agg=collections.defaultdict(collections.Counter); em=collections.defaultdict(float)
for r in b:
    if r['kind']!='B-fidelidade': continue
    k=(r['grade'],r['politica'])
    for kk,vv in r.items():
        if isinstance(vv,int) and kk!='n': agg[k][kk]+=vv
    if 'erro_disparo_s' in r: em[k]=max(em[k],r['erro_disparo_s']['max_abs'] or 0)
for k in sorted(agg): print(k,dict(agg[k]),'errmax_s',em[k])
fam=collections.defaultdict(dict)
for r in b:
    if r['kind']=='B-fidelidade' and r['politica']=='ne-fim':
        fam[r['grade']][r['familia']]=(r.get('disparo_antecipado',0),r.get('disparo_atrasado',0),r.get('disparo_omitido',0),r.get('disparo_extra',0),r.get('falhas',r.get('falha',None)))
for g in fam: print('fam',g,fam[g])
print('keys B',sorted({kk for r in b if r['kind']=='B-fidelidade' for kk in r}))
for r in b:
    if r['kind']=='B-horizonte' and (r['capacidade'] or not r['relativo_igual']): print(r)
c=L('verifica-c.jsonl')
print('## C')
part={(r['espaco'],r['tempo'],r['politica']):(r['dependem_da_particao'],r['caminhos'],r['maior_espalhamento_ticks']) for r in c if r['kind']=='C-particao'}
for r in c:
    if r['kind']=='C-fidelidade':
        k=(r['espaco'],r['tempo'],r['politica']); e=r['erro_vs_fisico_ticks']
        print(k,r['chegadas'],'antFis',r['antecipa_vs_fisico'],'antQ',r.get('antecipa_vs_geometria_quantizada','-'),'nulo',r['salto_nulo_com_comprimento_fisico'],'inc',r.get('inconclusivo_fis','-'),'err',round(e['min'],2),round(e['mediana'],2),round(e['max'],2),'part',part.get(k))
d=L('verifica-d.jsonl')
print('## D')
dd=collections.defaultdict(collections.Counter)
for r in d:
    if r['kind']=='D-fidelidade':
        k=(r['espaco'],r['tempo'])
        for kk,vv in r.items():
            if isinstance(vv,int): dd[k][kk]+=vv
for k in dd: print(k,dict(dd[k]))
for r in d:
    if r['kind']=='D-primeiras-divergencias': print(json.dumps(r)[:3000])
e=L('verifica-e.jsonl')
print('## E')
ee=collections.defaultdict(collections.Counter)
for r in e:
    if r['kind']=='E-fidelidade':
        for kk,vv in r.items():
            if isinstance(vv,int) and kk!='n': ee[(r['escala'],r['politica'])][kk]+=vv
for k in ee: print(k,dict(ee[k]))
for r in e:
    if r['kind']=='E-fidelidade' and r.get('disparos_divergem'): print(' ',r['escala'],r['politica'],r['familia'],r['disparos_divergem'],r.get('disparos_suprimidos',0),r.get('disparos_extras',0))
