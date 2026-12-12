"""Primeira interpenetração no primeiro segmento compartilhado do traçado V20.3."""
import argparse
import json
import numpy as np

def norm(a):
    return np.linalg.norm(a, axis=-1)

def measure(case, diameter, speed):
    # No referencial com início do eixo comum como origem. Cada trecho existente
    # é radial, com r entre a ponta móvel e o ponto fixo de nascimento.
    src = np.array(case["origins"], dtype=float)
    if len(src)<2: return None
    rel = src[:,2:] - np.array(case["first_shared_mm"])
    L = norm(rel)
    if np.any(L<=1e-15): raise ValueError("Origem coincidente com eixo comum")
    u = rel / L[:,None]
    i,j = np.triu_indices(len(src),1)
    C = np.clip(np.einsum('ij,ij->i',u[i],u[j]),-1,1)
    B=src[:,1]
    lower=np.maximum(B[i],B[j])
    upper=np.maximum(B[i]+L[i]/speed,B[j]+L[j]/speed)
    def calc(t, i=i, j=j, C=C):
        lo=np.maximum(0,L[i]-(t-B[i])*speed)
        ro=np.maximum(0,L[j]-(t-B[j])*speed)
        # Minimização da distância entre dois segmentos radiais: projeção
        # na borda do retângulo de raios. Só raios não negativos.
        def value(fixed,lo,hi):
            r=np.clip(C*fixed,lo,hi)
            return np.maximum(0,fixed*fixed+r*r-2*C*fixed*r)
        return np.minimum.reduce([value(lo,ro,L[j]),value(L[i],ro,L[j]),
                                  value(ro,lo,L[i]),value(L[j],lo,L[i])])
    lim=(diameter/1000)**2
    assert np.all(calc(upper)<=lim)
    for _ in range(34):
        mid=(lower+upper)/2
        touch=calc(mid)<=lim
        upper=np.where(touch,mid,upper)
        lower=np.where(touch,lower,mid)
    k=int(np.argmin(upper))
    a,b=int(i[k]),int(j[k])
    at=float(upper[k])
    first_merge=float(np.min(B+L/speed))
    return {"orelha":case["ear"],"faixa":case["band"],"origens":len(src),
       "primeira_interpenetracao_s":at,"primeira_chegada_ao_eixo_s":first_merge,
       "interpenetracao_antes_do_eixo_ms":(first_merge-at)*1000,
       "origens_envolvidas":[int(src[a,0]),int(src[b,0])],
       "distancias_das_pontas_ao_eixo_um":[float(x) for x in
           1000*np.maximum(0,L[[a,b]]-(at-B[[a,b]])*speed)],
       "inicio_dos_dois_s":list(B[[a,b]])}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("sections");p.add_argument("--diametro-um",type=float,default=2.)
    p.add_argument("--velocidade-mm-s",type=float,default=20.)
    a=p.parse_args()
    assert a.diametro_um>0 and a.velocidade_mm_s>0
    all_sections=json.load(open(a.sections))
    results=[r for s in all_sections if (r:=measure(s,a.diametro_um,a.velocidade_mm_s))]
    print(json.dumps({"diametro_um":a.diametro_um,"velocidade_mm_s":a.velocidade_mm_s,
        "faixas_multiplas":len(results),"primeiro_contato_antes_da_primeira_chegada_ao_eixo":
        sum(r["interpenetracao_antes_do_eixo_ms"]>0 for r in results),
        "casos":results},indent=2,ensure_ascii=False))
if __name__=="__main__": main()
