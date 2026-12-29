"""Bancada observacional: influência vs repulsão (S-86/87), sem alterar motor.
Todas as decisões geométricas usam inteiros em pm. Caixa periódica instrumental.
Não mede capacidade de suporte a Uints, contatos efetivos nem reconhecimento.
"""
from random import Random
from math import isqrt
import numpy as np
import csv, json, os

UM=1_000_000
L=150*UM
STEP=5*UM
HALF=STEP//2
CORNER2=3*HALF**2
BOUND=isqrt(CORNER2)+(isqrt(CORNER2)**2!=CORNER2)
MIN_DIST=(35,40,45,50,55,60)
DIAM=(50,55,60,65,70,75,80)
SEEDS=(1701,1702,1703,1704)
ATTEMPTS=16000

def d2(a,b):
    # For periodic domain L=150e6 pm, largest square sum < 2^63.
    dif=np.abs(a-b)
    dif=np.minimum(dif,L-dif)
    return np.sum(dif*dif,axis=-1,dtype=np.int64)

def centers(seed,space):
    rng=Random(seed)
    pts=np.zeros((2000,3),dtype=np.int64)
    n=0
    cut=(space*UM)**2
    for _ in range(ATTEMPTS):
        p=np.array([rng.randrange(L) for _ in range(3)],dtype=np.int64)
        if n==0 or np.all(d2(pts[:n],p)>=cut):
            assert n<len(pts)
            pts[n]=p
            n+=1
    return pts[:n].copy()

g=np.arange(HALF,L,STEP,dtype=np.int64)
grid=np.stack(np.meshgrid(g,g,g,indexing='ij'),axis=-1).reshape(-1,3)
assert len(grid)==27000

def measures(pts):
    distances=d2(pts[:,None,:],pts[None,:,:])
    np.fill_diagonal(distances,np.iinfo(np.int64).max)
    nearest=np.concatenate([np.min(d2(q[:,None,:],pts[None,:,:]),axis=1) for q in np.array_split(grid,90)])
    return distances, nearest

rows=[]
for s in MIN_DIST:
    for seed in SEEDS:
        pts=centers(seed,s)
        distances,nearest=measures(pts)
        assert int(distances.min())>=(s*UM)**2
        for d in DIAM:
            rad=d*UM//2
            degree=np.sum(distances<=(d*UM)**2,axis=1)
            count=int(np.count_nonzero(nearest<=rad**2))
            cert_lo=int(np.count_nonzero(nearest<=max(0,rad-BOUND)**2))
            cert_hi=int(np.count_nonzero(nearest<=(rad+BOUND)**2))
            val={"min_um":s,"diam_um":d,"seed":seed,"centers":len(pts),
                 "grid_points":len(grid),"covered":count,
                 "bound_low":cert_lo,"bound_high":cert_hi,
                 "max_trigger_degree":int(degree.max()),
                 "degree_gt10":int(np.count_nonzero(degree>10)),
                 "degree_gt12":int(np.count_nonzero(degree>12)),
                 "degree_zero":int(np.count_nonzero(degree==0)),
                 "worst_sample_dist_sq_pm2":int(nearest.max())}
            rows.append(val)
        print("SET",s,seed,len(pts),flush=True)
os.makedirs("evidencias-cobertura",exist_ok=True)
with open("evidencias-cobertura/resultados.csv","w") as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
summary=[]
for s in MIN_DIST:
    for d in DIAM:
        rs=[v for v in rows if v["min_um"]==s and v["diam_um"]==d]
        n=sum(v["centers"] for v in rs)
        den=sum(v["grid_points"] for v in rs)
        z={"min_um":s,"diam_um":d,"mean_n":n/len(rs),
           "cover_avg_pct":round(100*sum(v["covered"] for v in rs)/den,3),
           "cover_worst_pct":round(100*min(v["covered"]/v["grid_points"] for v in rs),3),
           "cert_lower_worst_pct":round(100*min(v["bound_low"]/v["grid_points"] for v in rs),3),
           "cert_upper_worst_pct":round(100*min(v["bound_high"]/v["grid_points"] for v in rs),3),
           "max_degree":max(v["max_trigger_degree"] for v in rs),
           "pct_gt10":round(100*sum(v["degree_gt10"] for v in rs)/n,3),
           "pct_gt12":round(100*sum(v["degree_gt12"] for v in rs)/n,3),
           "pct_no_neighbors":round(100*sum(v["degree_zero"] for v in rs)/n,3),
           "worst_gap_pm_ceil":max(isqrt(v["worst_sample_dist_sq_pm2"])+(isqrt(v["worst_sample_dist_sq_pm2"])**2!=v["worst_sample_dist_sq_pm2"]) for v in rs)}
        summary.append(z)
        print("SUMMARY",json.dumps(z,separators=(',',':')),flush=True)
with open("evidencias-cobertura/resumo.json","w") as f:json.dump(summary,f,indent=2)
print("DONE",len(rows),"cases",len(summary),"conditions",len(SEEDS),"seeds",len(grid),"samples per condition")
