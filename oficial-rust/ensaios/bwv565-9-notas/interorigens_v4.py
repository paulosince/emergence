"""Terceiro eixo generalizado do cubo mágico: defasagem entre origens.
Os dados são a V18 já executada, sem nova transdução. Pareamentos são de
um observador, não conexões ou Uints do Sdom. Não é busca exaustiva de
todos os pares: o conjunto de candidatos é fixado sem inspecionar notas.
"""
import json,pathlib,time
import numpy as np
from scipy.ndimage import gaussian_filter,label,find_objects
from skimage.feature import peak_local_max
from skimage.segmentation import watershed
from skimage.measure import marching_cubes
import plotly.graph_objects as go
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
H=pathlib.Path(__file__).resolve().parent
inp=H/"resultado-v4"; out=H/"analise-interorigens-v4";out.mkdir(exist_ok=True)
meta=json.loads((inp/"incidencias.json").read_text())
spec=json.loads((H/"estimulo-v4.json").read_text())
prev=json.loads((H/"analise-v4/comparacao-notas.json").read_text())
assert meta["stim_sha256"]==spec["sha256"]["estereo"]
NB,NI,ND=64,400,80;DI=.1;DL=.025;LIM=1.
# Amostra determinística por distância de banda: adjacente, local,
# intermediária e longa, nos dois ouvidos. Para cada faixa-alvo,
# posição relativa do índice de ponto em sua faixa (limiares ordenados).
OFFSETS=(1,4,12,24)
caps=meta["capacidade_por_faixa"]
starts=np.array([e["inicio_s"] for e in spec["eventos"]]); ends=starts+np.array([e["duracao_s"] for e in spec["eventos"]])
def note_id(t):
    q=np.searchsorted(starts,t,side="right")-1
    return np.where((q>=0)&(t<ends[np.clip(q,0,8)]),q,9)
def nearest(a,b):
    j=np.searchsorted(b,a);lo=np.maximum(0,j-1);hi=np.minimum(len(b)-1,j)
    return np.where(abs(a-b[lo])<=abs(a-b[hi]),lo,hi)
def mutually(a,b):
    if not len(a) or not len(b):return np.empty(0,np.int64),np.empty(0)
    j=nearest(a,b); rev=nearest(b,a)
    ix=np.flatnonzero(rev[j]==np.arange(len(a)))
    lag=(b[j[ix]]-a[ix])*1000
    valid=abs(lag)<=LIM
    return ix[valid],lag[valid]
data={}
for e,name in enumerate(("esq","dir")):
    for b in range(NB):
        z=np.load(inp/name/f"faixa-{b:02d}.npz")
        t=z["t"];k=z["k"];order=np.lexsort((t,k));t=t[order];k=k[order]
        cuts=np.searchsorted(k,np.arange(caps[b]+1))
        data[e,b]=[t[cuts[p]:cuts[p+1]] for p in range(caps[b])]
modes=("binaural_original","intra_mesma_faixa","intra_entre_faixas","inter_entre_faixas","misto","misto_mesma_amostra")
support={name:np.zeros((NB,NI,ND),np.uint32) for name in modes}
windows={name:np.zeros((10,NB,NI,ND),np.uint16) for name in modes}
relations={name:0 for name in modes}
anchors={name:0 for name in modes}
raw_count=np.zeros((NB,NI,ND),np.uint32)
by_offset={f"{cat}:{off}":0 for cat in ("intra","inter") for off in OFFSETS}
by_offset.update({"intra:0":0,"inter:0":0})
raw_total=0
for b in range(NB):
    pending={}
    for e in (0,1):
        for p,a in enumerate(data[e,b]):
            raw_total+=len(a)
            if len(a)<2:continue
            dt=np.full(len(a),np.nan);dt[1:]=np.diff(a)*1000
            valid=(dt>0)&(dt<NI*DI)
            ni=np.zeros(len(a),int);ni[valid]=np.floor(dt[valid]/DI).astype(int)
            note=note_id(a)
            # Binaural original reproduz convenção D−E (mesmo sinal
            # nos dois lados) e o mapa anterior exatamente.
            ix,lag=mutually(a,data[1-e,b][p])
            ix,lag=ix[valid[ix]],lag[valid[ix]]
            base_mask=np.zeros(len(a),bool);base_mask[ix]=True
            groups={name:[] for name in modes}
            groups["binaural_original"].append((ix,lag if e==0 else -lag))
            groups["misto"].append((ix,lag))
            by_offset["inter:0"]+=len(ix)
            # Distintas origens na mesma faixa e ouvido: vizinhos
            # na ordem dos limiares V18, sem alegar vizinhança física.
            for q in (p-1,p+1):
                if 0<=q<caps[b]:
                    u,d=mutually(a,data[e,b][q]);u,d=u[valid[u]],d[valid[u]]
                    groups["intra_mesma_faixa"].append((u,d));groups["misto"].append((u,d))
                    by_offset["intra:0"]+=len(u)
            for off in OFFSETS:
                for target_b in (b-off,b+off):
                    if not 0<=target_b<NB:continue
                    q=min(caps[target_b]-1,int((p+.5)*caps[target_b]/caps[b]))
                    for target_e in (e,1-e):
                        u,d=mutually(a,data[target_e,target_b][q])
                        good=valid[u];u,d=u[good],d[good]
                        cat="intra" if target_e==e else "inter"
                        groups[cat+"_entre_faixas"].append((u,d));groups["misto"].append((u,d))
                        by_offset[cat+":"+str(off)]+=len(u)
            groups["misto_mesma_amostra"]=[(u[base_mask[u]],d[base_mask[u]]) for u,d in groups["misto"]]
            for mode,pieces in groups.items():
                if not pieces:continue
                u=np.concatenate([x[0] for x in pieces]); d=np.concatenate([x[1] for x in pieces])
                if not len(u):continue
                z=np.clip(np.floor((d+LIM)/DL).astype(int),0,ND-1)
                cell=ni[u]*ND+z
                # Cada origem, identificada por ouvido, faixa e ponto,
                # contribui uma vez por voxel; não contar recidivas como
                # novas origens. Para reproduce a referência anterior,
                # as duas orelhas eram uma mesma família índice/faixa:
                # corrigimos abaixo por união binária por família.
                # Aqui apenas registrar temporariamente por orelha.
                cells=np.unique(cell)
                keys=np.unique(note[u]*NI*ND+cell)
                idx=(e,b,p)
                # a união por família e por faixa ocorre por máscaras do
                # ponto em ambas as orelhas; manter conjuntos até terminar
                # o par de orelhas, em dicionário por faixa e índice.
                if e==0:
                    pending[mode,p]=(cells,keys)
                else:
                    older=pending.pop((mode,p),None)
                    if older is not None:
                        cells=np.union1d(cells,older[0]);keys=np.union1d(keys,older[1])
                    np.add.at(support[mode][b].ravel(),cells,1)
                    jj=keys//(NI*ND);cc=keys%(NI*ND)
                    np.add.at(windows[mode][:,b,:,:],(jj,cc//ND,cc%ND),1)
                relations[mode]+=len(u);anchors[mode]+=len(np.unique(u))
                if mode=="misto":np.add.at(raw_count[b].ravel(),cell,1)
    # Erros de apoio unilateral não devem descartar origens que não
    # produziram qualquer relação no outro ouvido.
    for (mode,p),(cells,keys) in pending.items():
        np.add.at(support[mode][b].ravel(),cells,1)
        jj=keys//(NI*ND);cc=keys%(NI*ND)
        np.add.at(windows[mode][:,b,:,:],(jj,cc//ND,cc%ND),1)
    pending.clear()
    print("faixa",b+1,"relações",relations["misto"],flush=True)
assert raw_total==20744175
assert relations["binaural_original"]==7216490
assert anchors["misto_mesma_amostra"]==anchors["binaural_original"]
notes=["1 Lá","2 Sol","3 Lá","4 Sol","5 Fá","6 Mi","7 Ré","8 Dó#","9 Ré"]
same=[(0,2),(1,3),(6,8)]
diff=[(i,j) for i in range(9) for j in range(i+1,9) if (i,j) not in same]
def compare(A):
    a=A[:9].reshape(9,-1);occ=a>0
    norm=a.astype(np.float64)/np.maximum(a.sum(axis=1,keepdims=True),1)
    v=np.empty((9,9))
    for i in range(9):
        for j in range(9):v[i,j]=np.minimum(norm[i],norm[j]).sum()
    common=occ.sum(axis=0);s=float(np.mean([v[i,j] for i,j in same]));d=float(np.mean([v[i,j] for i,j in diff]))
    return {"mesma_altura":s,"alturas_diferentes":d,"dif_pp":100*(s-d),"matriz":v.tolist(),
      "repeticoes":[{"par":[notes[i],notes[j]],"sobreposicao":float(v[i,j])} for i,j in same],
      "voxeis_notas":int(np.count_nonzero(common)),"voxeis_pelo_menos_2":int(np.count_nonzero(common>=2)),"voxeis_9":int(np.count_nonzero(common==9))}
stats={n:compare(windows[n]) for n in modes}
assert np.max(abs(np.asarray(stats["binaural_original"]["matriz"])-np.asarray(prev["comparacoes"]["3d"]["sobreposicao_normalizada"])))<1e-10
# Clusters para a combinação interorigens mista. A mesma definição
# de densidade, voxelização e extração da análise anterior.
density=gaussian_filter(support["misto"].astype(np.float32),sigma=(.65,1.,1.))
positive=density[support["misto"]>0];threshold=float(np.quantile(positive,.75))
mask=(density>=threshold)&(density>0)
peaks=peak_local_max(density,min_distance=3,threshold_abs=threshold,labels=mask,exclude_border=False)
markers=np.zeros(density.shape,np.int32)
for i,p in enumerate(peaks,1):markers[tuple(p)]=i
cc,ncc=label(mask);seeded=set(cc[tuple(peaks.T)].tolist()) if len(peaks) else set();extra=[]
for i,sl in enumerate(find_objects(cc),1):
    if i not in seeded:
        cut=np.where(cc[sl]==i,density[sl],-1)
        p=np.array(np.unravel_index(cut.argmax(),cut.shape))+np.array([s.start for s in sl]);extra.append(p);markers[tuple(p)]=len(peaks)+len(extra)
if extra:peaks=np.concatenate([peaks,np.array(extra)],axis=0)
labs=watershed(-density,markers,mask=mask);slices=find_objects(labs)
coverage=(windows["misto"][:9]>0).sum(axis=0);rows=[]
for i,sl in enumerate(slices,1):
    if sl is None:continue
    m=labs[sl]==i;p=peaks[i-1]
    rows.append({"id":i,"voxeis":int(m.sum()),"suporte_soma":int(support["misto"][sl][m].sum()),
      "relacoes":int(raw_count[sl][m].sum()),"pico":[int(p[0]+1),(p[1]+.5)*DI,-LIM+(p[2]+.5)*DL],
      "densidade_max":float(density[tuple(p)]),"max_notas_mesmo_voxel":int(coverage[sl][m].max())})
rows.sort(key=lambda x:x["suporte_soma"],reverse=True)
report={"status":"exploratório observacional; não constituição do Sdom",
 "eixos":["região ERB da origem âncora","intervalo intraorigem (ms)","defasagem destino-âncora entre origens distintas (ms)"],
 "amostragem":"pares mútuos temporalmente mais próximos até ±1 ms; faixas alvo ±1,4,12,24 por posição relativa de índice ordenado de limiar, em cada ouvido; vizinhos ±1 ponto na mesma faixa e ouvido; original binaural faixa e índice iguais; identidade de família = faixa+índice como no ensaio anterior",
 "candidatos_faixas":OFFSETS,"total_inc_v18":raw_total,"controle_reproduz_original":True,
 "relacoes_por_modo":relations,"incidencias_ancora_distintas_por_modo":anchors,"relacoes_direcionais_por_distancia":by_offset,
 "resumo":stats,"volumes_misto":len(rows),"limiar_densidade":threshold,"clusters_misto":rows}
(out/"interorigens.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
np.savez_compressed(out/"volumes-interorigens.npz",densidade=density,componentes=labs,relacoes=raw_count,**{"suporte_"+k:v for k,v in support.items()},**{"janelas_"+k:v for k,v in windows.items()})
fig=go.Figure()
static=plt.figure(figsize=(15,9),facecolor="#091321");ax=static.add_subplot(111,projection="3d",facecolor="#091321")
for rank,row in enumerate(rows[:16],1):
    sl=slices[row["id"]-1];v=np.where(labs[sl]==row["id"],density[sl],0);padded=np.pad(v,1);shift=np.array([s.start for s in sl])-1
    for level,opacity,col in zip((.32,.60,.84),(.14,.36,.85),("#246fad","#21cfcb","#dcfff8")):
        h=max(threshold*.97,level*row["densidade_max"])
        if not 0<h<padded.max():continue
        verts,faces,_,_=marching_cubes(padded,h);a=verts+shift
        a[:,0]+=1;a[:,1]=(a[:,1]+.5)*DI;a[:,2]=-LIM+(a[:,2]+.5)*DL
        fig.add_trace(go.Mesh3d(x=a[:,0],y=a[:,1],z=a[:,2],i=faces[:,0],j=faces[:,1],k=faces[:,2],color=col,opacity=opacity,
          legendgroup=str(rank),name=f"Grupo {rank}",showlegend=(level==.60),hovertemplate=f"Grupo {rank}<br>Faixa %{{x:.1f}}<br>Intervalo %{{y:.2f}} ms<br>Defasagem %{{z:.3f}} ms<extra></extra>"))
        if level in (.32,.84):ax.add_collection3d(Poly3DCollection(a[faces],facecolor=col,edgecolor="none",alpha=opacity))
    ax.scatter(*row["pico"],color="#e5fffd",s=10)
fig.update_layout(title="Cubo mágico | Região · intervalo intraorigem · defasagem interorigens",template="plotly_dark",paper_bgcolor="#091321",
 scene=dict(xaxis_title="Região coclear (faixa ERB)",yaxis_title="Intervalo intraorigem (ms)",zaxis_title="Defasagem interorigens (ms)",aspectmode="manual",aspectratio=dict(x=1.2,y=1.2,z=.9)),margin=dict(l=0,r=0,t=60,b=0))
fig.write_html(out/"interorigens-3d.html",include_plotlyjs=True)
ax.set_xlim(1,64);ax.set_ylim(0,min(40,max(r["pico"][1] for r in rows[:16])+5));ax.set_zlim(-1,1)
for a in (ax.xaxis,ax.yaxis,ax.zaxis):a.pane.set_facecolor((.04,.08,.13,1));a.pane.set_edgecolor("#335069")
ax.tick_params(colors="#b1c6d6");ax.set_xlabel("Região coclear",color="white");ax.set_ylabel("Intervalo intraorigem (ms)",color="white");ax.set_zlabel("Defasagem interorigens (ms)",color="white");ax.view_init(25,-58)
static.suptitle("Cubo mágico | Convergências interorigens",color="white",fontsize=22)
static.text(.5,.04,f"{anchors['misto']:,} incidências-âncora distintas · {relations['misto']:,} relações dirigidas · {len(rows)} volumes\n16 volumes de maior suporte; coordenadas do observador, não anatomia de Uint.",ha="center",color="#a8c9d8",fontsize=12)
static.savefig(out/"interorigens-3d.png",dpi=150,facecolor=static.get_facecolor(),bbox_inches="tight")
# Comparação direta dos mesmos eventos-âncora onde possível.
fig2,ax2=plt.subplots(figsize=(12,6),facecolor="#091321");ax2.set_facecolor("#102131")
x=np.arange(len(modes));ax2.bar(x-.18,[100*stats[n]["mesma_altura"] for n in modes],.36,label="Mesma altura",color="#09b7c8")
ax2.bar(x+.18,[100*stats[n]["alturas_diferentes"] for n in modes],.36,label="Alturas diferentes",color="#a48aca")
ax2.set_xticks(x,["Binaural\noriginal","Intra\nmesma faixa","Intra\nentre faixas","Inter\nentre faixas","Misto\ntodos","Misto\nmesmas âncoras"],color="white")
ax2.tick_params(colors="white");ax2.set_ylabel("Sobreposição normalizada (%)",color="white");ax2.legend(facecolor="#102131",labelcolor="white")
fig2.suptitle("O que muda ao ampliar o terceiro eixo?",color="white",fontsize=20)
fig2.text(.5,.025,"Somente a primeira e a última barras* usam a mesma amostra de incidências-âncora. Relações podem ser múltiplas.",ha="center",color="#a8c9d8")
fig2.savefig(out/"comparacao-interorigens.png",dpi=150,facecolor=fig2.get_facecolor(),bbox_inches="tight")
print(json.dumps({k:v for k,v in report.items() if k!="clusters_misto"},ensure_ascii=False),flush=True)
