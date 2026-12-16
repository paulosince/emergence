"""Protocolo T21/T22 (16/12) — oráculo independente e corpus do Ensaio A; resumo do Ensaio B.
Instrumento de auditoria (não runtime). Não importa código Rust.
Oráculo: `dist2` e `aabb` do T21 (Fraction; mínimo da quadrática no retângulo), carregados sem edição.

  gen T21_FIXTURES ESC_FIXTURES ESC_PHYSICAL T21_META  -> cg-fixtures.csv, cg-meta.json (corpus original, hash fixado)
  gen-sup                                              -> cg-sup.csv, cg-sup-meta.json (controles do limite estático, continuidade §3)
  verify TRACE                                         -> aceite A (falha se houver qualquer violação)
  w512-gen / w512-verify SAIDA                         -> controles independentes da aritmética de 512 bits (continuidade §2)
  perf FILES...                                        -> resumo do Ensaio B
  asm ARQ.s                                            -> histograma de instruções das funções de bancada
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

# ---------------- Continuidade (16/12): corpus original fixado + controles do limite estático ----------------
# Hashes do corpus original produzidos pelo run 49787707899 (idênticos nos 4 jobs). O corpus é regenerado
# mecanicamente e precisa coincidir byte a byte; qualquer diferença reprova o job.
PIN={"cg-fixtures.csv":"55951952f2a02a6fde5c08c00f0ab8f8ffafff4a5bce00e6aefeb0ae46d7830e",
     "cg-meta.json":"6bc0d18b8df6f32503363648e95d176fbb0528fc2d5cfd2e2f7d507c802f1329"}
SEED2=SEED+2   # suplemento; fixado antes da execução
SEED3=SEED+3   # controles de 512 bits; fixado antes da execução

def gen_sup():
    """Controles pré-especificados do limite estático (continuidade §3): fronteiras de decisão (=, ±1) em todas as
    amplitudes 2^k-1, 2^k, 2^k+1 (k=0..55), cobrindo a transição de exatidão do Float64, a conversão em 2^53
    e as rotas i64/i128/512. Translações 0, 2^53+1 e -2^62. 6 casos aleatórios perto do contato por amplitude."""
    rows=[];meta={"cases":{}};rng=random.Random(SEED2)
    Ls=sorted({x for k in range(56) for x in (2**k-1,2**k,2**k+1) if x>=1})
    P=lambda x=0,y=0,z=0:[x,y,z]
    def A(name,fam,pad,p):
        if pad>=0 and fits(p,pad):
            rows.append([name,"sup/"+fam,1,pad,*[x for q in p for x in q]])
            meta["cases"][name]=dict(corpus="sup",profile=fam,base=None)
    for L in Ls:
        for b in (0,2**53+1,-(2**62)):
            T=lambda q:[q[0]+b,q[1],q[2]]
            for dr in (-1,0,1):
                A(f"sup:pp:{L}:{b}:{dr}","contato",7*L+dr,[T(P()),T(P()),T(P(2*L,3*L,6*L)),T(P(2*L,3*L,6*L))])
                A(f"sup:cruz:{L}:{b}:{dr}","tangente",1+dr,[T(P(-L)),T(P(L)),T(P(0,-L,1)),T(P(0,L,1))])
                A(f"sup:sdet:{L}:{b}:{dr}","param_s_det",1+dr,[T(P()),T(P(L)),T(P(L,-L,1)),T(P(L,L,1))])
                A(f"sup:t0:{L}:{b}:{dr}","param_t_0",1+dr,[T(P(-L)),T(P(L)),T(P(0,0,1)),T(P(0,L,1))])
                A(f"sup:npar:{L}:{b}:{dr}","quase_paralelo",1+dr,[T(P()),T(P(L)),T(P(0,1,1)),T(P(L,2,1))])
                A(f"sup:qvvv:{L}:{b}:{dr}","projecao_extremo",1+dr,[T(P(L,1)),T(P(L,1)),T(P()),T(P(L))])
                A(f"sup:col:{L}:{b}:{dr}","colinear",dr+1,[T(P()),T(P(L)),T(P(L+1)),T(P(2*L+1))])
            A(f"sup:sobre:{L}:{b}","ponto_no_segmento",0,[T(P(L//2)),T(P(L//2)),T(P()),T(P(L))])
            for i in range(6):
                pts=[T([rng.randrange(0,L+1) for _ in range(3)]) for _ in range(4)]
                d=dist2(pts);r=math.isqrt(math.floor(d))+rng.choice((-1,0,0,1))
                A(f"sup:rnd:{L}:{b}:{i}","aleatorio_fronteira",max(r,0),pts)
    with open("cg-sup.csv","w") as f:csv.writer(f,lineterminator="\n").writerows(rows)
    Path("cg-sup-meta.json").write_text(json.dumps(meta))
    print(json.dumps(dict(kind="cg-sup",cases=len(rows),seed=SEED2,amplitudes=len(Ls))))

def load_fx(files):
    fx={};raw=0
    for f in files:
        for r in csv.reader(open(f)):
            raw+=1;x=list(map(int,r[4:]))
            if len(r)!=16:raise SystemExit(f"linha malformada em {f}: {r[0]}")
            if r[0] in fx:raise SystemExit(f"ID duplicado nas fixtures: {r[0]}")
            fx[r[0]]=(r[1],int(r[3]),[x[i:i+3] for i in range(0,12,3)])
    return fx,raw

DEC=("E","H","E2","H2","H2E2","SEL")
PATHS={"E":{"1","2"},"H":{"0","1","2"},"E2":{"1","2","3","4"},"H2":{"0","1","2"},"H2E2":{"0","1","2","3","4"},"SEL":{"0","1","2","3","4"}}
PATHNAME={"0":"filtro","1":"i128_checked","2":"512","3":"i64_provado","4":"i128_provado"}

def verify(trace):
    import hashlib
    for f,h in PIN.items():
        got=hashlib.sha256(Path(f).read_bytes()).hexdigest()
        if got!=h:raise SystemExit(f"{f}: sha256 {got} != fixado {h}")
    fx,raw=load_fx(["cg-fixtures.csv","cg-sup.csv"])
    meta=json.loads(Path("cg-meta.json").read_text());sup=json.loads(Path("cg-sup-meta.json").read_text())
    if set(meta["cases"])&set(sup["cases"]):raise SystemExit("IDs repetidos entre metadados")
    allmeta={**meta["cases"],**sup["cases"]}
    if set(allmeta)!=set(fx) or len(allmeta)!=raw:raise SystemExit("metadados e fixtures diferem")
    man=json.loads(Path("cg-crescimento-manifesto.json").read_text())
    if len(man["growth"])!=108 or meta["growth"]!=man["growth"]:raise SystemExit("grupos de crescimento diferem do manifesto fixado (108)")
    rows=list(csv.DictReader(open(trace)));tr={}
    for r in rows:
        if r["case"] in tr:raise SystemExit(f"ID duplicado no traço: {r['case']}")
        tr[r["case"]]=r
    if len(rows)!=raw or set(tr)!=set(fx):raise SystemExit("traço e fixtures diferem (contagem ou IDs)")
    tot=collections.Counter();by=collections.defaultdict(collections.Counter);truth={};viol=[];fexamples=[]
    def inc(st,k,v=1):st[k]+=v;tot[k]+=v
    for name,(grp,pad,p) in fx.items():
        r=tr[name];st=by[grp];inc(st,"cases")
        if pad<0:
            inc(st,"invalid_inputs")
            for k in DEC:
                if r[k]!="9" or r[k+"_path"]!="9":viol.append((name,k,"entrada inválida não rejeitada"))
            continue
        d=dist2(p);t=cmp(d,pad*pad);truth[name]=t;box=aabb(p,pad)
        if r["aabb_int"] not in ("0","1") or int(r["aabb_int"])!=int(box):viol.append((name,"AABB","difere do oráculo"))
        for k in DEC:
            if r[k] not in ("-1","0","1"):viol.append((name,k,f"saída desconhecida {r[k]}"));continue
            if r[k+"_path"] not in PATHS[k]:viol.append((name,k,f"caminho desconhecido {r[k+'_path']}"));continue
            pk=f"{k}:{PATHNAME[r[k+'_path']]}";inc(st,pk)
            if int(r[k])!=t:viol.append((name,k,f"{r[k]}!={t} via {pk}"))
        # Contrato de candidatos (continuidade §2): colisão E tangência precisam sobreviver à AABB inteira.
        if t<=0 and not box:viol.append((name,"AABB","candidato omitido (colisão ou tangência)"))
        if box and t>0:inc(st,"aabb_false_positive")
        if t<=0 and r["aabb_ticks"]=="0":inc(st,"aabb_f64_omite_candidato")
        f=r["F"]
        if f not in ("-1","0","1"):inc(st,"F_nao_finito_ou_invalido")
        if f!=str(t):
            inc(st,"F_ternary")
            if f in ("-1","0","1") and (int(f)<0)!=(t<0):inc(st,"F_collision_omitted" if t<0 else "F_collision_false")
            if len(fexamples)<50:fexamples.append(dict(case=name,truth=t,F=f))
    # Invariância (§3.4.3), conferida individualmente para cada caminho.
    inv=collections.Counter()
    for name,m in allmeta.items():
        if m["base"] is None or fx[name][1]<0:continue
        b=m["base"];inv["variants"]+=1
        if b not in truth:viol.append((name,"invariância","base ausente"));continue
        if truth[name]!=truth[b]:viol.append((name,"oráculo","relação não invariante"))
        for k in DEC:
            if tr[name][k]!=tr[b][k]:viol.append((name,k,"decisão difere da base"))
            else:inv[f"{k}_igual_base"]+=1
    # Crescimento: primeira proposta segura (relação != Less) na ordem declarada; grupos e membros obrigatórios.
    gr=collections.Counter()
    for g,names in man["growth"].items():
        miss=[n for n in names if n not in truth]
        if miss:viol.append((g,"crescimento",f"membros ausentes {miss[:3]}"));continue
        pick=lambda f:next((n for n in names if f(n)>=0),None)
        ref=pick(lambda n:truth[n]);gr["groups"]+=1
        for k in DEC+("F",):
            got=pick(lambda n:int(tr[n][k]) if tr[n][k] in ("-1","0","1") else -1)
            if got!=ref:
                if k=="F":gr["F_choice_changed"]+=1
                else:viol.append((g,k,"escolha de crescimento"))
    if gr["groups"]!=108:viol.append(("crescimento","contagem",f"{gr['groups']} != 108"))
    for g,v in sorted(by.items()):print(json.dumps(dict(kind="group",group=g,**v)))
    print(json.dumps(dict(kind="invariance",**inv)));print(json.dumps(dict(kind="growth",**gr)))
    ok=not viol
    print(json.dumps(dict(kind="acceptance-A",ok=ok,violations=len(viol),first=viol[:20],fixtures_raw=raw,**tot)))
    Path("cg-F-exemplos.json").write_text(json.dumps(fexamples,indent=1))
    if not ok:sys.exit("ACEITE A REPROVADO")

# ---------------- Controles independentes da aritmética de 512 bits ----------------
M512=1<<512
def hx(x):return format(x%M512,"0128x")
def w512_gen():
    """Casos-limite e aleatórios determinísticos DENTRO do domínio da prova (CG-PROVA.md §3):
    add/sub/cmp com |a|,|b| < 2^510; mul com bits(a)+bits(b) <= 510; sign/neg com |a| < 2^511; from_i128 em todo i128."""
    rng=random.Random(SEED3);L=[]
    def edges(bits):
        e={0,1,-1,2,-2}
        for k in (1,31,32,52,53,54,63,64,65,126,127,128,129,191,192,255,256,383,384,392,393,447,448,509,510):
            for d in (-1,0,1):
                for s in (1,-1):e.add(s*(2**k+d))
        return sorted(x for x in e if abs(x)<2**bits)
    def pick(bits):
        if rng.random()<0.35:return rng.choice(edges(bits))
        b=rng.randrange(1,bits+1);return rng.randrange(-(2**b)+1,2**b)
    for _ in range(4000):
        L.append(("add",pick(510),pick(510)));L.append(("sub",pick(510),pick(510)));L.append(("cmp",pick(510),pick(510)))
        ba=rng.randrange(1,510);L.append(("mul",pick(ba),pick(510-ba)))
        L.append(("sign",pick(511),0));L.append(("neg",pick(511),0))
    for x in [0,1,-1,2**127-1,-(2**127),2**64,-(2**64),2**63-1,-(2**63)]+[rng.randrange(-(2**127),2**127) for _ in range(2000)]:
        L.append(("fromi",x,0))
    for a,b in ((2**255-1,2**255-1),(-(2**255)+1,2**255-1),(2**392,2**117),(-(2**392),-(2**117))):L.append(("mul",a,b))
    with open("w512-in.txt","w") as f:
        for op,a,b in L:f.write(f"{op} {a if op=='fromi' else hx(a)} {hx(b)}\n")
    print(json.dumps(dict(kind="w512-gen",cases=len(L),seed=SEED3)))
def w512_verify(out):
    sg=lambda x:(x>0)-(x<0)
    def sx(h):v=int(h,16);return v-M512 if v>>511 else v
    ins=open("w512-in.txt").read().split("\n")[:-1];outs=open(out).read().split("\n")[:-1]
    if len(ins)!=len(outs):raise SystemExit("w512: contagem difere")
    bad=[];cnt=collections.Counter()
    for li,lo in zip(ins,outs):
        op,a,b=li.split();o=lo.split()
        if o[0]!=op:bad.append((li,lo));continue
        A=int(a) if op=="fromi" else sx(a);B=sx(b);cnt[op]+=1
        exp={"add":hx(A+B),"sub":hx(A-B),"mul":hx(A*B),"neg":hx(-A),"fromi":hx(A),"sign":str(sg(A)),"cmp":str(sg(A-B))}[op]
        if o[1]!=exp:bad.append((li,lo))
    print(json.dumps(dict(kind="w512-verify",ok=not bad,cases=sum(cnt.values()),by_op=cnt,first=bad[:5])))
    if bad:sys.exit("CONTROLES 512 BITS REPROVADOS")

# ---------------- Ensaio B: resumo do custo (um arquivo por job; pareado dentro da mesma VM) ----------------
def perf(files):
    for f in files:
        lots=collections.defaultdict(list);meta={};routes=collections.defaultdict(dict);info={};allocs=collections.Counter()
        for line in open(f):
            r=line.rstrip("\n").split(",")
            if r[0]=="lot":
                _,g,mode,rep,n,loops,ns,dig,al=r
                lots[(g,mode)].append(int(ns)/(int(n)*int(loops)));meta[(g,mode)]=(int(n),int(loops));allocs[(g,mode)]+=int(al)
            elif r[0]=="rota":routes[r[1]][f"{r[2]}:{r[3]}"]=int(r[4])
            elif r[0]=="info":info[r[1]]=r[2]
        print(json.dumps(dict(kind="info",arquivo=Path(f).name,**info)))
        per=collections.defaultdict(dict)
        for (g,m),v in sorted(lots.items()):
            v=sorted(v);k=len(v);n,loops=meta[(g,m)]
            s=dict(mediana_ns=statistics.median(v),min_ns=v[0],max_ns=v[-1],p90_dos_lotes_ns=v[min(k-1,math.ceil(0.9*k)-1)],
                   lotes=k,consultas_por_lote=n*loops,consultas_por_s=1e9/statistics.median(v),alocacoes=allocs[(g,m)])
            per[g][m]=s
        for g,d in per.items():
            row=dict(kind="perf",grupo=g,n=meta[(g,next(iter(d)))][0],rotas=routes.get(g,{}))
            for m,s in d.items():row[m]=s
            med=lambda m:d[m]["mediana_ns"] if m in d else None
            for a,b in (("E","E2"),("E","H"),("H","H2"),("E2","H2"),("E2","H2E2"),("E","H2"),("H2E2","F"),("E2","F"),("Fc","F"),("E","SEL"),("E2","SEL"),("SEL","F")):
                if med(a) and med(b):row[f"{a}/{b}"]=med(a)/med(b)
            print(json.dumps(row))

# ---------------- Código gerado: histograma de instruções das funções de bancada ----------------
def asm(path):
    import re
    funcs={};cur=None;types=set()
    keys=("cgb_","exact","filtro","h2_","pred","point_segment","wps","cg_e2","cg_exact","cg_hybrid")
    for line in open(path,errors="replace"):
        m=re.match(r"\s*\.type\s+([^,]+),\s*[@%]function",line)
        if m:types.add(m.group(1).strip());continue
        m=re.match(r"^([^\s:]+):",line)
        if m and m.group(1) in types:
            nm=m.group(1);cur=nm if any(k in nm for k in keys) else None
            if cur:funcs[cur]=collections.Counter()
            continue
        if cur is None:continue
        if re.match(r"^\.Lfunc_end",line) or ".cfi_endproc" in line:cur=None;continue
        s=line.strip()
        if not s or s.startswith((".","#","//",";")) or s.endswith(":"):continue
        op=s.split()[0];funcs[cur][op]+=1
        if op in ("call","bl","callq","jmp","b") and len(s.split())>1:funcs[cur]["->"+s.split()[1].split("@")[0][:60]]+=1
    MUL=("imul","mul","mulx","umulh","smulh","madd","msub","umull","smull","mulq","imulq")
    for nm,c in sorted(funcs.items()):
        ins=sum(v for k,v in c.items() if not k.startswith("->"))
        print(json.dumps(dict(kind="asm",funcao=nm,instrucoes=ins,multiplicacoes=sum(v for k,v in c.items() if k in MUL),
            chamadas={k[2:]:v for k,v in c.items() if k.startswith("->")},top=c.most_common(20))))

cmd=sys.argv[1]
if cmd=="gen":gen(*sys.argv[2:6])
elif cmd=="gen-sup":gen_sup()
elif cmd=="verify":verify(sys.argv[2])
elif cmd=="w512-gen":w512_gen()
elif cmd=="w512-verify":w512_verify(sys.argv[2])
elif cmd=="perf":perf(sys.argv[2:])
elif cmd=="asm":asm(sys.argv[2])
else:raise SystemExit("modo desconhecido")
