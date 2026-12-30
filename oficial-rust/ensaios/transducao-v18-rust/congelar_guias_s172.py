#!/usr/bin/env python3
"""Arquivar a geometria candidata auditada S172 sem recalcular fan
ou associações das raízes. Não é aprovação de rodada nem Upro material."""
import pathlib,sys,re,struct,hashlib,json,shutil
source=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
def v(s):
    m=re.fullmatch(r"Voxel \{ x: (-?\d+), y: (-?\d+), z: (-?\d+) \}",s)
    assert m,s
    return tuple(map(int,m.groups()))
fan={}
for line in (source/"trajetos-fan.tsv").read_text().splitlines():
    lado,faixa,ponto,a,b=line.split("\t")
    k=({"Esquerda":0,"Direita":1}[lado],int(faixa),int(ponto))
    a,b=v(a),v(b)
    if k not in fan:fan[k]=[a]
    assert fan[k][-1]==a and a!=b
    fan[k].append(b)
assert len(fan)==43462 and sum(len(p)-1 for p in fan.values())==43963
distal=(source/"corredores-permutados-gradual.bin").read_bytes()
assert distal[:8]==b"V21GUI01"
pos=8;centros={}
while pos<len(distal):
    a,b,n=struct.unpack_from("<BBI",distal,pos);pos+=6
    pts=list(struct.iter_unpack("<qqq",distal[pos:pos+n*24]));pos+=n*24
    assert len(pts)==458
    centros[(a,b)]=(pts[14],pts[-1],pts[15])
assert len(centros)==128 and pos==len(distal)
blob=bytearray(b"V21FAN01"+struct.pack("<I",len(fan)));saidas=bytearray(b"V21LAN01"+struct.pack("<I",len(fan)))
for k,ps in sorted(fan.items()):
    t,f,n=centros[k[:2]];sg=1 if n[1]>t[1] else -1
    assert all((b[1]-a[1])*sg>0 for a,b in zip(ps,ps[1:]))
    assert ps[-1][1]==t[1]
    x,z=ps[-1][0]-t[0],ps[-1][2]-t[2]
    blob.extend(struct.pack("<BBII",*k,len(ps)))
    for p in ps:blob.extend(struct.pack("<qqq",*p))
    saidas.extend(struct.pack("<BBIqqq",*k,f[0]+x,f[1],f[2]+z))
(out/"fan-s172.bin").write_bytes(blob)
(out/"guias-distais-s159.bin").write_bytes(distal)
(out/"saidas-s172.bin").write_bytes(saidas)
manifest=dict(status="geometria estática CANDIDATA, envelopes certificados, sem matéria instalada",run=52795776355,artifact=18259936443,
    raizes=43462,segmentos_fan=43963,faixas=128,fonte_trace_sha256=sha((source/"trajetos-fan.tsv").read_bytes()),
    arquivos={name:sha((out/name).read_bytes()) for name in ("fan-s172.bin","guias-distais-s159.bin","saidas-s172.bin")})
(out/"guias-s172-manifesto.json").write_text(json.dumps(manifest,indent=2,ensure_ascii=False)+"\n")
print(json.dumps(manifest,ensure_ascii=False))
