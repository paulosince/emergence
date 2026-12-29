"""Visualização dos 339 volumes e centros candidatos com Ustr.
Não transforma os clusters observacionais em Uints efetivas da PCRT.
Configuração representativa: 1024 Ustr aleatórias, semente 18, raio .06
no cubo normalizado, nascimentos antes dos centros, sem recortar território.
"""
import json,pathlib
import numpy as np
from scipy.ndimage import find_objects
from scipy.spatial import cKDTree
from skimage.measure import marching_cubes
import plotly.graph_objects as go
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
H=pathlib.Path(__file__).resolve().parent
out=H/"analise-ustr-v4"; prep=out/"ustr-representante.npz"
data=np.load(H/"analise-interorigens-v4/volumes-interorigens.npz")
density=data["densidade"];support=data["suporte_misto"];ref=data["componentes"]
rep=np.load(prep)
labs=rep["labels_adaptativa_centros"]
ustr=rep["ustr_adaptativa_centros"]
description=json.loads((H/"analise-interorigens-v4/interorigens.json").read_text())
results=json.loads((out/"ustr-resultados.json").read_text())
params=next(r for r in results["execucoes"] if r["N"]==1024 and r["raio"]==.06 and r["semente"]==18 and r["modo"]=="adaptativa_centros")
assert np.array_equal(labs,ref)
assert len(ustr)==1024+params["ustr_novas"]==1116
dims=np.array(labs.shape)
rows=sorted(description["clusters_misto"],key=lambda r:r["id"])
assert len(rows)==339 and set(r["id"] for r in rows)==set(range(1,340))
p=np.array([[int(r["pico"][0])-1,round(r["pico"][1]/.1-.5),round((r["pico"][2]+1)/.025-.5)] for r in rows],dtype=int)
assert np.array_equal(labs[tuple(p.T)],np.arange(1,340))
dist,assignment=cKDTree((ustr+.5)/dims).query((p+.5)/dims)
assert float(dist.max())<=.06+1e-12
assert len(np.unique(assignment))==params["ustr_usadas"]==210
def transform(v):
    a=np.array(v,dtype=float);a[:,0]+=1;a[:,1]=(a[:,1]+.5)*.1;a[:,2]=-1+(a[:,2]+.5)*.025
    return np.round(a,5)
P=transform(p);U=transform(ustr)
used=np.unique(assignment);initial=used[used<1024];new=used[used>=1024];unused=np.setdiff1d(np.arange(len(ustr)),used)
counts=np.bincount(assignment,minlength=len(ustr))
threshold=description["limiar_densidade"]
vertices=[];faces=[];totalv=0
static_models=[]
slices=find_objects(labs)
biggest={r["id"] for r in sorted(rows,key=lambda x:x["suporte_soma"],reverse=True)[:16]}
for i,sl in enumerate(slices,1):
    mask=labs[sl]==i; v=np.where(mask,density[sl],0)
    padded=np.pad(v,1);shift=np.array([s.start for s in sl])-1
    level=max(threshold*.97,0.28*float(v.max()))
    if not 0<level<padded.max():continue
    # Todas as 339 regiões entram no mapa. Redução de malha somente nas
    # maiores superfícies para visualização móvel, sem alterar dados.
    step=2 if mask.sum()>5000 and min(padded.shape)>4 else 1
    try: vs,fs,_,_=marching_cubes(padded,level,step_size=step,allow_degenerate=False)
    except ValueError:vs,fs,_,_=marching_cubes(padded,level,step_size=1,allow_degenerate=False)
    a=transform(vs+shift)
    vertices.append(a);faces.append(fs.astype(np.int32)+totalv);totalv+=len(a)
    if i in biggest:static_models.append((a,fs))
V=np.concatenate(vertices,axis=0);F=np.concatenate(faces,axis=0)
assert len(vertices)==339
fig=go.Figure()
fig.add_trace(go.Mesh3d(x=V[:,0],y=V[:,1],z=V[:,2],i=F[:,0],j=F[:,1],k=F[:,2],
 color="#4eced4",opacity=.18,flatshading=False,hoverinfo="skip",name="Clusters (339 volumes translúcidos)",
 lighting=dict(ambient=.75,diffuse=.5,specular=.1),lightposition=dict(x=100,y=40,z=10)))
def structural(idx,name,color,symbol,visible=True):
    a=U[idx];custom=np.column_stack([idx+1,counts[idx]])
    fig.add_trace(go.Scatter3d(x=a[:,0],y=a[:,1],z=a[:,2],mode="markers",marker=dict(size=7,color=color,symbol=symbol,line=dict(width=1,color=color),opacity=.88),
      name=name,visible=visible,customdata=custom,hovertemplate="Ustr %{customdata[0]}<br>%{customdata[1]} centros candidatos próximos<br>Faixa %{x:.1f}<br>Intervalo %{y:.2f} ms<br>Defasagem %{z:.3f} ms<extra></extra>"))
structural(initial,f"Ustr existentes usadas ({len(initial)})","#FFB85E","circle-open")
structural(new,f"Ustr recém-criadas ({len(new)})","#D78CFF","circle-open")
structural(unused,f"Ustr não usadas ({len(unused)})","#526b85","circle",visible="legendonly")
# Linhas unicamente geométricas, desligadas por default. Não são Upros.
xx=[];yy=[];zz=[]
for a,b in zip(P,U[assignment]):
    xx.extend((a[0],b[0],None));yy.extend((a[1],b[1],None));zz.extend((a[2],b[2],None))
fig.add_trace(go.Scatter3d(x=xx,y=yy,z=zz,mode="lines",line=dict(color="#d6e5e9",width=1),opacity=.42,
 name="Proximidade Ustr–Uint (não Upro)",visible="legendonly",hoverinfo="skip"))
custom=np.column_stack([np.arange(1,340),assignment+1,dist,[r["densidade_max"] for r in rows]])
fig.add_trace(go.Scatter3d(x=P[:,0],y=P[:,1],z=P[:,2],mode="markers",marker=dict(size=3.7,color="#E5FFFC",symbol="diamond",opacity=1),
 name="Uint candidatas (339)",customdata=custom,hovertemplate="Centro %{customdata[0]:.0f}<br>Ustr mais próxima %{customdata[1]:.0f}<br>Distância normalizada %{customdata[2]:.4f}<br>Densidade %{customdata[3]:.1f}<extra></extra>"))
fig.update_layout(title="Clusters transparentes · Ustr e Uint candidatas",template="plotly_dark",paper_bgcolor="#091321",
 legend=dict(orientation="h",x=0,y=-.06,font=dict(size=11)),margin=dict(l=0,r=0,b=60,t=45),
 scene=dict(xaxis_title="Região coclear (faixa ERB)",yaxis_title="Intervalo intraorigem (ms)",zaxis_title="Defasagem interorigens (ms)",
 aspectmode="manual",aspectratio=dict(x=1.1,y=1.15,z=.9),camera=dict(eye=dict(x=1.5,y=-1.7,z=1.25)),
 xaxis_range=[1,64],yaxis_range=[0,max(12,float(P[:,1].max()+1))],zaxis_range=[-1,1]))
fig.write_html(out/"ustr-uint-3d.html",include_plotlyjs=True,config={"responsive":True,"displaylogo":False})
# Prévia estática com todos os centros e Ustr usadas, as 16 maiores superfícies.
fig2=plt.figure(figsize=(15,10),facecolor="#091321")
ax=fig2.add_subplot(111,projection="3d",facecolor="#091321")
for a,fs in static_models:ax.add_collection3d(Poly3DCollection(a[fs],facecolor="#4dcbd2",edgecolor="none",alpha=.11))
ax.scatter(*U[initial].T,facecolors="none",edgecolors="#ffb85e",s=35,label=f"Ustr existentes ({len(initial)})",depthshade=False)
ax.scatter(*U[new].T,facecolors="none",edgecolors="#d78cff",s=44,label=f"Ustr novas ({len(new)})",depthshade=False)
ax.scatter(*P.T,c="#e5fffc",marker="D",s=10,label="Uint candidatas (339)",depthshade=False)
ax.set_xlim(1,64);ax.set_ylim(0,max(12,float(P[:,1].max()+1)));ax.set_zlim(-1,1)
ax.set_xlabel("Região coclear (ERB)",color="white",labelpad=10);ax.set_ylabel("Intervalo intraorigem (ms)",color="white",labelpad=10);ax.set_zlabel("Defasagem (ms)",color="white",labelpad=10)
for a in (ax.xaxis,ax.yaxis,ax.zaxis):a.pane.set_facecolor((.04,.08,.13,1));a.pane.set_edgecolor("#335069")
ax.tick_params(colors="#b1c6d6");ax.view_init(27,-56)
ax.legend(facecolor="#102131",labelcolor="white",loc="upper left")
fig2.suptitle("Ustr e centros candidatos | cubo mágico",color="white",fontsize=22)
fig2.text(.5,.04,"339 centros • 210 Ustr usadas • 92 novas Ustr. Prévia das 16 maiores superfícies; o HTML mostra todas as 339.",ha="center",color="#acc7d8",fontsize=12)
fig2.savefig(out/"ustr-uint-3d.png",dpi=140,facecolor=fig2.get_facecolor(),bbox_inches="tight",pad_inches=.35)
report={"configuracao":"1024 Ustr iniciais, semente 18, raio 0,06 no cubo observacional normalizado, crescimento adaptativo, restrição de centros apenas",
"clusters_exibidos":len(vertices),"uint_candidatas":len(p),"ustr_existentes_usadas":len(initial),"ustr_novas_usadas":len(new),"ustr_nao_usadas":len(unused),
"vertices":len(V),"triangulos":len(F),"arquivo_html_bytes":(out/"ustr-uint-3d.html").stat().st_size,
"notas":"Cada marcador Uint é centro candidato de densidade, não unidade constituída; arestas opcionais significam proximidade, não Upros. Todas as coordenadas no espaço observacional."}
(out/"ustr-uint-mapa.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(report,ensure_ascii=False),flush=True)
