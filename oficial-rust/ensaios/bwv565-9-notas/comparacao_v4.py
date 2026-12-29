"""Comparação pós-hoc entre janelas nominais; rótulos jamais entram na V18.
O propósito é perguntar se o espaço observacional distingue melhor as
repetições da mesma altura que notas diferentes, sem confundir isso com
reconhecimento por Sdom.
"""
import json,pathlib
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
H=pathlib.Path(__file__).resolve().parent
out=H/"analise-v4"
d=np.load(out/"volumes.npz")
S=d["origens_por_janela"][:9].astype(np.float64)
names=[f"{i+1} {n}" for i,n in enumerate(["Lá","Sol","Lá","Sol","Fá","Mi","Ré","Dó#","Ré"])]
def comparisons(S):
    A=S.reshape(9,-1)
    B=A>0
    norm=A/np.maximum(A.sum(axis=1,keepdims=True),1)
    J=np.empty((9,9)); O=np.empty((9,9)); I=np.empty((9,9),np.int64)
    for i in range(9):
        for j in range(9):
            I[i,j]=np.count_nonzero(B[i]&B[j])
            J[i,j]=I[i,j]/max(1,np.count_nonzero(B[i]|B[j]))
            O[i,j]=np.minimum(norm[i],norm[j]).sum()
    return dict(jaccard=J.tolist(),sobreposicao_normalizada=O.tolist(),intersecao=I.tolist(),ocupados=B.sum(axis=1).tolist())
results={"3d":comparisons(S),
 "regiao":comparisons(S.sum(axis=(2,3))),
 "intervalo":comparisons(S.sum(axis=(1,3))),
 "atraso":comparisons(S.sum(axis=(1,2))),
 "regiao_intervalo":comparisons(S.sum(axis=3)),
 "regiao_atraso":comparisons(S.sum(axis=2)),
 "intervalo_atraso":comparisons(S.sum(axis=1))}
# Comparar as repetições observacionais, sem assumir que a duração diferente
# ou a ressonância da nota anterior não interferem.
same=[(0,2),(1,3),(6,8)]
diff=[(i,j) for i in range(9) for j in range(i+1,9) if (i,j) not in same]
summary={}
for axis,v in results.items():
    mat=np.asarray(v["sobreposicao_normalizada"])
    js=np.asarray(v["jaccard"])
    summary[axis]={"pares_mesma_nota":[{"notas":[names[i],names[j]],"overlap_normalizado":float(mat[i,j]),"jaccard":float(js[i,j])} for i,j in same],
     "media_mesma_nota":float(np.mean([mat[i,j] for i,j in same])),
     "media_notas_diferentes":float(np.mean([mat[i,j] for i,j in diff])),
     "par_diferente_mais_semelhante":max([{"notas":[names[i],names[j]],"overlap_normalizado":float(mat[i,j])} for i,j in diff],key=lambda x:x["overlap_normalizado"])}
# Histograma marginal de intervalos em todos os eventos pareados e na
# distribuição de suporte por origem. O pico pode ser reserva da V18.
ev=d["incidencias"].sum(axis=(0,2))
support=d["origens"].sum(axis=(0,2))
interval=d["intervalos_ms"]
rank=np.argsort(ev)[::-1][:12]
peaks=[{"intervalo_ms":float(interval[i]),"incidencias":int(ev[i]),"suporte":int(support[i])} for i in rank]
report={"nota":"Janelas nominais no estímulo; não atribuem causalidade; comparações exploratórias, não reconhecimento.", "nomes":names,"comparacoes":results,"resumo":summary,"picos_intervalo":peaks}
(out/"comparacao-notas.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
fig,axs=plt.subplots(1,2,figsize=(13,6),facecolor="#091321")
for ax,key,title in [(axs[0],"jaccard","Interseção / união dos voxels"),(axs[1],"sobreposicao_normalizada","Sobreposição normalizada do suporte")]:
    a=np.asarray(results["3d"][key])
    im=ax.imshow(a,vmin=0,vmax=1,cmap="viridis")
    ax.set_xticks(range(9),names,rotation=40,ha="right",color="white");ax.set_yticks(range(9),names,color="white")
    ax.set_title(title,color="white")
    for i in range(9):
        for j in range(9):
            ax.text(j,i,f"{a[i,j]:.2f}",ha="center",va="center",color="black" if a[i,j]>.65 else "white",fontsize=8)
    for i,j in same:
        for y,x in ((i,j),(j,i)):
            from matplotlib.patches import Rectangle
            ax.add_patch(Rectangle((x-.49,y-.49),.98,.98,fill=False,edgecolor="#fef081",linewidth=2))
fig.suptitle("Semelhança dos volumes | janelas das nove notas",color="white",fontsize=18)
fig.text(.5,.03,"Contorno amarelo: mesma altura. Nenhum rótulo foi utilizado na construção dos volumes.",color="#b4c8d6",ha="center")
fig.tight_layout(rect=(0,.06,1,.91))
fig.savefig(out/"comparacao-notas.png",dpi=150,facecolor=fig.get_facecolor())
print(json.dumps({"resumo":summary,"picos_intervalo":peaks},ensure_ascii=False),flush=True)
