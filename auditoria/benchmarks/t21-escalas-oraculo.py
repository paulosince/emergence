"""Fixed physical fixtures in 0.1 nm units. Independent Fraction geometric oracle (T21)."""
import csv,sys,json,random,collections,statistics
from fractions import Fraction as Q
from pathlib import Path
src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
ns={};exec(src,ns)
dist2=ns["dist2"];cmp=ns["cmp"];aabb=ns["aabb"]
SCALES=[1,10,100,1000,10000] # ticks per micrometer
R=20000 # 2 um in 0.1nm reference units, historical test fixture
def gen():
    corpus={};groups={}
    def add(name,profile,p,pad=R):
        corpus[name]=dict(profile=profile,p=p,pad=pad)
    P=lambda x,y=0,z=0:[x,y,z]
    # Controls near all candidate quantum boundaries; offsets in 0.1 nm.
    for d in [-9999,-5001,-5000,-4999,-2500,-1001,-1000,-999,-501,-500,-499,-101,-100,-99,-51,-50,-49,-11,-10,-9,-6,-5,-4,-1,0,1,4,5,6,9,10,11,49,50,51,99,100,101,499,500,501,999,1000,1001,2500,4999,5000,5001,9999]:
        for o in (0,2000000000): # exact translation of 0 or 200 mm, not a robot parameter
            a=P(o);b=P(o+R+d)
            add(f"boundary:p:{d}:{o}","boundary",[a,a,b,b])
            add(f"boundary:c:{d}:{o}","boundary",[P(o-50000),P(o+50000),P(o,-50000,R+d),P(o,50000,R+d)])
            add(f"boundary:l:{d}:{o}","boundary",[P(o),P(o+100000),P(o,R+d),P(o+100000,R+d)])
    for i in range(96):
        rng=random.Random(0x21BEEF+i)
        o=2000000000 if i%2 else 0
        # source sampled in 0.1nm; aligned controls mixed with arbitrary source ticks.
        z=lambda lo,hi:rng.randrange(lo,hi+1)*1000 if i%3==0 else rng.randrange(lo*1000,hi*1000+1)
        a=P(o+z(-50,50),z(-50,50),z(-50,50))
        b=[a[k]+z(-35,35) for k in range(3)]
        add(f"points:{i}","points",[a,a,b,b])
        sep=R+z(-15,15)
        add(f"parallel:{i}","parallel",[P(o,0),P(o+100000,0),P(o,sep),P(o+100000,sep)])
        add(f"cross:{i}","cross",[P(o-50000),P(o+50000),P(o,-50000,sep),P(o,50000,sep)])
        add(f"random:{i}","random",[[o+z(-100,100),z(-100,100),z(-100,100)] for _ in range(4)])
        # 100 um-scale local extent, deliberately larger than a 10um historical step.
        add(f"large:{i}","large",[[o+z(-500,500),z(-500,500),z(-500,500)] for _ in range(4)])
    # Fixed first-safe growth alternatives with near-threshold offsets.
    for k,d in enumerate([1,5,10,49,50,51,99,100,101,499,500,501,999,1000,1001,4999,5000,5001]):
        g=f"growth:{k}";groups[g]=[]
        o=0 if k%2 else 2000000000
        for j,x in enumerate([R-d,R,R+d]):
            name=f"{g}:{j}";add(name,"growth",[P(o+x,-50000),P(o+x,50000),P(o,-100000),P(o,100000)]);groups[g].append(name)
    Path("physical.json").write_text(json.dumps(dict(cases=corpus,groups=groups),indent=1))
    with open("fixtures.csv","w") as f:
        w=csv.writer(f,lineterminator="\n")
        for s in SCALES:
            quantum=10000//s
            for name,c in corpus.items():
                q=lambda x:round(Q(x,quantum))
                w.writerow([f"{name}|{s}",c["profile"],s,q(c["pad"]),*[q(x) for p in c["p"] for x in p]])
    print(json.dumps(dict(kind="fixtures",physical=len(corpus),scales=SCALES,total=len(corpus)*len(SCALES),growth_groups=len(groups))))
def verify():
    corpus=json.loads(Path("physical.json").read_text())
    original={}
    for n,c in corpus["cases"].items():
        p=c["p"];r=c["pad"];d=dist2(p);original[n]=(cmp(d,r*r),aabb(p,r),d)
    fixtures={}
    for row in csv.reader(open("fixtures.csv")):
        name,profile,s,r,*x=row;s=int(s);r=int(r);x=list(map(int,x));p=[x[i:i+3] for i in range(0,12,3)]
        fixtures[name]=(profile,s,r,p)
    by=collections.defaultdict(collections.Counter);bp=collections.defaultdict(collections.Counter);tr={};examples=[]
    for row in csv.DictReader(open("trace.csv")):
        n=row["case"];name=n.rsplit("|",1)[0];profile,s,r,p=fixtures[n]
        exp=cmp(dist2(p),r*r);box=aabb(p,r);ref,refbox,_=original[name]
        b=by[s];k=bp[(s,profile)];tr[n]=(exp,int(row["bounded"]),int(row["float_ticks"]),int(row["float_um"]),box)
        for d in (b,k):
            d["cases"]+=1;d["width_"+row["width"]]+=1
            if exp!=ref:d["quant_relation"]+=1
            if (exp<0)!=(ref<0):d["quant_collision"]+=1
            if ref<0 and exp>=0:d["quant_missed_collision"]+=1
            if ref>=0 and exp<0:d["quant_false_collision"]+=1
            if box!=refbox:d["quant_aabb"]+=1
            if ref<0 and not box:d["quant_aabb_misses_physical_collision"]+=1
            if int(row["checked"])==9:d["checked_rejected"]+=1
            if int(row["bounded"])==9:d["bounded_rejected"]+=1
            for t in ("float_ticks","float_um"):
                v=int(row[t])
                if v!=exp:d[t+"_relation"]+=1
                if (v<0)!=(exp<0):d[t+"_collision"]+=1
                if (v<0)!=(ref<0):d[t+"_physical_collision"]+=1
        assert int(row["aabb_int"])==int(box)
        if int(row["float_aabb"])!=int(box):b["float_aabb_mismatch"]+=1
        for key in ("checked","bounded"):
            v=int(row[key]);assert v==9 or v==exp,(n,key,v,exp)
        if exp!=ref and len(examples)<60:examples.append(dict(case=n,reference=ref,quantized=exp,integer=int(row["bounded"])))
    assert set(tr)==set(fixtures)
    growth=[]
    for s in SCALES:
        for g,names in corpus["groups"].items():
            ref=next((n for n in names if original[n][0]>=0),None)
            quant=next((n for n in names if tr[f"{n}|{s}"][0]>=0),None)
            bounded=next((n for n in names if tr[f"{n}|{s}"][1] in (0,1)),None)
            f=next((n for n in names if tr[f"{n}|{s}"][2]>=0),None)
            assert quant==bounded
            if ref!=quant:by[s]["growth_quant_changed"]+=1
            if f!=quant:by[s]["growth_float_changed"]+=1
            by[s]["growth_groups"]+=1
            growth.append(dict(scale=s,group=g,source=ref,quantized=quant,bounded=bounded,float_ticks=f))
    Path("growth.json").write_text(json.dumps(growth,indent=1))
    Path("examples.json").write_text(json.dumps(examples,indent=1))
    for s,v in by.items():print(json.dumps(dict(kind="scale",scale=s,**v)))
    for (s,p),v in bp.items():print(json.dumps(dict(kind="profile",scale=s,profile=p,**v)))
def perf():
    p=collections.defaultdict(list)
    for r in csv.DictReader(open("perf.csv")):p[r["profile"],r["scale"],r["rep"]].append(r)
    out=collections.defaultdict(list)
    for (prof,s,_),v in p.items():
        assert len(v)==4
        assert len(set((r["eligible"],r["total"],r["n64"],r["ops"],r["count"]) for r in v))==1
        out[prof,s].append(({r["kind"]:int(r["ns"])/int(r["ops"]) for r in v},v[0]))
    for (prof,s),v in out.items():
        assert len(v)==9
        med=lambda k:statistics.median(d[k] for d,_ in v)
        row=v[0][1]
        print(json.dumps(dict(kind="perf",profile=prof,scale=int(s),eligible=int(row["eligible"]),total=int(row["total"]),n64=int(row["n64"]),checked_ns=med("checked"),bounded_ns=med("bounded"),prepared_ns=med("prepared"),float_ns=med("float"),bounded_over_float=statistics.median(d["bounded"]/d["float"] for d,_ in v),prepared_over_float=statistics.median(d["prepared"]/d["float"] for d,_ in v))))
{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()
