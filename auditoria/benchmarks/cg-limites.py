"""Continuidade T21/T22 (16/12) — derivação mecânica dos limites de E, E2 e H2 (CG-PROVA.md §4–§6).
Instrumento de auditoria; executado SOMENTE no GitHub Actions. Aritmética racional exata (Fraction).

  gen  -> h2const.rs (incluído por cg-geometria.rs) e limites.json (coeficientes exatos, para a prova)

Modelo (CG-PROVA.md §1): cada grandeza X do predicado é homogênea de grau k em D, onde D é a maior
amplitude local (max das amplitudes por eixo das 4 extremidades e do raio). Toda coordenada de
diferença satisfaz |d| <= D, e pad <= D. Para cada nó guardamos:
  m  : |X exato| <= m * D^k                         (cota de magnitude)
  e  : |X^ - X| <= e * D^k                           (cota de erro do Float64, arredondamento ao mais próximo)
  mm : max dos m de todos os nós da subárvore        (critério de exatidão: mm * D^K <= 2^53, D >= 1)
Regras (u = 2^-53; |fl(z) - z| <= u|z| sem underflow, CG-PROVA.md §5.1):
  folha (diferença exata):  m = 1, e = 0
  X*Y: m = mX mY;  e = mX eY + mY eX + eX eY + u (mX+eX)(mY+eY)
  X±Y (mesmo grau): m = mX + mY;  e = eX + eY + u (mX+eX+mY+eY)
A árvore abaixo espelha LITERALMENTE a ordem de avaliação de `algebra`/`point_segment`/`exact` do T21
e das funções `h2_*` de cg-geometria.rs: dot = (a0 b0 + a1 b1) + a2 b2; cross_i = a_j b_k - a_k b_j.
"""
import json,sys
from fractions import Fraction as Fr
U=Fr(1,2**53)

class N:
    def __init__(s,k,m,e,mm,tag="",cmp=False):s.k,s.m,s.e,s.mm,s.tag,s.cmp=k,m,e,mm,tag,cmp
NODES=[]
def reg(n):NODES.append(n);return n
def leaf():return reg(N(1,Fr(1),Fr(0),Fr(1),"folha"))
def mul(x,y,tag="mul"):
    m=x.m*y.m;e=x.m*y.e+y.m*x.e+x.e*y.e+U*(x.m+x.e)*(y.m+y.e)
    return reg(N(x.k+y.k,m,e,max(x.mm,y.mm,m),tag))
def add(x,y,tag="add",cmp=False):
    assert x.k==y.k,(x.tag,y.tag)
    m=x.m+y.m;e=x.e+y.e+U*(x.m+x.e+y.m+y.e)
    return reg(N(x.k,m,e,max(x.mm,y.mm,m),tag,cmp))
sub=add  # cotas idênticas para soma e subtração (|X-Y| <= |X|+|Y|)
def vec():return [leaf(),leaf(),leaf()]
def dot(a,b,tag="dot"):return add(add(mul(a[0],b[0]),mul(a[1],b[1])),mul(a[2],b[2]),tag)
def cross(a,b):return [sub(mul(a[1],b[2]),mul(a[2],b[1]),"cross"),sub(mul(a[2],b[0]),mul(a[0],b[2]),"cross"),sub(mul(a[0],b[1]),mul(a[1],b[0]),"cross")]

C={}
def comp(name,node):C[name]=node;return node
# ---- point_segment (q = p-a, v = b-a, z = p-b; r2 = pad*pad) ----
q,v,z=vec(),vec(),vec();pad=leaf();r2=mul(pad,pad,"r2")
qv=comp("QV",dot(q,v,"qv"))                       # sinal de qv
qq=dot(q,q,"qq");comp("QQ",sub(qq,r2,"qq-r2",True)) # dist² ao extremo a  vs r2
vv=dot(v,v,"vv");comp("QVVV",sub(qv,vv,"qv-vv",True))
zz=dot(z,z,"zz");comp("ZZ",sub(zz,r2,"zz-r2",True))
c=cross(q,v);cc=dot(c,c,"cc");rv=mul(r2,vv,"r2*vv");comp("CC",sub(cc,rv,"cc-r2vv",True))
# ---- interior (v = b-a, w = d-c, r = a-c) ----
v2,w,r=vec(),vec(),vec();pad2=leaf();r2b=mul(pad2,pad2,"r2")
n=cross(v2,w);comp("N",n[0])  # as três componentes têm a mesma cota
det=dot(n,n,"det")
aa=dot(v2,v2,"aa");bb=dot(v2,w,"bb");cc2=dot(w,w,"cc");dd=dot(v2,r,"dd");ee=dot(w,r,"ee")
s=comp("S",sub(mul(bb,ee),mul(cc2,dd),"s"));t=comp("T",sub(mul(aa,ee),mul(bb,dd),"t"))
comp("SD",sub(s,det,"s-det",True));comp("TD",sub(t,det,"t-det",True))
h=dot(r,n,"h");comp("H",sub(mul(h,h,"h*h"),mul(r2b,det,"r2*det"),"hh-r2det",True))

def up(x):
    """Menor double >= x (x racional positivo)."""
    f=float(x)
    import math
    while Fr(f)<x:f=math.nextafter(f,math.inf)
    return f

def maxD(bits,nodes):
    """Maior D inteiro com m*D^k <= 2^bits - 1 para todos os nós (aritmética inteira exata)."""
    lim=2**bits-1
    ok=lambda D:all(nd.m*D**nd.k<=lim for nd in nodes)
    lo,hi=1,2**64
    while lo<hi:
        mid=(lo+hi+1)//2
        if ok(mid):lo=mid
        else:hi=mid-1
    return lo

def gen():
    # E2: núcleo sem verificação usa apenas nós de valor (comparações finais por cmp, sem subtração).
    kern=[nd for nd in NODES if not nd.cmp]
    d64,d128=maxD(63,kern),maxD(127,kern)
    # E (512 bits): diferenças de coordenadas i64 têm |d| <= 2^64-1 < 2^64; pad <= 2^63-1. Todos os nós,
    # inclusive as subtrações de comparação (cmpw), precisam |x| < 2^511 para leitura de sinal sem ambiguidade.
    e512=max(nd.m*Fr(2**64)**nd.k for nd in NODES)
    import math
    e512_bits=math.ceil(math.log2(e512))
    assert e512<2**393,"cota de E 512 bits excede 2^393"
    out={"u":"2^-53","E2_D64":d64,"E2_D128":d128,"E512_max_log2":e512_bits,"E512_bound_lt_2^393":True,
         "comparacoes":{k:dict(grau=v.k,m=str(v.m),e=str(v.e),mm=str(v.mm),e_f64=up(v.e).hex(),mm_f64=up(v.mm).hex()) for k,v in C.items()},
         "nos":len(NODES),"nos_nucleo":len(kern),
         "max_m_por_grau":{str(k):str(max(nd.m for nd in kern if nd.k==k)) for k in sorted({nd.k for nd in kern})}}
    rs=["// GERADO por cg-limites.py no GitHub Actions — não editar à mão. Ver CG-PROVA.md §4–§6.",
        f"pub const E2_D64:i128={d64};",f"pub const E2_D128:i128={d128};"]
    for k,v in C.items():
        # (e arredondado para cima, mm arredondado para cima, grau)
        rs.append(f"pub const C_{k}:(f64,f64,usize)=(f64::from_bits(0x{struct_bits(up(v.e))}),f64::from_bits(0x{struct_bits(up(v.mm))}),{v.k});")
    open("h2const.rs","w").write("\n".join(rs)+"\n")
    open("limites.json","w").write(json.dumps(out,indent=1)+"\n")
    print(json.dumps(dict(kind="limites",E2_D64=d64,E2_D128=d128,E512_max_log2=e512_bits,
        e={k:up(v.e) for k,v in C.items()},mm={k:float(v.mm) for k,v in C.items()})))

def struct_bits(f):
    import struct
    return struct.pack(">d",f).hex()

if sys.argv[1]=="gen":gen()
else:raise SystemExit("modo desconhecido")
