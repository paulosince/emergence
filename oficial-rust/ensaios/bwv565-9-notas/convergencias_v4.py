"""Mapeamento observacional independente das saídas V18. Não altera Sdom.
Região = faixa ERB; intervalo = diferença entre duas incidências consecutivas
do mesmo ponto e ouvido; atraso = t_dir - t_esq em pares mútuos mais próximos,
mesma faixa e índice de ponto. Pareamento diagnóstico, não vínculo no sistema.
Nenhuma anotação musical participa da construção dos clusters.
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
HERE=pathlib.Path(__file__).resolve().parent
inp=HERE/"resultado-v4"
out=HERE/"analise-v4";out.mkdir(exist_ok=True)
meta=json.loads((inp/"incidencias.json").read_text())
spec=json.loads((HERE/"estimulo-v4.json").read_text())
assert meta["stim_sha256"]==spec["sha256"]["estereo"]
NB,NI,ND=64,400,80
DI,DL=.1,.025 # ms
MAX_LAG=1.0 # ms, critério de visualização não modelo; sensibilidade abaixo.
# Dois volumes: incidências e quantidade de origens distintas por voxel.
events=np.zeros((NB,NI,ND),np.uint32)
support=np.zeros_like(events)
by_note=np.zeros((10,NB,NI,ND),np.uint16)
counts=np.zeros(10,np.int64)
all_counts=np.zeros(10,np.int64)
pair_counts={k:0 for k in (.25,.5,1.,2.)}
raw_ear=np.zeros(2,np.int64)
matched_ear=np.zeros(2,np.int64)
excluded_interval=0; excluded_first=0; included=0
note_start=np.array([e["inicio_s"] for e in spec["eventos"]])
note_end=note_start+np.array([e["duracao_s"] for e in spec["eventos"]])
def note_id(t):
    q=np.searchsorted(note_start,t,side="right")-1
    valid=(q>=0)&(t<note_end[np.clip(q,0,8)])
    return np.where(valid,q,9)
def nearest(a,b):
    j=np.searchsorted(b,a)
    lo=np.maximum(0,j-1); hi=np.minimum(len(b)-1,j)
    return np.where(abs(a-b[lo])<=abs(a-b[hi]),lo,hi)
for b in range(NB):
    e=[]
    for ei,ear in enumerate(("esq","dir")):
        z=np.load(inp/ear/f"faixa-{b:02d}.npz")
        k=z["k"]; t=z["t"]
        order=np.lexsort((t,k)); t=t[order]; k=k[order]
        raw_ear[ei]+=len(t)
        all_counts+=np.bincount(note_id(t),minlength=10)
        bounds=np.searchsorted(k,np.arange(meta["capacidade_por_faixa"][b]+1))
        e.append((t,bounds))
    for p in range(meta["capacidade_por_faixa"][b]):
        l=e[0][0][e[0][1][p]:e[0][1][p+1]]
        r=e[1][0][e[1][1][p]:e[1][1][p+1]]
        if not len(l) or not len(r):continue
        j=nearest(l,r); inv=nearest(r,l)
        ii=np.flatnonzero(inv[j]==np.arange(len(l))); jj=j[ii]
        lag=(r[jj]-l[ii])*1000
        for lim in pair_counts: pair_counts[lim]+=int(np.count_nonzero(abs(lag)<=lim))
        ok=abs(lag)<=MAX_LAG; ii=ii[ok]; jj=jj[ok]; lag=lag[ok]
        matched_ear+=len(lag)
        if not len(lag): continue
        dd=np.clip(np.floor((lag+MAX_LAG)/DL).astype(int),0,ND-1)
        flat_all=[]; note_all=[]
        for a,ix in ((l,ii),(r,jj)):
            valid=ix>0
            excluded_first+=int(np.count_nonzero(~valid))
            nt=note_id(a[ix])
            interval=np.full(len(ix),np.nan)
            interval[valid]=(a[ix[valid]]-a[ix[valid]-1])*1000
            use=valid&(interval>0)&(interval<NI*DI)
            excluded_interval+=int(np.count_nonzero(valid&~use))
            ni=np.floor(interval[use]/DI).astype(int)
            cell=ni*ND+dd[use]
            np.add.at(events[b].ravel(),cell,1)
            counts+=np.bincount(nt[use],minlength=10)
            included+=len(cell)
            flat_all.append(cell)
            note_all.append(nt[use]*NI*ND+cell)
        u=np.unique(np.concatenate(flat_all)); np.add.at(support[b].ravel(),u,1)
        u=np.unique(np.concatenate(note_all))
        nidx=u//(NI*ND); cell=u%(NI*ND)
        np.add.at(by_note[:,b,:,:],(nidx,cell//ND,cell%ND),1)
    print("faixa",b,"incidências",int(raw_ear.sum()),"pares",pair_counts[1.],flush=True)
assert int(raw_ear.sum())==sum(x["total"] for x in meta["orelhas"].values())
assert included==int(events.sum())==int(counts.sum())
assert included+excluded_interval+excluded_first==int(matched_ear.sum())
# Densidade de origens, não simplesmente repetição de um mesmo ponto.
# Voxelização observacional explícita; suavização serve APENAS ao desenho e
# extração de volumes. Não representa posições físicas de Uints.
density=gaussian_filter(support.astype(np.float32),sigma=(.65,1.,1.))
occ=density[density>0]
if len(occ)==0: raise ValueError("Nenhum par com intervalos utilizáveis")
# Piso relativo à distribuição de voxels efetivamente ocupados, não
# número pré-fixado de grupos. Sensibilidade em três cortes de quantil.
positive=density[support>0]
threshold=float(np.quantile(positive,.75))
mask=(density>=threshold)&(density>0)
peaks=peak_local_max(density,min_distance=3,threshold_abs=threshold,labels=mask,exclude_border=False)
markers=np.zeros(density.shape,np.int32)
for i,p in enumerate(peaks,1):markers[tuple(p)]=i
# Componentes pequenos sem marcador merecem registro, não omissão silenciosa.
cc,ncc=label(mask)
seeded_ids=set(cc[tuple(peaks.T)].tolist()) if len(peaks) else set()
extra=[]
for i,sl in enumerate(find_objects(cc),1):
    if i in seeded_ids:continue
    cut=np.where(cc[sl]==i,density[sl],-1)
    p=np.array(np.unravel_index(cut.argmax(),cut.shape))+np.array([s.start for s in sl])
    extra.append(p)
    markers[tuple(p)]=len(peaks)+len(extra)
if extra:peaks=np.concatenate([peaks,np.array(extra)],axis=0)
labs=watershed(-density,markers,mask=mask)
coverage=(by_note[:9]>0).sum(axis=0)
rows=[]
for i,sl in enumerate(find_objects(labs),1):
    if sl is None:continue
    m=labs[sl]==i
    sup=support[sl][m]; ev=events[sl][m]
    peak=peaks[i-1]
    rows.append({"id":i,"voxels":int(m.sum()),"incidencias":int(ev.sum()),"origens_voxel_soma":int(sup.sum()),
      "pico_densidade":float(density[tuple(peak)]),"pico":[float(peak[0]+1),float((peak[1]+.5)*DI),float(-MAX_LAG+(peak[2]+.5)*DL)],
      "max_notas_mesmo_voxel":int(coverage[sl][m].max()),
      "notas_com_suporte":[int(x+1) for x in range(9) if (by_note[(x,)+sl][m]>0).any()]})
rows.sort(key=lambda r:r["origens_voxel_soma"],reverse=True)
np.savez_compressed(out/"volumes.npz",incidencias=events,origens=support,origens_por_janela=by_note,densidade=density,componentes=labs,faixas=np.arange(1,65),intervalos_ms=(np.arange(NI)+.5)*DI,atrasos_ms=-MAX_LAG+(np.arange(ND)+.5)*DL)
meta2={"status":"diagnóstico observacional; não é constituição de Uints","eixos":["faixa ERB 1–64","intervalo entre incidências do mesmo ponto (ms)","atraso dir-esq (ms)"],
 "bins":{"regiao":1,"intervalo_ms":DI,"atraso_ms":DL,"intervalo_max_ms":NI*DI,"atraso_max_ms":MAX_LAG},
 "eventos_v18_orelhas":raw_ear.tolist(),"pares_mutuos_janela_ms":{str(k):v for k,v in pair_counts.items()},
 "incidencias_pareadas":matched_ear.tolist(),"incidencias_no_volume":included,"sem_intervalo_anterior":excluded_first,"intervalo_fora_do_volume":excluded_interval,
 "incidencias_por_janela_nominal":all_counts.tolist(),"volume_por_janela_nominal":counts.tolist(),
 "observacao_janelas":"início/fim do ataque no arquivo fonte; caudas, pausas e fronteiras não demonstram qual nota causou um evento; a décima janela é o restante",
 "voxeis_ocupados":int(np.count_nonzero(events)),"voxeis_com_2_ou_mais_notas":int(np.count_nonzero(coverage>=2)),
 "voxeis_com_9_notas":int(np.count_nonzero(coverage==9)),
 "cluster_metodo":"suporte de origens distintas por voxel; gaussiana apenas do observador (sigma .65,1,1 voxel); quantil 75 dos voxels ocupados; máximos locais e watershed; nenhum k predefinido",
 "quantil_sensibilidade":[{"q":q,"limiar":float(np.quantile(positive,q)),"componentes_conexos":int(label(density>=np.quantile(positive,q))[1])} for q in (.60,.75,.90)],
 "limiar":threshold,"cluster_count":len(rows),"incidencias_dentro_clusters":int(events[labs>0].sum()),"clusters":rows}
(out/"convergencias.json").write_text(json.dumps(meta2,ensure_ascii=False,indent=2)+"\n")
# Visualização das 16 regiões de maior suporte. Superfícies reais de
# isodensidade em cada região, três níveis de intensidade relativos ao pico.
# Todos os volumes e clusters completos constam nos arquivos de dados.
fig=go.Figure()
static=plt.figure(figsize=(15,9),facecolor="#091321")
ax=static.add_subplot(111,projection="3d",facecolor="#091321")
colors=["#207eac","#1dc6d1","#d2fff8"]
for rank,row in enumerate(rows[:16],1):
    i=row["id"]
    sl=find_objects(labs)[i-1]
    v=np.where(labs[sl]==i,density[sl],0)
    padded=np.pad(v,1)
    shift=np.array([s.start for s in sl])-1
    for level,opacity,col in zip((.32,.60,.84),(.14,.36,.85),colors):
        h=max(threshold*.97,level*row["pico_densidade"])
        if not 0<h<padded.max(): continue
        verts,faces,_,_=marching_cubes(padded,h)
        a=verts+shift
        a[:,0]+=1;a[:,1]=(a[:,1]+.5)*DI;a[:,2]=-MAX_LAG+(a[:,2]+.5)*DL
        fig.add_trace(go.Mesh3d(x=a[:,0],y=a[:,1],z=a[:,2],i=faces[:,0],j=faces[:,1],k=faces[:,2],color=col,opacity=opacity,
            name=f"Grupo {rank} — {level:.0%} do pico",legendgroup=str(rank),showlegend=(level==.60),hovertemplate=f"Grupo {rank}<br>Origem: faixa %{{x:.1f}}<br>Intervalo %{{y:.2f}} ms<br>Atraso %{{z:.3f}} ms<extra></extra>"))
        if level in (.32,.84):
            # limitar faces no PNG somente para renderização (não nos dados).
            poly=Poly3DCollection(a[faces],facecolor=col,edgecolor="none",alpha=opacity)
            ax.add_collection3d(poly)
    p=row["pico"]
    fig.add_trace(go.Scatter3d(x=[p[0]],y=[p[1]],z=[p[2]],mode="markers",marker=dict(size=3,color="#e5fffd"),name=f"Núcleo {rank}",showlegend=False,
        hovertemplate=f"Núcleo {rank}<br>{row['incidencias']:,} incidências na região<br>Máximo {row['max_notas_mesmo_voxel']} janelas de nota no mesmo voxel<extra></extra>"))
    ax.scatter(*p,color="#e5fffd",s=12)
fig.update_layout(title="BWV 565 · convergências das incidências V18 | 16 grupos de maior suporte",template="plotly_dark",
 scene=dict(xaxis_title="Região coclear (faixa ERB)",yaxis_title="Intervalo (ms)",zaxis_title="Atraso dir−esq (ms)",aspectmode="manual",aspectratio=dict(x=1.2,y=1.2,z=.9)),
 paper_bgcolor="#091321",margin=dict(l=0,r=0,t=55,b=0))
fig.write_html(out/"convergencias-3d.html",include_plotlyjs=True)
top=rows[:16]
ax.set_xlim(1,64); ax.set_ylim(0,min(40,max(r["pico"][1] for r in top)+5)); ax.set_zlim(-1,1)
ax.set_xlabel("Região coclear · faixa ERB",color="white",labelpad=12);ax.set_ylabel("Intervalo (ms)",color="white",labelpad=12);ax.set_zlabel("Atraso D−E (ms)",color="white",labelpad=12)
ax.tick_params(colors="#b1c6d6")
for axis in (ax.xaxis,ax.yaxis,ax.zaxis):axis.pane.set_facecolor((.04,.08,.13,1));axis.pane.set_edgecolor("#335069")
ax.view_init(25,-58);static.suptitle("BWV 565 | Convergências das incidências V18",color="white",fontsize=22)
static.text(.5,.04,f"{included:,} incidências no volume · {len(rows)} grupos observados · 16 maiores exibidos\nSuperfícies de densidade de origens distintas; não são posições físicas de Uints.",ha="center",color="#a8c9d8",fontsize=12)
static.savefig(out/"convergencias-3d.png",dpi=150,facecolor=static.get_facecolor(),bbox_inches="tight")
# Segundo gráfico: sobreposição das notas nas três projeções, cores = número
# de janelas em que o voxel foi ocupado. Dá visibilidade ao compartilhamento.
fig2,axs=plt.subplots(1,3,figsize=(15,5),facecolor="#091321")
for ax2,proj,extent,xlab,ylab in [
 (axs[0],coverage.max(axis=2),[0,40,1,64],"Intervalo (ms)","Faixa ERB"),
 (axs[1],coverage.max(axis=1),[-1,1,1,64],"Atraso (ms)","Faixa ERB"),
 (axs[2],coverage.max(axis=0),[-1,1,0,40],"Atraso (ms)","Intervalo (ms)")]:
    im=ax2.imshow(proj,origin="lower",aspect="auto",extent=extent,vmin=0,vmax=9,cmap="viridis")
    ax2.set_xlabel(xlab,color="white");ax2.set_ylabel(ylab,color="white");ax2.tick_params(colors="white")
cb=fig2.colorbar(im,ax=axs.ravel().tolist(),shrink=.7);cb.set_label("Máximo de janelas de nota por voxel",color="white");cb.ax.tick_params(colors="white")
fig2.suptitle("Sobreposição observada — rótulos temporais apenas do observador",color="white")
fig2.savefig(out/"sobreposicao.png",dpi=150,facecolor=fig2.get_facecolor(),bbox_inches="tight")
print(json.dumps({k:v for k,v in meta2.items() if k!="clusters"},indent=2,ensure_ascii=False),flush=True)
