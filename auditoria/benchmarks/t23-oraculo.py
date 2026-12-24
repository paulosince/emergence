#!/usr/bin/env python3
"""T23 — resolução temporotopológica efetiva (PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md, 16/12/2026).

Instrumento de auditoria (nunca caminho crítico; não importa código Rust). Gera uma FONTE FÍSICA RACIONAL,
independente de qualquer grade, e deriva diretamente dela cada combinação de grade/política (nenhuma escala é
obtida de outra). Confere os traços da bancada Rust em dois eixos que não se misturam:
  eixo A (correção, obrigatório): mesma entrada representada, mesmo contrato -> zero divergência; falha o job.
  eixo B (fidelidade, resultado): grade/política contra a referência física exata; divergências são RESULTADOS.

  gen                 -> fonte/*.json, fx/{a,b,c,d,e}.csv, manifesto.json
  verify-a TRACE      -> T23-A espaço (predicado E2, crescimento, subcélula, AABB, rotas E2 e D)
  verify-b TRACE      -> T23-B tempo (contrato Uint por eventos; empates, inversões, janelas)
  verify-c TRACE      -> T23-C atraso (teto por segmento, resíduo local, contraprovas; caminhos e partições)
  verify-d TRACE      -> T23-D traços integrados (Utrd/Upro/Uint, contato e seleção, cadeia, esparso/denso)
  verify-e TRACE      -> T23-E magnitude (escalas 10..1e9 por unidade)
  perf ARQ...         -> resumo de custo (medianas dos lotes; percentis rotulados como percentis de lotes)

Oráculo espacial: `dist2`, `aabb`, `cmp` do T21 (Fraction; mínimo da quadrática no retângulo), carregados sem edição.
Oráculo temporal: simulação independente do contrato Uint (UINT-CONTRATO-DE-FRONTEIRA.md), genérica em int/Fraction.
Somas de raízes: intervalos inteiros certificados (isqrt) com refinamento; não resolvido => "inconclusivo".
Situações sintéticas e adversariais são declaradas como tais; nenhuma é fisiológica.
"""
import json,sys,random,collections,statistics,math,hashlib
from fractions import Fraction as Q
from pathlib import Path
_src=Path("t21-oraculo.py").read_text().split('{"gen":gen,"verify":verify,"perf":perf}[sys.argv[1]]()')[0]
_ns={};exec(_src,_ns);dist2=_ns["dist2"];cmp=_ns["cmp"];aabb=_ns["aabb"]

SEED=0xC0DE2316  # fixado antes de qualquer execução
U64=2**64-1
um,nm,pm,fm=Q(1,10**6),Q(1,10**9),Q(1,10**12),Q(1,10**15)
ms,us,ns_,ps,fs=Q(1,10**3),Q(1,10**6),Q(1,10**9),Q(1,10**12),Q(1,10**15)
# Grades: ticks por metro (espaço) e ticks por segundo (tempo). 10 pm e 1 pm, 1 ps e 1 fs são referências de convergência.
GS={"1um":10**6,"100nm":10**7,"10nm":10**8,"1nm":10**9,"100pm":10**10,"10pm":10**11,"1pm":10**12}
GT={"1ms":10**3,"1us":10**6,"1ns":10**9,"1ps":10**12,"1fs":10**15}
GM={"x10":10,"x1e3":10**3,"x1e6":10**6,"x1e9":10**9}   # magnitude: ticks por unidade (T20/T22)
E2_D64,E2_D128=796,1295441   # conferidos contra limites.json (hash fixado) no workflow
POLS_B=["ne-fim","ne-dur","teto","piso"]
POLS_C=["teto","teto-sub","arred","piso","duas","f64","f64-acum"]
SUB=2**20  # subticks do resíduo local transportado (teto-sub)
C_COMBOS=[(s,"1ns") for s in GS]+[("100pm",t) for t in GT if t!="1ns"]+[("1nm","1us"),("10pm","1ps"),("1nm","1ps"),("10pm","1us"),("1pm","1fs")]
D_COMBOS=[(s,"1fs") for s in GS]+[("1pm",t) for t in GT if t!="1fs"]+[("100pm","1ns"),("10pm","1ns"),("100pm","1ps"),("1nm","1ns"),("100pm","1us"),("1nm","1us")]
# Direções racionais unitárias (comprimentos exatos): eixos, (3,4,0)/5, (0,3,4)/5, (1,2,2)/3, (2,3,6)/7, (4,4,7)/9.
DIRS=[(Q(1),Q(0),Q(0)),(Q(0),Q(1),Q(0)),(Q(0),Q(0),Q(1)),(Q(3,5),Q(4,5),Q(0)),(Q(0),Q(3,5),Q(4,5)),
      (Q(1,3),Q(2,3),Q(2,3)),(Q(2,7),Q(3,7),Q(6,7)),(Q(4,9),Q(4,9),Q(7,9))]

def F(x):x=Q(x);return f"{x.numerator}/{x.denominator}"
def P(s):n,_,d=str(s).partition("/");return Q(int(n),int(d or 1))
def vF(v):return [F(x) for x in v]
def vP(v):return [P(x) for x in v]
def vadd(a,b):return [x+y for x,y in zip(a,b)]
def vsub(a,b):return [x-y for x,y in zip(a,b)]
def vsc(k,u):return [k*x for x in u]
def qz(x,g,pol):
    """Quantização declarada: ne = mais próximo com empate para par; piso; teto."""
    y=Q(x)*g
    if pol=="ne":return round(y)
    if pol=="piso":return math.floor(y)
    if pol=="teto":return math.ceil(y)
    raise ValueError(pol)
def jit(rng):return Q(rng.randrange(1,10**6),7*10**21)       # resíduo sub-fm fora de qualquer grade decimal
def frac(rng,n=10**6):return Q(rng.randrange(0,n),n)
def origem(rng,amp):return [amp*Q(rng.randrange(-10**6,10**6),10**6)+jit(rng) for _ in range(3)]
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def quant(v,qs):
    v=sorted(v)
    if not v:return None
    return [v[min(len(v)-1,int(q*(len(v)-1)+0.5))] for q in qs]
def rota_esperada(pts,pad):
    lo=[min(p[i] for p in pts) for i in range(3)];hi=[max(p[i] for p in pts) for i in range(3)]
    D=max(max(hi[i]-lo[i] for i in range(3)),pad)
    return D,("3" if D<=E2_D64 else "4" if D<=E2_D128 else "E")
def out(**k):print(json.dumps(k,ensure_ascii=False),flush=True)

# ======================= Contrato Uint (simulação independente, genérica int/Fraction) =======================
class Falha(Exception):pass
class USim:
    """Espelho do contrato: [A,E); lote do instante completo antes da avaliação; limiar estrito; consumo integral;
    refratariedade impede emissão, não integração; ao término, emite se ainda acima. cap=U64 emula a capacidade."""
    def __init__(s,th,R,ini,cap=None):
        if R==0:raise Falha("ZeroRefractory")
        s.th,s.R,s.cap=th,R,cap;s.last=None;s.ru=ini;s.exp={};s.live=set();s.sum=0
    def nw(s):
        k=[min(s.exp)] if s.exp else []
        if s.ru is not None:k.append(s.ru)
        return min(k) if k else None
    def step(s,t,batch):  # batch: [(id,dur,mag)]
        if s.last is not None and t<=s.last:raise Falha("LateOrRepeatedBatch")
        w=s.nw()
        if w is not None and w<t:raise Falha("SkippedDeadline")
        integ=s.sum-sum(m for _,m in s.exp.get(t,[]))
        seen=set()
        for (i,d,m) in batch:
            if d==0:raise Falha("ZeroDuration")
            if i in s.live or i in seen:raise Falha("DuplicateIncidence")
            seen.add(i)
            if s.cap is not None and t+d>s.cap:raise Falha("Overflow")
            integ+=m
            if s.cap is not None and integ>s.cap:raise Falha("Overflow")
        rel=(s.ru is not None and s.ru==t);cur=None if rel else s.ru
        fired=cur is None and integ>s.th
        if fired:
            fut=t+s.R
            if s.cap is not None and fut>s.cap:raise Falha("Overflow")
        else:fut=cur
        ex=sorted(i for i,_ in s.exp.pop(t,[]))
        for i in ex:s.live.discard(i)
        for (i,d,m) in batch:
            s.live.add(i);s.exp.setdefault(t+d,[]).append((i,m))
        if fired:
            co=sorted(i for v in s.exp.values() for i,_ in v);s.exp={};s.live=set()
        else:co=[]
        s.sum=0 if fired else integ;s.ru=fut;s.last=t
        return (t,integ,s.sum,int(fired),int(rel),s.nw(),ex,co)
def ids(v):return ":".join(str(i) for i in v)
def fstep(r):
    t,integ,rem,fired,rel,nw,ex,co=r
    return f"{t},{integ},{rem},{fired},{rel},{'-' if nw is None else nw},{ids(ex)},{ids(co)}"
def simula(th,R,ini,arr,cap=None):
    """Por eventos (sem avançar por ticks vazios). arr: [(id,t,dur,mag)] na ordem do lote. -> (passos, falha|None, t_falha)"""
    try:u=USim(th,R,ini,cap)
    except Falha as f:return [],str(f),None
    pend={}
    for (i,t,d,m) in arr:pend.setdefault(t,[]).append((i,d,m))
    st=[]
    while True:
        c=[min(pend)] if pend else []
        w=u.nw()
        if w is not None:c.append(w)
        if not c:break
        t=min(c)
        try:st.append(u.step(t,pend.pop(t,[])))
        except Falha as f:return st,str(f),t
    return st,None,None
def linhas_sim(res):
    st,f,tf=res
    L=[fstep(r) for r in st]
    if f is not None:L.append(f"{'-' if tf is None else tf},FALHA:{f}")
    return L
def disparos(res):return [(r[0],tuple(r[7])) for r in res[0] if r[3]==1]

# ======================= Somas de raízes certificadas =======================
def raiz_int(x,B):
    """floor(sqrt(x)*2^B) e exatidão, x inteiro >= 0."""
    s=math.isqrt(x<<(2*B));return s,(s*s==(x<<(2*B)))
def prefixo_q(Qs,q,p,B):
    """Prefixos de [lo,hi] de sum sqrt(Q_i q^2)/p * p * 2^B = sum sqrt(Q_i q^2)*2^B (unidades: tick*p*2^B)."""
    lo=hi=0;L=[];H=[]
    for Qi in Qs:
        s,e=raiz_int(Qi*q*q,B);lo+=s;hi+=s+(0 if e else 1);L.append(lo);H.append(hi)
    return L,H
def prefixo_fis(seg2,fator,t0g,B):
    """Prefixos de [lo,hi] de (t0*gt + sum sqrt(seg2_i)*fator)*2^B; seg2_i e fator racionais >= 0."""
    a,b=fator.numerator,fator.denominator
    base_lo=math.floor(t0g*(2**B));base_hi=math.ceil(t0g*(2**B))
    lo,hi=base_lo,base_hi;L=[];H=[]
    for x in seg2:
        n,d=x.numerator,x.denominator;den=d*b
        s,e=raiz_int(n*d*a*a,B)
        lo+=s//den;hi+=-(-(s+(0 if e else 1))//den);L.append(lo);H.append(hi)
    return L,H

# ======================= Geração: T23-A (espaço) =======================
def gen_a():
    rng=random.Random(SEED+1);C=[];TR=[]
    def add(cid,fam,cls,p,r,**kw):
        C.append(dict(id=cid,fam=fam,cls=cls,p=[vF(x) for x in p],r=F(r),**{k:(F(v) if isinstance(v,Q) else v) for k,v in kw.items()}))
    for L,ln in [(100*pm,"100pm"),(nm,"1nm"),(10*nm,"10nm"),(100*nm,"100nm"),(um,"1um"),(10*um,"10um"),(100*um,"100um")]:
        for i in range(200):
            o=origem(rng,um);p=[[o[k]+L*frac(rng) for k in range(3)] for _ in range(4)]
            add(f"reg:{ln}:{i}","regular",ln,p,L*frac(rng))
    U=(Q(3,5),Q(4,5),Q(0));N=(Q(-4,5),Q(3,5),Q(0))
    DEL=[-10*nm,-nm,-100*pm,-10*pm,-pm,-fm,Q(0),fm,pm,10*pm,100*pm,nm,10*nm]
    j=0
    for r,rn in [(nm,"1nm"),(50*nm,"50nm"),(2*um,"2um")]:
        l=max(10*r,10*nm)
        for d in DEL:
            s=r+d
            if s<0:continue
            for conf in ("paralelo","paralelo-rot","ponto","ponto-rot","extremo","cruzado"):
                o=origem(rng,um)
                if conf=="paralelo":loc=[[0,0,0],[l,0,0],[0,s,0],[l,s,0]]
                elif conf=="paralelo-rot":loc=[[0,0,0],vsc(l,U),vsc(s,N),vadd(vsc(s,N),vsc(l,U))]
                elif conf=="ponto":P0=[l/2,s,0];loc=[[0,0,0],[l,0,0],P0,P0]
                elif conf=="ponto-rot":P0=vadd(vsc(l/2,U),vsc(s,N));loc=[[0,0,0],vsc(l,U),P0,P0]
                elif conf=="extremo":c=vsc(s,U);loc=[[0,0,0],[-l,0,0],c,vadd(c,vsc(l,U))]
                else:loc=[[-l,0,0],[l,0,0],[0,-l,s],[0,l,s]]
                p=[vadd(o,[Q(x) for x in q]) for q in loc]
                add(f"fr:{conf}:{rn}:{j}","fronteira",f"{conf}|r={rn}",p,r,delta=d,esperado=(d>0)-(d<0));j+=1
    for i,(r,d) in enumerate([(Q(0),Q(0)),(Q(0),fm),(Q(0),pm),(nm,Q(0)),(nm,-fm),(nm,fm),(100*pm,Q(0)),(100*pm,pm),(100*pm,-pm)]):
        s=r+d
        for conf in ("ponto-ponto","colinear","quase-paralelo-1fm","quase-paralelo-1pm","quase-paralelo-100pm"):
            o=origem(rng,um)
            if conf=="ponto-ponto":B0=vsc(s,U);loc=[[0,0,0],[0,0,0],B0,B0]
            elif conf=="colinear":loc=[[0,0,0],[um,0,0],[um+s,0,0],[2*um+s,0,0]]
            else:
                e={"quase-paralelo-1fm":fm,"quase-paralelo-1pm":pm,"quase-paralelo-100pm":100*pm}[conf]
                loc=[[0,0,0],[um,0,0],[0,s+e,0],[um,s,0]]
            p=[vadd(o,[Q(x) for x in q]) for q in loc]
            add(f"dg:{conf}:{i}","degenerado",conf,p,r,delta=d,esperado=(d>0)-(d<0))
    # Crescimento/seleção: regra vigente do T21/V20.4 — primeira proposta segura (não colisão) na ordem declarada.
    DIRP=[(Q(0),Q(-1),Q(0)),(Q(3,5),Q(-4,5),Q(0)),(Q(-3,5),Q(-4,5),Q(0)),(Q(4,5),Q(-3,5),Q(0)),(Q(1),Q(0),Q(0)),(Q(0),Q(1),Q(0))]
    g=0
    for r,rn in ((50*nm,"50nm"),(2*um,"2um")):
        for l,lnm in ((200*nm,"200nm"),(20*um,"20um")):
            for jj in (0,1,3):
                for d in (-nm,-100*pm,-pm,Q(0),pm,100*pm,nm):
                    c=-DIRP[jj][1];h=r+l*c+d;o=origem(rng,um);tip=[Q(0),h,Q(0)]
                    S0=[[-100*um,Q(0),Q(0)],[100*um,Q(0),Q(0)]]
                    for k,u in enumerate(DIRP):
                        p=[vadd(o,q) for q in (tip,vadd(tip,vsc(l,u)),S0[0],S0[1])]
                        add(f"cr:{g}:{k}","crescimento",f"r={rn}|l={lnm}|alvo={jj}",p,r,grupo=f"cr:{g}",membro=k,delta=d)
                    g+=1
    # Deslocamentos menores que uma célula, repetidos (posição absoluta x incremento quantizado).
    for r,rn in ((50*nm,"50nm"),(2*um,"2um")):
        for dl,dn in ((37*pm,"37pm"),(3*pm,"3pm"),(Q(3,10)*pm,"300fm"),(Q(7,3)*nm,"7/3nm")):
            for rep in range(2):
                o=origem(rng,um)
                TR.append(dict(id=f"tr:{len(TR)}",cls=f"r={rn}|d={dn}",r=F(r),T0=vF(vadd(o,[Q(0),r+150*dl+dl/2,Q(0)])),
                               D=vF([Q(0),-dl,Q(0)]),N=300,S=[vF(vadd(o,[-100*um,0,0])),vF(vadd(o,[100*um,0,0]))],contato_exato=151))
    # Vizinhanças de D = 796 e 1.295.441 na grade de 100 pm (-1/igual/+1), sobre a grade exata.
    g100=Q(1,10**10)
    for n in (795,796,797,1295440,1295441,1295442):
        L=n*g100;s=(n//4)*g100
        for k in (-1,0,1):
            o=[Q(rng.randrange(-10**6,10**6))*g100 for _ in range(3)]
            p=[vadd(o,q) for q in ([0,0,0],[L,0,0],[0,s,0],[L,s,0])]
            add(f"lim:{n}:{k}","limiar-D",f"D={n}",p,s+k*g100,delta=-k*g100,esperado=(-k>0)-(-k<0))
    # Envoltória sintética das consultas da V20.4 (rodar.mjs: diameter=2 µm, step<=20 µm, nearBox): parâmetros lidos
    # do código, não consultas registradas.
    for i in range(1000):
        while True:
            o=origem(rng,100*um);u1=DIRS[rng.randrange(8)];u2=DIRS[rng.randrange(8)]
            s1=[x*rng.choice((-1,1)) for x in u1];s2=[x*rng.choice((-1,1)) for x in u2]
            l1=20*um*Q(rng.randrange(1,10**6),10**6);l2=20*um*Q(rng.randrange(1,10**6),10**6)
            a=o;b=vadd(a,vsc(l1,s1));c=vadd(a,[(l1+2*um)*Q(rng.randrange(-10**6,10**6),10**6)+jit(rng) for _ in range(3)]);d=vadd(c,vsc(l2,s2))
            if aabb([a,b,c,d],2*um):break
        add(f"env:{i}","envelope-v204","sintetico",[a,b,c,d],2*um)
    # Translação física fora da grade (subconjunto): a referência é invariante; a grade pode não ser.
    base=[c for c in C if c["fam"]=="fronteira"]+[c for c in C if c["fam"]=="regular" and int(c["id"].split(":")[2])<20]
    for c in base:
        for jx in range(2):
            t=origem(rng,um);p=[vadd(vP(q),t) for q in c["p"]]
            add(f"{c['id']}~t{jx}","inv-trans",c["fam"],p,P(c["r"]),base=c["id"])
    return C,TR

def fx_a(C,TR,path):
    K=(12345678,-7654321,31415926)
    n=0
    with open(path,"w") as f:
        def w(name,fam,g,r,p):
            nonlocal n;n+=1
            f.write(f"{name},{fam},{max(1,g//10**6)},{r},"+",".join(str(x) for q in p for x in q)+"\n")
        for gn,g in GS.items():
            for c in C:
                pts=[vP(q) for q in c["p"]];r=P(c["r"])
                for pol in (["ne","piso"] if c["fam"] in ("regular","fronteira") else ["ne"]):
                    p=[[qz(x,g,pol) for x in q] for q in pts];rq=qz(r,g,pol)
                    w(f"{c['id']}|{gn}|{pol}",c["fam"],g,rq,p)
                    if pol=="ne" and c["fam"] in ("regular","fronteira"):
                        w(f"{c['id']}|{gn}|ne|perm1",c["fam"],g,rq,[p[2],p[3],p[0],p[1]])
                        w(f"{c['id']}|{gn}|ne|perm2",c["fam"],g,rq,[p[1],p[0],p[3],p[2]])
                        w(f"{c['id']}|{gn}|ne|transZ",c["fam"],g,rq,[[x+k for x,k in zip(q,K)] for q in p])
            for t in TR:
                T0=vP(t["T0"]);D=vP(t["D"]);S=[vP(s) for s in t["S"]];r=P(t["r"])
                Sq=[[qz(x,g,"ne") for x in s] for s in S];rq=qz(r,g,"ne")
                T0q=[qz(x,g,"ne") for x in T0];Dq=[qz(x,g,"ne") for x in D]
                for k in range(t["N"]+1):
                    pa=[qz(x,g,"ne") for x in vadd(T0,vsc(k,D))]
                    pi=[a+k*b for a,b in zip(T0q,Dq)]
                    w(f"{t['id']}#{k}|{gn}|abs","subcelula",g,rq,[pa,pa,Sq[0],Sq[1]])
                    w(f"{t['id']}#{k}|{gn}|inc","subcelula",g,rq,[pi,pi,Sq[0],Sq[1]])
    return n

# ======================= Geração: T23-B (tempo) e T23-E (magnitude) =======================
def gen_b():
    rng=random.Random(SEED+2);S=[]
    def add(sid,fam,cls,th,R,arr,ini=None,origem_s=None):
        S.append(dict(id=sid,fam=fam,cls=cls,th=th,R=F(R),ini=None if ini is None else F(ini),
                      arr=[[i,F(t),F(d),m] for i,t,d,m in arr],origem=None if origem_s is None else F(origem_s)))
    DT=[-us,-ns_,-ps,-fs,Q(0),fs,ps,ns_,us]
    for un,u in (("1ms",ms),("1us",us),("7/3us",Q(7,3)*us),("1ns",ns_)):
        for k,d in enumerate(DT+[-u/10,u/10]):
            if abs(d)>=u:continue  # nenhuma duração física negativa ou nula
            add(f"b:expfim:{un}:{k}","contrato-fronteira",f"expira_e_fim|u={un}",150,3*u,[(1,0,20*u,100),(2,3*u,10*u+d,100)],ini=13*u)
            add(f"b:expchegfim:{un}:{k}","contrato-fronteira",f"expira_chega_fim_0.75|u={un}",150,3*u,[(1,0,20*u,100),(2,3*u,10*u,100),(3,13*u+d,5*u,75)],ini=13*u)
        add(f"b:acima:{un}","contrato",f"acima_fim_refrat|u={un}",150,3*u,[(1,0,20*u,100),(2,0,20*u,100)],ini=13*u)
        add(f"b:expchegfim50:{un}","contrato",f"expira_chega_fim_0.5|u={un}",150,3*u,[(1,0,20*u,100),(2,3*u,10*u,100),(3,13*u,5*u,50)],ini=13*u)
        add(f"b:consumida:{un}","contrato",f"expira_consumida|u={un}",150,3*u,[(1,0,10*u,100),(2,u,20*u,100),(3,5*u,20*u,100)])
    # Meio quantum de cada grade: A em t_a (dur d) e B em t_a+d+eta; sobreposição (=> disparo) sse eta<0.
    for gn,g in GT.items():
        D=Q(1,g)
        for k,eta in enumerate((-D/2,-fs,Q(0),fs,D/2,D)):
            ta=1000*D+D/2;d=3*D+D/2
            add(f"b:meio:{gn}:{k}","meio-quantum",f"q={gn}",1,10*ms,[(1,ta,d,1),(2,ta+d+eta,d,1)])
    # Simultâneos de fato (permutações do lote) e quase simultâneos (empate fabricado pela grade).
    for k in (2,3,5):
        base=[(i+1,ms+Q(1,3)*us,ms,1) for i in range(k)]
        for pj in range(3):
            arr=base[:];rng.shuffle(arr);add(f"b:simult:{k}:p{pj}","simultaneos",f"k={k}",k-1,ms,arr)
    for en,eps in (("1fs",fs),("1ps",ps),("1ns",ns_),("1us",us),("1ms",ms)):
        t=2*ms+Q(1,7)*us
        add(f"b:quase:{en}","quase-simultaneos",f"eps={en}",2,ms,[(1,t-ms,ms+eps/2,1),(2,t,10*ms,1),(3,t+eps,10*ms,1)])
    # Aleatórios (instantes racionais fora de qualquer grade).
    for i in range(100):
        n=rng.randrange(5,61);arr=[]
        for j in range(n):arr.append((j+1,Q(rng.randrange(0,10**7),7*10**9),Q(rng.randrange(5*10**4,5*10**6),7*10**9)+jit(rng),rng.randrange(1,11)))
        tot=sum(a[3] for a in arr)
        add(f"b:rnd:{i}","aleatorio","",rng.randrange(0,max(1,tot//3)),Q(rng.randrange(10**5,2*10**6),7*10**9),arr,
            ini=None if rng.random()<0.7 else Q(rng.randrange(1,10**6),7*10**9))
    # Horizonte e origem deslocada (relativos idênticos na referência).
    for on,O in (("0",Q(0)),("1s",Q(1)),("1h",Q(3600)),("18000s",Q(18000)),("18446s",Q(18446)),("1ano",Q(31536000)),("1s+1/3us",1+Q(1,3)*us)):
        ta=O+ms+Q(1,3)*us
        add(f"b:hor:{on}","horizonte",f"O={on}",1,ms,[(1,ta,100*us,1),(2,ta+50*us,100*us,1),(3,ta+2*ms,100*us,1)],origem_s=O)
    # Esparso (longos intervalos sem atividade) e denso.
    arr=[];k=1
    for T in (Q(0),Q(1),Q(100)):
        for dt in (Q(0),2*us,4*us):arr.append((k,T+dt+Q(1,3)*us,10*us,1));k+=1
    add("b:esparso","esparso","0,1s,100s",2,ms,arr)
    arr=[(j+1,Q(rng.randrange(0,10**6),10**9)+jit(rng),100*us,1) for j in range(300)]
    add("b:denso","denso","300 em 1 ms",20,50*us,arr)
    return S

def quant_b(s,g,pol):
    ip={"ne-fim":"ne","ne-dur":"ne","teto":"teto","piso":"piso"}[pol]
    R=qz(P(s["R"]),g,ip);ini=None if s["ini"] is None else qz(P(s["ini"]),g,ip)
    arr=[]
    for i,t,d,m in s["arr"]:
        t,d=P(t),P(d);tq=qz(t,g,ip)
        dq=qz(d,g,"ne") if pol=="ne-dur" else qz(t+d,g,ip)-tq
        arr.append((i,tq,dq,m))
    return s["th"],R,ini,arr

def fx_tempo(S,grades,pols,quantf,path):
    n=0
    with open(path,"w") as f:
        for s in S:
            for gn,g in grades.items():
                for pol in pols:
                    th,R,ini,arr=quantf(s,g,pol)
                    f.write(f"C,{s['id']}|{gn}|{pol},{th},{R},{'-' if ini is None else ini}\n")
                    for i,t,d,m in arr:f.write(f"A,{t},{i},{d},{m}\n")
                    n+=1
    return n

def gen_e():
    rng=random.Random(SEED+5);S=[]
    def add(sid,fam,th,R,arr):S.append(dict(id=sid,fam=fam,th=F(th),R=R,ini=None,arr=[[i,t,d,F(m)] for i,t,d,m in arr]))
    add("e:dec:0.1+0.2","decimal",Q(3,10),5,[(1,0,10,Q(1,10)),(2,0,10,Q(2,10))])
    add("e:dec:3x0.1","decimal",Q(3,10),5,[(i,0,10,Q(1,10)) for i in (1,2,3)])
    add("e:dec:3x1/3","decimal",Q(1),5,[(i,0,10,Q(1,3)) for i in (1,2,3)])
    for k,eps in enumerate((Q(1,10),Q(1,10**3),Q(1,10**6),Q(1,10**9),Q(1,10**12),Q(1,3*10**9))):
        for sg in (-1,0,1):add(f"e:perto:{k}:{sg}","perto-limiar",Q(1),5,[(1,0,10,Q(1,2)),(2,0,10,Q(1,2)+sg*eps)])
    add("e:longa:0","longa",Q(1),5,[(i,i,2000,Q(1,1000)) for i in range(1,1001)])
    add("e:longa:1","longa",Q(1),5,[(i,i,2000,Q(1,1000)) for i in range(1,1001)]+[(1001,1000,2000,Q(1,10**12))])
    for i in range(60):
        n=rng.randrange(3,40);arr=[]
        for j in range(n):arr.append((j+1,rng.randrange(0,200),rng.randrange(1,60),Q(rng.randrange(1,10**6),7*10**rng.randrange(3,9))))
        tot=sum(a[3] for a in arr)
        add(f"e:rnd:{i}","aleatorio",tot*Q(rng.randrange(1,10**4),3*10**4),rng.randrange(1,30),arr)
    add("e:cap:0","capacidade",Q(10),5,[(1,0,10,Q(2*10**10)),(2,0,10,Q(1))])
    add("e:cap:1","capacidade",Q(10**10),5,[(1,0,10,Q(9*10**9)),(2,0,10,Q(9*10**9))])
    return S
def quant_e(s,g,pol):
    th=qz(P(s["th"]),g,pol)
    return th,s["R"],None,[(i,t,d,qz(P(m),g,pol)) for i,t,d,m in s["arr"]]

# ======================= Geração: T23-C (atraso) =======================
def gen_c():
    rng=random.Random(SEED+3);Ps=[]
    def add(pid,fam,cls,pts,t0=Q(0)):Ps.append(dict(id=pid,fam=fam,cls=cls,pts=[vF(p) for p in pts],t0=F(t0)))
    for dn,u in (("x",DIRS[0]),("345",DIRS[3]),("122",DIRS[5]),("111",None)):
        for L,ln in ((um,"1um"),(37*um,"37um"),(Q(10,3)*um,"10/3um"),(1000*um,"1mm")):
            o=origem(rng,um)
            uu=[Q(1)]*3 if u is None else u  # (1,1,1): comprimento L*sqrt(3), irracional
            for k in (1,3,10,100,1000):
                add(f"c:reta:{dn}:{ln}:{k}","reta",f"{dn}|{ln}|k={k}",[vadd(o,vsc(L*Q(i,k),uu)) for i in range(k+1)])
            for k in (10,100):
                cuts=sorted({frac(rng) for _ in range(k-1)}|{Q(0),Q(1)})
                add(f"c:retadesig:{dn}:{ln}:{k}","reta-desigual",f"{dn}|{ln}|k={len(cuts)-1}",[vadd(o,vsc(L*c,uu)) for c in cuts])
    for k in (3,10,100):
        for i in range(5):
            o=origem(rng,um);pts=[o]
            for _ in range(k):pts.append(vadd(pts[-1],[100*um*Q(rng.randrange(-10**6,10**6),10**6)/k+jit(rng) for _ in range(3)]))
            add(f"c:poli:{k}:{i}","poligonal",f"k={k}",pts)
    for L,ln,k in ((37*pm,"37pm",1),(37*pm,"37pm",10),(37*pm,"37pm",1000),(nm,"1nm",100)):
        o=origem(rng,um);add(f"c:curto:{ln}:{k}","curto",f"{ln}|k={k}",[vadd(o,[L*Q(i,k),0,0]) for i in range(k+1)])
    o=origem(rng,um)
    for tn,t0 in (("18446s",Q(18446)),("18446.744s",Q(18446744,1000))):
        add(f"c:hor:{tn}","horizonte",f"t0={tn}",[o,vadd(o,[10*um,0,0]),vadd(o,[20*um,0,0])],t0)
    return Ps
VS=[("1",Q(1)),("20",Q(20)),("7/3",Q(7,3))]
def reportados(k):return list(range(1,k+1)) if k<=100 else sorted(set([1]+list(range(100,k+1,100))+[k]))
def fx_c(Ps,path):
    n=0
    with open(path,"w") as f:
        for c in Ps:
            pts=[vP(p) for p in c["pts"]];t0=P(c["t0"])
            for vn,v in VS:
                for sn,tn in C_COMBOS:
                    gs,gt=GS[sn],GT[tn];pq=v*gs/gt;t0q=qz(t0,gt,"ne")
                    name=f"{c['id']}@{vn}|{sn}|{tn}"
                    if pq.numerator>U64 or pq.denominator>U64 or t0q>U64:f.write(f"P,{name},CAP,CAP,CAP\n");n+=1;continue
                    f.write(f"P,{name},{pq.numerator},{pq.denominator},{t0q}\n")
                    for p in pts:f.write("X,"+",".join(str(qz(x,gs,"ne")) for x in p)+"\n")
                    n+=1
    return n

# ======================= Geração: T23-D (traços integrados) =======================
def caminho(o,passos):
    pts=[list(o)]
    for di,l in passos:pts.append(vadd(pts[-1],vsc(l,DIRS[di])))
    return pts
def gen_d():
    rng=random.Random(SEED+4);N=[]
    def U(i,th,R):return dict(id=i,th=th,R=F(R))
    def Fo(i,em):return dict(id=i,emis=[F(x) for x in em])
    def Up(i,de,para,pts,v,dur,mag=1,cands=(),obst=(),soma=None):
        return dict(id=i,de=de,para=para,pts=[vF(p) for p in pts],v=F(v),dur=F(dur),mag=mag,cands=[vF(c) for c in cands],
                    obst=[[vF(a),vF(b),F(r)] for a,b,r in obst],soma=None if soma is None else [vF(soma[0]),F(soma[1])])
    def net(nid,fam,cls,uints,fontes,upros,rev=0):N.append(dict(id=nid,fam=fam,cls=cls,rev=rev,uints=uints,fontes=fontes,upros=upros))
    for i,te in enumerate((ms,ms+Q(1,3)*us)):
        o=origem(rng,um);net(f"d1a:{i}","isolada","1 incidência",[U(1,0,ms)],[Fo(1000,[te])],[Up(10000,1000,1,caminho(o,[(3,50*um)]),1,10*us)])
    for i,e in enumerate((Q(0),fm,-fm,ps,-ps,ns_,-ns_,10*us-fm,10*us,10*us+fm,-10*us+fm,-10*us)):
        o1,o2=origem(rng,um),origem(rng,um)
        net(f"d1b:{i}","duas",f"e={F(e)}",[U(1,1,ms)],[Fo(1000,[ms]),Fo(1001,[ms+e])],
            [Up(10000,1000,1,caminho(o1,[(0,30*um)]),1,10*us),Up(10001,1001,1,caminho(o2,[(3,30*um),(5,30*um)]),2,10*us)])
    for i in range(3):
        fo=[];up=[]
        for j in range(20):
            o=origem(rng,um);ps_=[(rng.randrange(8),um*Q(rng.randrange(7,700),7)) for _ in range(rng.randrange(1,4))]
            fo.append(Fo(1000+j,[ms*Q(rng.randrange(0,10**6),10**6)+jit(rng)]))
            up.append(Up(10000+j,1000+j,1,caminho(o,ps_),rng.choice((Q(1,2),Q(1),Q(7,3),Q(20))),us*Q(rng.randrange(10*7,200*7),7)))
        net(f"d1c:{i}","convergentes","20 fontes",[U(1,10,100*us)],fo,up)
    for i,e in enumerate((Q(0),fm,-fm,ps,-ps,ns_,-ns_,us,-us,us-fm)):
        o1,o2,o3=origem(rng,um),origem(rng,um),origem(rng,um)
        p3=caminho(o3,[(rng.randrange(8),9*um) for _ in range(10)])
        net(f"d2:{i}","tres-caminhos",f"e={F(e)}",[U(1,2,ms)],[Fo(1000,[ms]),Fo(1001,[ms]),Fo(1002,[ms+e])],
            [Up(10000,1000,1,caminho(o1,[(0,30*um)]),1,us),Up(10001,1001,1,caminho(o2,[(5,20*um),(6,20*um),(7,20*um)]),2,us),Up(10002,1002,1,p3,3,us)])
    for i,d in enumerate((-ns_,-fm,Q(0),fm,ps,ns_)):
        for rev in (0,1):
            fo=[];up=[];k=0
            for te in [90*us]*4+[110*us]*3+[140*us+d]:
                o=origem(rng,um);fo.append(Fo(1000+k,[te]));up.append(Up(10000+k,1000+k,1,caminho(o,[(0,10*um)]),1,100*us));k+=1
            net(f"d3:{i}:r{rev}","limiar-refratario",f"d={F(d)}",[U(1,3,50*us)],fo,up,rev=rev)
    r=2*um
    for i,d in enumerate((-nm,-100*pm,-10*pm,-pm,-fm,Q(0),fm,pm,10*pm,100*pm,nm)):
        o=origem(rng,um);pth=caminho(o,[(3,40*um)]);S=vadd(pth[-1],vsc(r+d,DIRS[3]))
        net(f"d4a:{i}","contato",f"d={F(d)}",[U(1,0,ms),U(2,0,ms)],[Fo(1000,[ms])],
            [Up(10000,1000,1,pth,1,10*us,soma=(S,r)),Up(10001,1,2,caminho(S,[(0,20*um)]),1,10*us)])
        o=origem(rng,um);Bp=caminho(o,[(3,40*um)]);c0=vadd(Bp[-1],vsc(10*um,DIRS[0]));c1=vadd(Bp[-1],vsc(10*um,DIRS[1]))
        ro=um;off=[Q(0),-(ro+d),Q(0)];ob=(vadd(vadd(Bp[-1],[um,0,0]),off),vadd(c0,off),ro)
        SA=vadd(c0,[um/2,0,0]);SB=vadd(c1,[0,um/2,0])
        net(f"d4b:{i}","selecao",f"d={F(d)}",[U(1,0,ms),U(2,0,ms),U(3,0,ms)],[Fo(1000,[ms])],
            [Up(10000,1000,1,Bp,1,10*us,cands=[c0,c1],obst=[ob],soma=(SA,r)),Up(10001,1000,2,Bp,1,10*us,cands=[c0,c1],obst=[ob],soma=(SB,r)),
             Up(10002,1,3,caminho(SA,[(0,20*um)]),1,10*us),Up(10003,2,3,caminho(SB,[(1,20*um)]),1,10*us)])
    for i,d in enumerate((-5*us,-ns_,-fm,Q(0),fm,ns_,5*us-fm,5*us)):
        o=origem(rng,um);Ls=[um*Q(rng.randrange(7,700),7) for _ in range(5)];dirs=[rng.randrange(8) for _ in range(5)]
        ups=[Up(10000,1000,1,caminho(o,[(0,10*um)]),1,5*us)];t=10*us+10*us;pos=caminho(o,[(0,10*um)])[-1]
        for j in range(5):
            pth=caminho(pos,[(dirs[j],Ls[j])]);ups.append(Up(10001+j,1+j,2+j,pth,1,5*us));pos=pth[-1]
            if j<3:t+=Ls[j]
        o2=origem(rng,um);ups.append(Up(10010,1001,4,caminho(o2,[(0,10*um)]),1,5*us))
        net(f"d5:{i}","cadeia",f"d={F(d)}",[U(1,0,20*us),U(2,0,20*us),U(3,0,20*us),U(4,1,20*us),U(5,0,20*us),U(6,0,20*us)],
            [Fo(1000,[10*us]),Fo(1001,[t-10*us+d])],ups)
    o1,o2=origem(rng,um),origem(rng,um)
    net("d6:esparso","esparso","0, 1 s, 100 s",[U(1,1,ms)],[Fo(1000,[Q(0),Q(1),Q(100)]),Fo(1001,[2*us,1+2*us,100+11*us])],
        [Up(10000,1000,1,caminho(o1,[(0,10*um)]),1,10*us),Up(10001,1001,1,caminho(o2,[(0,10*um)]),1,10*us)])
    ui=[U(i,5,50*us) for i in range(1,101)]+[U(i,2,20*us) for i in range(101,121)];fo=[];up=[];k=0
    for i in range(1,101):
        for j in range(10):
            fid=1000+k;o=origem(rng,100*um)
            fo.append(Fo(fid,sorted(ms*Q(rng.randrange(0,10**6),10**6)+jit(rng) for _ in range(5))))
            up.append(Up(10000+k,fid,i,caminho(o,[(rng.randrange(8),um*Q(rng.randrange(7,350),7)) for _ in range(rng.randrange(1,4))]),
                         rng.choice((Q(1),Q(2),Q(7,3))),us*Q(rng.randrange(20*7,100*7),7)));k+=1
        for s in rng.sample(range(101,121),3):
            o=origem(rng,100*um);up.append(Up(10000+k,i,s,caminho(o,[(rng.randrange(8),um*Q(rng.randrange(7,350),7))]),1,20*us));k+=1
    net("d6:denso","denso","100 Uints x 10 fontes x 5 + 20 sorvedouros",ui,fo,up)
    return N

def fx_d(Ns,path):
    n=0
    with open(path,"w") as f:
        for nt in Ns:
            for sn,tn in D_COMBOS:
                gs,gt=GS[sn],GT[tn];name=f"{nt['id']}|{sn}|{tn}"
                f.write(f"N,{name},{nt['rev']}\n")
                for u in nt["uints"]:f.write(f"U,{u['id']},{u['th']},{qz(P(u['R']),gt,'ne')}\n")
                for fo in nt["fontes"]:f.write(f"F,{fo['id']},"+":".join(str(qz(P(t),gt,'ne')) for t in fo["emis"])+"\n")
                for up in nt["upros"]:
                    pq=P(up["v"])*gs/gt
                    f.write(f"P,{up['id']},{up['de']},{up['para']},{pq.numerator},{pq.denominator},{qz(P(up['dur']),gt,'ne')},{up['mag']}\n")
                    for p in up["pts"]:f.write("X,"+",".join(str(qz(P(x),gs,'ne')) for x in p)+"\n")
                    for c in up["cands"]:f.write("K,"+",".join(str(qz(P(x),gs,'ne')) for x in c)+"\n")
                    for a,b,r in up["obst"]:f.write("O,"+",".join(str(qz(P(x),gs,'ne')) for x in a+b)+f",{qz(P(r),gs,'ne')}\n")
                    if up["soma"]:s,r=up["soma"];f.write("S,"+",".join(str(qz(P(x),gs,'ne')) for x in s)+f",{qz(P(r),gs,'ne')}\n")
                f.write("E\n");n+=1
    return n

def gen():
    Path("fonte").mkdir(exist_ok=True);Path("fx").mkdir(exist_ok=True)
    A,TR=gen_a();B=gen_b();Cp=gen_c();Dn=gen_d();E=gen_e()
    for nome,obj in (("a",dict(casos=A,trajetorias=TR)),("b",B),("c",Cp),("d",Dn),("e",E)):
        Path(f"fonte/{nome}.json").write_text(json.dumps(obj,ensure_ascii=False,sort_keys=True))
    cont=dict(a=fx_a(A,TR,"fx/a.csv"),b=fx_tempo(B,GT,POLS_B,quant_b,"fx/b.csv"),c=fx_c(Cp,"fx/c.csv"),d=fx_d(Dn,"fx/d.csv"),
              e=fx_tempo(E,GM,["ne","piso","teto"],quant_e,"fx/e.csv"))
    fam=lambda L:dict(collections.Counter(x["fam"] for x in L))
    man=dict(seed=SEED,protocolo="PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md",ancora="9f9885d02c9f07397fae53ab99254fcce7a4b9f5",
             grades_espaco_ticks_por_m=GS,grades_tempo_ticks_por_s=GT,escalas_magnitude=GM,politicas_tempo=POLS_B,politicas_atraso=POLS_C,
             combos_atraso=C_COMBOS,combos_integrado=D_COMBOS,subticks_residuo=SUB,
             familias=dict(a=fam(A),a_trajetorias=len(TR),b=fam(B),c=fam(Cp),d=fam(Dn),e=fam(E)),linhas_fixture=cont,
             declaracoes=["fontes sintéticas/adversariais; nenhuma é fisiológica",
                          "envelope-v204: parâmetros de rodar.mjs (diameter=2 µm, step<=20 µm), não consultas registradas",
                          "contato no T23-D: distância ponta-soma < r (mesma relação estrita do safe da V20.4), regra sintética de bancada",
                          "seleção no T23-D: primeira proposta segura (não colisão) na ordem declarada, regra vigente do T21/V20.4",
                          "escalonador do T23-D: varredura do menor próximo instante local (instrumento sequencial, não organização multicore)"],
             sha256={p:sha(p) for p in sorted([str(x) for x in Path("fonte").glob("*.json")]+[str(x) for x in Path("fx").glob("*.csv")])})
    Path("manifesto.json").write_text(json.dumps(man,ensure_ascii=False,indent=1,sort_keys=True))
    out(kind="t23-gen",seed=SEED,linhas=cont,familias=man["familias"])

# ======================= Leitura de traços =======================
def ler_trace(path,ncol_nome=1):
    T={};dup=[]
    for l in open(path):
        l=l.rstrip("\n")
        if not l or l.startswith("#"):continue
        k,_,v=l.partition(",")
        if k in T:dup.append(k)
        T[k]=v
    return T,dup
def grupos(path):
    G=collections.defaultdict(list)
    for l in open(path):
        l=l.rstrip("\n")
        if l:k,_,v=l.partition(",");G[k].append(v)
    return G

# ======================= verify-a =======================
def verify_a(trace):
    A=json.loads(Path("fonte/a.json").read_text());C={c["id"]:c for c in A["casos"]};TR={t["id"]:t for t in A["trajetorias"]}
    T,dup=ler_trace(trace);viol=[];fxs={}
    for l in open("fx/a.csv"):
        x=l.rstrip("\n").split(",");fxs[x[0]]=(x[1],int(x[3]),[[int(v) for v in x[4+3*i:7+3*i]] for i in range(4)])
    if dup:viol.append(("ids","duplicados",dup[:5]))
    falt=set(fxs)-set(T);extra=set(T)-set(fxs)
    if falt or extra:viol.append(("cobertura","faltam/sobram",[len(falt),len(extra),sorted(falt)[:3],sorted(extra)[:3]]))
    dec={};rotas=collections.Counter();Ddist=collections.defaultdict(list);rt=collections.defaultdict(collections.Counter)
    aabb_fp=collections.Counter()
    for name,(fam,pad,p) in fxs.items():
        if name not in T:continue
        e2,e2p,e,ep,ab=T[name].split(",")
        o=cmp(dist2(p),pad*pad)
        if int(e2)!=o or int(e)!=o:viol.append((name,"decisao",f"E2={e2} E={e} oraculo={o}"))
        D,re=rota_esperada(p,pad)
        if (re in "34" and e2p!=re) or (re=="E" and e2p not in ("1","2")) or ep not in ("1","2"):viol.append((name,"rota",f"E2={e2p} E={ep} esperada={re} D={D}"))
        if o<=0 and ab!="1":viol.append((name,"aabb","falso negativo no contrato de candidatos (colisão e tangência)"))
        parts=name.split("|");g=parts[1]
        if o>0 and ab=="1":aabb_fp[g]+=1
        dec[name]=o
        if len(parts)==3 and parts[2] in ("ne","abs") and not parts[0].startswith("tr:"):
            Ddist[(g,fam)].append(D);rt[(g,fam)][e2p]+=1
    for name in fxs:
        parts=name.split("|")
        if len(parts)==4:
            b="|".join(parts[:3])
            if b in dec and name in dec and dec[b]!=dec[name]:viol.append((name,"invariancia",f"{parts[3]}: {dec[name]} != {dec[b]}"))
    # --------- eixo B: fidelidade à referência física ---------
    ref={cid:cmp(dist2([vP(q) for q in c["p"]]),P(c["r"])**2) for cid,c in C.items()}
    for cid,c in C.items():
        if "esperado" in c and ref[cid]!=c["esperado"]:viol.append((cid,"construcao",f"referência {ref[cid]} != construída {c['esperado']}"))
    tab=collections.defaultdict(collections.Counter);err=collections.defaultdict(list);exemplos=collections.defaultdict(list)
    for name,(fam,pad,p) in fxs.items():
        parts=name.split("|")
        if len(parts)!=3 or name.startswith("tr:"):continue
        cid,g,pol=parts;c=C[cid];r0=ref[cid];q=dec.get(name)
        if q is None:continue
        key=(g,pol,c["fam"])
        t=tab[key];t["n"]+=1
        if q!=r0:t["ternaria_difere"]+=1
        if (q==-1)!=(r0==-1):t["binaria_difere"]+=1
        if r0==-1 and q!=-1:t["colisao_omitida"]+=1
        if r0!=-1 and q==-1:t["colisao_indevida"]+=1
        if r0==0 and q!=0:t["tangencia_perdida"]+=1
        if r0!=0 and q==0:t["tangencia_fabricada"]+=1
        if r0<=0:
            t["candidatos_ref"]+=1
            if not aabb(p,pad):t["candidato_ref_omitido_pela_grade"]+=1
        if q!=r0 and len(exemplos[(g,pol)])<3:exemplos[(g,pol)].append(dict(caso=cid,ref=r0,grade=q,cls=c["cls"],delta=c.get("delta")))
        gv=GS[g];xs=[x for qq in c["p"] for x in vP(qq)]+[P(c["r"])];xq=[x for qq in p for x in qq]+[pad]
        err[(g,pol)].append(max(abs(Q(a,gv)-b) for a,b in zip(xq,xs)))
    for k in sorted(tab):out(kind="A-fidelidade",grade=k[0],politica=k[1],familia=k[2],**tab[k])
    for k in sorted(err):
        v=err[k];out(kind="A-erro-espacial",grade=k[0],politica=k[1],casos=len(v),max_pm=float(max(v)/pm),mediana_pm=float(statistics.median(v)/pm),
                     zero=sum(1 for x in v if x==0),meio_quantum_pm=float(Q(1,2*GS[k[0]])/pm))
    # fronteiras: diferenças por |delta| relativo ao quantum
    fr=collections.defaultdict(collections.Counter)
    for name,q in dec.items():
        parts=name.split("|")
        if len(parts)!=3 or parts[2]!="ne":continue
        c=C.get(parts[0])
        if not c or c["fam"] not in ("fronteira","degenerado","limiar-D"):continue
        d=abs(P(c["delta"]));qt=Q(1,GS[parts[1]]);cl="delta=0" if d==0 else ("subquantum" if d<qt/2 else "acima_meio_quantum")
        fr[(parts[1],cl)]["n"]+=1
        if q!=ref[parts[0]]:fr[(parts[1],cl)]["difere"]+=1
    for k in sorted(fr):out(kind="A-fronteira-por-delta",grade=k[0],classe=k[1],**fr[k])
    # crescimento
    G=collections.defaultdict(dict)
    for cid,c in C.items():
        if c["fam"]=="crescimento":G[c["grupo"]][c["membro"]]=cid
    def escolha(dm):
        for k in sorted(dm):
            if dm[k]!=-1:return k
        return None
    cres=collections.Counter()
    for gid,mem in G.items():
        er=escolha({k:ref[cid] for k,cid in mem.items()})
        for gn in GS:
            eq=escolha({k:dec[f"{cid}|{gn}|ne"] for k,cid in mem.items()})
            cres[(gn,"n")]+=1
            if eq!=er:cres[(gn,"escolha_difere")]+=1
    for gn in GS:out(kind="A-crescimento",grade=gn,grupos=cres[(gn,"n")],escolha_difere=cres[(gn,"escolha_difere")])
    # subcélula
    sc=collections.defaultdict(collections.Counter)
    for tid,t in TR.items():
        for gn in GS:
            for pol in ("abs","inc"):
                k1=next((k for k in range(t["N"]+1) if dec.get(f"{tid}#{k}|{gn}|{pol}")==-1),None)
                s=sc[(gn,pol,t["cls"])];s["n"]+=1
                if k1 is None:s["nunca_toca"]+=1
                elif k1==t["contato_exato"]:s["igual"]+=1
                elif k1<t["contato_exato"]:s["antecipa"]+=1;s["passos_antes_max"]=max(s["passos_antes_max"],t["contato_exato"]-k1)
                else:s["atrasa"]+=1;s["passos_depois_max"]=max(s["passos_depois_max"],k1-t["contato_exato"])
    for k in sorted(sc):out(kind="A-subcelula",grade=k[0],politica=k[1],deslocamento=k[2],**sc[k])
    # translação fora da grade
    tr=collections.Counter()
    for cid,c in C.items():
        if c["fam"]!="inv-trans":continue
        for gn in GS:
            a,b=dec.get(f"{cid}|{gn}|ne"),dec.get(f"{c['base']}|{gn}|ne")
            tr[(gn,"n")]+=1
            if a!=b:tr[(gn,"difere_da_base")]+=1
    for gn in GS:out(kind="A-translacao-fora-da-grade",grade=gn,casos=tr[(gn,"n")],difere_da_base=tr[(gn,"difere_da_base")])
    # convergência: grade mais fina em que a decisão ainda difere da referência
    conv=collections.Counter();ordem=list(GS)
    for cid,c in C.items():
        if c["fam"] in ("inv-trans","crescimento"):continue
        dif=[gn for gn in ordem if dec.get(f"{cid}|{gn}|ne") is not None and dec[f"{cid}|{gn}|ne"]!=ref[cid]]
        conv[(c["fam"],dif[-1] if dif else "nenhuma")]+=1
        if dif and dif[-1]!=ordem[-1]:
            fino=ordem[ordem.index(dif[-1])+1:]
            if any(dec.get(f"{cid}|{gn}|ne")!=ref[cid] for gn in fino):conv[(c["fam"],"nao_monotona")]+=1
    for k in sorted(conv):out(kind="A-convergencia",familia=k[0],grade_mais_fina_divergente=k[1],casos=conv[k])
    for k in sorted(Ddist):
        v=Ddist[k];gv=GS[k[0]];qq=quant(v,(0,.5,.9,1))
        out(kind="A-rotas",grade=k[0],familia=k[1],consultas=len(v),D_ticks_q0_q50_q90_q100=qq,D_um=[float(Q(x,gv)/um) for x in qq],
            rotas=dict(rt[k]),i64=sum(1 for x in v if x<=E2_D64),i128_provado=sum(1 for x in v if E2_D64<x<=E2_D128),E=sum(1 for x in v if x>E2_D128))
    for g,v in exemplos.items():out(kind="A-exemplos",grade=g[0],politica=g[1],casos=v)
    out(kind="A-aabb",falsos_positivos_por_grade=dict(aabb_fp))
    ok=not viol;out(kind="aceite-A",ok=ok,violacoes=len(viol),primeiras=viol[:20],linhas=len(fxs))
    if not ok:sys.exit(1)

# ======================= verify-b / verify-e (contrato Uint) =======================
def ler_fx_tempo(path):
    S={};cur=None
    for l in open(path):
        x=l.rstrip("\n").split(",")
        if x[0]=="C":cur=x[1];S[cur]=dict(th=int(x[2]),R=int(x[3]),ini=None if x[4]=="-" else int(x[4]),arr=[])
        else:S[cur]["arr"].append((int(x[2]),int(x[1]),int(x[3]),int(x[4])))
    return S
def aceite_tempo(fxpath,trace,rot):
    S=ler_fx_tempo(fxpath);G=grupos(trace);viol=[];res={}
    falt=set(S)-set(G);extra=set(G)-set(S)
    if falt or extra:viol.append(("cobertura",len(falt),len(extra),sorted(falt)[:3],sorted(extra)[:3]))
    for name,s in S.items():
        cap=any(v>U64 for v in [s["R"]]+([s["ini"]] if s["ini"] is not None else [])+[x for a in s["arr"] for x in a[1:3]])
        if cap or s["th"]>U64 or any(a[3]>U64 for a in s["arr"]):
            esp=["CAP,entrada"];res[name]=None
        else:
            r=simula(s["th"],s["R"],s["ini"],s["arr"],cap=U64);res[name]=r;esp=linhas_sim(r)
        if G.get(name)!=esp:viol.append((name,"traco",f"rust={G.get(name,[])[:3]} oraculo={esp[:3]}"))
    return S,res,viol
def verify_b(trace):
    B={s["id"]:s for s in json.loads(Path("fonte/b.json").read_text())}
    S,res,viol=aceite_tempo("fx/b.csv",trace,"b")
    # invariância às permutações do lote (mesmo instante): traços idênticos
    for name in S:
        sid,g,pol=name.split("|")
        if ":p" in sid and not sid.endswith(":p0"):
            b0="|".join([sid.rsplit(":p",1)[0]+":p0",g,pol])
            if res.get(name) and res.get(b0) and linhas_sim(res[name])!=linhas_sim(res[b0]):viol.append((name,"permutacao","traço difere da ordem base"))
    ref={}
    for sid,s in B.items():
        ref[sid]=simula(s["th"],P(s["R"]),None if s["ini"] is None else P(s["ini"]),[(i,P(t),P(d),m) for i,t,d,m in s["arr"]])
        if ref[sid][1] is not None:viol.append((sid,"referencia",ref[sid][1]))
    tab=collections.defaultdict(collections.Counter);errs=collections.defaultdict(list);prim=collections.defaultdict(list)
    for name,s in S.items():
        sid,gn,pol=name.split("|");src=B[sid];g=GT[gn];k=(gn,pol,src["fam"]);t=tab[k];t["n"]+=1
        r=res[name]
        if r is None:t["capacidade_entrada"]+=1;continue
        if r[1] is not None:t["falha_"+r[1]]+=1
        dr=disparos(ref[sid]);dq=disparos(r)
        if [c for _,c in dr]!=[c for _,c in dq]:
            t["disparos_divergem"]+=1
            i=next((j for j in range(max(len(dr),len(dq))) if j>=len(dr) or j>=len(dq) or dr[j][1]!=dq[j][1]),0)
            if len(prim[k])<3:prim[k].append(dict(cenario=sid,indice=i,ref=[(F(a),list(b)) for a,b in dr[:i+1]][-2:],grade=[(F(Q(a,g)),list(b)) for a,b in dq[:i+1]][-2:]))
        for (a,ca),(b,cb) in zip(dr,dq):
            if ca!=cb:break
            e=Q(b,g)-a;errs[k].append(e)
            if e<0:t["disparo_antecipado"]+=1
            if e>0:t["disparo_atrasado"]+=1
        # empates fabricados, inversões de ordem e janelas
        inst=[];  # (físico, tick)
        for (i,tp,dp,m),(i2,tq,dq_,m2) in zip([(i,P(tt),P(dd),m) for i,tt,dd,m in src["arr"]],s["arr"]):
            inst.append((tp,tq));inst.append((tp+dp,tq+dq_))
            if dq_==0:t["janela_zerada"]+=1
        byq=collections.defaultdict(set)
        for tp,tq in inst:byq[tq].add(tp)
        t["empates_fabricados"]+=sum(len(v)*(len(v)-1)//2 for v in byq.values())
        so=sorted(set(inst))
        t["inversoes"]+=sum(1 for a in range(len(so)) for b in range(a+1,len(so)) if so[a][0]<so[b][0] and so[a][1]>so[b][1]) if len(so)<=1300 else 0
        W=[(P(tt),P(tt)+P(dd),tq,tq+dq_) for (i,tt,dd,m),(i2,tq,dq_,m2) in zip(src["arr"],s["arr"])]
        if len(W)<=300:
            t["sobreposicao_muda"]+=sum(1 for a in range(len(W)) for b in range(a+1,len(W)) if ((W[a][0]<W[b][1] and W[b][0]<W[a][1])!=(W[a][2]<W[b][3] and W[b][2]<W[a][3])))
    for k in sorted(tab):
        e=errs[k];out(kind="B-fidelidade",grade=k[0],politica=k[1],familia=k[2],**tab[k],
                     erro_disparo_s=dict(n=len(e),max_abs=float(max((abs(x) for x in e),default=0)),mediana=float(statistics.median(e)) if e else 0.0))
    for k,v in prim.items():out(kind="B-primeiras-divergencias",grade=k[0],politica=k[1],familia=k[2],casos=v)
    # horizonte: traço relativo à origem quantizada igual ao da origem 0?
    for gn,g in GT.items():
        for pol in POLS_B:
            base=res.get(f"b:hor:0|{gn}|{pol}")
            for sid,s in B.items():
                if s["fam"]!="horizonte" or sid=="b:hor:0":continue
                r=res.get(f"{sid}|{gn}|{pol}");O=qz(P(s["origem"]),g,"ne")
                rel=None if r is None or base is None else ([(a-O,c) for a,c in disparos(r)]==[(a,c) for a,c in disparos(base)])
                out(kind="B-horizonte",grade=gn,politica=pol,cenario=sid,capacidade=(r is None),origem_alinhada=(P(s["origem"])*g).denominator==1,relativo_igual=rel)
    ok=not viol;out(kind="aceite-B",ok=ok,violacoes=len(viol),primeiras=viol[:20],cenarios=len(S))
    if not ok:sys.exit(1)
def verify_e(trace):
    E={s["id"]:s for s in json.loads(Path("fonte/e.json").read_text())}
    S,res,viol=aceite_tempo("fx/e.csv",trace,"e")
    ref={sid:simula(P(s["th"]),s["R"],None,[(i,t,d,P(m)) for i,t,d,m in s["arr"]]) for sid,s in E.items()}
    tab=collections.defaultdict(collections.Counter);res_err=collections.defaultdict(list);ex=collections.defaultdict(list)
    for name,s in S.items():
        sid,gn,pol=name.split("|");src=E[sid];g=GM[gn];k=(gn,pol,src["fam"]);t=tab[k];t["n"]+=1;r=res[name]
        if r is None:t["capacidade_entrada"]+=1;continue
        if r[1] is not None:t["falha_"+r[1]]+=1;continue
        t["contribuicoes_zeradas"]+=sum(1 for a in s["arr"] if a[3]==0)
        t["erro_entrada_limiar"]+=int(Q(s["th"],g)!=P(src["th"]))
        dr=disparos(ref[sid]);dq=disparos(r)
        if dr!=dq:
            t["disparos_divergem"]+=1
            if len(dr)>len(dq):t["disparos_suprimidos"]+=len(dr)-len(dq)
            if len(dq)>len(dr):t["disparos_extras"]+=len(dq)-len(dr)
            if len(ex[k])<3:ex[k].append(dict(cenario=sid,ref=[(a,list(b)) for a,b in dr[:3]],grade=[(a,list(b)) for a,b in dq[:3]]))
        rr={x[0]:x[2] for x in ref[sid][0]}
        for x in r[0]:
            if x[0] in rr:res_err[k].append(abs(Q(x[2],g)-rr[x[0]]))
    for k in sorted(tab):
        v=res_err[k];out(kind="E-fidelidade",escala=k[0],politica=k[1],familia=k[2],**tab[k],residuo_abs_max=float(max(v,default=0)),residuo_abs_mediana=float(statistics.median(v)) if v else 0.0)
    for k,v in ex.items():out(kind="E-exemplos",escala=k[0],politica=k[1],familia=k[2],casos=v)
    ok=not viol;out(kind="aceite-E",ok=ok,violacoes=len(viol),primeiras=viol[:20],cenarios=len(S))
    if not ok:sys.exit(1)

# ======================= verify-c (atraso) =======================
def isqrt_teto(x):r=math.isqrt(x);return r+(r*r<x)
def pol_int(pol,Qs,p,q,t0):
    """Espelho exato (inteiros e IEEE binary64) das políticas da bancada. -> lista de chegadas absolutas (ou None=CAP)."""
    acc=0;acs=0;acf=0.0;outv=[];cap=False
    for Qi in Qs:
        if cap or Qi>=2**128:cap=True;outv.append(None);continue
        x=Qi*q*q
        if pol=="teto":n=None if x>=2**128 else -(-isqrt_teto(x)//p)
        elif pol=="teto-sub":
            y=x*SUB*SUB
            if y>=2**128:n=None
            else:acs+=-(-isqrt_teto(y)//p);n=None if acs>=2**128 else 0
        elif pol=="arred":n=None if 4*x>=2**128 else (math.isqrt(4*x)+p)//(2*p)
        elif pol=="piso":n=None if x>=2**128 else math.isqrt(x)//p
        elif pol=="duas":
            r=math.isqrt(Qi);l=r+1 if Qi-r*r>r else r;n=None if l*q>=2**128 else -(-(l*q)//p)
        elif pol=="f64":
            v=math.ceil(math.sqrt(float(Qi))*float(q)/float(p)) if True else 0
            n=v if 0<=v<1.8e19 else None
        elif pol=="f64-acum":
            acf=acf+math.sqrt(float(Qi))*float(q)/float(p);v=math.ceil(acf);n=0 if 0<=v<1.8e19 else None
        if n is None or (pol not in ("teto-sub","f64-acum") and n>U64):cap=True;outv.append(None);continue
        if pol=="teto-sub":tot=-(-acs//SUB)
        elif pol=="f64-acum":tot=math.ceil(acf)
        else:acc+=n;tot=acc
        if tot>U64 or t0+tot>U64:cap=True;outv.append(None);continue
        outv.append(t0+tot)
    return outv
def verify_c(trace):
    Ps={c["id"]:c for c in json.loads(Path("fonte/c.json").read_text())}
    fxp={};cur=None
    for l in open("fx/c.csv"):
        x=l.rstrip("\n").split(",")
        if x[0]=="P":cur=x[1];fxp[cur]=dict(cap=x[2]=="CAP",p=None if x[2]=="CAP" else int(x[2]),q=None if x[2]=="CAP" else int(x[3]),t0=None if x[2]=="CAP" else int(x[4]),pts=[])
        else:fxp[cur]["pts"].append([int(v) for v in x[1:]])
    T={}
    for l in open(trace):
        name,pol,v=l.rstrip("\n").split(",",2);T[(name,pol)]=v
    viol=[];tab=collections.defaultdict(collections.Counter);lat=collections.defaultdict(list);fins=collections.defaultdict(dict)
    falt=[(n,pl) for n in fxp for pl in POLS_C if (n,pl) not in T]
    if falt or len(T)!=len(fxp)*len(POLS_C):viol.append(("cobertura",len(falt),len(T)))
    for name,f in fxp.items():
        pid,rest=name.split("@");vn,sn,tn=rest.replace("|","@",0).split("|");vn=vn
        src=Ps[pid];k=len(src["pts"])-1;rep=reportados(k)
        if f["cap"]:
            for pl in POLS_C:
                if T.get((name,pl))!="CAP":viol.append((name,pl,"esperado CAP de entrada"))
                tab[(sn,tn,pl)]["capacidade_entrada"]+=1
            continue
        Qs=[sum((a-b)**2 for a,b in zip(f["pts"][i+1],f["pts"][i])) for i in range(k)]
        v=dict(VS)[vn];gs,gt=GS[sn],GT[tn];p,q,t0q=f["p"],f["q"],f["t0"]
        pts=[vP(x) for x in src["pts"]];seg2=[sum((a-b)**2 for a,b in zip(pts[i+1],pts[i])) for i in range(k)]
        fator=gt/v;t0g=P(src["t0"])*gt;B=64
        Lq,Hq=prefixo_q(Qs,q,p,B);Lf,Hf=prefixo_fis(seg2,fator,t0g,B)
        for pl in POLS_C:
            arr=pol_int(pl,Qs,p,q,t0q)
            esp=":".join(f"{j}={'CAP' if arr[j-1] is None else arr[j-1]}" for j in rep)
            if T.get((name,pl))!=esp:viol.append((name,pl,f"rust={T.get((name,pl),'')[:80]} oraculo={esp[:80]}"))
            t=tab[(sn,tn,pl)];t["instancias"]+=1
            if any(a is None for a in arr):t["capacidade"]+=1
            for j in rep:
                a=arr[j-1]
                if a is None:continue
                n=a-t0q;t["chegadas"]+=1
                X=n*p<<B
                if X<Lq[j-1]:t["antecipa_vs_geometria_quantizada"]+=1
                elif X<Hq[j-1]:
                    L2,H2=prefixo_q(Qs[:j],q,p,1024)
                    X2=n*p<<1024
                    if X2<L2[-1]:t["antecipa_vs_geometria_quantizada"]+=1
                    elif X2<H2[-1]:t["inconclusivo_q"]+=1
                Y=a<<B
                if Y<Lf[j-1]:t["antecipa_vs_fisico"]+=1
                elif Y<Hf[j-1]:
                    L2,H2=prefixo_fis(seg2[:j],fator,t0g,1024)
                    if (a<<1024)<L2[-1]:t["antecipa_vs_fisico"]+=1
                    elif (a<<1024)<H2[-1]:t["inconclusivo_fis"]+=1
                lat[(sn,tn,pl)].append(float(Q(Y-Lf[j-1],2**B)))
            prev=t0q
            for j in rep:
                a=arr[j-1]
                if a is None:break
                if j-1 in rep or j==1:
                    if a==prev and seg2[j-1]>0:t["salto_nulo_com_comprimento_fisico"]+=1
                prev=a
            if arr[-1] is not None:fins[(pid.rsplit(":",1)[0],vn,sn,tn,pl)][k]=arr[-1]
    for k in sorted(tab):
        v=lat[k];out(kind="C-fidelidade",espaco=k[0],tempo=k[1],politica=k[2],**tab[k],
                     erro_vs_fisico_ticks=dict(n=len(v),min=min(v,default=0),mediana=statistics.median(v) if v else 0,max=max(v,default=0)))
    part=collections.defaultdict(collections.Counter)
    for (base,vn,sn,tn,pl),d in fins.items():
        if not base.startswith("c:reta:") or len(d)<2:continue
        part[(sn,tn,pl)]["caminhos"]+=1;sp=max(d.values())-min(d.values());part[(sn,tn,pl)]["dependem_da_particao"]+=int(sp>0)
        part[(sn,tn,pl)]["maior_espalhamento_ticks"]=max(part[(sn,tn,pl)]["maior_espalhamento_ticks"],sp)
    for k in sorted(part):out(kind="C-particao",espaco=k[0],tempo=k[1],politica=k[2],**part[k])
    ok=not viol;out(kind="aceite-C",ok=ok,violacoes=len(viol),primeiras=viol[:20],instancias=len(fxp))
    if not ok:sys.exit(1)

# ======================= verify-d (integrado) =======================
def ler_fx_d(path):
    Ns={};cur=None;up=None
    for l in open(path):
        x=l.rstrip("\n").split(",")
        if x[0]=="N":cur=dict(rev=int(x[2]),uints=[],fontes=[],upros=[]);Ns[x[1]]=cur
        elif x[0]=="U":cur["uints"].append((int(x[1]),int(x[2]),int(x[3])))
        elif x[0]=="F":cur["fontes"].append((int(x[1]),[int(v) for v in x[2].split(":") if v!=""]))
        elif x[0]=="P":up=dict(id=int(x[1]),de=int(x[2]),para=int(x[3]),p=int(x[4]),q=int(x[5]),dur=int(x[6]),mag=int(x[7]),pts=[],cands=[],obst=[],soma=None);cur["upros"].append(up)
        elif x[0]=="X":up["pts"].append([int(v) for v in x[1:]])
        elif x[0]=="K":up["cands"].append([int(v) for v in x[1:]])
        elif x[0]=="O":v=[int(z) for z in x[1:]];up["obst"].append((v[0:3],v[3:6],v[6]))
        elif x[0]=="S":v=[int(z) for z in x[1:]];up["soma"]=(v[0:3],v[3])
    return Ns
def ligacao(up,pred,atraso_f):
    rot=[];esc="-";path=up["pts"]
    if up["cands"]:
        esc="X"
        for ci,c in enumerate(up["cands"]):
            seguro=True
            for a,b,r in up["obst"]:
                o=pred([path[-1],c,a,b],r);rot.append(([path[-1],c,a,b],r))
                if o==-1:seguro=False;break
            if seguro:esc=ci;path=path+[c];break
        if esc=="X":return esc,"-",0,None,rot,path
    cont="-";lig=1
    if up["soma"]:
        s,r=up["soma"];cont=pred([path[-2],path[-1],s,s],r);rot.append(([path[-2],path[-1],s,s],r));lig=int(cont==-1)
    return esc,cont,lig,atraso_f(path),rot,path
def fmt_d(name,x):
    if x[0]=="lig":return f"{name},lig,{x[1]},{x[2]},{x[3]},{x[4]},{x[5]}"
    if x[0]=="emit":return f"{name},emit,{x[1]},{x[2]},{x[3]},{x[4]}"
    if x[0]=="passo":return f"{name},passo,{x[1]},"+fstep(x[2:])
    return f"{name},fim,{x[1]}"
def atraso_teto(p,q):
    def f(path):
        tot=0
        for i in range(len(path)-1):
            x=sum((a-b)**2 for a,b in zip(path[i+1],path[i]))*q*q
            if x>=2**128:return None
            tot+=-(-isqrt_teto(x)//p)
            if tot>U64:return None
        return tot
    return f
def atraso_exato(v):
    def f(path):
        tot=Q(0)
        for i in range(len(path)-1):
            s2=sum((a-b)**2 for a,b in zip(path[i+1],path[i]))
            n,d=math.isqrt(s2.numerator),math.isqrt(s2.denominator)
            if n*n!=s2.numerator or d*d!=s2.denominator:raise SystemExit("referência D com comprimento irracional (construção)")
            tot+=Q(n,d)
        return tot/v
    return f
def verify_d(trace):
    Ds={n["id"]:n for n in json.loads(Path("fonte/d.json").read_text())};Ns=ler_fx_d("fx/d.csv")
    T=collections.defaultdict(list)
    for l in open(trace):
        l=l.rstrip("\n");name=l.split(",",1)[0];T[name].append(l)
    viol=[];res={}
    falt=set(Ns)-set(T);extra=set(T)-set(Ns)
    if falt or extra:viol.append(("cobertura",len(falt),len(extra)))
    pint=lambda p,r:cmp(dist2(p),r*r)
    for name,nt in Ns.items():
        res_l=sim_rede_q(nt,pint)  # cada Upro com seu próprio p/q
        res[name]=res_l
        esp=[fmt_d(name,x) for x in res_l]
        got=T.get(name,[])
        g2=[",".join(l.split(",")[:7]) if l.split(",")[1]=="lig" else l for l in got]
        if g2!=esp:
            i=next((j for j in range(max(len(g2),len(esp))) if j>=len(g2) or j>=len(esp) or g2[j]!=esp[j]),0)
            viol.append((name,"traco",f"linha {i}: rust={got[i] if i<len(got) else None} oraculo={esp[i] if i<len(esp) else None}"))
        for l,x in zip(got,res_l):
            if x[0]!="lig":continue
            rs=l.split(",")[7] if len(l.split(","))>7 else ""
            for ch,(pp,r) in zip(rs,x[6]):
                D,re=rota_esperada(pp,r)
                if (re in "34" and ch!=re) or (re=="E" and ch not in "12"):viol.append((name,"rota",f"{ch} esperada {re} D={D}"))
    # eixo B
    ref={}
    for nid,nt in Ds.items():
        ntr=dict(rev=nt["rev"],uints=[(u["id"],u["th"],P(u["R"])) for u in nt["uints"]],fontes=[(f["id"],[P(t) for t in f["emis"]]) for f in nt["fontes"]],
                 upros=[dict(id=u["id"],de=u["de"],para=u["para"],dur=P(u["dur"]),mag=u["mag"],pts=[vP(p) for p in u["pts"]],cands=[vP(c) for c in u["cands"]],
                             obst=[(vP(a),vP(b),P(r)) for a,b,r in u["obst"]],soma=None if u["soma"] is None else (vP(u["soma"][0]),P(u["soma"][1])),v=P(u["v"])) for u in nt["upros"]])
        ref[nid]=sim_rede_ref(ntr)
        if ref[nid][-1][1]!="ok":viol.append((nid,"referencia",ref[nid][-1]))
    tab={};prim=[]
    for name,r in res.items():
        nid,sn,tn=name.split("|");gt=GT[tn];rr=ref[nid];t=collections.Counter()
        ligr={x[1]:x[4] for x in rr if x[0]=="lig"};ligq={x[1]:x[4] for x in r if x[0]=="lig"}
        t["upros"]=len(ligr);t["ligacao_difere"]=sum(1 for k in ligr if ligr[k]!=ligq.get(k))
        fr=collections.defaultdict(list);fq=collections.defaultdict(list)
        for x in rr:
            if x[0]=="passo" and x[5]:fr[x[1]].append((x[2],tuple(x[9])))
        for x in r:
            if x[0]=="passo" and x[5]:fq[x[1]].append((x[2],tuple(x[9])))
        t["disparos_ref"]=sum(len(v) for v in fr.values());t["disparos_grade"]=sum(len(v) for v in fq.values())
        fim=[x for x in r if x[0]=="fim"][0][1];t["fim_"+fim]+=1
        primeira=None
        for uid in set(fr)|set(fq):
            a,b=fr.get(uid,[]),fq.get(uid,[])
            for j in range(max(len(a),len(b))):
                if j>=len(a) or j>=len(b) or a[j][1]!=b[j][1]:
                    tt=a[j][0] if j<len(a) else Q(b[j][0],gt)
                    if primeira is None or tt<primeira[0]:primeira=(tt,uid,j)
                    t["uints_divergentes"]+=1;break
                e=Q(b[j][0],gt)-a[j][0]
                if e<0:t["disparo_antecipado"]+=1
                t["erro_max_ns"]=max(t["erro_max_ns"],int(abs(e)*10**9))
        causa=None
        if primeira:
            causa="topologia(espaço)" if t["ligacao_difere"] else ("espaço(atraso)" if tn=="1fs" else "tempo" if sn=="1pm" else "combinação")
            if len(prim)<40:prim.append(dict(traco=name,t_ref=F(primeira[0]),uint=primeira[1],indice=primeira[2],causa=causa))
        tab[name]=dict(t,causa=causa)
    agg=collections.defaultdict(collections.Counter)
    for name,t in tab.items():
        nid,sn,tn=name.split("|");fam=Ds[nid]["fam"];a=agg[(sn,tn,fam)];a["redes"]+=1
        a["redes_divergentes"]+=int(t["causa"] is not None)
        for k,v in t.items():
            if k!="causa" and isinstance(v,int):a[k]+=v if k!="erro_max_ns" else 0
        a["erro_max_ns"]=max(a["erro_max_ns"],t.get("erro_max_ns",0))
    for k in sorted(agg):out(kind="D-fidelidade",espaco=k[0],tempo=k[1],familia=k[2],**agg[k])
    out(kind="D-primeiras-divergencias",casos=prim)
    ok=not viol;out(kind="aceite-D",ok=ok,violacoes=len(viol),primeiras=viol[:20],tracos=len(Ns))
    if not ok:sys.exit(1)
def sim_rede_q(nt,pint):
    return _sim(nt,lambda up:ligacao(up,pint,atraso_teto(up["p"],up["q"])),U64)
def sim_rede_ref(ntr):
    pr=lambda p,r:cmp(dist2(p),r*r)
    return _sim(ntr,lambda up:ligacao(up,pr,atraso_exato(up["v"])),None)
def _sim(nt,ligf,cap):
    L=[];ups=sorted(nt["upros"],key=lambda u:u["id"]);info={}
    for up in ups:
        esc,cont,lig,d,rot,path=ligf(up);info[up["id"]]=(lig,d)
        L.append(("lig",up["id"],esc,cont,lig,"CAP" if (d is None and lig) else (d if d is not None else "-"),rot))
    try:U={uid:USim(th,R,None,cap) for uid,th,R in nt["uints"]}
    except Falha as f:L.append(("fim",f"FALHA:{f}"));return L
    cx={uid:{} for uid in U};fe={};cnt=collections.Counter();de=collections.defaultdict(list)
    for up in ups:de[up["de"]].append(up)
    for fid,em in sorted(nt["fontes"]):
        for t in em:fe.setdefault(t,[]).append(fid)
    def emite(src,t):
        for up in de[src]:
            lig,d=info[up["id"]]
            if not lig:continue
            if d is None:raise Falha("CapacidadeAtraso")
            if d==0:raise Falha("AtrasoZero")
            ta=t+d
            if cap is not None and ta>cap:raise Falha("CapacidadeChegada")
            k=cnt[up["id"]];cnt[up["id"]]+=1;aid=(up["id"]<<32)|k
            L.append(("emit",up["id"],k,t,ta));cx[up["para"]].setdefault(ta,[]).append((aid,up["dur"],up["mag"]))
    try:
        while True:
            c=[min(fe)] if fe else []
            for uid in U:
                if cx[uid]:c.append(min(cx[uid]))
                w=U[uid].nw()
                if w is not None:c.append(w)
            if not c:break
            t=min(c)
            for fid in sorted(fe.pop(t,[])):emite(fid,t)
            for uid in sorted(U):
                if t in cx[uid] or U[uid].nw()==t:
                    b=sorted(cx[uid].pop(t,[]));b=b[::-1] if nt["rev"] else b
                    r=U[uid].step(t,b);L.append(("passo",uid)+r)
                    if r[3]:emite(uid,t)
        L.append(("fim","ok"))
    except Falha as f:L.append(("fim",f"FALHA:{f}"))
    return L

# ======================= perf =======================
def perf(files):
    for fn in files:
        G=collections.defaultdict(list);info={}
        for l in open(fn):
            l=l.rstrip("\n")
            if l.startswith("info,"):k,_,v=l[5:].partition(",");info[k]=v;continue
            if l.startswith("kind,"):continue
            x=l.split(",")
            if len(x)<7:continue
            kind,grupo,modo,lote,nsv,un,al=x[:7]
            if lote=="aquec":continue
            G[(kind,grupo,modo)].append((int(nsv)/max(1,int(un)),int(al)))
        out(kind="perf-info",arquivo=fn,**info)
        for k in sorted(G):
            v=sorted(a for a,_ in G[k])
            out(kind="perf",arquivo=fn,tipo=k[0],grupo=k[1],modo=k[2],lotes=len(v),mediana_ns=statistics.median(v),min_ns=v[0],max_ns=v[-1],
                p90_dos_lotes_ns=v[min(len(v)-1,int(0.9*(len(v)-1)+0.5))],alocacoes_max_por_lote=max(a for _,a in G[k]))

if __name__=="__main__":
    c=sys.argv[1]
    if c=="gen":gen()
    elif c=="verify-a":verify_a(sys.argv[2])
    elif c=="verify-b":verify_b(sys.argv[2])
    elif c=="verify-c":verify_c(sys.argv[2])
    elif c=="verify-d":verify_d(sys.argv[2])
    elif c=="verify-e":verify_e(sys.argv[2])
    elif c=="perf":perf(sys.argv[2:])
    else:raise SystemExit("modo desconhecido")
