"""Sondagem observacional: quatro projeções, mesmas incidências V18 já arquivadas.
Comparar identidade exata de relações dirigidas (mesma linha de observação, origem,
destino e instantes), sobreposição de origens e coatividade temporal.
Clusters do observador NÃO são Uints nem coordenadas físicas. Nenhuma constituição forçada.
"""
import itertools,json,pathlib,sys,statistics
import numpy as np
from scipy.ndimage import gaussian_filter,label,find_objects
from skimage.feature import peak_local_max
from skimage.segmentation import watershed
H=pathlib.Path(__file__).resolve().parent
ROOT=H.parents[2]
V18=ROOT/"toy-experiments/v18/borda";sys.path.insert(0,str(V18))
import pontos
NAME=sys.argv[1];BASE=pathlib.Path("entrada")/"cubo-voz-neuromat";assert NAME=="voz"
meta=json.loads((BASE/"resultado.json").read_text());assert meta["obra"]==NAME
P=pontos.construir();caps=[len(p["limiar_db"]) for p in P];base=np.r_[0,np.cumsum(caps)]
assert all(c>0 for c in caps)
MAPS=("RIL","RIP","ILN","ILP") # top three of music plus transposition comparison
PROPS="RILMNP";TRIS={m:tuple(PROPS.index(x) for x in m) for m in MAPS};Q=(.60,.75,.90)
IE=np.geomspace(.2,40.,65);RES=32;BINS=64;W=.25;nw=meta["janelas"];nms=int(np.ceil(meta["duracao_s"]*1000))+1
# reconstruct identical active window definition from stored hist and acoustic level.
level=np.asarray(meta["acustica"])[:,0];active=(level>=level.max()-45)
labs={};centers={};sizes={}
for name in MAPS:
    with np.load(BASE/"hist"/f"{name}.npz") as f: h64=f["hist"]
    assert h64.shape==(nw,64,64,64)
    h=h64.reshape(nw,32,2,32,2,32,2).sum(axis=(2,4,6),dtype=np.uint32);del h64
    act=active&(h.sum(axis=(1,2,3))>0);assert act.sum()==meta["janelas_ativas"]
    active=act;z=h[active].astype(np.float64).sum(axis=0);del h
    den=gaussian_filter(z,sigma=1.);positive=z>0
    for q in Q:
        threshold=float(np.quantile(den[positive],q));mask=(den>=threshold)&(den>0)
        cc,_=label(mask);p=peak_local_max(den,min_distance=2,threshold_abs=threshold,labels=mask,exclude_border=False)
        seen=set(cc[tuple(p.T)].tolist()) if len(p) else set()
        extra=[]
        for i,sl in enumerate(find_objects(cc),1):
            if i not in seen and sl is not None:
                v=np.where(cc[sl]==i,den[sl],-1);extra.append(np.array(np.unravel_index(v.argmax(),v.shape))+np.array([s.start for s in sl]))
        if extra:p=np.vstack([p,np.array(extra)])
        p=np.asarray(sorted(p.tolist(),key=lambda x:(-float(den[tuple(x)]),tuple(x))),dtype=np.int64)
        markers=np.zeros((32,32,32),np.int32);markers[tuple(p.T)]=np.arange(1,len(p)+1)
        lab=watershed(-den,markers,mask=mask).astype(np.int32)
        assert lab.max()==len(p)
        labs[q,name]=lab;centers[q,name]=p.tolist();sizes[q,name]=int(len(p))
    print(NAME,name,{str(q):sizes[q,name] for q in Q},flush=True)
# reconstruct the exact same directed observations (same source origins, target origins,
# anchor and partner times). Use the same prior measurement code and identical 6 axes.
per={}
for e,ear in enumerate(("esq","dir")):
    count=0
    for b in range(64):
        with np.load(BASE/ear/f"faixa-{b:02d}.npz") as ff:
            t,k,m=ff["t"],ff["k"],ff["m"]
        count+=len(t);o=np.lexsort((t,k));ts=t[o];ms=m[o];ks=k[o];cuts=np.searchsorted(ks,np.arange(caps[b]+1))
        per[e,b]=[(ts[cuts[p]:cuts[p+1]],ms[cuts[p]:cuts[p+1]]) for p in range(caps[b])]
    assert count==meta["orelhas"][ear]["incidencias"]
def near(a,b):
    j=np.searchsorted(b,a);lo=np.maximum(j-1,0);hi=np.minimum(j,len(b)-1)
    return np.where(abs(a-b[lo])<=abs(a-b[hi]),lo,hi)
def mutual(a,b):
    if len(a)==0 or len(b)==0:return np.empty(0,np.int64),np.empty(0)
    j=near(a,b);rev=near(b,a);ii=np.flatnonzero(rev[j]==np.arange(len(a)));d=(b[j[ii]]-a[ii])*1000
    valid=np.abs(d)<=1.;return ii[valid],d[valid]
def recruitment(points,nms,cap):
    change=np.zeros(nms+12,np.int32)
    for t,m in points:
        if not len(t):continue
        start=np.clip(np.floor(t*1000).astype(int)+1,0,nms+1)
        split=np.flatnonzero(np.diff(start)>10)+1
        first=np.r_[0,split];last=np.r_[split-1,len(start)-1]
        np.add.at(change,start[first],1);np.add.at(change,start[last]+10,-1)
    return np.cumsum(change)[:nms]/cap
def binlin(v,a,b):return np.clip(np.floor((v-a)/(b-a)*64).astype(np.int64),0,63).astype(np.uint8)
PAIRS=list(itertools.combinations(MAPS,2));allrows=0;active_rows=0
matrix={(q,u,v):np.zeros((sizes[q,u]+1,sizes[q,v]+1),np.int64) for q in Q for u,v in PAIRS}
marg={(q,u):np.zeros(sizes[q,u]+1,np.int64) for q in Q for u in MAPS}
cover={q:np.zeros(5,np.int64) for q in Q}
struct={u:set() for u in MAPS};temporal={u:np.zeros((nms,sizes[.75,u]+1),np.int64) for u in MAPS};orig_total=int(base[-1])*2
for b in range(64):
    AA=[];TT=[];OR1=[];OR2=[]
    for e in (0,1):
        N=recruitment(per[e,b],nms,caps[b])
        for p,(a,mags) in enumerate(per[e,b]):
            if len(a)<2:continue
            dt=np.r_[np.nan,np.diff(a)*1000];valid=(dt>=IE[0])&(dt<IE[-1]);ix0=np.arange(len(a))
            first=np.maximum.accumulate(np.where(np.r_[True,np.diff(a)>.025],ix0,0));persist=a-a[first]
            off=4 if p%2==0 else -4;bb=b+off
            if not 0<=bb<64:bb=b-off
            v=min(caps[bb]-1,int((p+.5)*caps[bb]/caps[b]))
            for te,tb,tk in [(1-e,b,p),(e,bb,v),(1-e,bb,v)]:
                ix,lag=mutual(a,per[te,tb][tk][0]);ok=valid[ix];ix=ix[ok];lag=lag[ok]
                if not len(ix):continue
                wi=np.floor(a[ix]/W).astype(int);full=(wi>=0)&(wi<nw);allrows+=int(full.sum())
                use=full&active[np.clip(wi,0,nw-1)];ix=ix[use];lag=lag[use]
                if not len(ix):continue
                A=np.column_stack((np.full(len(ix),b,np.uint8),np.clip(np.searchsorted(IE,dt[ix],side="right")-1,0,63).astype(np.uint8),binlin(lag,-1,1),binlin(mags[ix],0,1),binlin(N[np.clip(np.floor(a[ix]*1000).astype(int),0,nms-1)],0,1),binlin(persist[ix],0,.7)))//2
                AA.append(A);TT.append(np.floor(a[ix]*1000).astype(np.int64).clip(0,nms-1))
                OR1.append(np.full(len(ix),(base[b]+p)*2+e,np.int64));OR2.append(np.full(len(ix),(base[tb]+tk)*2+te,np.int64))
    if not AA:continue
    A=np.concatenate(AA);T=np.concatenate(TT);O1=np.concatenate(OR1);O2=np.concatenate(OR2);active_rows+=len(A)
    for q in Q:
        ids={u:labs[q,u][tuple(A[:,j] for j in TRIS[u])] for u in MAPS}
        cv=np.sum(np.stack([ids[u]>0 for u in MAPS]),axis=0);cover[q]+=np.bincount(cv,minlength=5)
        for u in MAPS:
            x=ids[u];marg[q,u]+=np.bincount(x,minlength=sizes[q,u]+1)
            if q==.75:
                keep=x>0
                # actual distinct cochlear origin IDs, with ear, for both members of each pair.
                keys=np.unique(np.r_[x[keep].astype(np.int64)*orig_total+O1[keep],x[keep].astype(np.int64)*orig_total+O2[keep]])
                struct[u].update(map(int,keys))
                ix=T*(sizes[q,u]+1)+x
                temporal[u]+=np.bincount(ix,minlength=nms*(sizes[q,u]+1)).reshape(nms,sizes[q,u]+1)
        for u,v in PAIRS:
            k=sizes[q,v]+1
            vflat=ids[u].astype(np.int64)*k+ids[v]
            matrix[q,u,v]+=np.bincount(vflat,minlength=(sizes[q,u]+1)*k).reshape(sizes[q,u]+1,k)
    if b%8==0:print(NAME,"band",b,"rows",allrows,"active",active_rows,flush=True)
assert allrows==meta["relacoes_janelas_completas"],(allrows,meta["relacoes_janelas_completas"])
assert all(int(cover[q].sum())==active_rows for q in Q)
# each candidate's exact event set similarity; complete-link grouping (never merge candidates
# from the same organization). Sensitivity thresholds are analytical, not rules for Uint identity.
def jacc(q,u,i,v,j):
    if u==v:return 1. if i==j else 0.
    if (u,v) in PAIRS:inter=int(matrix[q,u,v][i,j])
    else:inter=int(matrix[q,v,u][j,i])
    a=int(marg[q,u][i]);b=int(marg[q,v][j]);den=a+b-inter
    return inter/den if den else 0.
def matching(q,threshold):
    g=[[(u,i)] for u in MAPS for i in range(1,sizes[q,u]+1) if marg[q,u][i]>0]
    lut={p:k for k,gg in enumerate(g) for p in gg};edges=[]
    for u,v in PAIRS:
        C=matrix[q,u,v]
        ii,jj=np.nonzero(C[1:,1:]);ii+=1;jj+=1
        for i,j in zip(ii,jj):
            value=jacc(q,u,int(i),v,int(j))
            if value>=threshold:edges.append((value,(u,int(i)),(v,int(j))))
    for score,p,r in sorted(edges,reverse=True):
        a=lut[p];b=lut[r]
        if a==b:continue
        # all cross pairs must meet threshold, and distinct maps only
        if any(u==v or jacc(q,u,i,v,j)<threshold for u,i in g[a] for v,j in g[b]):continue
        for y in g[b]:g[a].append(y);lut[y]=a
        g[b]=[]
    groups=[x for x in g if x]
    return {"limiar_jaccard":threshold,"isoladas":len(lut),"uniao_candidatas":len(groups),"redundancia":len(lut)-len(groups),"grupos_multi":[x for x in groups if len(x)>1]}
origsets={}
for u in MAPS:
    arr=[set() for _ in range(sizes[.75,u]+1)]
    for k in struct[u]:i,o=divmod(k,orig_total);arr[i].add(o)
    origsets[u]=arr
tables=[]
for q in Q:
    t=[]
    for u,v in PAIRS:
        C=matrix[q,u,v];assert np.array_equal(C.sum(axis=1),marg[q,u]);assert np.array_equal(C.sum(axis=0),marg[q,v])
        # evaluate every cluster pair with common identical directed observation
        both=int(C[1:,1:].sum());a=int(marg[q,u][1:].sum());b=int(marg[q,v][1:].sum())
        rows=[]
        for i in range(1,sizes[q,u]+1):
            for j in range(1,sizes[q,v]+1):
                same=int(C[i,j]);aa=int(marg[q,u][i]);bb=int(marg[q,v][j])
                if not aa or not bb:continue
                score=jacc(q,u,i,v,j)
                item={"a":i,"b":j,"inter":same,"jaccard_evento":score,"contencao_menor":same/min(aa,bb)}
                if q==.75:
                    s1=origsets[u][i];s2=origsets[v][j];union=s1|s2
                    t1=temporal[u][:,i]>0;t2=temporal[v][:,j]>0
                    item.update({"jaccard_origens":len(s1&s2)/max(1,len(union)),"origens_a":len(s1),"origens_b":len(s2),"origens_novas_b":len(s2-s1),"jaccard_tempo_1ms":int(np.count_nonzero(t1&t2))/max(1,int(np.count_nonzero(t1|t2)))})
                rows.append(item)
        rows.sort(key=lambda r:(r["jaccard_evento"],r["inter"]),reverse=True)
        t.append({"mapas":[u,v],"inter_eventos":both,"uniao_eventos":a+b-both,"jaccard_cobertura":both/max(1,a+b-both),"melhores_pares":rows[:20],"n_pares":len(rows),"n_pares_jaccard_080":sum(r["jaccard_evento"]>=.8 for r in rows),"n_pares_jaccard_090":sum(r["jaccard_evento"]>=.9 for r in rows),"n_pares_jaccard_100":sum(r["jaccard_evento"]==1 for r in rows)})
    ss={"quantil":q,"clusters":{u:sizes[q,u] for u in MAPS},"clusters_com_observacoes":{u:int(np.count_nonzero(marg[q,u][1:])) for u in MAPS},"cobertura_por_numero_mapas":cover[q].tolist(),"eventos_cobertos_por_mapa":{u:int(marg[q,u][1:].sum()) for u in MAPS},"pares":t,"uniao":[matching(q,x) for x in (1.,.95,.9,.8,.7,.5)]}
    tables.append(ss)
out=H/f"resultado-{NAME}.json"
info={"status":"sondagem observacional sobre relações dirigidas da V18; clusters não são Uints","obra":NAME,"fonte_run":52558515030,"hash_stim":meta["hash_stim"],"mapas":MAPS,"relacoes_janelas_completas":allrows,"relacoes_janelas_ativas":active_rows,"resultados":tables,"metodo":"campos acumulados das janelas ativas de 250ms; 32 bins, Gaussian sigma1, watershed em regiões acima de quantis 0.60/0.75/0.90; mesma relação dirigida atravessa até 4 mapas; sem agrupamento causal. Jaccard de conjunto de observações dirigidas e exata identidade de linha; coatividade em bin de 1ms não implica relação ou disparo. União hipotética complete-link não aplica regra de constituição. Eixos analíticos não são dimensões físicas de Sdom."}
out.write_text(json.dumps(info,ensure_ascii=False,indent=2)+"\n")
print("RESUMO",json.dumps({"obra":NAME,"rows":active_rows,"quantis":[{k:v for k,v in r.items() if k!="pares"} for r in tables]},ensure_ascii=False),flush=True)
