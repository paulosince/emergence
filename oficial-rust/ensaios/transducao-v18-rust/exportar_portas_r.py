#!/usr/bin/env python3
"""S147: preservar posições de saída históricas, convertê-las para
centros de voxel e ordenar por escore R. Oráculo independente em
inteiros/racionais. Não desenhar caminho nem criar Upro."""
import pathlib,json,struct,sys,itertools,hashlib
from fractions import Fraction
d=pathlib.Path(sys.argv[1]);j=json.loads((d/"guias-ril.json").read_text())
v=pathlib.Path(sys.argv[2]);manifest=json.loads((v/"manifesto.json").read_text())
centros=manifest["centros_pm"];a=manifest["semieixos_pm"];P=10**9
def pm(x):return round(Fraction.from_float(float(x))*P)
blob=bytearray(b"V21PHT01");rows=[]
for i,l in enumerate(j["saidas"]):
    assert l["ear"]==i and len(l["linhas"])==64
    side="Esquerda" if i==0 else "Direita"
    c=centros[i];sg=1 if i==0 else -1
    slots=[]
    for p in l["linhas"]:
        r,y,z=p["saida_rup_mm"];x,yy,zz=-pm(z),-pm(r),pm(y)
        s=(zz-c[2])*a[1]-sg*(yy-c[1])*a[2]
        old=p["band"]
        blob.extend(struct.pack("<Bqqq",old,x,yy,zz))
        slots.append((s,x,yy,zz,old))
    assert len(set((x,y,z) for _,x,y,z,_ in slots))==64
    # Manter conjunto, ordenar só atribuições de banda.
    slots.sort()
    d2=min(sum((i-j)**2 for i,j in zip(p[1:4],q[1:4])) for p,q in itertools.combinations(slots,2))
    print("S147",side,"min_d2_pm2",d2,"mudaram",sum(f!=p[4] for f,p in enumerate(slots)),"empates_R",sum(a[0]==b[0] for a,b in itertools.combinations(slots,2)),flush=True)
    for f,(s,x,y,z,old) in enumerate(slots): rows.append((side,f,old,x,y,z,s))
(d/"slots-historicos.bin").write_bytes(blob);(d/"portas-oraculo.tsv").write_text("".join("\t".join(map(str,r))+"\n" for r in rows))
(d/"portas-manifesto.json").write_text(json.dumps({"schema":"V21PHT01","fonte_guias":hashlib.sha256((d/"guias-ril.json").read_bytes()).hexdigest(),"fonte_volume":hashlib.sha256((v/"nucleos.bin").read_bytes()).hexdigest(),"slots_sha256":hashlib.sha256(blob).hexdigest(),"status":"saídas potenciais históricas; reatribuição monotônica R candidata, não trajetos ou ocupação validada"},indent=2)+"\n")
