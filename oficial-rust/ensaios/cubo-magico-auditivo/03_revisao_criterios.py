"""Ranking pré-especificado de tripletos e sondagem estruturante.
Os rótulos só entram na avaliação do observador. A aquisição V18 é
independente, sem parametrização pelo resultado. Não é motor de Sdom.
"""
import itertools,json,pathlib
from fractions import Fraction
import numpy as np
from scipy.ndimage import gaussian_filter,label,find_objects
from scipy.spatial import cKDTree
from skimage.feature import peak_local_max
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
H=pathlib.Path(__file__).resolve().parent
out=H/"resultado-revisao";out.mkdir(exist_ok=True)
cases=[];parts=[]
for p in sorted((H/"aquisicao").glob("caso-*")):
    cases.append(json.loads((p/"caso.json").read_text()));parts.append(np.load(p/"tripletos.npz")["hist"])
assert len(cases)==54 and [x["id"] for x in cases]==list(range(54))
X=np.stack(parts,axis=0);del parts
names=cases[0]["tripletos"];assert X.shape==(54,20,64,64,64)
factors=["f0","timbre","nivel_db","duracao_s"]
labels={f:np.array([c[f] for c in cases]) for f in factors}
def coarse(a,res):
    if res==64:return a
    n=64//res
    return a.reshape(len(a),res,n,res,n,res,n).sum(axis=(2,4,6),dtype=np.uint32)
def affinity(a):
    # Hellinger/Bhattacharyya: normaliza distribuição de suporte de
    # origens de cada som. Não recebe escala acústica nem rótulo como eixo.
    A=a.reshape(len(a),-1).astype(np.float32);totals=A.sum(axis=1)
    A=np.sqrt(A/np.maximum(totals[:,None],1))
    return np.clip(A@A.T,0,1)
def score(sim,f,pure=False):
    ids=np.flatnonzero(labels["timbre"]=="seno") if pure else np.arange(54)
    classes=np.unique(labels[f][ids]);scores=[];pred=[]
    for i in ids:
        train=ids[ids!=i]
        # Desconhece o contexto de teste: TODAS as propriedades não-alvo
        # variam em relação à apresentação sob teste.
        for g in factors:
            if g==f or (pure and g=="timbre"):continue
            train=train[labels[g][train]!=labels[g][i]]
        vals=[]
        for c in classes:
            cand=train[labels[f][train]==c];assert len(cand)>0
            vals.append(float(sim[i,cand].mean()))
        prediction=classes[int(np.argmax(vals))]
        pred.append({"id":int(i),"alvo":str(labels[f][i]),"previsto":str(prediction),"certo":bool(prediction==labels[f][i])})
    # Exatidão racional: diferenças de representação numérica não
    # podem desempatar combinações com o mesmo desempenho real.
    balanced_q=sum((Fraction(sum(r["certo"] for r in pred if r["alvo"]==str(c)),sum(r["alvo"]==str(c) for r in pred)) for c in classes),Fraction(0))/len(classes)
    chance_q=Fraction(1,len(classes)); adj=(balanced_q-chance_q)/(1-chance_q)
    return {"balanced_accuracy":float(balanced_q),"chance":float(chance_q),"ajustado":float(adj),"ajustado_exato":[adj.numerator,adj.denominator],"predicoes":pred}
scores=[]
for q,name in enumerate(names):
    for res in (16,32,64):
        a=coarse(X[:,q],res);sim=affinity(a)
        metrics={f:score(sim,f) for f in factors};metrics["frequencia_seno"]=score(sim,"f0",pure=True)
        scores.append({"eixos":name,"resolucao":res,"metricas":metrics,
          "min_ajustado":min(x["ajustado"] for x in metrics.values()),"media_ajustada":float(np.mean([x["ajustado"] for x in metrics.values()]))})
    print("triplet",name,"concluído",flush=True)
# Ranking maximin: não sacrificar nenhuma propriedade para favorecer outra.
# Primário = pior desempenho ajustado entre cinco contrastes e três
# resoluções. Desempate pela média de todos. Não otimizar após ver dados.
ranking=[]
for n in names:
    a=[x for x in scores if x["eixos"]==n]
    v=[metric["ajustado"] for r in a for metric in r["metricas"].values()]
    q=next(x for x in a if x["resolucao"]==32)
    ranking.append({"eixos":n,"pior_ajustado":min(v),"media_ajustada":float(np.mean(v)),
      "acuracias_32":{k:m["balanced_accuracy"] for k,m in q["metricas"].items()},"pior_32":q["min_ajustado"]})
def exact_scores(n,keys=None):
    return [Fraction(*metric["ajustado_exato"]) for row in scores if row["eixos"]==n for k,metric in row["metricas"].items() if keys is None or k in keys]
def ranking_general(row):
    v=exact_scores(row["eixos"]);return min(v),sum(v)/len(v)
ranking.sort(key=ranking_general,reverse=True)
# Análise de sensibilidade à separação conceitual enunciada por Paulo:
# altura, timbre, frequência como discriminantes; nível e duração
# como propriedades que não devem ficar abaixo do acaso. Não substitui
# o ranking geral pré-especificado.
primary=("f0","timbre","frequencia_seno")
properties=("nivel_db","duracao_s")
identity=[]
for row in ranking:
    v=exact_scores(row["eixos"],primary);w=exact_scores(row["eixos"],properties)
    identity.append({**row,"min_discriminantes":float(min(v)),"media_discriminantes":float(sum(v)/len(v)),"min_propriedades":float(min(w)),"acima_acaso_propriedades":min(w)>0})
identity.sort(key=lambda r:(min(exact_scores(r["eixos"],properties))>0,min(exact_scores(r["eixos"],primary)),sum(exact_scores(r["eixos"],primary))/len(exact_scores(r["eixos"],primary)),min(exact_scores(r["eixos"],properties))),reverse=True)
top=list(dict.fromkeys([r["eixos"] for r in ranking[:3]]+[r["eixos"] for r in identity[:3]]))
# Verificar vínculo físico de nível com magnitude, recrutamento e taxa em
# uma janela 100ms idêntica de todos os estímulos; sem rótulo no motor.
amp=[]
for f,t,d in itertools.product(np.unique(labels["f0"]),np.unique(labels["timbre"]),np.unique(labels["duracao_s"])):
    c=sorted([x for x in cases if x["f0"]==f and x["timbre"]==t and x["duracao_s"]==d],key=lambda r:r["nivel_db"])
    for window in ("early_100ms","late_100ms"):
        amp.append({"f0":float(f),"timbre":str(t),"duracao":float(d),"janela":window,
          "niveis":[x["nivel_db"] for x in c],
          "M_media":[x[window]["M_media"] for x in c],"M_mediana":[x[window]["M_mediana"] for x in c],
          "recrutamento":[x[window]["origens"] for x in c],"taxa_inc":[x[window]["incidencias"] for x in c]})
amp_summary={}
for window in ("early_100ms","late_100ms"):
    rr=[x for x in amp if x["janela"]==window]
    res={}
    for k in ("M_media","M_mediana","recrutamento","taxa_inc"):
        valid=[x[k] for x in rr if all(y is not None for y in x[k])]
        a=np.array(valid)
        res[k]={"contextos":len(a),"crescente":int(np.count_nonzero((np.diff(a,axis=1)>0).all(axis=1))),
        "decrescente":int(np.count_nonzero((np.diff(a,axis=1)<0).all(axis=1))),"mediana_por_nivel":np.median(a,axis=0).tolist()}
    amp_summary[window]=res
dur=[]
for f,t,l in itertools.product(np.unique(labels["f0"]),np.unique(labels["timbre"]),np.unique(labels["nivel_db"])):
    c=sorted([x for x in cases if x["f0"]==f and x["timbre"]==t and x["nivel_db"]==l],key=lambda r:r["duracao_s"])
    dur.append({"f0":float(f),"timbre":str(t),"nivel":float(l),"duracao_nominal":[x["duracao_s"] for x in c],
      "atividade":[x["duracao_atividade_observada_s"] for x in c]})
# Teste estrutural condicionado aos três candidatos, na resolução 32.
# Campo pooled sem rótulos, cada apresentação tem massa normalizada igual.
# Ustr distribuída INDEPENDENTEMENTE desse campo. A propriedade de custo
# físico é desconhecida: ocupação é apenas uma sondagem de dois raios core.
seeds=(18,29,43,71,101);sides=(4,6,8,10,12,13,14,15,16);radii=(.06,.07,.08);core_radii=(.015,.03)
grid=(np.indices((32,32,32)).reshape(3,-1).T+.5)/32
def test_points(side,seed,style):
    rng=np.random.default_rng(seed);n=side**3
    if style=="uniforme":return rng.random((n,3))
    sub=np.indices((side,side,side)).reshape(3,-1).T
    return (sub+rng.random((n,3)))/side
def peak_field(name):
    a=coarse(X[:,names.index(name)],32).astype(np.float32)
    norm=a/np.maximum(a.sum(axis=(1,2,3),keepdims=True),1)
    pool=norm.mean(axis=0);d=gaussian_filter(pool,sigma=1.)
    thr=float(np.quantile(d[pool>0],.75));mask=(d>=thr)&(d>0)
    cc,_=label(mask);p=peak_local_max(d,min_distance=2,threshold_abs=thr,labels=mask,exclude_border=False)
    has=set(cc[tuple(p.T)].tolist()) if len(p) else set()
    extra=[]
    for i,sl in enumerate(find_objects(cc),1):
        if i not in has:
            v=np.where(cc[sl]==i,d[sl],-1);extra.append(np.array(np.unravel_index(v.argmax(),v.shape))+np.array([s.start for s in sl]))
    if extra:p=np.vstack([p,np.array(extra)])
    p=np.array(sorted(p,key=lambda q:float(d[tuple(q)]),reverse=True))
    return (p+.5)/32,d[tuple(p.T)]
ustr=[]
for name in top:
    peaks,weights=peak_field(name)
    for side,seed,style in itertools.product(sides,seeds,("uniforme","estratificada_aleatoria")):
        pts=test_points(side,seed,style)
        kd=cKDTree(pts);dist=kd.query(peaks)[0];gdist=kd.query(grid)[0]
        for rad in radii:
            grown=[]
            for p,a in zip(peaks,dist):
                if a>rad and (not grown or np.linalg.norm(np.array(grown)-p,axis=1).min()>rad):grown.append(p)
            ustr.append({"eixos":name,"N":side**3,"semente":seed,"distribuicao":style,"raio":rad,"picos":len(peaks),
              "cobertura_centros":float((dist<=rad).mean()),"cobertura_ponderada":float(weights[dist<=rad].sum()/weights.sum()),"cobertura_cubo_total":float((gdist<=rad).mean()),"maior_distancia_grid":float(gdist.max()),
              "novas_Ustr":len(grown),"ocupacao_015":float((gdist<=core_radii[0]).mean()),"ocupacao_030":float((gdist<=core_radii[1]).mean()),
              "picos_dentro_core_015":float((dist<=core_radii[0]).mean()),"picos_dentro_core_030":float((dist<=core_radii[1]).mean())})
    print("estruturas",name,len(peaks),flush=True)
ustrsum=[]
for side,style,rad in itertools.product(sides,("uniforme","estratificada_aleatoria"),radii):
    rr=[r for r in ustr if r["N"]==side**3 and r["distribuicao"]==style and r["raio"]==rad]
    metrics={}
    for k in ("cobertura_centros","cobertura_ponderada","cobertura_cubo_total","maior_distancia_grid","novas_Ustr","ocupacao_015","ocupacao_030","picos_dentro_core_015","picos_dentro_core_030"):
        a=np.array([r[k] for r in rr]);metrics[k]={"min":float(a.min()),"media":float(a.mean()),"max":float(a.max())}
    ustrsum.append({"N":side**3,"distribuicao":style,"raio":rad,"medidas":metrics})
def candidate(item,r_core):
    m=item["medidas"];return m["cobertura_centros"]["min"]>=.95 and m[r_core]["max"]<=.05
conditional={}
for core in ("ocupacao_015","ocupacao_030"):
    eligible=[r for r in ustrsum if candidate(r,core)]
    eligible.sort(key=lambda r:(r["N"],-r["medidas"]["cobertura_centros"]["min"],r["medidas"][core]["max"]))
    conditional[core]=eligible[0] if eligible else None
# Critério complementar de cobertura do domínio inteiro, independente
# da amostra de picos sonoros. A ocupação continua proxy, não custo físico.
global_conditional={}
for core in ("ocupacao_015","ocupacao_030"):
    eligible=[r for r in ustrsum if r["medidas"]["cobertura_cubo_total"]["min"]>=.95 and r["medidas"][core]["max"]<=.05]
    eligible.sort(key=lambda r:(r["N"],-r["medidas"]["cobertura_cubo_total"]["min"],r["medidas"][core]["max"]))
    global_conditional[core]=eligible[0] if eligible else None
# Save raw metrics, all cases and conditional recommendation before plotting.
summary={"status":"calibração observacional; nenhuma representação ou Uint constituída",
"protocolo":{"n_casos":54,"tripletos":20,"resolucoes":[16,32,64],"ranking":"maximin, pior acurácia corrigida pela chance entre 5 contrastes × 3 resoluções; desempate pela média",
"avaliacao":"prototipo por semelhança de Hellinger; treino exclui cada valor das demais propriedades da condição de teste; frequência = subconjunto de senoides; F0 não equivale a percepção de altura já demonstrada",
"ustr":"Ustr sorteadas independentemente dos dados; uniforme contínua ou aleatória estratificada; cinco sementes; a ocupação por core é proxy geométrico, raios não físicos"},
"total_incidencias":sum(x["incidencias"] for x in cases),"total_ancoras":sum(x["ancoras"] for x in cases),"total_relacoes":sum(x["relacoes"] for x in cases),
"casos":cases,"ranking":ranking,"ranking_discriminantes":identity,"todos_escores":scores,"intensidade_pares":amp,"intensidade_resumo":amp_summary,
"duracao_pares":dur,"duracao_ordenada":int(sum(x["atividade"][1]>x["atividade"][0] for x in dur)),
"ustr_sweep":ustr,"ustr_resumo":ustrsum,"ustr_recomendacao_condicional":conditional,"ustr_recomendacao_cobertura_cubo":global_conditional}
(out/"calibracao-auditiva.json").write_text(json.dumps(summary,ensure_ascii=False,indent=2)+"\n")
# Smaller readily viewable summary.
short={k:summary[k] for k in ("status","protocolo","total_incidencias","total_ancoras","total_relacoes","ranking","ranking_discriminantes","intensidade_resumo","duracao_ordenada","ustr_resumo","ustr_recomendacao_condicional","ustr_recomendacao_cobertura_cubo")}
(out/"resumo.json").write_text(json.dumps(short,ensure_ascii=False,indent=2)+"\n")
fig,ax=plt.subplots(figsize=(11,9),facecolor="#091321");ax.set_facecolor("#142637")
keys=("f0","timbre","frequencia_seno","nivel_db","duracao_s")
arr=np.array([[r["acuracias_32"][k] for k in keys] for r in ranking])
im=ax.imshow(arr,cmap="viridis",vmin=0,vmax=1,aspect="auto")
ax.set_xticks(range(5),["Altura F0","Timbre","Frequência seno","Nível","Duração"],color="white")
ax.set_yticks(range(20),[r["eixos"] for r in ranking],color="white")
for i in range(20):
    for j in range(5):ax.text(j,i,f"{arr[i,j]*100:.0f}%",ha="center",va="center",color="black" if arr[i,j]>.65 else "white",fontsize=9)
for i in range(3):
    from matplotlib.patches import Rectangle
    ax.add_patch(Rectangle((-.49,i-.49),4.98,.98,fill=False,edgecolor="#ffe071",linewidth=1.8))
ax.set_title("Cubo mágico · 20 combinações | teste fora do contexto de treinamento",color="white",fontsize=16,pad=15)
fig.text(.5,.02,"R região | I intervalo | L defasagem | M magnitude | N recrutamento | P persistência",ha="center",color="#a9c9d8")
fig.tight_layout(rect=(0,.04,1,1));fig.savefig(out/"ranking-eixos.png",dpi=150,facecolor=fig.get_facecolor())
fig2,axs=plt.subplots(1,2,figsize=(14,6),facecolor="#091321")
for ax in axs:ax.set_facecolor("#142637");ax.tick_params(colors="white")
for style,col in (("uniforme","#c58ff2"),("estratificada_aleatoria","#46d9df")):
    for rad,ls in ((.06,"-"),(.07,":"),(.08,"--")):
        rr=sorted([x for x in ustrsum if x["distribuicao"]==style and x["raio"]==rad],key=lambda r:r["N"])
        axs[0].plot([r["N"] for r in rr],[100*r["medidas"]["cobertura_centros"]["min"] for r in rr],"o"+ls,color=col,label=f"{style} · r={rad}")
    rr=sorted([x for x in ustrsum if x["distribuicao"]==style and x["raio"]==.06],key=lambda r:r["N"])
    for core,ls in (("ocupacao_015","-"),("ocupacao_030","--")):
        axs[1].plot([r["N"] for r in rr],[100*r["medidas"][core]["max"] for r in rr],"o"+ls,color=col,label=f"{style} · {core}")
for ax in axs:ax.set_xscale("log");ax.set_xlabel("Quantidade de Ustr iniciais",color="white");ax.legend(facecolor="#142637",labelcolor="white",fontsize=8)
axs[0].axhline(95,color="white",linestyle=":",linewidth=1);axs[1].axhline(5,color="white",linestyle=":",linewidth=1)
axs[0].set_ylabel("Menor cobertura de centros (%)",color="white");axs[1].set_ylabel("Maior ocupação geométrica proxy (%)",color="white")
fig2.suptitle("Distribuição estrutural: cobertura versus ocupação hipotética",fontsize=18,color="white")
fig2.tight_layout();fig2.savefig(out/"ustr-pareto.png",dpi=150,facecolor=fig2.get_facecolor())
print(json.dumps({k:short[k] for k in ("ranking","intensidade_resumo","duracao_ordenada","ustr_recomendacao_condicional")},ensure_ascii=False),flush=True)
