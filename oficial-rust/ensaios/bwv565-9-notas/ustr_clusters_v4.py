"""Exercício Ustr: restrição estrutural no espaço de características.
Não é motor PCRT, nem física/anatomia Sdom. Distância: cubo normalizado
das três dimensões do observador. Unidades, raios e sementes são sondagem
paramétrica não biológica. Ustr é criada antes da Uint candidata.
"""
import json,pathlib
import numpy as np
from scipy.ndimage import distance_transform_edt,label,find_objects
from scipy.spatial import cKDTree
from skimage.feature import peak_local_max
from skimage.segmentation import watershed
from skimage.measure import marching_cubes
import plotly.graph_objects as go
from plotly.subplots import make_subplots
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
H=pathlib.Path(__file__).resolve().parent
inp=H/"analise-interorigens-v4";out=H/"analise-ustr-v4";out.mkdir(exist_ok=True)
z=np.load(inp/"volumes-interorigens.npz")
density=z["densidade"];stored=z["componentes"];raw=z["relacoes"];support=z["suporte_misto"];notes=z["janelas_misto"][:9]
shape=density.shape;dims=np.array(shape,dtype=float);sampling=tuple(1/dims)
threshold=float(np.quantile(density[support>0],.75))
mask=(density>=threshold)&(density>0)
cc,ncc=label(mask);cc_slices=find_objects(cc)
def candidates():
    peaks=peak_local_max(density,min_distance=3,threshold_abs=threshold,labels=mask,exclude_border=False)
    seeded=set(cc[tuple(peaks.T)].tolist()) if len(peaks) else set();extra=[]
    for i,sl in enumerate(cc_slices,1):
        if i in seeded:continue
        cut=np.where(cc[sl]==i,density[sl],-1)
        p=np.array(np.unravel_index(cut.argmax(),cut.shape))+np.array([s.start for s in sl])
        extra.append(p)
    if extra:peaks=np.concatenate([peaks,np.array(extra)],axis=0)
    return peaks
def coords(p):return (np.asarray(p)+.5)/dims
def partition(peaks,mask_in):
    mark=np.zeros(shape,np.int32)
    for i,p in enumerate(peaks,1):mark[tuple(p)]=i
    if not len(peaks):return mark
    return watershed(-density,mark,mask=mask_in)
base_cand=candidates()
base=partition(base_cand,mask)
assert np.array_equal(base,stored), "controle deve reproduzir a segmentação anterior"
base_n=len(base_cand);base_rel=int(raw[base>0].sum());total_rel=int(raw.sum())
same=[(0,2),(1,3),(6,8)]
diff=[(i,j) for i in range(9) for j in range(i+1,9) if (i,j) not in same]
def measure(labs):
    a=np.ravel(labs);n=int(a.max());v=np.zeros((9,n+1),float)
    for i in range(9):v[i]=np.bincount(a,weights=notes[i].ravel(),minlength=n+1)
    totals=v.sum(axis=1);kept=v[:,1:].sum(axis=1)
    norm=v[:,1:]/np.maximum(kept[:,None],1)
    def sim(i,j):return float(np.minimum(norm[i],norm[j]).sum())
    s=float(np.mean([sim(i,j) for i,j in same]));d=float(np.mean([sim(i,j) for i,j in diff]))
    used=labs>0
    # Melhor rótulo correspondente de cada volume de referência, ponderado
    # pelo número de voxels originais; zero nos voxels não cobertos.
    common=used&(base>0)
    keys=(base[common].astype(np.int64)*(n+1)+labs[common]).ravel()
    u,c=np.unique(keys,return_counts=True)
    best=np.zeros(base_n+1,np.int64)
    if len(u):np.maximum.at(best,u//(n+1),c)
    return {"clusters":int(np.unique(labs[used]).size),"voxeis":int(used.sum()),"relacoes":int(raw[used].sum()),
      "fracao_relacoes_baseline":float(raw[used].sum()/base_rel),
      "fracao_voxeis_baseline":float(common.sum()/mask.sum()),
      "retencao_grupos_baseline":int(np.count_nonzero(best)),
      "concordancia_particao_baseline":float(best.sum()/mask.sum()),
      "mesma_altura":s,"alturas_diferentes":d,"dif_pp":100*(s-d),
      "suporte_janelas_retido":float(kept.sum()/max(1,totals.sum())),
      "mesma_por_par":[sim(i,j) for i,j in same]}
base_metrics=measure(base)
def nearby(points,r):
    seedmask=np.ones(shape,bool);seedmask[tuple(points.T)]=False
    return distance_transform_edt(seedmask,sampling=sampling)<=r
def add_support_points(points,cand,r):
    # Nascimento estrutural primeiro. A ordem é observacional (maior
    # densidade primeiro), sem informações sobre altura ou identidade.
    grown=[];initial=coords(points)
    tree=cKDTree(initial)
    for p in sorted(cand,key=lambda p:float(density[tuple(p)]),reverse=True):
        loc=coords(p)
        if tree.query(loc)[0]>r and (not grown or np.min(np.linalg.norm(coords(np.array(grown))-loc,axis=1))>r):
            grown.append(p.copy())
    if grown:return np.vstack([points,np.array(grown)]),np.array(grown)
    return points,np.empty((0,3),int)
def seeds_supported(cand,near,territory=False):
    active=cand[near[tuple(cand.T)]]
    domain=mask&near if territory else mask
    components,n=label(domain)
    present=set(components[tuple(active.T)].tolist()) if len(active) else set()
    extra=[]
    # Where a region has support away from its original peak, a secondary
    # center may be born at the strongest supported point. No seed in a
    # component lacking any accessible structural unit.
    for i,sl in enumerate(find_objects(components),1):
        if i in present:continue
        ok=(components[sl]==i)&near[sl]
        if not ok.any():continue
        cut=np.where(ok,density[sl],-1)
        q=np.array(np.unravel_index(cut.argmax(),cut.shape))+np.array([s.start for s in sl])
        extra.append(q)
    if extra:active=np.vstack([active,np.array(extra)])
    return active,domain,len(extra)
def seed_metrics(peaks,ustr,ninitial,r):
    if not len(peaks):return {"ustr_usadas":0,"ustr_iniciais_usadas":0,"ustr_novas_usadas":0,"max_centros_por_ustr":0,"distancia_centro_ustr_max":None}
    dist,idx=cKDTree(coords(ustr)).query(coords(peaks));assert float(dist.max())<=r+1e-12
    count=np.bincount(idx,minlength=len(ustr))
    return {"ustr_usadas":int(np.count_nonzero(count)),"ustr_iniciais_usadas":int(np.count_nonzero(count[:ninitial])),
      "ustr_novas_usadas":int(np.count_nonzero(count[ninitial:])),"max_centros_por_ustr":int(count.max()),"distancia_centro_ustr_max":float(dist.max())}
conditions=[(256,.06),(1024,.06),(4096,.06),(1024,.04),(1024,.08)]
seeds=(18,29,43)
rows=[]; representative=None
for N,r in conditions:
    for seed in seeds:
        # Semeadura uniforme sem reposição no cubo observacional,
        # independente da densidade e dos rótulos.
        rng=np.random.default_rng(seed);ids=rng.choice(np.prod(shape),N,replace=False)
        initial=np.column_stack(np.unravel_index(ids,shape))
        near0=nearby(initial,r)
        cand=candidates() # nenhum cluster experimental existe até aqui
        original_supported=int(near0[tuple(cand.T)].sum())
        enlarged,new=add_support_points(initial,cand,r)
        near1=nearby(enlarged,r)
        assert near1[tuple(cand.T)].all()
        for mode,near,ustr,territory in (
            ("inicial_centros",near0,initial,False),
            ("adaptativa_centros",near1,enlarged,False),
            ("inicial_territorio",near0,initial,True),
            ("adaptativa_territorio",near1,enlarged,True)):
            pk,domain,shifted=seeds_supported(cand,near,territory)
            labs=partition(pk,domain)
            row={"N":N,"raio":r,"semente":seed,"modo":mode,"ustr_novas":len(new) if mode.startswith("adaptativa") else 0,
              "picos_originais_com_suporte_inicial":original_supported,"centros_secundarios":shifted,**measure(labs),**seed_metrics(pk,ustr,N,r)}
            rows.append(row)
            if N==1024 and abs(r-.06)<1e-12 and seed==18:
                if representative is None:representative={}
                representative[mode]={"labs":labs.copy(),"peaks":pk.copy(),"ustr":ustr.copy(),"new":new.copy() if mode.startswith("adaptativa") else np.empty((0,3),int),"row":row}
            # Gate-only, after unrestricted structural births, exactly
            # restores the candidate set and spatial partition.
            if mode=="adaptativa_centros":assert np.array_equal(labs,base)
        print("N",N,"r",r,"semente",seed,"picos sustentados",original_supported,"nascimentos Ustr",len(new),flush=True)
summary=[]
for N,r in conditions:
    for mode in ("inicial_centros","adaptativa_centros","inicial_territorio","adaptativa_territorio"):
        rr=[x for x in rows if x["N"]==N and x["raio"]==r and x["modo"]==mode]
        keys=["ustr_novas","picos_originais_com_suporte_inicial","clusters","fracao_relacoes_baseline","fracao_voxeis_baseline","concordancia_particao_baseline","mesma_altura","alturas_diferentes","dif_pp","ustr_usadas","max_centros_por_ustr","centros_secundarios"]
        summary.append({"N":N,"raio":r,"modo":mode,**{k:{"media":float(np.mean([v[k] for v in rr])),"min":float(np.min([v[k] for v in rr])),"max":float(np.max([v[k] for v in rr]))} for k in keys}})
report={"status":"sondagem observacional; Ustr aqui é restrição de disponibilidade, não simulação real de PCRT","controle_reproduz_339":True,"metricas_baseline":base_metrics,"relacoes_todas":total_rel,
 "metrica_distancia":"euclidiana em coordenadas normalizadas de 0 a 1 em cada eixo; raios e N são escolhas de sensibilidade, não medidas anatômicas",
 "regra_centros":"permite criação de Uint candidata se existe Ustr dentro do raio; cluster pode se estender ao redor do centro além desse raio",
 "regra_territorio":"hipótese EXTRA: toda a região do cluster também fica restrita ao alcance de Ustr; não se presume que PCRT exija isso",
 "regra_nascimento":"se pico da densidade sem Ustr no raio, cria Ustr nesse local antes de permitir o centro; em ordem decrescente de densidade para o exercício",
 "observacao":"sem cronologia de incidências, integração real, magnitude e crescimento; os escores são de agregados do observador",
 "execucoes":rows,"resumo":summary}
(out/"ustr-resultados.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
np.savez_compressed(out/"ustr-representante.npz",base=base,**{f"labels_{k}":v["labs"] for k,v in representative.items()},**{f"ustr_{k}":v["ustr"] for k,v in representative.items()})
# Comparativo visual de três estados da regra de proximidade.
fig=make_subplots(rows=1,cols=3,specs=[[{"type":"scene"}]*3],subplot_titles=("Livre","Ustr iniciais","Ustr adaptativas"))
def axis(v):
    a=np.array(v,dtype=float);a[:,0]+=1;a[:,1]=(a[:,1]+.5)*.1;a[:,2]=-1+(a[:,2]+.5)*.025;return a
def add_model(fig,col,labs,peaks,title,ustr=None,new=None):
    all_sl=find_objects(labs)
    ids=[(i,int(support[sl][labs[sl]==i].sum())) for i,sl in enumerate(all_sl,1) if sl is not None]
    for i,_ in sorted(ids,key=lambda x:x[1],reverse=True)[:12]:
        sl=all_sl[i-1];v=np.where(labs[sl]==i,density[sl],0);padded=np.pad(v,1)
        shift=np.array([s.start for s in sl])-1
        for level,op,color in ((.35,.20,"#127a9a"),(.80,.80,"#e0fff5")):
            h=max(threshold*.97,level*float(padded.max()))
            if not 0<h<padded.max():continue
            vs,fs,_,_=marching_cubes(padded,h);a=axis(vs+shift)
            fig.add_trace(go.Mesh3d(x=a[:,0],y=a[:,1],z=a[:,2],i=fs[:,0],j=fs[:,1],k=fs[:,2],color=color,opacity=op,showlegend=False,hoverinfo="skip"),row=1,col=col)
    p=axis(peaks)
    fig.add_trace(go.Scatter3d(x=p[:,0],y=p[:,1],z=p[:,2],mode="markers",marker=dict(size=2,color="#c0fff6"),name="Centros candidatos",showlegend=col==1),row=1,col=col)
    if ustr is not None:
        # Todos os pontos no mesmo domínio; unidades nascidas destacadas.
        q=axis(ustr[:1024])
        fig.add_trace(go.Scatter3d(x=q[:,0],y=q[:,1],z=q[:,2],mode="markers",marker=dict(size=2,color="#dda584",opacity=.25),name="Ustr iniciais",showlegend=col==2),row=1,col=col)
    if new is not None and len(new):
        q=axis(new)
        fig.add_trace(go.Scatter3d(x=q[:,0],y=q[:,1],z=q[:,2],mode="markers",marker=dict(size=4,color="#ffd33d"),name="Ustr novas",showlegend=True),row=1,col=col)
add_model(fig,1,base,base_cand,"Livre")
for col,mode in ((2,"inicial_centros"),(3,"adaptativa_centros")):
    a=representative[mode];add_model(fig,col,a["labs"],a["peaks"],mode,a["ustr"],a["new"])
for key in ("scene","scene2","scene3"):
    fig.layout[key].update(xaxis_title="Faixa ERB",yaxis_title="Intervalo (ms)",zaxis_title="Defasagem (ms)",xaxis_range=[1,64],yaxis_range=[0,12],zaxis_range=[-1,1])
fig.update_layout(title="Ustr: a disponibilidade estrutural condiciona o nascimento de centros",template="plotly_dark",paper_bgcolor="#091321",margin=dict(l=0,r=0,t=80,b=0),legend=dict(orientation="h",y=-.02))
fig.write_html(out/"ustr-comparacao-3d.html",include_plotlyjs=True)
fig2,axs=plt.subplots(1,2,figsize=(15,5.8),facecolor="#091321")
names=["256·6%","1024·6%","4096·6%","1024·4%","1024·8%"];x=np.arange(len(conditions))
colors=["#e6a16f","#6de0cd","#b59ee5","#3da0bf"]
labels=["Centros: iniciais","Centros: adaptativas","Território: iniciais","Território: adaptativas"]
for ax in axs:ax.set_facecolor("#102131");ax.tick_params(colors="white")
for i,mode in enumerate(("inicial_centros","adaptativa_centros","inicial_territorio","adaptativa_territorio")):
    a=[q for q in summary if q["modo"]==mode]
    for ax,key,scale in [(axs[0],"fracao_relacoes_baseline",100),(axs[1],"dif_pp",1)]:
        means=np.array([v[key]["media"]*scale for v in a]);lo=np.array([v[key]["min"]*scale for v in a]);hi=np.array([v[key]["max"]*scale for v in a])
        ax.errorbar(x+i*.035,means,yerr=[means-lo,hi-means],fmt="o-",color=colors[i],label=labels[i],capsize=3)
for ax in axs:ax.set_xticks(x,names,color="white");ax.set_xlabel("Ustr iniciais · raio no cubo normalizado",color="white")
axs[0].axhline(100,color="#dbe5ef",linestyle="--",linewidth=.8);axs[0].set_ylabel("Relações em clusters (% do controle)",color="white")
axs[1].axhline(base_metrics["dif_pp"],color="#dbe5ef",linestyle="--",linewidth=.8,label="Livre")
axs[1].set_ylabel("Diferença de sobreposição (p.p.)",color="white");axs[1].legend(facecolor="#102131",labelcolor="white",fontsize=8)
fig2.suptitle("Convergência e disponibilidade estrutural | 3 sementes por condição",color="white",fontsize=18)
fig2.tight_layout(rect=(0,0,1,.92));fig2.savefig(out/"ustr-comparacao.png",dpi=150,facecolor=fig2.get_facecolor())
print(json.dumps({"base":base_metrics,"resumo":summary},ensure_ascii=False),flush=True)
