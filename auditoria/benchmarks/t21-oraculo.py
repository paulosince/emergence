"""T21: fixtures and independent analytic Fraction oracle.
No dependency on the Rust dot/cross predicate; minimize quadratic on rectangle.
"""
import csv,json,sys,math,random,statistics,struct,collections
from fractions import Fraction as Q
from pathlib import Path

def dist2(p):
    a,b,c,d=p
    v=[b[i]-a[i] for i in range(3)]; w=[d[i]-c[i] for i in range(3)];r=[a[i]-c[i] for i in range(3)]
    dot=lambda a,b:sum(x*y for x,y in zip(a,b))
    f=lambda s,t:sum((r[i]+s*v[i]-t*w[i])**2 for i in range(3))
    clamp=lambda x:max(Q(0),min(Q(1),x))
    aa,bb,cc,dd,ee=dot(v,v),dot(v,w),dot(w,w),dot(v,r),dot(w,r)
    candidates=[(Q(0),clamp(Q(ee,cc)) if cc else Q(0)),(Q(1),clamp(Q(ee+bb,cc)) if cc else Q(0)),
                (clamp(Q(-dd,aa)) if aa else Q(0),Q(0)),(clamp(Q(bb-dd,aa)) if aa else Q(0),Q(1))]
    det=aa*cc-bb*bb
    if det>0:
        s,t=Q(bb*ee-cc*dd,det),Q(aa*ee-bb*dd,det)
        if 0<=s<=1 and 0<=t<=1:candidates.append((s,t))
    return min(f(s,t) for s,t in candidates)
def aabb(p,pad):
    a,b,c,d=p
    return all(min(a[i],b[i])<=max(c[i],d[i])+pad and min(c[i],d[i])<=max(a[i],b[i])+pad for i in range(3))
def cmp(a,b):return (a>b)-(a<b)
def gen():
    rows=[];meta={};groups={}
    def add(name,prof,scale,pad,p,orig=None):
        assert len(p)==4 and all(len(q)==3 for q in p)
        assert all(-2**63<=x<2**63 for q in p for x in q) and 0<=pad<2**63
        rows.append([name,prof,scale,pad,*[x for q in p for x in q]])
        if orig is not None:meta[name]=orig
    P=lambda x,y=0,z=0:[x,y,z]
    seed=0x21C0FFEE; rng=random.Random(seed)
    for s in [1,1000,1000000]:
        # Contact boundaries and translation. Include large absolute offsets beyond the mantissa.
        for origin in (0,2**53, -(2**53)):
            for delta in (-1,0,1):
                a=P(origin);b=P(origin+2*s+delta)
                add(f"point_boundary_{s}_{origin}_{delta}","point",s,2*s,[a,a,b,b])
                a,b=P(origin),P(origin+5*s);c,d=P(origin,2*s+delta),P(origin+5*s,2*s+delta)
                add(f"parallel_boundary_{s}_{origin}_{delta}","parallel",s,2*s,[a,b,c,d])
                a,b=P(origin-2*s),P(origin+2*s);c,d=P(origin,-2*s,2*s+delta),P(origin,2*s,2*s+delta)
                add(f"cross_boundary_{s}_{origin}_{delta}","cross",s,2*s,[a,b,c,d])
        for i in range(96):
            # Matched physical inputs in randomized local geometries; same set across scales.
            base=random.Random(seed+i)
            x,y,z=[base.randrange(-10,11) for _ in range(3)]
            p=P(x*s,y*s,z*s)
            q=P((x+base.randrange(-3,4))*s,(y+base.randrange(-3,4))*s,(z+base.randrange(-3,4))*s)
            add(f"point_{s}_{i}","point",s,2*s,[p,p,q,q])
            d=base.randrange(0,5)*s
            add(f"parallel_{s}_{i}","parallel",s,2*s,[p,P(p[0]+5*s,p[1],p[2]),P(p[0],p[1]+d,p[2]),P(p[0]+4*s,p[1]+d,p[2])])
            add(f"cross_{s}_{i}","cross",s,2*s,[P(-3*s,0,0),P(3*s,0,0),P(0,-3*s,d),P(0,3*s,d)])
            q=[[base.randrange(-10,11)*s for _ in range(3)] for _ in range(4)]
            add(f"random_{s}_{i}","random",s,2*s,q)
        for i in range(6):
            # First acceptable proposal in declared order, with one fixed local obstacle.
            # A grazing proposal, a rejected proposal, and a clear proposal.
            orig=(2**53 if i%2 else 0)
            obstacle=[P(orig,-4*s),P(orig,4*s)]
            g=f"growth_{s}_{i}"; groups[g]=[]
            for k in range(3):
                offset=[2*s-1,2*s,3*s][(k+i)%3]
                p=[P(orig+offset,-s),P(orig+offset,s),*obstacle]
                name=f"{g}_{k}";add(name,"growth",s,2*s,p);groups[g].append(name)
        # Rational inputs just across the collision boundary, then nearest-even discretization.
        for delta in (-1,0,1):
            original=Q(2)+Q(delta,4*s)
            q=round(original*s)
            name=f"quant_{s}_{delta}"
            add(name,"quant",s,2*s,[P(0),P(0),P(q),P(q)],orig=str(original))
    # Nearly parallel crossing (historical determinant cutoff and cancellation).
    # endpoints in ticks; exact crossing at middle for both cases.
    for s in (1000,1000000):
        for span in (1,10,100,1000):
            add(f"nearparallel_{s}_{span}","epsilon",s,0 if span==1 else 1,
                [P(0,0),P(span,0),P(0,-1),P(span,1)])
            add(f"nearparallel_radius_{s}_{span}","epsilon",s,1,
                [P(0,0),P(span,0),P(0,-1,1),P(span,1,1)])
    # Explicit extremes: differences may outgrow i128 products even when i64 coordinates fit.
    for k in (2**30,2**40,2**52,2**62):
        add(f"overflow_{k}","overflow",1,2,[P(-k,0),P(k,0),P(0,-k,1),P(0,k,1)])
        add(f"overflow3d_{k}","overflow",1,2,[P(-k,-k,-k),P(k,k,k),P(-k,k,0),P(k,-k,1)])
    add("extreme_endpoints","overflow",1,1,[P(-2**63),P(-2**63),P(2**63-1),P(2**63-1)])
    with open("fixtures.csv","w") as f:csv.writer(f,lineterminator="\n").writerows(rows)
    Path("meta.json").write_text(json.dumps(dict(seed=seed,quant=meta,growth=groups),indent=1))
    print(json.dumps(dict(kind="fixtures",cases=len(rows),growth_groups=len(groups),quantization=len(meta))))
def fb(s):return struct.unpack(">d",int(s).to_bytes(8,"big"))[0]
def verify():
    m=json.loads(Path("meta.json").read_text());oracle={};traces={};nodes={}
    for row in csv.reader(open("fixtures.csv")):
        name,profile,scale,pad,*x=row;scale=int(scale);pad=int(pad);x=list(map(int,x))
        p=[x[i:i+3] for i in range(0,12,3)]
        d=dist2(p);box=aabb(p,pad)
        assert not(d<pad**2 and not box),name
        oracle[name]=(cmp(d,pad**2),box,d/scale**2,profile,scale,pad)
    for r in csv.DictReader(open("node.csv")):nodes[r["case"]]=r
    stats=collections.Counter();prof=collections.defaultdict(collections.Counter);examples=[]
    for row in csv.DictReader(open("trace.csv")):
        name=row["case"];expected,box,d,profile,scale,pad=oracle[name];traces[name]=row
        p=prof[profile];p["cases"]+=1;stats["cases"]+=1
        v=int(row["exact"]); assert int(row["aabb_int"])==int(box)
        if v==9:stats["integer_rejected"]+=1;p["rejected"]+=1
        else:
            assert v==expected,(name,v,expected);stats["integer_verified"]+=1
        if int(row["aabb_float"])!=box:stats["float_aabb_mismatch"]+=1;p["float_aabb_mismatch"]+=1
        for key in ("hist_cmp","noepsilon_cmp","alg_cmp"):
            val=int(row[key])
            if val!=expected:stats[key+"_relation_mismatch"]+=1;p[key+"_relation_mismatch"]+=1
            if (val==-1)!=(expected==-1):stats[key+"_collision_mismatch"]+=1;p[key+"_collision_mismatch"]+=1
        h=fb(row["hist_bits"])
        actual=fb(nodes[name]["bits"]);assert math.isfinite(actual)
        if row["hist_bits"]!=nodes[name]["bits"]:stats["native_bits_diff"]+=1
        if (int(nodes[name]["collision"])!=int(expected<0)):stats["native_collision_mismatch"]+=1
        if float(d)!=h:stats["hist_dist2_diff_rounded"]+=1
        if int(row["hist_cmp"])!=expected or int(row["aabb_float"])!=box or v==9:
            examples.append(dict(case=name,profile=profile,scale=scale,exact_d2=str(d),hist_d2=repr(h),expected=expected,integer=v,historical=int(row["hist_cmp"]),noepsilon=int(row["noepsilon_cmp"]),algebra=int(row["alg_cmp"]),aabb=box,float_aabb=int(row["aabb_float"])))
    assert set(traces)==set(oracle)==set(nodes)
    growth=[]
    for g,names in m["growth"].items():
        safe=lambda n:not(oracle[n][0]==-1)
        expected=next((n for n in names if safe(n)),None)
        ints=next((n for n in names if int(traces[n]["exact"])>=0 and int(traces[n]["exact"])!=9),None)
        floats=next((n for n in names if not(int(traces[n]["aabb_float"]) and int(traces[n]["hist_cmp"])==-1)),None)
        assert expected==ints
        if floats!=expected:stats["growth_choice_changed"]+=1
        growth.append(dict(group=g,expected=expected,integer=ints,historical=floats))
    stats["growth_groups"]=len(growth)
    quant=[]
    for name,orig in m["quant"].items():
        actual=Q(orig);expected=actual<2;encoded=oracle[name][0]<0;assert (int(traces[name]["exact"])<0)==encoded
        if expected!=encoded:stats["quantized_decision_changed"]+=1
        quant.append(dict(case=name,source=str(actual),expected_collision=expected,quantized_collision=encoded))
    stats["quantization_cases"]=len(quant)
    Path("examples.json").write_text(json.dumps(examples,indent=1))
    Path("growth.json").write_text(json.dumps(growth,indent=1))
    Path("quantization.json").write_text(json.dumps(quant,indent=1))
    print(json.dumps(dict(kind="trace",**stats)))
    for k,v in prof.items():print(json.dumps(dict(kind="profile",profile=k,**v)))
    for e in [*examples[:3],*[e for e in examples if e["profile"]=="epsilon"][:3],*[e for e in examples if e["profile"]=="overflow"][:2]]:print(json.dumps(dict(kind="example",**e)))
def perf():
    groups=collections.defaultdict(list)
    for row in csv.DictReader(open("perf.csv")):groups[row["profile"],row["scale"],row["rep"]].append(row)
    out=collections.defaultdict(list)
    for (pro,s,rep),rows in groups.items():
        assert len(rows)==3
        assert len(set((r["eligible"],r["total"],r["ops"],r["count"]) for r in rows))==1
        by={r["kind"]:int(r["ns"])/int(r["ops"]) for r in rows}
        out[pro,s].append((by,rows[0]["eligible"],rows[0]["total"]))
    for (pro,s),v in out.items():
        assert len(v)==9
        med=lambda k:statistics.median(d[k] for d,_,_ in v)
        print(json.dumps(dict(kind="perf",profile=pro,scale=int(s),eligible=int(v[0][1]),total=int(v[0][2]),int_ns=med("int"),algebra_ns=med("algebra"),historical_ns=med("historical"),int_over_algebra=statistics.median(d["int"]/d["algebra"] for d,_,_ in v),int_over_historical=statistics.median(d["int"]/d["historical"] for d,_,_ in v))))
{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()
