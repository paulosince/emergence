"""S91: teste geométrico de territórios de potência com centros fixos.
Peso positivo amplia território; negativo retrai. Não modela ligações reais."""
from ensaio import *
def dist2(p,q,L):
    return sum(min(abs(x-y),L-abs(x-y))**2 for x,y in zip(p,q))
def pcell(i,sites,weights,L,R):
    p=sites[i];faces=box(R);neigh=[]
    for j,q in enumerate(sites):
        raw=sub(q,p)
        for d in product(*[[v+k*L for k in (-1,0,1) if abs(v+k*L)<=2*R] for v in raw]):
            ds=dot(d,d)
            if ds==0 or ds>(2*R)**2:continue
            b=ds+weights[i]-weights[j]
            assert b>0,("center outside own territory",i,j)
            shift=tuple((d[k]-raw[k])//L for k in range(3))
            neigh.append((ds,d,b,(j,shift)))
    for ds,d,b,own in sorted(neigh):faces=clip(faces,tuple(2*x for x in d),b,own)
    assert all(own is not None for own,_,_ in faces)
    vol=F(0);r2=F(0)
    for own,n,poly in faces:
        for k in range(1,len(poly)-1):vol+=abs(dot(poly[0],xyzcross(poly[k],poly[k+1])))/6
        r2=max(r2,max(dot(p,p) for p in poly))
    return {own for own,_,_ in faces},vol,ceil_sqrt_frac(r2)
def snapshot(sites,weights,L,R0):
    R=ceil_sqrt(R0**2+max(weights)-min(weights))+1
    assert 2*R<L
    adj=[];reach=[];vol=F(0)
    for i in range(len(sites)):
        ns,v,r=pcell(i,sites,weights,L,R);adj.append(ns);reach.append(r);vol+=v
    assert vol==L**3
    for i,ns in enumerate(adj):
        for j,s in ns:assert (i,tuple(-v for v in s)) in adj[j]
    edges={(i,j,s) for i,ns in enumerate(adj) for j,s in ns if i<j}
    return adj,reach,edges
rows=[]
for jitter,seed in [(0,1701),(2000,1701),(5000,1701)]:
    a,L,sites,R=arrangement("BCC",jitter*1000,seed)
    n=len(sites)
    adj,r,old=snapshot(sites,[0]*n,L,R)
    for name,p in [("void",(a+a//2,a+a//4,a)),("mid",(a+a//4,a+a//4,a+a//4)),("void2",(a,a+a//2,a+a//4))]:
        ds=[dist2(p,x,L) for x in sites];d=min(ds)
        # Restrict weight to below nearest-center squared distance,
        # so the new center and old centers remain interior.
        for k in (-8,-4,0,4,8):
            ws=[0]*n+[k*d//10]
            b,rr,ee=snapshot(sites+[p],ws,L,R)
            row={"jitter_nm":jitter,"seed":seed,"site":name,"weight_tenths_min_d2":k,"baseline_max_degree":max(map(len,adj)),"new_degree":len(b[-1]),"max_degree":max(map(len,b)),"gt14":sum(len(x)>14 for x in b),"lost_old_faces":len(old-ee),"max_reach_pm":max(rr),"above25um":sum(v>25*UM for v in rr),"volume_exact":True,"symmetric":True}
            rows.append(row);print("ELASTIC",json.dumps(row),flush=True)
os.makedirs("evidencias-elasticidade",exist_ok=True)
with open("evidencias-elasticidade/resultados.json","w") as f:json.dump(rows,f,indent=2)
print("DONE",len(rows),flush=True)
