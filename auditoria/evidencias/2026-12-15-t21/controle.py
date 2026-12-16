import csv,statistics,json,collections
# Import the oracle without its command-line dispatch.
from pathlib import Path
src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
ns={};exec(src,ns)
dist2=ns["dist2"];cmp=ns["cmp"]
cases={}
for row in csv.reader(open("fixtures.csv")):
    name,profile,scale,pad,*x=row;x=list(map(int,x));p=[x[i:i+3] for i in range(0,12,3)]
    cases[name]=(cmp(dist2(p),int(pad)**2),profile,int(scale))
counts=collections.Counter();by=collections.defaultdict(collections.Counter)
for row in csv.DictReader(open("resgate.csv")):
    expectation,profile,scale=cases[row["case"]];a,b=map(int,(row["direct"],row["rescue"]))
    if a!=9:assert a==expectation
    if b!=9:assert b==expectation
    if a==9:counts["direct_reject"]+=1;by[scale]["direct_reject"]+=1
    if a==9 and b!=9:counts["rescued"]+=1;by[scale]["rescued"]+=1
    if a!=9 and b==9:counts["rescue_lost"]+=1
    if a==9 and b==9:counts["still_rejected"]+=1;by[scale]["still_rejected"]+=1
    counts["cases"]+=1
assert counts["cases"]==len(cases)
print(json.dumps(dict(kind="exact_rescue",**counts,by_scale=by)))
p=collections.defaultdict(list)
for row in csv.DictReader(open("aabb-perf.csv")):p[row["scale"],row["rep"]].append(row)
out=collections.defaultdict(list)
for (s,rep),v in p.items():
    assert len(v)==2 and len(set((x["eligible"],x["total"],x["ops"],x["count"]) for x in v))==1
    d={x["kind"]:int(x["ns"])/int(x["ops"]) for x in v};out[s].append((d,v[0]["eligible"],v[0]["total"]))
for s,v in out.items():
    assert len(v)==11
    print(json.dumps(dict(kind="aabb_perf",scale=int(s),integer_ns=statistics.median(d["int"] for d,_,_ in v),float_ns=statistics.median(d["float"] for d,_,_ in v),int_over_float=statistics.median(d["int"]/d["float"] for d,_,_ in v),eligible=int(v[0][1]),total=int(v[0][2]))))
