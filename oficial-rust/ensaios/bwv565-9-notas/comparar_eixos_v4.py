"""Comparação de tripletos com as MESMAS incidências pareadas do ensaio anterior.
Magnitude é a reserva repassada pela V18, não intensidade acústica.
Não modifica a V18. Rótulos de notas são apenas janelas do observador.
"""
import pathlib,json
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
H=pathlib.Path(__file__).resolve().parent
inp=H/"resultado-v4"; out=H/"analise-v4";out.mkdir(exist_ok=True)
spec=json.loads((H/"estimulo-v4.json").read_text())
meta=json.loads((inp/"incidencias.json").read_text())
old=json.loads((out/"comparacao-notas.json").read_text())
assert meta["stim_sha256"]==spec["sha256"]["estereo"]
N={"R":64,"I":400,"L":80}
steps=(.01,.025,.05)
# Cada origem (faixa, índice) contribui uma vez a cada voxel e janela.
spaces=[("RIL",None,(64,400,80))]
for step in steps:
    nm=round(1/step)
    for name in ("RIM","RLM","ILM"):
        shape=tuple(nm if x=="M" else N[x] for x in name)
        spaces.append((name,step,shape))
arrays={(name,step):np.zeros((10,*shape),dtype=np.uint32) for name,step,shape in spaces}
starts=np.array([e["inicio_s"] for e in spec["eventos"]])
ends=starts+np.array([e["duracao_s"] for e in spec["eventos"]])
def note_id(t):
    q=np.searchsorted(starts,t,side="right")-1
    return np.where((q>=0)&(t<ends[np.clip(q,0,8)]),q,9)
def nearest(a,b):
    j=np.searchsorted(b,a)
    lo=np.maximum(0,j-1);hi=np.minimum(len(b)-1,j)
    return np.where(abs(a-b[lo])<=abs(a-b[hi]),lo,hi)
included=0; paired=0; mag_min=1.;mag_max=0.
for b in range(64):
    ear_data=[]
    for ear in ("esq","dir"):
        z=np.load(inp/ear/f"faixa-{b:02d}.npz")
        k=z["k"];t=z["t"];m=z["m"]
        o=np.lexsort((t,k));t=t[o];m=m[o];k=k[o]
        bounds=np.searchsorted(k,np.arange(meta["capacidade_por_faixa"][b]+1))
        ear_data.append((t,m,bounds))
    for p in range(meta["capacidade_por_faixa"][b]):
        tt=[];mm=[]
        for t,m,bounds in ear_data:
            a,c=bounds[p:p+2];tt.append(t[a:c]);mm.append(m[a:c])
        l,r=tt
        if not len(l) or not len(r):continue
        j=nearest(l,r); inv=nearest(r,l)
        ii=np.flatnonzero(inv[j]==np.arange(len(l)));jj=j[ii]
        lag=(r[jj]-l[ii])*1000
        ok=abs(lag)<=1;ii=ii[ok];jj=jj[ok];lag=lag[ok];paired+=len(lag)
        if not len(lag):continue
        DD=np.clip(np.floor((lag+1)/.025).astype(int),0,79)
        v={k:[] for k in ("I","L","M","J")}
        for t,m,ix in ((l,mm[0],ii),(r,mm[1],jj)):
            valid=ix>0
            interval=np.full(len(ix),np.nan)
            interval[valid]=(t[ix[valid]]-t[ix[valid]-1])*1000
            use=valid&(interval>0)&(interval<40)
            v["I"].append(np.floor(interval[use]/.1).astype(int));v["L"].append(DD[use])
            v["M"].append(m[ix[use]].astype(np.float64));v["J"].append(note_id(t[ix[use]]))
        v={k:np.concatenate(x) for k,x in v.items()}
        size=len(v["I"])
        if size==0:continue
        included+=size
        mag_min=min(mag_min,float(v["M"].min()));mag_max=max(mag_max,float(v["M"].max()))
        assert (v["M"]>=-1e-6).all() and (v["M"]<=1+1e-6).all()
        v["R"]=np.full(size,b,dtype=int)
        for name,step,shape in spaces:
            mag=v["M"] if step is None else np.clip(np.floor(v["M"]/step).astype(int),0,round(1/step)-1)
            coord=[mag if k=="M" else v[k] for k in name]
            key=np.ravel_multi_index((v["J"],*coord),(10,*shape))
            np.add.at(arrays[(name,step)].ravel(),np.unique(key),1)
    print("faixa",b+1,"observações",included,flush=True)
assert included==7216490 and paired==3631494,(included,paired)
notes=["1 Lá","2 Sol","3 Lá","4 Sol","5 Fá","6 Mi","7 Ré","8 Dó#","9 Ré"]
same=[(0,2),(1,3),(6,8)]
diff=[(i,j) for i in range(9) for j in range(i+1,9) if (i,j) not in same]
def compare(A):
    a=A[:9].reshape(9,-1)
    occ=a>0
    norm=a.astype(np.float64)/np.maximum(a.sum(axis=1,keepdims=True),1)
    overlap=np.empty((9,9));jacc=np.empty((9,9))
    for i in range(9):
        for j in range(9):
            overlap[i,j]=np.minimum(norm[i],norm[j]).sum()
            jacc[i,j]=np.count_nonzero(occ[i]&occ[j])/max(1,np.count_nonzero(occ[i]|occ[j]))
    common=occ.sum(axis=0)
    same_mean=float(np.mean([overlap[i,j] for i,j in same]))
    diff_mean=float(np.mean([overlap[i,j] for i,j in diff]))
    bestdiff=max(diff,key=lambda ij:overlap[ij])
    return {"mesma_altura_media":same_mean,"alturas_diferentes_media":diff_mean,"diferenca_pp":100*(same_mean-diff_mean),
      "pares_mesma_nota":[{"par":[notes[i],notes[j]],"sobreposicao":float(overlap[i,j]),"jaccard":float(jacc[i,j])} for i,j in same],
      "maior_par_diferente":{"par":[notes[bestdiff[0]],notes[bestdiff[1]]],"sobreposicao":float(overlap[bestdiff])},
      "voxeis_ocupados_nas_notas":int(np.count_nonzero(common)),"voxeis_2_ou_mais":int(np.count_nonzero(common>=2)),
      "voxeis_9":int(np.count_nonzero(common==9)),"jaccard":jacc.tolist(),"sobreposicao_normalizada":overlap.tolist()}
base=compare(arrays[("RIL",None)])
assert np.max(abs(np.asarray(base["sobreposicao_normalizada"])-np.asarray(old["comparacoes"]["3d"]["sobreposicao_normalizada"])))<1e-10
results=[]
for name,step,shape in spaces:
    res=compare(arrays[(name,step)])
    res.update({"eixos":name,"passo_magnitude":step,"shape":shape})
    results.append(res)
report={"status":"exploratório, pós-hoc; não demonstra generalização do Sdom", "eixos":{"R":"faixa ERB","I":"intervalo entre incidências do mesmo ponto","L":"atraso D−E de pares mútuos","M":"magnitude repassada, reserva de efeito V18"},
 "mesma_amostra_incidencias":included,"pares":paired,"magnitude_min_max":[mag_min,mag_max],
 "controle_reproduz_matriz_anterior":True,"resultados":results}
(out/"comparacao-eixos.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
fig,axs=plt.subplots(1,2,figsize=(15,6),facecolor="#091321")
colors=["#09b7c8","#d5e6e9","#a8d86f","#d4a0ff"]
order=["RIL","RIM","RLM","ILM"]
friendly=["Região · intervalo · atraso","Região · intervalo · magnitude","Região · atraso · magnitude","Intervalo · atraso · magnitude"]
for ax in axs:
    ax.set_facecolor("#102131"); ax.tick_params(colors="#d5e6e9")
    for s in ax.spines.values():s.set_color("#35536a")
x=np.arange(4);main=[next(r for r in results if r["eixos"]==n and (r["passo_magnitude"]==.025 or n=="RIL")) for n in order]
axs[0].bar(x-.18,[100*r["mesma_altura_media"] for r in main],.36,label="Mesma altura",color="#09b7c8")
axs[0].bar(x+.18,[100*r["alturas_diferentes_media"] for r in main],.36,label="Alturas diferentes",color="#a48aca")
axs[0].set_xticks(x,order);axs[0].set_ylabel("Sobreposição normalizada (%)",color="white");axs[0].legend(facecolor="#102131",labelcolor="white")
axs[0].set_title("Compartilhamento de características",color="white")
for i,n in enumerate(order):
    rr=[r for r in results if r["eixos"]==n]
    y=[rr[0]["diferenca_pp"]]*3 if n=="RIL" else [next(r["diferenca_pp"] for r in rr if r["passo_magnitude"]==s) for s in steps]
    axs[1].plot(steps,y,"o-",label=n,color=colors[i])
axs[1].axhline(0,color="#90a6b5",linewidth=.8)
axs[1].set_xticks(steps,["0,01","0,025","0,05"]);axs[1].set_xlabel("Largura do voxel de magnitude",color="white");axs[1].set_ylabel("Mesma − diferente (p.p.)",color="white");axs[1].set_title("Separação média e sensibilidade à resolução",color="white")
axs[1].legend(facecolor="#102131",labelcolor="white")
fig.suptitle("Mesmas 7.216.490 incidências · quatro espaços tridimensionais",color="white",fontsize=20)
fig.text(.5,.03,"R = região · I = intervalo · L = atraso · M = magnitude de reserva (não intensidade acústica)",color="#a9c9d8",ha="center")
fig.tight_layout(rect=(0,.06,1,.91))
fig.savefig(out/"comparacao-eixos.png",dpi=150,facecolor=fig.get_facecolor())
print(json.dumps([{k:v for k,v in r.items() if k not in ("jaccard","sobreposicao_normalizada")} for r in results],ensure_ascii=False),flush=True)
