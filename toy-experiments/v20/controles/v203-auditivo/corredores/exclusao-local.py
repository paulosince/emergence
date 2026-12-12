"""Restrição transversal instrumental, não simulação da PCRT nem replay."""
import argparse
import json
import numpy as np
from scipy.spatial import cKDTree, distance

def measure(x, diameter, radial):
    d = distance.pdist(x)
    return {"menor_distancia_um":float(d.min()),
            "pares_penetrando":int((d < diameter - 1e-6).sum()),
            "fora_da_secao":int((np.linalg.norm(x, axis=1)>radial+1e-6).sum())}

def run(s, diameter, budget):
    # Início: projeção transversal dos pontos de origem, sem IDs ou slots dirigindo
    # a atualização. A contração inicial para a seção é só preparação do controle.
    xy = np.array(s["origins"], dtype=float)[:,2:]
    xy -= xy.mean(axis=0)
    R = s["radius_um"] - diameter/2
    xy *= min(1, R / np.linalg.norm(xy, axis=1).max())
    before = measure(xy, diameter, R)
    start = xy.copy()
    clearance = .01  # margem instrumental, em µm
    goal = diameter + clearance
    for k in range(budget):
        p = cKDTree(xy).query_pairs(goal-1e-6, output_type="ndarray")
        if not len(p): break
        d=xy[p[:,0]]-xy[p[:,1]]
        n=np.linalg.norm(d,axis=1)
        if (n < 1e-12).any(): raise ValueError("Projeção exatamente coincidente")
        push = d*((goal-n)/n)[:,None] * .25
        delta=np.zeros_like(xy)
        np.add.at(delta,p[:,0],push)
        np.add.at(delta,p[:,1],-push)
        # Passo simultâneo e restrito pelo contorno, sem parâmetros de alvo.
        xy += delta
        xy *= np.minimum(1,R / np.maximum(1e-12,np.linalg.norm(xy,axis=1)))[:,None]
    return {"orelha":s["ear"],"faixa":s["band"],"origens":len(xy),
            "raio_um":s["radius_um"],"diametro_instrumental_um":diameter,
            "limite_por_area":int((s["radius_um"]/(diameter/2))**2),
            "margem_um":clearance,"iterações":k+1,"antes":before,"depois":measure(xy,diameter,R),
            "deslocamento_mediano_um":float(np.median(np.linalg.norm(xy-start,axis=1)))}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("sections")
    p.add_argument("--limite",type=int,default=1000)
    a=p.parse_args()
    all_sections=json.load(open(a.sections))
    cases=[s for ear in range(2) for s in sorted((v for v in all_sections if v["ear"]==ear),
        key=lambda v:-len(v["origins"]))[:3]]
    print(json.dumps([run(s,d,a.limite) for d in (2,2.6,3.6) for s in cases],indent=2,ensure_ascii=False))
if __name__=="__main__": main()
