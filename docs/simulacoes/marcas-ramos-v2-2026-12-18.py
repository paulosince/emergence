# Simulação v2 (regras do responsável, 18/12/2026). Inteiros; tick = 1 ns.
# Decidido pelo responsável: janela 100 ms medida no disparo das origens; conjunto = origens
#   a <= 100 ms umas das outras (sem encadeamento); vida útil soma só quando o mesmo conjunto
#   dispara de novo; se uma Uint existente dispara junto, as origens novas do conjunto se ligam
#   a ela; se nenhuma dispara, nasce integração nova numa Uint sem significado anterior.
# Escolhas da SIMULAÇÃO (não decididas; declaradas no relatório):
#   E1 limiar da Uint: dispara se origens ligadas presentes >= THETA x ligadas (pesos iguais).
#   E2 tempo de contato fixo T_C desde o nascimento do ramo (sem geometria).
#   E3 "mesmo conjunto dispara de novo" = Uint em formação cujos membros previstos presentes
#      >= THETA x previstos; renova (+L) os ramos pendentes dos presentes; não cria Uint nova.
#   E4 uma camada só (Uints não servem de origem). E5 ramo que expira antes do contato regride.
import random, sys
MS=1_000_000; S=1000*MS; MIN=60*S; H=60*MIN
W=100*MS

def conjuntos(disparos):
    # disparos: lista (t, origem). Conjuntos maximais com amplitude <= W.
    d=sorted(disparos); out=[]
    for i,(t0,_) in enumerate(d):
        c=frozenset(o for t,o in d[i:] if t-t0<=W)
        if not any(c<=x for x in out): out=[x for x in out if not x<c]+[c]
    return out

class Uint:
    def __init__(s,idx): s.id=idx; s.lig=set(); s.ramos={}  # origem -> [nasc, expira]

class Mundo:
    def __init__(s,L,TC,TH):
        s.L,s.TC,s.TH=L,TC,TH; s.u=[]; s.reg=0; s.conex=0; s.maxvivos=0; s.maxvida=0; s.somas=0; s.prim=None
    def avancar(s,t):
        for u in s.u:
            for o,(n,e) in list(u.ramos.items()):
                if n+s.TC<=min(t,e): u.lig.add(o); del u.ramos[o]; s.conex+=1; s.prim=n+s.TC if s.prim is None else min(s.prim,n+s.TC)
                elif e<=t: del u.ramos[o]; s.reg+=1
    def vivos(s): return sum(len(u.ramos) for u in s.u)
    def conjunto(s,t,C):
        s.avancar(t)
        disparou=[u for u in s.u if u.lig and len(u.lig&C)>=s.TH*len(u.lig)]
        for u in disparou:
            for o in C-u.lig:
                if o in u.ramos:
                    n,e=u.ramos[o]; u.ramos[o]=[n,e+s.L]; s.somas+=1
                else: u.ramos[o]=[t,t+s.L]
        if not disparou:
            forma=[u for u in s.u if not u.lig and u.ramos and len(set(u.ramos)&C)>=s.TH*len(u.ramos)]
            if forma:
                for u in forma:
                    for o in C&set(u.ramos):
                        n,e=u.ramos[o]; u.ramos[o]=[n,e+s.L]; s.somas+=1
            else:
                u=Uint(len(s.u)); s.u.append(u)
                for o in C: u.ramos[o]=[t,t+s.L]
        s.maxvivos=max(s.maxvivos,s.vivos())
        for u in s.u:
            for n,e in u.ramos.values(): s.maxvida=max(s.maxvida,e-n)

def fmt(t):
    s=t/S
    return f'{s/60:.0f} min' if s<7200 else f'{s/3600:.1f} h'

# Cenário A: um padrão de 50 origens repetido a cada R; quando a Uint passa a existir de fato?
def cenarioA():
    print('## Cenário A: 1 padrão (50 origens), repetido a cada R, todas presentes, 6 h')
    print('L | T_C | R | Uints criadas | ligações feitas | ramos regredidos | 1ª ligação em | vida máx de um ramo')
    for L in (5*MIN,19*MIN,60*MIN):
        for TC in (2*MIN,10*MIN,30*MIN):
            for R in (1*MIN,3*MIN,10*MIN,30*MIN,None):
                m=Mundo(L,TC,0.5)
                ts=[0] if R is None else list(range(0,6*H,R))
                for t in ts: m.conjunto(t,frozenset(range(50)))
                m.avancar(8*H); prim=m.prim; ntent=len(m.u)
                print(f'{L//MIN} min | {TC//MIN} min | {"1 vez" if R is None else str(R//MIN)+" min"} | {ntent} | {m.conex} | {m.reg} | {"—" if prim is None else fmt(prim)} | {fmt(m.maxvida)}')

# Cenário B: população. 1000 origens, 20 padrões de 50 (sobreposição aleatória).
def cenarioB(seed,L,TC,TH,taxa_min,p_pres,jit):
    rnd=random.Random(seed)
    pads=[frozenset(rnd.sample(range(1000),50)) for _ in range(20)]
    m=Mundo(L,TC,TH); t=0
    while t<6*H:
        t+=int(rnd.expovariate(1/taxa_min)*MIN)+1
        P=rnd.choice(pads)
        disp=[(t+rnd.randrange(jit+1),o) for o in P if rnd.random()<p_pres]
        for C in conjuntos(disp): m.conjunto(min(x for x,_ in disp),C)
    m.avancar(6*H+3*H)
    # Uints formadas (>=1 ligação) por padrão (maioria das ligações)
    ok=[u for u in m.u if len(u.lig)>=10]
    porpad={}
    for u in ok:
        best=max(range(20),key=lambda i:len(u.lig&pads[i]))
        porpad.setdefault(best,[]).append(u)
    return dict(uints=len(m.u),formadas=len(ok),padroes=len(porpad),
                dupl=sum(len(v)-1 for v in porpad.values()),conex=m.conex,reg=m.reg,
                maxvivos=m.maxvivos,maxvida=m.maxvida)

def cenarioB_tab():
    print('\n## Cenário B: 1000 origens, 20 padrões de 50, 6 h; cada apresentação: 80% das origens do padrão, dispersão de 50 ms; 3 sementes (média)')
    print('L | T_C | apresentação a cada (média) | Uints criadas | Uints formadas (>=10 ligações) | padrões representados (de 20) | duplicatas | ramos regredidos | ramos pendentes máx | vida máx de um ramo')
    for L in (5*MIN,19*MIN,60*MIN):
        for TC in (2*MIN,10*MIN,30*MIN):
            for taxa in (1,10):
                rs=[cenarioB(sd,L,TC,0.5,taxa,0.8,50*MS) for sd in (1,2,3)]
                a=lambda k: sum(r[k] for r in rs)/3
                print(f'{L//MIN} min | {TC//MIN} min | {taxa} min | {a("uints"):.1f} | {a("formadas"):.1f} | {a("padroes"):.1f} | {a("dupl"):.1f} | {a("reg"):.0f} | {a("maxvivos"):.0f} | {fmt(max(r["maxvida"] for r in rs))}')

def sensib():
    print('\n## Sensibilidade (L = 19 min, T_C = 10 min, apresentação a cada 1 min): limiar THETA e dispersão')
    print('THETA | dispersão | Uints criadas | formadas | padrões | duplicatas | regredidos')
    for TH in (0.3,0.5,0.8):
        for jit in (50*MS,150*MS):
            rs=[cenarioB(sd,19*MIN,10*MIN,TH,1,0.8,jit) for sd in (1,2,3)]
            a=lambda k: sum(r[k] for r in rs)/3
            print(f'{TH} | {jit//MS} ms | {a("uints"):.1f} | {a("formadas"):.1f} | {a("padroes"):.1f} | {a("dupl"):.1f} | {a("reg"):.0f}')

cenarioA(); cenarioB_tab(); sensib()
