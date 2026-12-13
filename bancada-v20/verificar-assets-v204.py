import sys,json,hashlib
from pathlib import Path
src=Path(sys.argv[1])
m=json.loads((src/"manifesto.json").read_text())
sala=json.loads((src/"sala-v20.4.json").read_text())
assert m["schema"]=="emergence.v20.upros-visual.v1"
assert [l["lado"] for l in m["lados"]]==[0,1]
assert sala["excerto_s"]==[0,60] and sala["distancia_m"]==[.6,1.4]
assert m["lados"][0]["proveniencia"]==m["lados"][1]["proveniencia"]
assert m["lados"][0]["proveniencia"]["run"]=="v20.4-crescimento-cpro"
assert m["lados"][0]["proveniencia"]["mic_sha256"]==sala["mic_sha256"]
assert sala["mic_sha256"][0]!=sala["mic_sha256"][1]
for i,l in enumerate(m["lados"]):
    assert len(l["faixas"])==64 and len(l["arquivos"])==8
    assert l["auditoria"]["penetracoes"]==0
    lado=("esquerda","direita")[i]
    assert json.loads((src/(lado+".validado.json")).read_text())==l["auditoria"]
    assert l["auditoria"]["nascidas"]>6
    for j,a in enumerate(l["arquivos"]):
        name=f"upros-{i}-{8*j:02}.bin.gz"
        assert a["url"]==name and a["faixa_inicial"]==8*j
        b=(src/name).read_bytes()
        assert len(b)==a["bytes"] and hashlib.sha256(b).hexdigest()==a["sha256"]
print(json.dumps([l["auditoria"] for l in m["lados"]]))
