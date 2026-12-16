"""T21 follow-up: 100 pm timing vs 1 nm and 10 nm, matched physical inputs.
Adds controlled wider neighborhoods; no runtime changes."""
import csv,json,random,sys,collections,statistics
from fractions import Fraction as Q
from pathlib import Path
# Exact same independent oracle from T21.
src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
ns={};exec(src,ns);dist2=ns["dist2"];cmp=ns["cmp"]
SCALES=(100,1000,10000)
PROFILES=("points","parallel","cross","random","large",*(f"wide_{x}" for x in (50,100,101,200,500,1000)))
def add():
    corpus=json.loads(Path("physical.json").read_text())
    rows=[]
    for width in (50,100,101,200,500,1000):
        L=width*10000 # input units 0.1 nm
        for i in range(24):
            rng=random.Random(0x64F00D+width*100+i);o=2000000000 if i%2 else 0
            # Force extent in x to L; endpoints alternate skew, crossing, parallel, random.
            # Use offsets spanning near and away from contact with different z coordinates.
            if i%4==0:
                p=[[o,0,0],[o+L,L,L//2],[o,L,L//5+rng.randrange(-20000,20001)],[o+L,0,L//5+rng.randrange(-20000,20001)]]
            elif i%4==1:
                p=[[o,0,0],[o+L,0,0],[o+L//2,-L//2,19999+i],[o+L//2,L//2,19999+i]]
            elif i%4==2:
                p=[[o,0,0],[o+L,0,0],[o,20000+i-12,0],[o+L,20000+i-12,0]]
            else:
                p=[[o,0,0],[o+L,L//3,L//4],[o+rng.randrange(0,L+1),rng.randrange(-L//2,L//2),rng.randrange(-L//2,L//2)],[o+rng.randrange(0,L+1),rng.randrange(-L//2,L//2),rng.randrange(-L//2,L//2)]]
            name=f"wide_{width}:{i}";corpus["cases"][name]=dict(profile=f"wide_{width}",p=p,pad=20000)
            for s in (1,10,100,1000,10000):
                quantum=10000//s;q=lambda x:round(Q(x,quantum))
                rows.append([f"{name}|{s}",f"wide_{width}",s,q(20000),*[q(x) for t in p for x in t]])
    Path("physical.json").write_text(json.dumps(corpus,indent=1))
    with open("fixtures.csv","a") as f:csv.writer(f,lineterminator="\n").writerows(rows)
    print(json.dumps(dict(kind="added",physical=len(corpus["cases"]),wide=144,three_scales=3*len(corpus["cases"]))))
def select():
    corpus=json.loads(Path("physical.json").read_text())["cases"]
    traces={r["case"]:r for r in csv.DictReader(open("trace.csv"))}
    rows=list(csv.reader(open("fixtures.csv")));selected=[];coverage={}
    records=collections.defaultdict(dict)
    for row in rows:
        name,profile,s,pad,*xs=row;s=int(s)
        if s not in SCALES or profile not in PROFILES:continue
        base=name.rsplit("|",1)[0];t=traces[name];x=list(map(int,xs));p=[x[i:i+3] for i in range(0,12,3)]
        exp=cmp(dist2(p),int(pad)**2);orig=corpus[base];ref=cmp(dist2(orig["p"]),orig["pad"]**2)
        # Common set requires equal ternary decisions to physical original in all 3 scales and all 4 kernels.
        ok=exp==ref and all(int(t[k])==exp for k in ("checked","bounded","float_ticks","float_um"))
        records[base][s]=(row,ok,t,exp,ref)
    assert all(set(x)==set(SCALES) for x in records.values())
    for base,by in records.items():
        common=all(x[1] for x in by.values())
        for s,(row,ok,t,exp,ref) in by.items():
            profile=row[1];k=profile+"|"+str(s);d=coverage.setdefault(k,dict(profile=profile,scale=s,total=0,common=0,bounded_rejected=0,checked_rejected=0,width64=0,width128=0,fallback=0,quant_collision=0,float_collision=0,missed=0))
            d["total"]+=1
            d["width64"]+=int(t["width"]=="64");d["width128"]+=int(t["width"]=="128");d["fallback"]+=int(t["width"]=="0")
            d["bounded_rejected"]+=int(t["bounded"]=="9");d["checked_rejected"]+=int(t["checked"]=="9")
            d["quant_collision"]+=int((exp<0)!=(ref<0))
            d["float_collision"]+=int((int(t["float_ticks"])<0)!=(exp<0))
            d["missed"]+=int(not ok)
            if common: d["common"]+=1;selected.append(row)
    with open("perf-fixtures.csv","w") as f:csv.writer(f,lineterminator="\n").writerows(selected)
    Path("coverage.json").write_text(json.dumps(list(coverage.values()),indent=1))
    for d in coverage.values():print(json.dumps(dict(kind="coverage",**d)))
def paired():
    data=collections.defaultdict(list)
    for r in csv.DictReader(open("perf.csv")):data[r["profile"],r["scale"],r["rep"]].append(r)
    p=collections.defaultdict(dict)
    for (prof,scale,rep),v in data.items():
        assert len(v)==4
        assert len(set((r["ops"],r["eligible"],r["count"]) for r in v))==1
        p[prof,rep][int(scale)]={r["kind"]:int(r["ns"])/int(r["ops"]) for r in v}
    out=collections.defaultdict(list)
    for (prof,rep),d in p.items():
        assert set(d)==set(SCALES)
        out[prof].append(d)
    for prof,d in out.items():
        assert len(d)==9
        print(json.dumps(dict(kind="cross_scale",profile=prof,**{f"{k}_100pm_over_1nm":statistics.median(x[10000][k]/x[1000][k] for x in d) for k in ("checked","bounded","prepared","float")},**{f"{k}_100pm_over_10nm":statistics.median(x[10000][k]/x[100][k] for x in d) for k in ("checked","bounded","prepared","float")})))
{"add":add,"select":select,"paired":paired}[sys.argv[1]]()
