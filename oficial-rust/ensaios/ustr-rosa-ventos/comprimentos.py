"""S95 candidato: sensibilidade a comprimentos de pontas; sem mudança oficial.
Bancada construtiva exata, não regra de nascimento nem equivalência de trajetos."""
from ensaio import *
def faces_of(i,sites,L,R):
    p=sites[i];neigh=[];faces=box(R)
    for j,q in enumerate(sites):
        raw=sub(q,p)
        for d in product(*[[v+k*L for k in (-1,0,1) if abs(v+k*L)<=2*R] for v in raw]):
            ds=dot(d,d)
            if 0<ds<=(2*R)**2:
                shift=tuple((d[k]-raw[k])//L for k in range(3))
                neigh.append((ds,d,(j,shift)))
    for ds,d,own in sorted(neigh):faces=clip(faces,tuple(2*x for x in d),ds,own)
    assert all(own is not None for own,_,_ in faces)
    return faces
def vol_origin(poly):
    return sum(abs(dot(poly[0],xyzcross(poly[k],poly[k+1])))/6 for k in range(1,len(poly)-1))
def scale(p,t):return tuple(v*t for v in p)
def roundint(n):return F(round(n))
def center(poly):return tuple(sum(p[k] for p in poly)/len(poly) for k in range(3))
def max_r2(poly,p):return max(dot(sub(x,p),sub(x,p)) for x in poly)
def inside_polygon(q,poly,n,strict=False):
    vals=[dot(xyzcross(sub(poly[(i+1)%len(poly)],p),sub(q,p)),n) for i,p in enumerate(poly)]
    return (all(x>0 for x in vals) or all(x<0 for x in vals)) if strict else (all(x>=0 for x in vals) or all(x<=0 for x in vals))
def intersection(p,q,n,h):
    v=sub(q,p);t=(h-dot(n,p))/dot(n,v)
    assert 0<t<1
    return tuple(x+t*y for x,y in zip(p,v))
def regenerate(a,jitter,seed):
    rng=Random(seed);L=N*a
    pts=sorted(tuple(v[k]*a+b[k] for k in range(3)) for v in product(range(N),repeat=3) for b in [(0,0,0),(a//2,)*3])
    sites=[tuple((x+rng.randint(-jitter,jitter))%L for x in p) for p in pts]
    R=ceildiv(ceil_sqrt(5*a*a),4)+ceil_sqrt(3*jitter*jitter)+1
    return L,sites,R
res=[]
for a_um,j_um,s in [(F("50.890706"),0,1701),(F(42),F("0.5"),1701),(F(40),1,1701),(F(38),2,1701),(F(38),2,1702),(F(29),5,1701)]:
    a=int(a_um*UM);j=int(j_um*UM)
    L,sites,R=regenerate(a,j,s);cells=[faces_of(i,sites,L,R) for i in range(len(sites))]
    adj=[{own for own,_,_ in faces} for faces in cells];degrees=list(map(len,adj))
    assert sum(vol_origin(poly) for faces in cells for _,_,poly in faces)==L**3
    for i,ns in enumerate(adj):
        for q,shift in ns:assert (i,tuple(-x for x in shift)) in adj[q]
    reach=max(ceil_sqrt_frac(max_r2(poly,(0,0,0))) for faces in cells for _,_,poly in faces)
    cnt=Counter();max_c=0;min_len=10**30;max_len=0;min_soma=10**30
    for i,faces in enumerate(cells):
        total=sum(vol_origin(poly) for _,_,poly in faces)
        for own,n,poly in faces:
            q,shift=own;d=tuple(sites[q][k]+shift[k]*L-sites[i][k] for k in range(3));h=dot(n,poly[0]);assert h>0
            v=vol_origin(poly);g=center(poly)
            for t in (F(1,4),F(1,2),F(3,4)):
                inner=[scale(x,t) for x in poly]
                c=tuple(roundint(x*(1+t)/2) for x in g)
                cnt["attempts"]+=1
                # Strictly interior to frustum and off all lateral planes.
                if not t*h<dot(n,c)<h:cnt["invalid_center"]+=1;continue
                ray=scale(c,h/dot(n,c))
                if not inside_polygon(ray,poly,n,True):cnt["invalid_center"]+=1;continue
                # The remaining cell is union of the 13 other radial pyramids plus inner pyramid.
                # The frustum reaches the entire old shared face; all its other vertices are interior.
                cvol=v*(1-t**3);avol=total-v+v*t**3
                assert cvol>0 and avol>0 and cvol+avol==total
                # Independently calculate frustum volume from triangulated faces about its center.
                cfaces=[poly,inner]+[[poly[k],poly[(k+1)%len(poly)],inner[(k+1)%len(poly)],inner[k]] for k in range(len(poly))]
                direct=sum(vol_origin([sub(x,c) for x in face]) for face in cfaces)
                assert direct==cvol
                for o,nn,pp in faces:
                    hh=dot(nn,pp[0])
                    assert all(dot(nn,x)<=hh for x in poly+inner)
                    assert all(dot(nn,x)<hh for x in inner)
                    if o!=own:assert sum(dot(nn,x)==hh for x in poly)<=2
                cnt["coverage"]+=1
                # Replace A--B by A--C--B; counts old unchanged, C 2.
                if max(degrees)<=14:cnt["degree14"]+=1
                cr=ceil_sqrt_frac(max_r2(poly+inner,c));max_c=max(max_c,cr)
                if cr<=25*UM and reach<=25*UM:cnt["reach25"]+=1
                # Check straight material spike intersections from A and B.
                pa=intersection((0,0,0),c,n,t*h);pb=intersection(d,c,n,h)
                if not inside_polygon(pa,inner,n,True) or not inside_polygon(pb,poly,n,True):cnt["axis_outside"]+=1;continue
                cnt["contact_axes"]+=1
                dl=[dot(sub(x,y),sub(x,y)) for x,y in [(pa,(0,0,0)),(pa,c),(pb,c),(pb,d)]]
                lengths=[ceil_sqrt_frac(x) for x in dl];min_len=min(min_len,*lengths);max_len=max(max_len,*lengths)
                cg=tuple((sites[i][k]+int(c[k]))%L for k in range(3))
                sm=min(sum(min(abs(x-y),L-abs(x-y))**2 for x,y in zip(cg,p)) for p in sites)
                min_soma=min(min_soma,ceil_sqrt_frac(sm))
                if sm>=(8*UM)**2:cnt["soma_clear"]+=1
                if all((10*UM)**2<=x<=(25*UM)**2 for x in dl):cnt["length10_25"]+=1
                if max(degrees)<=14 and cr<=25*UM and reach<=25*UM and sm>=(8*UM)**2:cnt["geometric_joint"]+=1
                # New body must fit entirely in its frustum; A's soma must not intrude.
                rad=4*UM
                def plane_clear(p,poly):
                    nn=xyzcross(sub(poly[1],poly[0]),sub(poly[2],poly[0]))
                    return dot(nn,sub(p,poly[0]))**2>=rad**2*dot(nn,nn)
                body_ok=all(plane_clear(c,f) for f in cfaces) and (t*h)**2>=rad**2*dot(n,n)
                if body_ok:cnt["sphere_inside"]+=1
                # Test terminal contact center plus conservative circle of 0.125um in face plane.
                # A disk tilted relative to face has in-plane projection no larger than this.
                def rim_clear(pos,face):
                    tip=125000
                    for k,u in enumerate(face):
                        e=sub(face[(k+1)%len(face)],u)
                        v=xyzcross(e,sub(pos,u))
                        if dot(v,v)<tip**2*dot(e,e):return False
                    return True
                disk_ok=rim_clear(pa,inner) and rim_clear(pb,poly)
                if disk_ok:cnt["rim_clear"]+=1
                if body_ok and disk_ok and max(degrees)<=14 and cr<=25*UM and reach<=25*UM and sm>=(8*UM)**2:
                    cnt["qualified_before_length"]+=1
                    for threshold in (4000001,4500000,4700000,5000000,5250000,6000000,10000000):
                        if all(threshold**2<=x<=(25*UM)**2 for x in dl):
                            cnt["min_radial_"+str(threshold)]+=1
    row=dict(cnt,step_pm=a,jitter_pm=j,seed=s,initial_max_degree=max(degrees),initial_max_reach_pm=reach,max_new_reach_pm=max_c,min_axis_length_pm=min_len,max_axis_length_pm=max_len,min_soma_distance_pm=min_soma)
    res.append(row);print("LENGTHS",json.dumps(row),flush=True)
os.makedirs("evidencias-comprimentos",exist_ok=True)
with open("evidencias-comprimentos/resultados.json","w") as f:json.dump(res,f,indent=2)
print("DONE",len(res),flush=True)
