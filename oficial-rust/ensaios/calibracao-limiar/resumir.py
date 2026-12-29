import csv,json,collections
with open("resultado.csv",newline="") as f: rows=list(csv.DictReader(f))
assert len(rows)==2268, len(rows)
groups=collections.defaultdict(list)
for r in rows:
    case=r["case"]
    if case.startswith("full_spread_"):
        typ=case.rsplit("_",1)[0]
    else: typ=case
    groups[(int(r["duration_us"]),int(r["threshold_pct"]),typ)].append(r)
result=[]
for (d,p,k), rs in sorted(groups.items()):
    result.append(dict(dur_us=d,threshold_pct=p,case=k,n=len(rs),any_fire=sum(int(r["fires"])>0 for r in rs),complete=sum(int(r["full_same_fire"]) for r in rs),fragmented=sum(int(r["fragmented"]) for r in rs),fires=sum(int(r["fires"]) for r in rs),first_origins_total=sum(int(r["first_origins"]) for r in rs)))
with open("resumo.json","w") as f:json.dump(result,f,indent=2)
print("SUMMARY_BEGIN")
for r in result: print(f'{r["dur_us"]},{r["threshold_pct"]},{r["case"]},{r["n"]},{r["any_fire"]},{r["complete"]},{r["fragmented"]},{r["fires"]},{r["first_origins_total"]}')
print("SUMMARY_END")
