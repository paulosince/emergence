#!/usr/bin/env python3
"""S148: escala RIL dos ensaios observacionais já realizados.
I: 64 intervalos entre 0,2 e 40 ms, razão geométrica 200^(1/64).
L: 64 intervalos lineares -1 a +1 ms. R: identidade da faixa 0..63.
Determinar arestas de I em fs pelo menor inteiro que não é anterior à
aresta matemática; nenhuma aproximação float e nenhum estímulo/resultado
entra no cálculo. Não são Uints ou caixas de destino.
"""
import json,pathlib,sys,struct,hashlib
MIN=200_000_000_000;MAX=40_000_000_000_000
def ceil_root_ratio(k):
    # x^64 >= MIN^64*200^k, exatamente em inteiros grandes.
    target=MIN**64*200**k
    lo,hi=MIN,MAX
    while lo<hi:
        mid=(lo+hi)//2
        if mid**64>=target:hi=mid
        else:lo=mid+1
    assert lo**64>=target and (lo-1)**64<target
    return lo
I=[ceil_root_ratio(k) for k in range(65)]
L=[-1_000_000_000_000+31_250_000_000*k for k in range(65)]
assert I[0]==MIN and I[-1]==MAX and L[-1]==1_000_000_000_000
assert all(a<b for a,b in zip(I,I[1:]))
d=pathlib.Path(sys.argv[1]);d.mkdir(parents=True,exist_ok=True)
m={"schema":"V21_RIL_CHART/1","I_fs":I,"L_fs":L,"R_faixas":64,
   "fonte":"auditoria/cubo-polivalencia-voz, sobreposicao.py; escalas analíticas, não limiares constitutivos",
   "status":"calibração candidata de regiões; fora da faixa não autoriza descartar incidência ou invocar destino"}
blob=b"V21RIL01"+struct.pack("<65Q65q",*I,*L)
m["sha256_binario"]=hashlib.sha256(blob).hexdigest()
(d/"ril-escalas.bin").write_bytes(blob)
(d/"ril-escalas.json").write_text(json.dumps(m,indent=2)+"\n")
print("S148_I_FS",json.dumps(I))
print("S148_L_FS",json.dumps(L))

# S149: dois encaixes candidatos de uma MESMA carta RIL no volume
# elipsoidal histórico. Eixos ortogonais em coordenadas normalizadas:
# R=(z/c-side*y/b)/sqrt(2), I=x/a, L=(z/c+side*y/b)/sqrt(2).
# O cubo inscrito preserva todas as combinações; recorte do cubo
# envolvente pode ter células vazias. Nenhum voxel fora da carta é
# removido do volume físico ou declarado incapaz de constituir.
import math,itertools
a,b,c=1_640_000_000,1_120_000_000,2_012_710_376
den=b*c
def fronteira(q,scale,num,denom):
    # ceil(q*scale/32 * sqrt(num/denom)), piso exato do módulo.
    n=(abs(q)*scale)**2*num
    div=32**2*denom
    fl=math.isqrt(n//div)
    exact=fl*fl*div==n
    return (fl if exact else fl+1) if q>=0 else -fl
def edges(scale,num,denom):
    e=[fronteira(q,scale,num,denom) for q in range(-32,33)]
    # max admissível é floor da fronteira positiva; não aceitar
    # centro um pm além da face por conta de ceil.
    maximo=-e[0]
    assert all(x<y for x,y in zip(e,e[1:]))
    return e,maximo
modes=[]
for nome,fator in [("envolvente_recortada",1),("inscrita",3)]:
    i,imax=edges(a,1,fator)
    rl,rlmax=edges(den,2,fator)
    modes.append({"nome":nome,"limiar_i_pm":i,"limiar_rl_numerador":rl,"max_i_pm":imax,"max_rl_numerador":rlmax})
blob2=bytearray(b"V21RFG01")
for m2 in modes:
    blob2.extend(struct.pack("<65q65q2q",*m2["limiar_i_pm"],*m2["limiar_rl_numerador"],m2["max_i_pm"],m2["max_rl_numerador"]))
(d/"ril-campo.bin").write_bytes(blob2)
def near(k):
    x=k-32;y=x+1
    return min(abs(x),abs(y))
def far(k):
    x=k-32;y=x+1
    return max(abs(x),abs(y))
inter=full=touch=0
for ijk in itertools.product(range(64),repeat=3):
    mn=sum(near(k)**2 for k in ijk);mx=sum(far(k)**2 for k in ijk)
    inter+=mn<32**2
    touch+=mn==32**2
    full+=mx<=32**2
m3={"schema":"V21_RIL_CAMPO/1","sha256_binario":hashlib.sha256(blob2).hexdigest(),
    "orientacao":"R=(z/c-side*y/b)/sqrt(2); I=x/a; L=(z/c+side*y/b)/sqrt(2), eixos normalizados. I curto no posterior, longo no anterior; L orientação candidata, não dado NB",
    "modos":modes,"total_celulas":64**3,
    "envolvente_com_volume":inter,"envolvente_apenas_tangente":touch,"envolvente_inteiramente_contida":full,
    "inscrita_com_volume":64**3,"inscrita_fracao_volume":2/(math.pi*math.sqrt(3)),
    "status":"dois modos de encaixe candidatos, não regiões ocupadas, não seleção de Uint"}
(d/"ril-campo.json").write_text(json.dumps(m3,indent=2)+"\\n")
print("S149_COMBINACOES",json.dumps({k:v for k,v in m3.items() if k not in ("modos",)}))
