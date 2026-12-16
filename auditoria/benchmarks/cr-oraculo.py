"""Protocolo T21/T22 §5–§6 + continuidade §6–§7 — Ensaio C e comprimento→atraso: fixtures e oráculo independente.
Instrumento de auditoria; executado SOMENTE no GitHub Actions. Inteiros Python de precisão arbitrária; não importa Rust.

  gen T22_SUMS T20_FIXTURES   -> cr-somas.csv, cr-tracos.csv, cr-atraso.csv
  somas SAIDA / tracos SAIDA / atraso SAIDA   -> verificação (falha se houver divergência)
  perf ARQ / asm ARQ.s
"""
import csv,json,sys,random,math,collections,statistics,re
from pathlib import Path
SEED=0xC0DE1613   # fixado antes da execução
U64=2**64-1
METODOS=("seq_checked","seq_u128","lanes4","lanes8","tree","split32","threads2","threads4")

def gen(t22_sums,t20_fx):
    rng=random.Random(SEED)
    # ---- C1: somas com limiar estrito: entradas T22 (inteiras) + extremos de capacidade ----
    S=[]
    for name,scale,ths,vals in csv.reader(open(t22_sums)):S.append((f"t22:{name}",ths.split(";"),vals.split(";")))
    def add(name,v,ths):S.append((name,[str(t) for t in ths],[str(x) for x in v]))
    add("zero_vazio",[],[0,1]);add("zero",[0,0,0],[0,1]);add("um",[1],[0,1])
    add("max_exato",[U64],[U64-1,U64]);add("max_soma",[U64-5,2,3],[U64-1,U64]);add("misto",[U64-2**40,2**40-1,1,0],[U64-2,U64-1])
    add("cap_por_1",[U64,1],[0,U64]);add("cap_metades",[2**63,2**63],[0]);add("cap_muitos",[2**60]*16,[0])
    add("limite_split32",[2**32-1]*1000+[2**64-1-1000*(2**32-1)],[U64-1,U64])
    for i in range(300):
        n=rng.choice([2,3,5,17,100,1000,4096]);tot=rng.choice([U64-rng.randrange(0,3),U64+1+rng.randrange(0,3),rng.randrange(0,U64)])
        cuts=sorted(rng.randrange(0,tot+1) for _ in range(n-1));v=[b-a for a,b in zip([0]+cuts,cuts+[tot])]
        if any(x>U64 for x in v):continue
        add(f"perto_limite:{i}",v,[max(0,min(U64,tot+d)) for d in (-1,0,1)])
    with open("cr-somas.csv","w") as f:
        for n,t,v in S:f.write(f"{n},{';'.join(t)},{';'.join(v)}\n")
    # ---- C2: traços Uint: T20 + contrato de fronteira + simultaneidade permutada + capacidade ----
    T=[]
    cur=None
    for r in open(t20_fx).read().split("\n"):
        if not r:continue
        p=r.split(",")
        if p[0]=="C":cur=[f"t20:{p[1]}",int(p[3]),int(p[4]),int(p[5]),int(p[6]),[]];T.append(cur)
        else:cur[5].append((int(p[1]),int(p[2]),int(p[3]),int(p[4])))
    def case(n,th,refr,ini,steps,arr):T.append([n,th,refr,ini,steps,list(arr)])
    # Escala ilustrativa 100 = 1,0 (UINT-CONTRATO-DE-FRONTEIRA.md); tick ilustrativo 0,1 ms.
    case("contrato:acima_fim_refrat",150,3,13,20,[(0,1,20,100),(0,2,20,100)])
    case("contrato:expira_e_fim",150,3,13,20,[(0,1,20,100),(3,2,10,100)])
    case("contrato:expira_chega_fim",150,3,13,20,[(0,1,20,100),(3,2,10,100),(13,3,5,50)])
    case("contrato:expira_chega_fim_controle",150,3,13,20,[(0,1,20,100),(3,2,10,100),(13,3,5,75)])
    case("contrato:expira_consumida",150,3,0,20,[(0,1,10,100),(1,2,20,100),(5,3,20,100)])
    case("capacidade:intermediario",U64,2,0,8,[(0,1,5,2**64-4),(0,2,3,2),(3,3,4,3)])
    case("capacidade:excede",U64,2,0,6,[(0,1,5,U64),(1,2,3,1)])
    case("capacidade:lote",U64,2,0,4,[(0,1,3,2**63),(0,2,3,2**63)])
    for i in range(40):
        steps=rng.choice([50,300]);arr=[];k=1
        for t in range(steps):
            for _ in range(rng.choice([0,0,1,1,2,3,6])):arr.append((t,k,rng.randint(1,15),rng.choice([0,1,rng.randint(0,1000),rng.randint(0,2**40)])));k+=1
        tot=max(1,sum(a[3] for a in arr)//max(1,steps//4))
        base=f"rnd:{i}";th=rng.choice([0,rng.randint(0,2000),tot]);refr=rng.randint(1,10);ini=rng.choice([0,0,rng.randint(1,20)])
        case(base,th,refr,ini,steps,arr)
        for j in range(2):  # permutações das chegadas do mesmo instante (ordem no lote)
            a2=sorted(arr,key=lambda a:(a[0],rng.random()));case(f"{base}~perm{j}",th,refr,ini,steps,a2)
    with open("cr-tracos.csv","w") as f:
        for n,th,refr,ini,steps,arr in T:
            f.write(f"C,{n},{th},{refr},{ini},{steps}\n")
            for a in arr:f.write(f"A,{a[0]},{a[1]},{a[2]},{a[3]}\n")
    # ---- §7: comprimento -> atraso ----
    A=[];speeds=[(1,1),(5,1),(1000,1),(10000,1),(1,3),(7,3),(3,7),(2**32-1,1),(1,2**32-1),(10**6,999983)]
    def at(n,Q,p,q,t0=0):A.append((n,Q,p,q,t0))
    for p,q in speeds:
        for n in (0,1,2,3,10,1000,10**6,10**9):
            X=(n*p)**2;b=X//(q*q)
            for Q in sorted({b-1,b,b+1,-(-X//(q*q))}):
                if Q>=0:at(f"fronteira:{p}/{q}:{n}:{Q-b}",Q,p,q)
        for i in range(20):at(f"rnd:{p}/{q}:{i}",rng.randrange(0,2**62),p,q)
        for Q in (0,1,2,3,4):at(f"pequeno:{p}/{q}:{Q}",Q,p,q)
        lim=(2**128-1)//(q*q)
        for Q in (lim,lim+1):
            if Q<2**128:at(f"cap:{p}/{q}:{Q-lim}",Q,p,q)
        at(f"chegada_max:{p}/{q}",4,p,q,U64-1);at(f"chegada_cap:{p}/{q}",10**12,p,q,U64-1)
    with open("cr-atraso.csv","w") as f:
        for n,Q,p,q,t0 in A:f.write(f"{n},{Q},{p},{q},{t0}\n")
    print(json.dumps(dict(kind="cr-fixtures",somas=len(S),tracos=len(T),atraso=len(A),seed=SEED)))

def fail(msg):sys.exit(msg)

def somas(out):
    cases={}
    for line in open("cr-somas.csv"):
        n,t,v=line.rstrip("\n").split(",");cases[n]=([int(x) for x in t.split(";")],[int(x) for x in v.split(";")] if v else [])
    seen=collections.defaultdict(set);bad=[];cnt=collections.Counter()
    for r in csv.DictReader(open(out)):
        n,m=r["case"],r["method"]
        if m in seen[n]:bad.append((n,m,"duplicado"));continue
        seen[n].add(m);th,v=cases[n];tot=sum(v)
        if tot>U64:
            cnt["capacidade"]+=1
            if (r["total"],r["decisions"])!=("CAP","CAP"):bad.append((n,m,"capacidade não explicitada"))
        else:
            exp=";".join("1" if tot>t else "0" for t in th)
            if r["total"]!=str(tot) or r["decisions"]!=exp:bad.append((n,m,r["total"],tot))
            cnt["decisoes"]+=len(th);cnt["disparos"]+=exp.count("1")
    for n in cases:
        if seen[n]!=set(METODOS):bad.append((n,"métodos",sorted(seen[n])))
    print(json.dumps(dict(kind="aceite-C1",ok=not bad,casos=len(cases),metodos=len(METODOS),divergencias=len(bad),first=bad[:10],**cnt)))
    if bad:fail("ACEITE C1 REPROVADO")

def simulate(name,th,refr,ini,steps,arr):
    live={};ru=ini or None;out=[]
    for t in range(steps):
        expired=sorted(i for i,(E,m) in live.items() if E==t)
        for i in expired:del live[i]
        batch=[a for a in arr if a[0]==t]
        for a in batch:live[a[1]]=(t+a[2],a[3])
        integ=sum(m for E,m in live.values())
        if integ>U64 or any(t+a[2]>U64 for a in batch):out.append(f"{t},FALHA:Overflow,,,,,,");break
        released=ru==t;cur=None if released else ru
        fired=cur is None and integ>th
        fut=t+refr if fired else cur
        consumed=sorted(live) if fired else []
        if fired:live={}
        ru=fut;rem=0 if fired else integ
        ws=[E for E,m in live.values()]+([ru] if ru is not None else [])
        nw=str(min(ws)) if ws else "-"
        out.append(f"{t},{integ},{rem},{int(fired)},{int(released)},{nw},{';'.join(map(str,expired))},{';'.join(map(str,consumed))}")
    return out

def tracos(out):
    T={};cur=None
    for line in open("cr-tracos.csv"):
        p=line.rstrip("\n").split(",")
        if p[0]=="C":
            if p[1] in T:fail(f"caso duplicado {p[1]}")
            cur=[int(p[2]),int(p[3]),int(p[4]),int(p[5]),[]];T[p[1]]=cur
        else:cur[4].append(tuple(map(int,p[1:])))
    got=collections.defaultdict(list)
    for line in list(open(out))[1:]:
        p=line.rstrip("\n").split(",",2);got[(p[0],p[1])].append(p[2])
    bad=[];cnt=collections.Counter();exp_all={}
    for n,(th,refr,ini,steps,arr) in T.items():
        exp=simulate(n,th,refr,ini,steps,arr);exp_all[n]=exp
        cnt["passos"]+=len(exp);cnt["disparos"]+=sum(1 for e in exp if e.split(",")[3:4]==["1"]);cnt["falhas_capacidade"]+=sum(1 for e in exp if "FALHA" in e)
        for impl in ("uint",)+METODOS:
            g=got.get((n,impl))
            if g!=exp:
                first=next((i for i,(a,b) in enumerate(zip(g or [],exp)) if a!=b),min(len(g or []),len(exp)))
                bad.append(dict(case=n,impl=impl,passo=first,obtido=(g or [None])[first] if g and first<len(g) else None,esperado=exp[first] if first<len(exp) else None))
    for n in T:
        if "~perm" in n and exp_all[n]!=exp_all[n.split("~")[0]]:bad.append(dict(case=n,impl="oráculo",erro="permutação altera traço"))
    extra=set(k for k in got)-{(n,i) for n in T for i in ("uint",)+METODOS}
    if extra:bad.append(dict(erro="traços inesperados",n=len(extra)))
    print(json.dumps(dict(kind="aceite-C2",ok=not bad,casos=len(T),implementacoes=1+len(METODOS),divergencias=len(bad),first=bad[:10],**cnt)))
    if bad:fail("ACEITE C2 REPROVADO")

def atraso(out):
    rows={r["case"]:r for r in csv.DictReader(open(out))}
    bad=[];diag=collections.Counter();mono=collections.defaultdict(list)
    for line in open("cr-atraso.csv"):
        n,Q,p,q,t0=line.rstrip("\n").split(",");Q,p,q,t0=int(Q),int(p),int(q),int(t0);r=rows.get(n)
        if r is None:bad.append((n,"ausente"));continue
        X=Q*q*q
        if X>=2**128:e="CAP"
        else:
            m=math.isqrt(X);m=m if m*m==X else m+1;k=-(-m//p);e=str(k) if k<=U64 else "CAP"
        if e!="CAP":  # verificação independente da definição: mínimo n com (n p)^2 >= Q q^2
            k=int(e)
            if not ((k*p)**2>=X and (k==0 or ((k-1)*p)**2<X)):bad.append((n,"oráculo","minimalidade"))
            if Q>0 and k<1:bad.append((n,"instantâneo"))
        ch="CAP" if e=="CAP" or t0+int(e)>U64 else str(t0+int(e))
        if r["exato"]!=e or r["chegada"]!=ch:bad.append((n,r["exato"],e,r["chegada"],ch))
        if e!="CAP":
            diag["casos_dentro"]+=1
            for c in ("duas","float"):
                if r[c]!=e:
                    diag[f"{c}_difere"]+=1
                    if r[c]!="CAP" and int(r[c])<int(e):diag[f"{c}_adiantado"]+=1
                    elif r[c]!="CAP":diag[f"{c}_atrasado"]+=1
                if Q>0 and r[c]=="0":diag[f"{c}_instantaneo_Q>0"]+=1
            mono[(p,q)].append((Q,int(e),r["duas"],r["float"]))
        else:diag["capacidade_explicita"]+=1
    for k,v in mono.items():
        v.sort()
        for i,c in enumerate(("exato","duas","float")):
            xs=[(a[0],int(a[1+i])) for a in v if str(a[1+i])!="CAP"]
            diag[f"{c}_monotonia_violada"]+=sum(1 for (q1,a),(q2,b) in zip(xs,xs[1:]) if q2>q1 and b<a)
    if diag["exato_monotonia_violada"]:bad.append(("monotonia",diag["exato_monotonia_violada"]))
    print(json.dumps(dict(kind="aceite-atraso",ok=not bad,casos=len(rows),divergencias=len(bad),first=bad[:10],**diag)))
    if bad:fail("ACEITE ATRASO REPROVADO")

def perf(f):
    L=collections.defaultdict(list)
    for r in csv.DictReader(open(f)):
        k=(r["kind"],int(r["size"]),r["method"]);reps=int(r["reps_por_lote"]);ns=int(r["ns"]);size=int(r["size"])
        if r["kind"]=="reduce":L[k].append((ns/(reps*size),ns/reps))
        elif r["kind"].startswith("units"):L[k].append((ns/(reps*size),ns/reps))
        elif r["kind"]=="uint_step":L[k].append((ns/(reps*size),ns/reps))
        elif r["kind"].startswith("atraso"):L[k].append((ns/(reps*size),ns/(reps*size)))
    for (kind,size,m),v in sorted(L.items()):
        a=sorted(x[0] for x in v);b=sorted(x[1] for x in v)
        print(json.dumps(dict(kind="perf-C",tipo=kind,tamanho=size,metodo=m,lotes=len(v),ns_por_elemento_mediana=statistics.median(a),
            ns_por_elemento_min=a[0],ns_por_elemento_max=a[-1],ns_por_operacao_mediana=statistics.median(b))))

def asm(path):
    funcs={};cur=None;types=set()
    for line in open(path,errors="replace"):
        m=re.match(r"\s*\.type\s+([^,]+),\s*[@%]function",line)
        if m:types.add(m.group(1).strip());continue
        m=re.match(r"^([^\s:]+):",line)
        if m and m.group(1) in types:
            cur=m.group(1) if re.match(r"^(cr_|ca_)",m.group(1)) else None
            if cur:funcs[cur]=collections.Counter()
            continue
        if cur is None:continue
        if line.startswith(".Lfunc_end") or ".cfi_endproc" in line:cur=None;continue
        s=line.strip()
        if not s or s.startswith((".","#","//")) or s.endswith(":"):continue
        op=s.split()[0];funcs[cur]["_total"]+=1
        if re.search(r"%[xyz]mm\d+|\bv\d+\.(2d|4s|8h|16b|2s|1d|4h|8b)\b|\bq\d+\b",s):funcs[cur]["_vetor"]+=1;funcs[cur]["v:"+op]+=1
    for nm,c in sorted(funcs.items()):
        print(json.dumps(dict(kind="asm-C",funcao=nm,instrucoes=c["_total"],instrucoes_vetoriais=c["_vetor"],
            mnemonicos_vetoriais={k[2:]:v for k,v in c.most_common() if k.startswith("v:")})))

cmd=sys.argv[1]
if cmd=="gen":gen(sys.argv[2],sys.argv[3])
elif cmd=="somas":somas(sys.argv[2])
elif cmd=="tracos":tracos(sys.argv[2])
elif cmd=="atraso":atraso(sys.argv[2])
elif cmd=="perf":perf(sys.argv[2])
elif cmd=="asm":asm(sys.argv[2])
else:raise SystemExit("modo desconhecido")
