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
