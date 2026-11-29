"""AC01–AC12: extrator retrospectivo complementar, proposto por Clara em 29/11.
Somente leitura de saídas LOCAIS confiáveis da rodada e da análise de entrada.
Não importa motor, não recalcula transdução, não escreve nos dados experimentais.
Uso: python complementar_clara.py > analise/dados/complementar-clara.json
ATENÇÃO: pickle executa código ao carregar; usar exclusivamente os pkl produzidos
pela própria execução confiável. Script novo, não executado/validado por Clara.
"""
import json
from pathlib import Path
import pickle
import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components

ROOT = Path(__file__).resolve().parent
D = ROOT.parent / "motor" / "dados"
AD = ROOT / "dados"
F0, GAIN, W, CUBE = 1.5 / 4.6, .0065, .0003, .02e-3 / .3
ARMS = ("faixa790", "faixa263", "compacta263")
GR = ("alciatore", "baiocchi", "kolodin", "coleman", "bach-chaconne-goldstein")

def ratio(a, b):
    return float(a / b) if b else None

def quant(x):
    x = np.asarray(x)
    x = x[np.isfinite(x)]
    return dict(n=int(len(x)), mediana=float(np.median(x)), media=float(x.mean()),
                minimo=float(x.min()), maximo=float(x.max())) if len(x) else dict(n=0)

def cosine(a, b):
    a, b = np.asarray(a, float), np.asarray(b, float)
    return ratio(np.dot(a, b), np.linalg.norm(a)*np.linalg.norm(b))

def diffs(d, field, n):
    z = [np.zeros(n, np.int64)]
    for k in range(1,6):
        a = d[f"ap{k}_{field}"]
        z.append(np.pad(a, (0,n-len(a))))
    return np.diff(np.stack(z),axis=0)

def mask_reach(banda, nU, src, dst):
    """Bandas estruturalmente alcançáveis, NÃO trajetórias causais.
    Itera união monotônica de bits até ponto fixo, inclusive ciclos."""
    N = len(banda)
    m = np.zeros(N+nU, np.uint64)
    m[:N] = np.left_shift(np.uint64(1), banda.astype(np.uint64))
    steps = 0
    while True:
        old = m.copy()
        np.bitwise_or.at(m, dst, old[src])
        steps += 1
        if np.array_equal(old, m):
            return m, steps

def bands_count(mask):
    return np.fromiter((int(x).bit_count() for x in mask), dtype=np.int16, count=len(mask))

def arm(name, entry):
    with np.load(D/f"principal-{name}-esq.npz", allow_pickle=False) as d:
        with open(D/f"principal-{name}-estado-esq.pkl","rb") as f:
            s = pickle.load(f)
        N = int(d["N"]); ut = d["log_u"][:,0]; nu = len(ut)
        R = json.loads(str(d["resumo"])); ini = np.array([x["inicio"] for x in R]); fim = ini + np.array([x["dur"] for x in R])+.2
        pt = d["p_t"]; pa,pb,pu = d["p_a"],d["p_b"],d["p_u"]
        src,dst,rl,atr,rf,rok,rpart,sem,_,_,born,_,_ = s["r_"]
        pc, nv, vr, pr0, pr1 = s["p_"][3],s["p_"][8],s["p_"][9],s["p_"][6],s["p_"][7]
        nr = len(src); habil = rok==1
        eu = s["S"]["eu"]; mem,nmem=s["mem"],s["nmem"]; nt=len(nmem)
        tr = np.stack([d[f"ap{k}_tr"] for k in range(1,6)])
        trp=int(d["tr_passos"]); input_terr=d["pu"]; band=d["banda"]
        du=diffs(d,"u_nin",nu); dc=diffs(d,"rch",nr); dp=diffs(d,"r_part",nr)
        assert np.all(du>=0) and np.all(dc>=0) and np.all(dp>=0)
        assert np.array_equal(dp.sum(0),rpart)
        assert np.array_equal(dc.sum(0),s["r_ch"])
        assert np.array_equal(du.sum(0),d["u_nin"])
        out={}
        # AC02: structural exposure, not causal attribution. Existing pairs also eligible.
        member=np.zeros(N+nu,bool)
        for t in range(nt): member[mem[t,:nmem[t]]]=True
        outside=np.flatnonzero(~member[N:]); first_out=np.full(nt,np.inf)
        if len(outside): np.minimum.at(first_out,eu[N+outside],ut[outside])
        m0=mem[:,0]; pairTerr=eu[pa]
        # Include ties; use first outside creation as conservative exposure onset.
        affected=np.isfinite(first_out[pairTerr]) & ((pa==m0[pairTerr])|(pb==m0[pairTerr]))
        new_susp=affected & (pt>=first_out[pairTerr])
        old_susp=affected & ~new_susp
        rr=np.unique(np.r_[pr0[affected],pr1[affected],vr[affected][np.arange(vr.shape[1])[None,:]<nv[affected,None]]])
        out["AC02"]=dict(outside=int(len(outside)),outside_disparos=int(du[:,outside].sum()),
                         pares_novos_suspeitos_inclui_empates=int(new_susp.sum()),
                         pares_preexistentes_expostos=int(old_susp.sum()),ramos_associados_distintos=int(len(rr)),
                         ramos_associados_habilitados=int(habil[rr].sum()),
                         nota="exposição potencial; sem trace não identifica fraude de origem nem efeitos indiretos")
        # AC03: variants cannot activate after cap or base participation.
        pi,slot=np.nonzero(np.arange(vr.shape[1])[None,:]<nv[:,None])
        v=vr[pi,slot]; assert len(np.unique(v))==len(v)
        cap=nv[pi]>=vr.shape[1]; sup=(rpart[pr0[pi]]>0)|(rpart[pr1[pi]]>0)
        eligible=pc[pi]>=12*rl[v]; inactive=~habil[v]
        out["AC03"]=dict(variantes=int(len(v)),inativas=int(inactive.sum()),
                         inativas_elegiveis=int((inactive&eligible).sum()),
                         elegiveis_teto_sem_promocao_base=int((inactive&eligible&cap&~sup).sum()),
                         elegiveis_teto_com_promocao_base=int((inactive&eligible&cap&sup).sum()),
                         elegiveis_sem_teto_com_promocao_base=int((inactive&eligible&~cap&sup).sum()),
                         elegiveis_sem_teto_sem_promocao_base=int((inactive&eligible&~cap&~sup).sum()),
                         nota="elegibilidade final por contagem; supressão histórica não identificada")
        # AC04: denominator matched, both extensive and intensive usage.
        out["AC04"]={}
        for k,label in [(0,"base"),(1,"variante")]:
            m=sem==k; h=m&habil; p=h&(rpart>0); c=h&(s["r_ch"]>0)
            out["AC04"][label]=dict(candidatos=int(m.sum()),habilitados=int(h.sum()),percorridos=int(c.sum()),participantes=int(p.sum()),
                participante_por_candidato=ratio(p.sum(),m.sum()),participante_por_habilitado=ratio(p.sum(),h.sum()),
                participante_por_percorrido=ratio(p.sum(),c.sum()),participacoes_por_passagem=ratio(rpart[h].sum(),s["r_ch"][h].sum()))
        # AC05: aggregate amount subtracted by punishment (not event counts).
        loss=F0+GAIN*rpart-rf
        assert np.min(loss)>-1e-8, "negative accumulated loss: verify parameters/model"
        out["AC05"]={"perda_total":float(loss.sum()),"perda_por_ramo":quant(loss[habil]),"coortes":[]}
        for a in range(5):
            h=habil&(born>=ini[a])&(born<=fim[a])
            out["AC05"]["coortes"].append(dict(ap=a+1,forca=quant(rf[h]),perda=quant(loss[h]),
                   ganho=quant(GAIN*rpart[h]),participacoes_por_passagem=ratio(rpart[h].sum(),s["r_ch"][h].sum()),
                   perda_por_passagem=ratio(loss[h].sum(),s["r_ch"][h].sum()),
                   limite_superior_forca_historica=quant((F0+GAIN*rpart)[h])))
        # AC06: genealogical mask and operational reachability, distinct concepts.
        creator=np.full(nu,-1,int)
        for i in np.argsort(pt,kind="stable"):
            u=pu[i]-N
            if creator[u]<0: creator[u]=i
        assert np.all(creator>=0)
        gene=np.zeros(N+nu,np.uint64); gene[:N]=np.left_shift(np.uint64(1),band.astype(np.uint64))
        for u in np.argsort(ut,kind="stable"):
            i=creator[u]; gene[N+u]=gene[pa[i]]|gene[pb[i]]
        gc=bands_count(gene[N:])
        out["AC06"]=[]
        for a in range(5):
            h=habil&(born<=fim[a]); participated=dp[a]>0
            active_mask,it=mask_reach(band,nu,src[h],dst[h])
            part_mask,itp=mask_reach(band,nu,src[participated],dst[participated])
            active_count=bands_count(active_mask[N:]); part_count=bands_count(part_mask[N:])
            co=ut<=fim[a]
            out["AC06"].append(dict(ap=a+1,gene_multibanda=int((co&(gc>1)).sum()),
                alcançaveis_multibanda=int((co&(active_count>1)).sum()),
                subgrafo_participante_multibanda=int((co&(part_count>1)).sum()),
                divergencia_gene_vs_alcance=int((co&(gene[N:]!=active_mask[N:])).sum()),iteracoes=[it,itp]))
        # AC07: coorte fixa e estratificação por apresentação de nascimento.
        out["AC07"]=[]
        for a in range(2,5):
            incoming=np.bincount(dst-N,weights=dc[a],minlength=nu)
            for birth in range(2):
                for label,multi in [("mono",gc==1),("multi",gc>1)]:
                    co=(ut>=ini[birth])&(ut<ini[birth+1])&multi
                    out["AC07"].append(dict(ap=a+1,nascimento=birth+1,grupo=label,n=int(co.sum()),
                        ativos=int((co&(du[a]>0)).sum()),disparos=int(du[a,co].sum()),
                        disparos_por_candidata=ratio(du[a,co].sum(),co.sum()),
                        passagens_entrada=float(incoming[co].sum()),
                        disparos_por_mil_passagens=ratio(1000*du[a,co].sum(),incoming[co].sum())))
        # AC08: snapshots of SCC; not a trace of causal closure.
        out["AC08"]=[]
        for a in range(5):
            h=habil&(src>=N)&(born<=fim[a])
            graph=csr_matrix((np.ones(h.sum()),(src[h]-N,dst[h]-N)),shape=(nu,nu))
            _,lab=connected_components(graph,directed=True,connection="strong")
            sizes=np.bincount(lab); hidx=np.flatnonzero(h)
            cyc=hidx[(lab[src[h]-N]==lab[dst[h]-N])&(sizes[lab[src[h]-N]]>1)]
            out["AC08"].append(dict(ap=a+1,componentes=int((sizes>1).sum()),uints=int(sizes[sizes>1].sum()),
                ramos=int(len(cyc)),percorridos_na_ap=int((dc[a,cyc]>0).sum()),participantes_na_ap=int((dp[a,cyc]>0).sum())))
        # AC09: same cohort; exact comparators, passage prediction by source emissions.
        uco=ut<ini[2]; rco=habil&(born<ini[2])
        out["AC09"]={}
        for a,b in [(2,3),(2,4),(3,4)]:
            k=f"{GR[a]}x{GR[b]}"
            row=dict(disparos=cosine(du[a,uco],du[b,uco]),passagens=cosine(dc[a,rco],dc[b,rco]),
                     participacoes=cosine(dp[a,rco],dp[b,rco]))
            if entry is not None:
                for key in ["por_ponto","soma_m"]:
                    x,y=entry[a][key],entry[b][key]
                    row[key]=cosine(x,y); row[key+"_por_banda"]=cosine(np.bincount(band,weights=x,minlength=64),np.bincount(band,weights=y,minlength=64))
            out["AC09"][k]=row
        if entry is not None:
            rows=[]
            for a in range(2,5):
                em=np.r_[entry[a]["por_ponto"],du[a]]
                expected=em[src[rco]]; observed=dc[a,rco]
                rows.append(dict(ap=a+1,esperado=int(expected.sum()),observado=int(observed.sum()),
                                 discrepancia_absoluta=int(np.abs(expected-observed).sum()),
                                 nota="decomposição mecânica com emissões internas observadas; não teste independente"))
            out["AC09"]["decomposicao"]=rows
        # AC10: readiness proxy, separate creation target from source territory.
        out["AC10"]=[]
        for a in range(5):
            virgin=np.ones(nt,bool); virgin[eu[N:][ut<ini[a]]]=False
            target=eu[N:][(ut>=ini[a])&(ut<=fim[a])]
            occ=np.bincount(target,minlength=nt)>0
            st=np.zeros(N,dtype=bool) if a==0 else tr[a-1]>=trp
            en=tr[a]>=trp
            row=dict(ap=a+1,virgens=int(virgin.sum()),ocupados=int((virgin&occ).sum()))
            for label,ready in [("inicio",st),("fim",en)]:
                proxy=np.bincount(input_terr[ready],minlength=nt)>=2
                row[label]=dict(virgens_proxy=int((virgin&proxy).sum()),ocupados_proxy=int((virgin&proxy&occ).sum()),
                    taxa_ocupacao_proxy=ratio((virgin&proxy&occ).sum(),(virgin&proxy).sum()),
                    ocupados_sem_proxy=int((virgin&~proxy&occ).sum()))
            out["AC10"].append(row)
        # AC11: compare readiness vs first possible arrival (causal lower bound).
        lt=d["log_t"]; pr=np.full(N,np.inf); m=lt[:,2]>=1-1e-9
        np.minimum.at(pr,lt[m,1].astype(int),lt[m,0])
        m=(pa<N)&(pb<N)&(pt<ini[0]+R[0]["dur"]+.2)
        wait=pt[m]-np.maximum(pr[pa[m]],pr[pb[m]])
        corrected=wait-int(d["nervo"])*CUBE
        out["AC11"]=dict(n=int(m.sum()),bruto_ms=quant(wait*1000),descontado_ms=quant(corrected*1000),
                         abaixo_limite_causal=int((corrected<-1e-9).sum()))
        if entry is not None:
            rate=entry[0]["por_ponto"]/float(entry[0]["dur"])
            expected=1/np.maximum(1e-12,2*W*rate[pa[m]]*rate[pb[m]])
            out["AC11"]["poisson_aproximado_ms"]=quant(expected*1000)
        return out

if __name__=="__main__":
    files=[AD/f"entrada-{g}.npz" for g in GR]
    entry=None
    if all(p.exists() for p in files):
        entry=[]
        for p in files:
            with np.load(p,allow_pickle=False) as d:
                entry.append({k:d[k].copy() for k in ["por_ponto","soma_m","dur"]})
    print(json.dumps({a:arm(a,entry) for a in ARMS},ensure_ascii=False,indent=2,allow_nan=False))
