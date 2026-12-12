#!/usr/bin/env python3
"""Auditoria geométrica. Não modifica a PCRT nem cria Upros ou Uints."""
import gzip
import itertools
import json
import math
import sys
from collections import Counter
from hashlib import sha256
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

origens, binario, saida = map(Path, sys.argv[1:4])
raw = binario.read_bytes()
if len(raw) != 21731*13:
    raise ValueError("referência incompatível")
n = 21731
dados = json.loads(gzip.decompress(origens.read_bytes()))
xyz = np.frombuffer(raw, dtype="<f4", count=3*n).reshape(n, 3).astype(np.float64)
band = np.frombuffer(raw, dtype="u1", offset=12*n)
idx = [np.flatnonzero(band==b) for b in range(64)]
assert [len(p) for p in idx] == dados["capacidade_por_faixa"]

def packing(diameter_mm, radius_mm):
    """Construção discreta apenas para provar um limite inferior de capacidade."""
    gap = np.nextafter(diameter_mm, math.inf)*1.00000001
    lim = radius_mm - diameter_mm/2
    if lim < 0:
        return 0
    extent = math.ceil(2*lim/gap)+1
    coords = [(gap*(i+j/2),gap*math.sqrt(3)/2*j)
              for i,j in itertools.product(range(-extent,extent+1), repeat=2)]
    points = np.array([(x,y) for x,y in coords if math.hypot(x,y)<=lim])
    if len(points)>1:
        assert np.min(cKDTree(points).query(points,k=2)[0][:,1])>=diameter_mm
    return len(points)

ret = {"schema":"emergence.v20.controle.ocupacao.v1","somente_auditoria":True,
       "referencia_sha256":sha256(raw).hexdigest(),"entrada_sha256":sha256(origens.read_bytes()).hexdigest(),
       "cenario":{"diametros_um":[1,2,3.6],"raios_saida_um":[18,24,35]}}
ret["capacidade_construtiva"]=[
    {"diametro_um":d,"raio_um":r,"discos_disjuntos":packing(d/1000,r/1000)}
    for d,r in itertools.product(ret["cenario"]["diametros_um"],ret["cenario"]["raios_saida_um"])]
ret["origens"]=[]
for ear,rows in zip(dados["orelha"],dados["origens"], strict=True):
    pts=np.array([idx[b][k] for b,k,*_ in rows])
    counts=Counter(row[0] for row in rows)
    tree=cKDTree(xyz[pts])
    ds=tree.query(xyz[pts],k=2)[0][:,1]*1000
    ret["origens"].append({
        "orelha":ear,"origens_com_incidencias":len(rows),"frequencias_ativas":len(counts),
        "maior_numero_por_faixa":max(counts.values()),
        "distancia_entre_origens_mais_proximas_um":{
            "min":float(ds.min()),"mediana":float(np.median(ds)),
            "pontos_com_vizinha_a_menos_de_1_um":int(np.sum(ds<1)),
            "pontos_com_vizinha_a_menos_de_2_um":int(np.sum(ds<2)),
            "pontos_com_vizinha_a_menos_de_3p6_um":int(np.sum(ds<3.6))
        }})
saida.write_text(json.dumps(ret,ensure_ascii=False,indent=2)+"\n")
print(saida.read_text())
