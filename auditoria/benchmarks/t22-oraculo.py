"""T22: oráculo independente (Fraction e reimplementação Python das ordens de soma) e resumos.
Não importa o código Rust; não altera motor, fixtures históricas nem parâmetros.
Subcomandos:
  sums-gen                      -> sums.csv
  sums-verify TRACE             -> confere bits de cada ordem e decisões contra Fraction
  geo-verify FIXTURES TRACE TAG -> decisões ternárias/binárias de cada variante contra Fraction (dist2 do T21)
  ident DIR                     -> compara traços de cada build com opt-level=2 (sha256)
  perf FILES...                 -> medianas por build e razões pareadas
"""
import csv,json,sys,random,statistics,struct,hashlib,collections,math
from fractions import Fraction as Q
from pathlib import Path

def sums_gen():
    rows=[]
    rng=random.Random(0x22D0)
    for scale in (10,1000,10**6,10**9):
        for n in (2,3,4,8,16,64,256,1024,4096):
            for dist in ("uniform","mixed","decimal"):
                for k in range(8 if n<=256 else 3):
                    if dist=="uniform":v=[rng.randint(1,scale) for _ in range(n)]
                    elif dist=="mixed":v=[rng.randint(1,scale)*(10**rng.randint(0,6)) for _ in range(n)]
                    else:v=[(scale//10)*rng.randint(1,9)+rng.choice((0,0,0,1)) for _ in range(n)]
                    tot=sum(v)
                    # limiar estrito: total-1 (dispara), total (não dispara), total+1 (não dispara) no decimal exato
                    rows.append([f"{dist}:{scale}:{n}:{k}",scale,f"{tot-1};{tot};{tot+1}",";".join(map(str,v))])
    with open("sums.csv","w") as f:csv.writer(f,lineterminator="\n").writerows(rows)
    print(json.dumps(dict(kind="sums-fixtures",rows=len(rows),values=sum(len(r[3].split(";")) for r in rows))))

# Reimplementação Python (IEEE binary64, arredondamento ao mais próximo), independente do Rust.
def p_seq(x):
    s=0.0
    for v in x:s+=v
    return s
def p_rev(x):return p_seq(list(reversed(x)))
def p_pair(x):
    if not x:return 0.0
    if len(x)==1:return x[0]
    m=len(x)//2;return p_pair(x[:m])+p_pair(x[m:])
def p_lanes(K):
    def f(x):
        acc=[0.0]*K;full=len(x)-len(x)%K
        for i in range(full):acc[i%K]+=x[i]
        for j,v in enumerate(x[full:]):acc[j]+=v
        return p_seq(acc)
    return f
def p_kahan(x):
    s=c=0.0
    for v in x:y=v-c;t=s+y;c=(t-s)-y;s=t
    return s
def p_sorted(x):return p_seq(sorted(x))
PY={"seq":p_seq,"rev":p_rev,"pairwise":p_pair,"lanes4":p_lanes(4),"lanes8":p_lanes(8),"kahan":p_kahan,"sorted":p_sorted}
def fb(s):return struct.unpack(">d",int(s).to_bytes(8,"big"))[0]
def ulps(a,exact):
    # distância em ulps de binary64 entre o valor obtido e o valor exato (racional)
    if Q(a)==exact:return 0
    return abs(Q(a)-exact)/Q(math.ulp(float(exact)))

def sums_verify(trace):
    data={}
    for r in csv.reader(open("sums.csv")):
        scale=int(r[1]);thr=[int(t) for t in r[2].split(";")];ints=[int(v) for v in r[3].split(";")]
        data[r[0]]=(scale,thr,ints)
    seen=collections.Counter();stats=collections.defaultdict(collections.Counter);worst=collections.defaultdict(lambda:Q(0))
    disagree=collections.Counter();per_row=collections.defaultdict(dict);examples=[]
    for row in csv.DictReader(open(trace)):
        name,var=row["case"],row["variant"];scale,thr,ints=data[name]
        x=[float(v)/float(scale) for v in ints]   # mesma conversão do Rust: int->f64 / scale->f64
        got=fb(row["bits"]);py=PY[var](x)
        assert struct.pack(">d",got)==struct.pack(">d",py),(name,var,got,py)
        rep=sum((Q(v) for v in x),Q(0))           # soma exata das entradas já representadas
        dec=Q(sum(ints),scale)                     # soma decimal exata (física pretendida)
        fire=row["fire"];seen[var]+=1
        dist=name.split(":")[0];key=(var,dist,scale)
        for i,t in enumerate(thr):
            tf=float(t)/float(scale)
            f=fire[i]=="1";assert f==(got>tf)
            truth_rep=rep>Q(tf);truth_dec=dec>Q(t,scale)
            st=stats[key];st["decisions"]+=1
            if f!=truth_rep:st["flip_vs_rep"]+=1;st["spurious_vs_rep" if f else "omitted_vs_rep"]+=1
            if f!=truth_dec:st["flip_vs_dec"]+=1;st["spurious_vs_dec" if f else "omitted_vs_dec"]+=1
            if f!=truth_dec and len(examples)<40 and var=="seq":examples.append(dict(case=name,variant=var,threshold=f"{t}/{scale}",fired=f,decimal_truth=truth_dec))
        u=ulps(got,rep);worst[key]=max(worst[key],u)
        st=stats[key];st["sums"]+=1;st["exact_rep"]+=int(Q(got)==rep);st["ulp_total_x1000"]+=int(u*1000)
        per_row[name][var]=fire
    for name,v in per_row.items():
        if len(set(v.values()))>1:disagree[name.split(":")[0]]+=1
    assert len(set(seen.values()))==1 and seen["seq"]==len(data)
    for (var,dist,scale),st in sorted(stats.items(),key=lambda kv:(kv[0][1],kv[0][2],kv[0][0])):
        print(json.dumps(dict(kind="sum",variant=var,dist=dist,scale=scale,worst_ulps=float(worst[(var,dist,scale)]),
            mean_ulps=st["ulp_total_x1000"]/1000/st["sums"],**{k:v for k,v in st.items() if k!="ulp_total_x1000"})))
    print(json.dumps(dict(kind="sum-order-disagreement",rows_with_any_decision_difference_between_orders=dict(disagree),rows=len(data))))
    Path("sums-examples.json").write_text(json.dumps(examples,indent=1))

def geo_verify(fixtures,trace,tag):
    src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
    ns={};exec(src,ns);dist2=ns["dist2"];cmp=ns["cmp"]
    fx={}
    for r in csv.reader(open(fixtures)):
        x=list(map(int,r[4:]));fx[r[0]]=(r[1],int(r[2]),int(r[3]),[x[i:i+3] for i in range(0,12,3)])
    cols=["ticks_orig","ticks_base","ticks_fma","ticks_rev","um_orig","um_base","um_fma","um_rev"]
    st=collections.defaultdict(collections.Counter);cases=collections.defaultdict(list);n=0
    for r in csv.DictReader(open(trace)):
        prof,s,pad,p=fx[r["case"]];truth=cmp(dist2(p),pad*pad);n+=1
        ex=int(r["exact"]);assert ex==9 or ex==truth,(r["case"],ex,truth)
        k=(s,);st[k]["cases"]+=1;st[k]["exact_rejected"]+=int(ex==9)
        assert r["ticks_orig"]==r["ticks_base"] and r["um_orig"]==r["um_base"]
        for c in cols:
            v=int(r[c])
            if v==9:st[k][c+"_nan"]+=1;continue
            if v!=truth:st[k][c+"_ternary"]+=1;cases[c].append(r["case"])
            if (v<0)!=(truth<0):st[k][c+"_collision"]+=1;st[k][c+("_omitted" if truth<0 else "_false")]+=1
        for a,b in [("ticks_base","ticks_fma"),("ticks_base","ticks_rev"),("um_base","um_fma"),("um_base","um_rev")]:
            if r[a]!=r[b]:st[k][f"{b}_differs_from_base"]+=1
    assert n==len(fx)
    for k,v in sorted(st.items()):print(json.dumps(dict(kind="geo",corpus=tag,scale=k[0],**v)))
    tot=collections.Counter()
    for v in st.values():tot.update(v)
    print(json.dumps(dict(kind="geo-total",corpus=tag,**tot)))
    Path(f"geo-{tag}-casos.json").write_text(json.dumps({c:v for c,v in cases.items()},indent=1))

def ident(d):
    d=Path(d);out=[]
    builds=sorted(p.name for p in d.iterdir() if p.is_dir())
    files=sorted({f.name for b in builds for f in (d/b).iterdir()})
    for f in files:
        h={b:hashlib.sha256((d/b/f).read_bytes()).hexdigest() for b in builds if (d/b/f).exists()}
        out.append(dict(kind="identity",trace=f,builds=len(h),identical=len(set(h.values()))==1,sha256=h))
    for o in out:print(json.dumps(o))
    # Expectativa explícita (protocolo 16/12, §7): 4 builds × 8 traços, todos idênticos; senão, falhar.
    problems=[]
    if builds!=sorted(BUILDS):problems.append(f"builds {builds} != {sorted(BUILDS)}")
    if files!=sorted(TRACES):problems.append(f"traços {files} != {sorted(TRACES)}")
    problems+=[f"{o['trace']}: presente em {o['builds']}/{len(BUILDS)}" for o in out if o["builds"]!=len(BUILDS)]
    problems+=[f"{o['trace']}: divergente entre builds" for o in out if not o["identical"]]
    print(json.dumps(dict(kind="identity-check",ok=not problems,problems=problems)))
    if problems:raise SystemExit("identidade entre builds reprovada: "+"; ".join(problems))
BUILDS=("o1","o2","o3","o3n")
TRACES=("t19-conversao.csv","t20-controles.txt","t20-limiar.csv","t21-escalas.csv","t21-geometria.csv","t22-geo-escalas.csv","t22-geo-t21.csv","t22-somas.csv")

def perf(files):
    # Cada arquivo: perf-<build>-r<rodada>.csv. Mediana dos 9 lotes por (build,rodada,grupo,kind);
    # razões pareadas dentro da mesma rodada (builds executados em sequência, ordem alternada).
    med=collections.defaultdict(dict);meta={}
    for f in files:
        b,r=Path(f).stem.split("-")[1:3]
        rows=collections.defaultdict(list)
        for x in csv.DictReader(open(f)):
            g=(x["part"],x["group"],x["scale"]);rows[g,x["kind"]].append(int(x["ns"])/int(x["ops"]))
            meta[g]=(int(x["eligible"]),int(x["total"]))
        for (g,k),v in rows.items():assert len(v)==9;med[(b,r)][g,k]=statistics.median(v)
    builds=sorted({b for b,_ in med});rounds=sorted({r for _,r in med})
    keys=sorted({k for v in med.values() for k in v})
    for g,k in keys:
        row=dict(kind="perf",part=g[0],group=g[1],scale=int(g[2]),variant=k,eligible=meta[g][0],total=meta[g][1])
        for b in builds:row[f"{b}_ns"]=statistics.median(med[(b,r)][g,k] for r in rounds)
        for b in builds:
            if b!="o2":row[f"{b}_over_o2"]=statistics.median(med[(b,r)][g,k]/med[("o2",r)][g,k] for r in rounds)
        print(json.dumps(row))
    # razões entre variantes dentro do mesmo build/rodada
    for b in builds:
        for g in sorted({g for g,_ in keys}):
            ks=[k for gg,k in keys if gg==g]
            base="f_base" if g[0]=="geo" else "seq"
            r=dict(kind="perf-ratio",build=b,part=g[0],group=g[1],scale=int(g[2]),reference=base)
            for k in ks:
                if k!=base:r[f"{k}_over_{base}"]=statistics.median(med[(b,rr)][g,k]/med[(b,rr)][g,base] for rr in rounds)
            print(json.dumps(r))

cmd=sys.argv[1]
if cmd=="sums-gen":sums_gen()
elif cmd=="sums-verify":sums_verify(sys.argv[2])
elif cmd=="geo-verify":geo_verify(*sys.argv[2:5])
elif cmd=="ident":ident(sys.argv[2])
elif cmd=="perf":perf(sys.argv[2:])
else:raise SystemExit("modo desconhecido")
