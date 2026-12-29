"""Bancada observacional: influência vs repulsão (S-86/87), sem alterar motor.
Todas as decisões geométricas usam inteiros em pm. Caixa periódica instrumental.
Não mede capacidade de suporte a Uints, contatos efetivos nem reconhecimento.
"""
from random import Random
from math import isqrt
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
    dx=abs(a[0]-b[0]);dx=min(dx,L-dx)
    dy=abs(a[1]-b[1]);dy=min(dy,L-dy)
    dz=abs(a[2]-b[2]);dz=min(dz,L-dz)
    return dx*dx+dy*dy+dz*dz

def centers(seed,space):
    rng=Random(seed)
    pts=[]
    cut=(space*UM)**2
    for _ in range(ATTEMPTS):
        p=tuple(rng.randrange(L) for _ in range(3))
        if all(d2(q,p)>=cut for q in pts):
            pts.append(p)
    return pts

g=tuple(range(HALF,L,STEP))
grid=[(x,y,z) for x in g for y in g for z in g]
assert len(grid)==27000

def measures(pts):
    distances=[[d2(a,b) if i!=j else 10**50 for j,b in enumerate(pts)] for i,a in enumerate(pts)]
    nearest=[]
    owners=[]
    for q in grid:
        k,dd=min(enumerate(d2(p,q) for p in pts),key=lambda v:v[1])
        owners.append(k);nearest.append(dd)
    return distances,nearest,owners

def neighbor_image(center, q):
    return tuple(q[i]+((center[i]-q[i]+L//2)%L-L//2) for i in range(3))

def cert_face(p,q,axis,ia,ib,pts):
    # Exact rational intersection of bisector with segment p→q.
    a=neighbor_image(pts[ia],p);b=neighbor_image(pts[ib],q)
    dp=sum((p[k]-b[k])**2-(p[k]-a[k])**2 for k in range(3))
    den=2*(q[axis]-p[axis])*(b[axis]-a[axis])
    if den<=0 or not 0<=dp<=den:return False
    x=[p[k]*den+(q[k]-p[k])*dp for k in range(3)]
    period=L*den
    dd=[]
    for u in pts:
        dd.append(sum(((x[k]-u[k]*den+period//2)%period-period//2)**2 for k in range(3)))
    base=dd[ia]
    # Strictly closer than all others = relative interior of a true shared
    # Voronoi face; no floating geometry, no proof of absence.
    return dd[ib]==base and all(v>base for j,v in enumerate(dd) if j not in (ia,ib))

def face_observation(pts,owners):
    width=len(g); seen=set();cert=set()
    for idx,p in enumerate(grid):
        ijk=[idx//(width*width),(idx//width)%width,idx%width]
        for axis in range(3):
            v=ijk.copy();v[axis]=(v[axis]+1)%width
            ni=(v[0]*width+v[1])*width+v[2]
            ia,ib=owners[idx],owners[ni]
            if ia==ib:continue
            edge=tuple(sorted((ia,ib)));seen.add(edge)
            if edge in cert:continue
            q=list(p);q[axis]+=STEP
            if cert_face(p,q,axis,ia,ib,pts):cert.add(edge)
    deg=[0]*len(pts)
    for i,j in cert:deg[i]+=1;deg[j]+=1
    return {"observed_pairs":len(seen),"certified_faces":len(cert),
            "min_degree_lower":min(deg),"max_degree_lower":max(deg),
            "mean_degree_lower":round(sum(deg)/len(deg),3),
            "count_gt12_proven":sum(d>12 for d in deg)}

rows=[]
face_rows=[]
for s in MIN_DIST:
    for seed in SEEDS:
        pts=centers(seed,s)
        distances,nearest,owners=measures(pts)
        assert min(min(row) for row in distances)>=(s*UM)**2
        face={"min_um":s,"seed":seed,"centers":len(pts),**face_observation(pts,owners)}
        face_rows.append(face)
        print("VORONOI_LOWER",json.dumps(face,separators=(',',':')),flush=True)
        for d in DIAM:
            rad=d*UM//2
            degree=[sum(x<=(d*UM)**2 for x in row) for row in distances]
            count=sum(x<=rad**2 for x in nearest)
            cert_lo=sum(x<=max(0,rad-BOUND)**2 for x in nearest)
            cert_hi=sum(x<=(rad+BOUND)**2 for x in nearest)
            val={"min_um":s,"diam_um":d,"seed":seed,"centers":len(pts),
                 "grid_points":len(grid),"covered":count,
                 "bound_low":cert_lo,"bound_high":cert_hi,
                 "max_trigger_degree":max(degree),
                 "degree_gt10":sum(v>10 for v in degree),
                 "degree_gt12":sum(v>12 for v in degree),
                 "degree_zero":sum(v==0 for v in degree),
                 "worst_sample_dist_sq_pm2":max(nearest)}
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
with open("evidencias-cobertura/voronoi-inferior.json","w") as f:json.dump(face_rows,f,indent=2)
print("DONE",len(rows),"cases",len(summary),"conditions",len(SEEDS),"seeds",len(grid),"samples per condition")
