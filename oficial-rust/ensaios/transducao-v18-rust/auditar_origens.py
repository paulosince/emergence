#!/usr/bin/env python3
"""S142: independentemente audita exclusivamente a geometria arquivada.
Lê o recorte de coordenadas e bandas do binário de referência V19;
não abre áudio, incidências históricas, Uints, ramos ou resultados.
"""
import pathlib,json,struct,hashlib,sys,collections
from fractions import Fraction
ROOT=pathlib.Path(__file__).resolve().parents[3]
out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
v20=ROOT/"bancada-v20/v19-origens.bin"
meta=ROOT/"toy-experiments/v19/visual/principal.json"
old=ROOT/"toy-experiments/v19/visual/principal-compacta263.bin"
atlas=ROOT/"bancada-v20/mapa-sdom.json"
hw=ROOT/"oficial-rust/ensaios/transducao-v18-rust/hardware/hardware-borda.bin"
j=json.loads(meta.read_text());a=json.loads(atlas.read_text())
assert j["n_pontos"]==21731 and j["ouvido"]=="esq"
n=j["n_pontos"]; raw=v20.read_bytes();assert len(raw)==13*n
positions=list(struct.iter_unpack("<fff",raw[:12*n]));bands=raw[12*n:]
with old.open("rb") as f:
    x=j["compacta263_o_xyz"]; b=j["compacta263_banda"];assert x["tipo"]=="float32" and b["tipo"]=="uint8"
    assert x["n"]==3*n and b["n"]==n
    f.seek(x["off"]);old_xyz=f.read(x["n"]*4)
    f.seek(b["off"]);old_bands=f.read(b["n"])
assert old_bands==bands, "ordem de faixas histórica divergente"
diff=0; diff32=0;max_mm=0.
scale32=struct.unpack("<f",struct.pack("<f",.02))[0]
for i,v in enumerate(struct.iter_unpack("<fff",old_xyz)):
    p=(v[0]*.02,v[2]*.02,-v[1]*.02)
    p32=(v[0]*scale32,v[2]*scale32,-v[1]*scale32)
    bits=struct.pack("<fff",*p)
    b32=struct.pack("<fff",*p32)
    if bits!=raw[i*12:(i+1)*12]:diff+=1;max_mm=max(max_mm,max(abs(p[k]-positions[i][k]) for k in range(3)))
    if b32!=raw[i*12:(i+1)*12]:diff32+=1
print("S142 origem V19 compacta -> arquivo V20: pontos",n,"bits_diff_fator64",diff,"bits_diff_fator32",diff32,"max_mm",max_mm,flush=True)
# Exportador original não está no repositório. Diagnóstico de duas
# aritméticas historicamente plausíveis (fator .02 em JS/NumPy); não
# ajustar coordenadas nem pressupor qual foi executada.
assert diff==0 or diff32==0,"não demonstrada reconstrução exata do arquivo geométrico V20 nessas duas aritméticas"
assert a["cochleae_mm"]==[[-42,0,10],[42,0,10]],"calibração do marco mudou"
# A identidade por índice da faixa é a convenção histórica de nativo.mjs.
# A capacidade deve concordar faixa por faixa com o hardware V18 fixado.
b=hw.read_bytes();assert b[:8]==b"V18HWB01"
i=8+13*8;nb=struct.unpack_from("<I",b,i)[0];i+=4;assert nb==64
caps=[]
for f in range(64):
    c=struct.unpack_from("<I",b,i)[0];i+=4;caps.append(c);i+=c*(8+1+8)
assert i==len(b)
ct=collections.Counter(bands);assert [ct[f] for f in range(64)]==caps
print("S142 contagens por faixa idênticas ao hardware",sum(caps),flush=True)
# Rational exact independent oracle for each coordinate; nearest ties even.
P=10**9
def pm(v):return round(Fraction.from_float(v)*P)
indices=[0]*64;rows=[]
for i,(f,(r,u,post)) in enumerate(zip(bands,positions)):
    p=indices[f];indices[f]+=1
    x=-pm(post);yl=42*P-(pm(r)-(-49)*P);z=10*P+pm(u)
    rows.extend([("Esquerda",f,p,i,x,yl,z),("Direita",f,p,i,x,-yl,z)])
rows.sort(key=lambda x:(0 if x[0]=="Esquerda" else 1,x[1],x[2]))
(out/"oraculo.tsv").write_text("".join("\t".join(map(str,r))+"\n" for r in rows))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
man={"schema":"V21_RAIZES_CANDIDATAS/1","fonte":{"geometria_v20":sha(v20),"recorte_xyz_v19":hashlib.sha256(old_xyz).hexdigest(),"recorte_bandas_v19":hashlib.sha256(old_bands).hexdigest(),"atlas":sha(atlas),"hardware_v18":sha(hw)},"n_por_ouvido":n,"n_total":len(rows),"contagens_por_faixa":caps,"transformacao":"eixos Rust anterior/esquerda/superior; âncora -49mm; cócleas +/-42mm e superior 10mm; arredondamento coordenada binária exata para pm mais próximo, empate par","bits_diff_V19_V20_fator64":diff,"bits_diff_V19_V20_fator32":diff32,"status":"catálogo de raízes potenciais, não Upros materiais nem anatomia validada"}
(out/"manifesto.json").write_text(json.dumps(man,indent=2)+"\n")
print("S142 oracle",len(rows), "hash",sha(out/"oraculo.tsv"),flush=True)
