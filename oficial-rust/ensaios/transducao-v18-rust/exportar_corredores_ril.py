#!/usr/bin/env python3
"""S155: linhas centrais Cpro CANDIDATAS, preservar fan/tronco
visual histórico e ligar suavemente às saídas R ordenadas.
Não é trajeto de Upro nem ocupação material. A prova conservadora
de disjunção dos envelopes é feita no motor Rust; sobreposição
do envelope não é declaração de colisão de cilindros.
"""
import json,struct,sys,pathlib,hashlib
from fractions import Fraction
root=pathlib.Path(__file__).resolve().parents[3]
h=root/"oficial-rust/ensaios/transducao-v18-rust/hardware"
d=pathlib.Path(sys.argv[1])
old=json.loads((d/"vias-visuais.json").read_text())
m=json.loads((h/"geometria-ril-manifesto.json").read_text())["nucleos"]
raw=(h/"slots-historicos-ril.bin").read_bytes()
assert raw[:8]==b"V21PHT01" and len(raw)==8+2*64*25
b,c=m["semieixos_pm"][1:]
centros=m["centros_pm"]
P=10**9
def pm(x):return round(Fraction.from_float(x)*P)
def xyz(q):r,u,p=q;return (-pm(p),-pm(r),pm(u))
blob=bytearray(b"V21GUI01")
for ear in (0,1):
    slots=list(struct.iter_unpack("<Bqqq",raw[8+ear*64*25:8+(ear+1)*64*25]))
    cen=centros[ear];sg=1 if ear==0 else -1
    slots.sort(key=lambda s:((s[3]-cen[2])*b-sg*(s[2]-cen[1])*c,*s[1:]))
    assert len(slots)==64
    for o in sorted(old["vias"][ear],key=lambda g:g["band"]):
        band=o["band"];orig=[xyz(q) for q in o["points"]]
        assert len(orig)==39
        fim=slots[band][1:];desl=[a-b for a,b in zip(fim,orig[-1])]
        # 14 passos do fan histórico; 24 passos do trecho seguinte.
        # Corrigir só rumo distal, w=j^2(3*24−2j)/24^3;
        # derivada nula nos extremos, sem selecionar trajetos por resultado.
        new=[]
        for k,p in enumerate(orig):
            j=max(0,k-14);w=Fraction(j*j*(72-2*j),24**3)
            new.append(tuple(x+round(w*v) for x,v in zip(p,desl)))
        assert new[0]==orig[0] and new[14]==orig[14] and new[-1]==fim
        assert all(a!=b for a,b in zip(new,new[1:]))
        blob.extend(struct.pack("<BBI",ear,band,len(new)))
        for p in new:blob.extend(struct.pack("<qqq",*p))
(d/"corredores-candidatos.bin").write_bytes(blob)
(d/"corredores-manifesto.json").write_text(json.dumps({"schema":"V21GUI01","sha256":hashlib.sha256(blob).hexdigest(),"fonte_slots":hashlib.sha256(raw).hexdigest(),"orientacao":"fan histórico intacto; deslocamento distal C1 smoothstep racional até saída R; linhas de referência candidatas","status":"não autoriza crescimento, conexão ou transporte; checar envelopes"},indent=2)+"\n")
print("S155 linhas potenciais",128,"pontos por linha",39,flush=True)
