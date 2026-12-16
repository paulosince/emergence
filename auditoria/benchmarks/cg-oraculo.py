"""Protocolo T21/T22 (16/12) — oráculo independente e corpus do Ensaio A; resumo do Ensaio B.
Instrumento de auditoria (não runtime). Não importa código Rust.
Oráculo: `dist2` e `aabb` do T21 (Fraction; mínimo da quadrática no retângulo), carregados sem edição.

  gen T21_FIXTURES ESC_FIXTURES ESC_PHYSICAL T21_META  -> cg-fixtures.csv, cg-meta.json
  verify TRACE                                         -> aceite A (falha se houver qualquer violação)
  perf FILES...                                        -> resumo do Ensaio B
"""
import csv,json,sys,random,statistics,collections,math
from fractions import Fraction as Q
from pathlib import Path
src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
ns={};exec(src,ns);dist2=ns["dist2"];cmp=ns["cmp"];aabb=ns["aabb"]
LO,HI=-2**63,2**63-1
SEED=0xC0DE1612  # fixado antes da execução

def fits(p,pad):return all(LO<=x<=HI for q in p for x in q) and pad<=HI

def adversarial():
    """Corpus adversarial fixado previamente (protocolo §3.4.2)."""
    out=[];rng=random.Random(SEED)
    def A(name,fam,pad,p):
        if fits(p,pad):out.append((name,fam,pad,[list(q) for q in p]))
    P=lambda x=0,y=0,z=0:[x,y,z]
    bases=[0,2**53-1,2**53,2**53+1,-(2**53)-3,2**62,-(2**62)]
    # 1. Limite de contato ponto-ponto: eixo e terna pitagórica (2,3,6) -> 7; abaixo/igual/acima.
    for k in [1,3,1000,2**20,2**40,2**50,2**52,2**53,2**58]:
        for b in bases:
            a=P(b);q=P(b+2*k,3*k,6*k);q2=P(b+k)
            for dr in (-1,0,1):
                A(f"pp7:{k}:{b}:{dr}","contact",7*k+dr,[a,a,q,q])
                A(f"ppx:{k}:{b}:{dr}","contact",k+dr,[a,a,q2,q2])
    # 2. Tangência entre segmentos: cruzados (separação em z) e paralelos.
    for L in [10,2**20,2**40,2**52,2**53,2**60]:
        for h in [1,7,2**30,2**52]:
            for b in (0,2**53+1,-(2**62)):
                cr=[P(b-L),P(b+L),P(b,-L,h),P(b,L,h)];pa=[P(b),P(b+L),P(b,h),P(b+L,h)]
                for dr in (-1,0,1):
                    A(f"tcross:{L}:{h}:{b}:{dr}","tangent",h+dr,cr)
                    A(f"tpar:{L}:{h}:{b}:{dr}","tangent",h+dr,pa)
    # 3. Degenerados: segmentos nulos, colineares sobrepostos/disjuntos, extremidade compartilhada, ponto sobre o interior.
    for L in [2,10,2**30,2**52,2**53+2]:
        for b in (0,2**53,-(2**62)):
            A(f"null2:{L}:{b}","degenerate",L,[P(b),P(b),P(b+L),P(b+L)])
            A(f"null1:{L}:{b}","degenerate",L//2,[P(b),P(b),P(b-L//2,L//2),P(b+L//2,L//2)])
            for r in (0,1):
                A(f"colover:{L}:{b}:{r}","degenerate",r,[P(b),P(b+L),P(b+L//2),P(b+2*L)])
                A(f"shared:{L}:{b}:{r}","degenerate",r,[P(b),P(b+L),P(b+L),P(b+L,L)])
            for g in (1,2,7):
                for dr in (-1,0,1):
                    A(f"coldisj:{L}:{b}:{g}:{dr}","degenerate",g+dr,[P(b),P(b+L),P(b+L+g),P(b+2*L+g)])
    # 4. Paralelos e quase paralelos (cancelamento no determinante).
    for L in [2**10,2**30,2**52,2**53,2**60]:
        for e in (1,2):
            for h in (1,2**20):
                for dr in (-1,0,1):
                    A(f"npar:{L}:{e}:{h}:{dr}","nearparallel",h+dr,[P(0,0,0),P(L,0,0),P(0,0,h),P(L,e,h)])
                    A(f"npar3:{L}:{e}:{h}:{dr}","nearparallel",h+dr,[P(-L,0,0),P(L,0,0),P(-L,-e,h),P(L,e,h)])
    # 5. Extremos assinados e diferenças perto do limite dos tipos (até 2^64-1).
    M=2**63-1;m=-2**63
    for r in (0,1,2**31,2**62,M):
        A(f"ext:full:{r}","extreme",r,[P(m),P(M),P(0,m,1),P(0,M,1)])
        A(f"ext:corner:{r}","extreme",r,[P(m,m,m),P(M,M,M),P(m,M,0),P(M,m,1)])
        A(f"ext:far:{r}","extreme",r,[P(m,m,m),P(m,m,m),P(M,M,M),P(M,M,M)])
        A(f"ext:near:{r}","extreme",r,[P(M,M,M),P(M,M,M),P(M-1,M,M),P(M-1,M,M)])
    # 6. Translações próximas e além de 2^53 de configurações locais.
    for T in [2**53-3,2**53-1,2**53,2**53+1,2**53+3,2**62,-(2**62),2**63-2**20]:
        for dr in (-1,0,1):
            A(f"trans:pp:{T}:{dr}","translation",7+dr,[P(T),P(T),P(T+2,3,6),P(T+2,3,6)])
            A(f"trans:cross:{T}:{dr}","translation",3+dr,[P(T-5),P(T+5),P(T,-5,3),P(T,5,3)])
    # 7. Amplitudes locais e amplas, perto do contato.
    for S in [2**10,2**30,2**52,2**53,2**53+1,2**54,2**60]:
        for dr in (-1,0,1):
            A(f"amp:{S}:{dr}","amplitude",S//4+dr,[P(-S//2,0,0),P(S//2,S//8,0),P(0,-S//2,S//4),P(S//8,S//2,S//4)])
    # 8. Raio zero e raio máximo.
    for b in (0,2**53+1):
        A(f"r0:touch:{b}","radius",0,[P(b),P(b+4),P(b+2,-1),P(b+2,1)])
        A(f"r0:apart:{b}","radius",0,[P(b),P(b+4),P(b+2,-1,1),P(b+2,1,1)])
        A(f"rmax:{b}","radius",M,[P(b),P(b),P(b+1),P(b+1)])
    A("rmax:far","radius",M,[P(m),P(m),P(M),P(M)])
    # 9. Entradas inválidas (rejeição legítima, contada à parte).
    A("invalid:negpad","invalid",-1,[P(0),P(1),P(2),P(3)])
    # 10. Fuzz perto do contato em várias escalas; raio = isqrt(dist²) + {-1,0,1}.
    scales=[2**4,2**20,2**40,2**52,2**53,2**60]
    for i in range(3000):
        s=rng.choice(scales);b=rng.choice([0,2**53,-(2**53),2**61,rng.randrange(-2**62,2**62)])
        p=[[b+rng.randrange(-s,s+1) if k==0 else rng.randrange(-s,s+1) for k in range(3)] for _ in range(4)]
        if rng.random()<0.15:p[1]=list(p[0])
        d=dist2(p);r=math.isqrt(math.floor(d))+rng.choice((-1,0,0,1))
        A(f"fuzz:{i}",f"fuzz@{s}",max(r,0),p)
    return out

def variants(name,fam,pad,p):
    """Protocolo §3.4.3: permutação de segmentos, inversão de extremos e translações (relação invariante)."""
    a,b,c,d=p;out=[("swap",[c,d,a,b]),("inv1",[b,a,c,d]),("inv2",[a,b,d,c])]
    for tag,t in (("t1",(1,-2,3)),("t40",(2**40,-7,3)),("t53",(2**53+1,0,0)),("tneg",(-(2**53)-5,2**33,0))):
        out.append((tag,[[q[k]+t[k] for k in range(3)] for q in p]))
    return [(f"{name}~{tag}",fam,pad,v) for tag,v in out if fits(v,pad)]

def gen(t21_fx,esc_fx,esc_phys,t21_meta):
    rows=[];meta={"cases":{},"growth":{}}
    def add(name,group,scale,pad,p,corpus,profile,base=None):
        rows.append([name,group,scale,pad,*[x for q in p for x in q]])
        meta["cases"][name]=dict(corpus=corpus,profile=profile,base=base)
    def rd(path):
        for r in csv.reader(open(path)):
            x=list(map(int,r[4:]));yield r[0],r[1],int(r[2]),int(r[3]),[x[i:i+3] for i in range(0,12,3)]
    WIDE_GT={"wide_101","wide_200","wide_500","wide_1000"}
    for name,prof,s,pad,p in rd(t21_fx):add("t21:"+name,f"t21/{prof}@{s}",s,pad,p,"t21",prof)
    for name,prof,s,pad,p in rd(esc_fx):
        cat=("regular" if prof in ("points","parallel","cross","random","large") else
             "wide_gt100" if prof in WIDE_GT else "wide_le100" if prof.startswith("wide_") else prof)
        add("esc:"+name,f"esc/{cat}@{s}",s,pad,p,"esc",prof)
    adv=adversarial()
    for name,fam,pad,p in adv:add("adv:"+name,"adv/"+fam,10000,pad,p,"adv",fam)
    # Variantes: todo o adversarial exceto fuzz, mais amostra fixa de 200 casos do T21 e do T21-escalas.
    pick=[r for r in rows if not r[0].startswith("adv:fuzz")]
    rs=random.Random(SEED+1);orig=[r for r in rows if not r[0].startswith("adv:")]
    sample=set(r[0] for r in rs.sample(orig,200))
    for r in list(pick):
        if r[0].startswith("adv:") or r[0] in sample:
            p=[r[4+i:7+i] for i in range(0,12,3)]
            for vn,fam,pad,v in variants(r[0],meta["cases"][r[0]]["profile"],r[3],p):
                add(vn,"inv/"+vn.rsplit("~",1)[1],r[2],pad,v,"inv",fam,base=r[0])
    # Grupos de crescimento: primeira proposta segura (não colisão) na ordem declarada, como no T21.
    for g,names in json.loads(Path(esc_phys).read_text())["groups"].items():
        for s in (1,10,100,1000,10000):meta["growth"][f"esc:{g}@{s}"]=[f"esc:{n}|{s}" for n in names]
    for g,names in json.loads(Path(t21_meta).read_text())["growth"].items():meta["growth"][f"t21:{g}"]=["t21:"+n for n in names]
    with open("cg-fixtures.csv","w") as f:csv.writer(f,lineterminator="\n").writerows(rows)
    Path("cg-meta.json").write_text(json.dumps(meta))
    c=collections.Counter(m["corpus"] for m in meta["cases"].values())
    print(json.dumps(dict(kind="cg-fixtures",cases=len(rows),by_corpus=c,growth_groups=len(meta["growth"]),seed=SEED)))

def verify(trace):
    fx={};meta=json.loads(Path("cg-meta.json").read_text())
    for r in csv.reader(open("cg-fixtures.csv")):
        x=list(map(int,r[4:]));fx[r[0]]=(r[1],int(r[3]),[x[i:i+3] for i in range(0,12,3)])
    tr={r["case"]:r for r in csv.DictReader(open(trace))}
    assert set(tr)==set(fx),"traço e fixtures diferem"
    tot=collections.Counter();by=collections.defaultdict(collections.Counter);truth={};viol=[];fexamples=[]
    for name,(grp,pad,p) in fx.items():
        r=tr[name];st=by[grp];st["cases"]+=1;tot["cases"]+=1
        if pad<0:
            tot["invalid_inputs"]+=1;st["invalid_inputs"]+=1
            for k in ("E","H"):
                if r[k]!="9":viol.append((name,k,"entrada inválida não rejeitada"))
            continue
        d=dist2(p);t=cmp(d,pad*pad);truth[name]=t;box=aabb(p,pad)
        assert int(r["aabb_int"])==int(box),name
        e,h,f=int(r["E"]),int(r["H"]),int(r["F"])
        if e!=t:viol.append((name,"E",f"{e}!={t}"))
        if h!=t:viol.append((name,"H",f"{h}!={t}"))
        st["E_path_i128" if r["E_path"]=="1" else "E_path_512"]+=1
        tot["E_path_i128" if r["E_path"]=="1" else "E_path_512"]+=1
        hp={"0":"H_fast","1":"H_fallback_i128","2":"H_fallback_512"}[r["H_path"]];st[hp]+=1;tot[hp]+=1
        if t<0 and not box:viol.append((name,"AABB","falso negativo"))
        if box and t>=0:st["aabb_false_positive"]+=1;tot["aabb_false_positive"]+=1
        if t==0 and not box:st["aabb_misses_contact"]+=1;tot["aabb_misses_contact"]+=1
        if t<0 and int(r["aabb_ticks"])==0:st["aabb_f64_false_negative"]+=1;tot["aabb_f64_false_negative"]+=1
        if f!=t:
            st["F_ternary"]+=1;tot["F_ternary"]+=1
            if (f<0)!=(t<0):k="F_collision_omitted" if t<0 else "F_collision_false";st[k]+=1;tot[k]+=1
            if len(fexamples)<50:fexamples.append(dict(case=name,truth=t,F=f))
    # Invariância (§3.4.3): mesma relação de referência e mesma decisão H/E nas variantes.
    inv=collections.Counter()
    for name,m in meta["cases"].items():
        if m["base"] is None or fx[name][1]<0:continue
        b=m["base"];inv["variants"]+=1
        if truth[name]!=truth[b]:viol.append((name,"oráculo","relação não invariante"))
        if tr[name]["H"]!=tr[b]["H"]:inv["H_differs_from_base"]+=1
    # Crescimento: primeira proposta segura (relação != Less) na ordem declarada.
    gr=collections.Counter()
    for g,names in meta["growth"].items():
        if not all(n in truth for n in names):continue
        pick=lambda f:next((n for n in names if f(n)>=0),None)
        ref=pick(lambda n:truth[n]);gr["groups"]+=1
        for k in ("E","H","F"):
            if pick(lambda n:int(tr[n][k]) if tr[n][k]!="9" else -1)!=ref:
                if k=="F":gr["F_choice_changed"]+=1
                else:viol.append((g,k,"escolha de crescimento"))
    for g,v in sorted(by.items()):print(json.dumps(dict(kind="group",group=g,**v)))
    print(json.dumps(dict(kind="invariance",**inv)));print(json.dumps(dict(kind="growth",**gr)))
    ok=not viol
    print(json.dumps(dict(kind="acceptance-A",ok=ok,violations=len(viol),first=viol[:20],**tot)))
    Path("cg-F-exemplos.json").write_text(json.dumps(fexamples,indent=1))
    if not ok:sys.exit("ACEITE A REPROVADO")

def perf(files):
    lots=collections.defaultdict(list);paths={};n={}
    for f in files:
        tag=Path(f).stem
        for r in csv.DictReader(open(f)):
            if r["mode"]=="paths":paths[r["group"]]=dict(n=int(r["n"]),fast=int(r["loops"]),fb_i128=int(r["ns"]),fb_512=int(r["digest"]));continue
            ops=int(r["n"])*int(r["loops"]);lots[(tag,r["group"],r["mode"])].append(int(r["ns"])/ops)
    out=collections.defaultdict(dict)
    for (tag,g,m),v in lots.items():
        assert len(v)==9
        v=sorted(v);out[(tag,g)][m]=dict(median=statistics.median(v),min=v[0],max=v[-1],p90_lots=v[7])
    for (tag,g),d in sorted(out.items()):
        row=dict(kind="perf",run=tag,group=g,**paths.get(g,{}))
        for m,s in d.items():row.update({f"{m}_{k}":x for k,x in s.items()})
        if "E" in d and "H" in d:row["E_over_H"]=d["E"]["median"]/d["H"]["median"]
        if "F" in d and "H" in d:row["H_over_F"]=d["H"]["median"]/d["F"]["median"]
        print(json.dumps(row))

cmd=sys.argv[1]
if cmd=="gen":gen(*sys.argv[2:6])
elif cmd=="verify":verify(sys.argv[2])
elif cmd=="perf":perf(sys.argv[2:])
else:raise SystemExit("modo desconhecido")
