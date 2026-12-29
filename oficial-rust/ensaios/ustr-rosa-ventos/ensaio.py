"""Comparação geométrica exata BCC/FCC, sem motor, sem floats decisórios.
Células de Voronoi periódicas, volume-alvo NB igual (arredondamento de passo em pm).
Recorte por semiespaços com Fraction; volume de cada célula por pirâmides.
Não modela força elástica, emissão, conexão material nem suporte efetivo.
"""
from fractions import Fraction as F
from itertools import product
from random import Random
from math import isqrt
from collections import Counter
import json,os

UM=1_000_000
VOL=65_900*UM**3
N=3
def ceildiv(a,b):return (a+b-1)//b
def ceil_sqrt(n):return isqrt(n)+(isqrt(n)**2!=n)
def ceil_sqrt_frac(x):
    r=isqrt(x.numerator//x.denominator)
    return r+(r*r*x.denominator<x.numerator)
def root3_floor(n):
    lo,hi=0,1
    while hi**3<=n:hi*=2
    while hi-lo>1:
        mid=(lo+hi)//2
        if mid**3<=n:lo=mid
        else:hi=mid
    return lo
def passo(m):
    n=m*VOL
    a=root3_floor(n)//2*2
    return min((a,a+2),key=lambda x:abs(x**3-n))
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def sub(a,b):return tuple(x-y for x,y in zip(a,b))
def xyzcross(a,b):
    return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def cross2(o,a,b):return (a[0]-o[0])*(b[1]-o[1])-(a[1]-o[1])*(b[0]-o[0])
def hull(points,n):
    # Project plane bijectively onto two axes; exact convex hull.
    ax=max(range(3),key=lambda k:abs(n[k]))
    rest=[i for i in range(3) if i!=ax]
    by={(p[rest[0]],p[rest[1]]):p for p in points}
    keys=sorted(by)
    if len(keys)<3:return []
    low=[]
    for p in keys:
        while len(low)>=2 and cross2(low[-2],low[-1],p)<=0: low.pop()
        low.append(p)
    high=[]
    for p in reversed(keys):
        while len(high)>=2 and cross2(high[-2],high[-1],p)<=0:high.pop()
        high.append(p)
    v=low[:-1]+high[:-1]
    return [by[k] for k in v] if len(v)>=3 else []

def box(R):
    vs=list(product((-F(R),F(R)),repeat=3))
    faces=[]
    for ax in range(3):
        for side in (-1,1):
            n=tuple(side if k==ax else 0 for k in range(3))
            faces.append((None,n,hull([p for p in vs if p[ax]==side*R],n)))
    return faces

def clip(faces,n,b,owner):
    # Existing vertices already inside means constraint redundant.
    values={p:dot(n,p)-b for _,_,poly in faces for p in poly}
    if max(values.values())<=0:return faces
    if min(values.values())>=0:raise AssertionError("central site should be interior")
    out=[];cut=set()
    for own,no,poly in faces:
        kept=[]
        for i,p in enumerate(poly):
            q=poly[(i+1)%len(poly)]
            dp,dq=values[p],values[q]
            if dp<=0:
                kept.append(p)
                if dp==0:cut.add(p)
            if (dp<0<dq) or (dq<0<dp):
                t=dp/(dp-dq)
                v=tuple(x+t*(y-x) for x,y in zip(p,q))
                kept.append(v);cut.add(v)
        if len(set(kept))>=3:
            poly2=hull(kept,no)
            if poly2:out.append((own,no,poly2))
    poly=hull(cut,n)
    if poly:out.append((owner,n,poly))
    return out

def cell(i,sites,L,R):
    p=sites[i]
    lim2=(2*R)**2
    neigh=[]
    for j,q in enumerate(sites):
        raw=sub(q,p)
        possible=[[v+k*L for k in (-1,0,1) if abs(v+k*L)<=2*R] for v in raw]
        for d in product(*possible):
            ds=dot(d,d)
            if ds==0 or ds>lim2:continue
            # Identity includes periodic image; no artificial collapse of pairs.
            shift=tuple((d[k]-raw[k])//L for k in range(3))
            neigh.append((ds,d,(j,shift)))
    faces=box(R)
    for ds,d,own in sorted(neigh):
        faces=clip(faces,tuple(2*x for x in d),ds,own)
    assert all(own is not None for own,_,_ in faces),"artificial face remains"
    volume=F(0); maxr2=F(0)
    for own,n,poly in faces:
        for k in range(1,len(poly)-1):
            volume+=abs(dot(poly[0],xyzcross(poly[k],poly[k+1])))/6
        maxr2=max(maxr2,max(dot(p,p) for p in poly))
    assert volume>0
    return {own for own,_,_ in faces},volume,ceil_sqrt_frac(maxr2)

def arrangement(kind,jitter,seed):
    mult=2 if kind=="BCC" else 4
    a=passo(mult);h=a//2;L=N*a
    basis=[(0,0,0),(h,h,h)] if kind=="BCC" else [(0,0,0),(h,h,0),(h,0,h),(0,h,h)]
    pts=sorted(tuple(v[i]*a+base[i] for i in range(3)) for v in product(range(N),repeat=3) for base in basis)
    rng=Random(seed)
    sites=[tuple((x+rng.randint(-jitter,jitter))%L for x in p) for p in pts]
    assert len(set(sites))==len(sites)
    reach=ceildiv(ceil_sqrt(5*a*a),4) if kind=="BCC" else h
    R=reach+ceil_sqrt(3*jitter*jitter)+1
    assert 2*R<L
    return a,L,sites,R

def go(kind,jitter,seed):
    a,L,sites,R=arrangement(kind,jitter*1000,seed) # jitter in nm; units pm.
    degree=[];volume=F(0);maxr=0;adj=[]
    for i in range(len(sites)):
        ns,v,r=cell(i,sites,L,R)
        adj.append(ns);degree.append(len(ns));volume+=v;maxr=max(maxr,r)
    assert volume==L**3, ("volume mismatch",kind,jitter,seed)
    for i,ns in enumerate(adj):
        for j,s in ns:
            assert (i,tuple(-x for x in s)) in adj[j],("asymmetry",kind,jitter,seed,i,j,s)
    if jitter==0:
        assert set(degree)==({14} if kind=="BCC" else {12})
    return {"kind":kind,"jitter_nm_per_axis":jitter,"seed":seed,"step_pm":a,"n":len(sites),
            "max_faces":max(degree),"min_faces":min(degree),"mean_faces":round(sum(degree)/len(degree),5),
            "counts":dict(sorted(Counter(degree).items())),"gt12":sum(d>12 for d in degree),
            "gt14":sum(d>14 for d in degree),"max_reach_pm_ceil":maxr,
            "volume_ok":True,"symmetry_ok":True}

if __name__=="__main__":
    out=[]
    for kind in ("FCC","BCC"):
        for j in (0,500,2000,5000):
            for s in ((1701,) if j==0 else (1701,1702,1703)):
                z=go(kind,j,s);out.append(z)
                print("ROSA_RESULT",json.dumps(z,separators=(',',':')),flush=True)
    os.makedirs("evidencias-rosa",exist_ok=True)
    with open("evidencias-rosa/resultados.json","w") as f:json.dump(out,f,indent=2)
    print("DONE",len(out),"cases","all_exact_volume",True,flush=True)
