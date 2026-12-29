"""S89: estresse de inserção em BCC, não regra de expansão do motor."""
from ensaio import *
def snapshot(sites,L,R):
    adj=[];volume=F(0);reach=[]
    for i in range(len(sites)):
        ns,v,r=cell(i,sites,L,R);adj.append(ns);volume+=v;reach.append(r)
    assert volume==L**3
    for i,ns in enumerate(adj):
        for j,s in ns:assert (i,tuple(-x for x in s)) in adj[j]
    edges={(i,j,s) for i,ns in enumerate(adj) for j,s in ns if i<j}
    return adj,reach,edges
def d2(x,y,L):
    return sum(min(abs(a-b),L-abs(a-b))**2 for a,b in zip(x,y))
rows=[]
for j,seed in [(0,1701),(2000,1701),(5000,1701),(5000,1702),(8000,1701),(10000,1701)]:
    a,L,sites,R=arrangement("BCC",j*1000,seed)
    adj,reach,edges=snapshot(sites,L,R)
    n=len(sites)
    baseline={"jitter_nm":j,"seed":seed,"n":n,"max_degree":max(map(len,adj)),"gt14":sum(len(v)>14 for v in adj),"max_reach_pm":max(reach),"above25um":sum(r>25*UM for r in reach)}
    print("BASE",json.dumps(baseline),flush=True)
    for name,p in [("ideal_void",(a+a//2,a+a//4,a)),("edge_mid",(a+a//4,a+a//4,a+a//4)),("second_void",(a,a+a//2,a+a//4))]:
        # New position is a candidate, not a choice made by Sdom.
        # Existing covering radius bound stays valid on insertion.
        assert p not in sites
        b,rr,ee=snapshot(sites+[p],L,R)
        oldlost=edges-ee
        oldnew={e for e in ee-edges if e[1]<n}
        row=dict(baseline,case=name,nearest_existing_pm=ceil_sqrt(min(d2(p,x,L) for x in sites)),inserted_degree=len(b[-1]),post_max_degree=max(map(len,b)),post_gt14=sum(len(v)>14 for v in b),lost_old_faces=len(oldlost),added_old_faces=len(oldnew),post_max_reach_pm=max(rr),post_above25um=sum(r>25*UM for r in rr),volume_exact=True,symmetry=True)
        rows.append(row);print("INSERT",json.dumps(row),flush=True)
os.makedirs("evidencias-insercao",exist_ok=True)
with open("evidencias-insercao/resultados.json","w") as f:json.dump(rows,f,indent=2)
print("DONE",len(rows),flush=True)
