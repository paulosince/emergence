#!/usr/bin/env python3
"""S144: exportar somente volume físico candidato, conforme referência
V20. Reproduzir o cálculo histórico de eixos e verificar o predicado
inteiro com aritmética racional independente. Nenhuma Uint nasce."""
import pathlib,json,math,struct,sys,hashlib
from fractions import Fraction
ROOT=pathlib.Path(__file__).resolve().parents[3]
out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
a=ROOT/"bancada-v20/mapa-sdom.json";j=json.loads(a.read_text())
assert j["units"]=="mm" and len(j["nuclei_mm"])==2
P=10**9
def pm(x):return round(Fraction.from_float(float(x))*P)
# ustr-iniciais.js eixosNucleo(): lateral=1.12, anterior=1.64,
# superior calculado de volume de referência, não medido.
lateral,anterior=1.12,1.64
superior=3*j["cn_reference_mm3"]/(4*math.pi*lateral*anterior)
eixos=[pm(x) for x in (anterior,lateral,superior)]
centros=[[pm(ant),-pm(right),pm(sup)] for right,ant,sup in j["nuclei_mm"]]
raw=b"V21NCL01"+b"".join(struct.pack("<qqqqqq",*c,*eixos) for c in centros)
(out/"nucleos.bin").write_bytes(raw)
print("S144 atlas volume_mm3",j["cn_reference_mm3"],"centros_pm",centros,"eixos_pm",eixos)
def trun(n,d):return n//d if n>=0 else -((-n)//d)
with (out/"oraculo.tsv").open("w") as f:
    for ear,(side,c) in enumerate(zip(("Esquerda","Direita"),centros)):
        for x in range(-11,12):
            for y in range(-11,12):
                for z in range(-11,12):
                    delta=[trun(a*k,10) for a,k in zip(eixos,(x,y,z))]
                    p=[i+d for i,d in zip(c,delta)]
                    inside=sum(Fraction(d*d,a*a) for d,a in zip(delta,eixos))<=1
                    ay,az=eixos[1:]
                    r=str(delta[2]*ay-(1 if ear==0 else -1)*delta[1]*az) if inside else "-"
                    f.write("\t".join(map(str,[side,*p,int(inside),r]))+"\n")
manifest={"schema":"V21_NCL01","fonte":hashlib.sha256(a.read_bytes()).hexdigest(),"centros_pm":centros,"semieixos_pm":eixos,"volume_referencia_mm3":j["cn_reference_mm3"],"eixo_R":"normalizado ventrolateral -> dorsomedial, direção candidata, não destino; I/L ainda não definidos como geometria","status":"geometria histórica candidata, não segmentação neonatal nem ocupação material"}
(out/"manifesto.json").write_text(json.dumps(manifest,indent=2)+"\n")
