"""Valida o arquivo integral, continuidade e contagens por faixa de ambos os lados."""
from pathlib import Path
import json, sys
from rotas_cpro import saidas_cpro
base=Path(sys.argv[1]); prov=[]
for ear,side in enumerate(("esquerda","direita")):
    p=base/side
    x=json.loads(p.with_suffix(".json").read_text()); m=x["metrics"]; prov.append(x["proveniencia"])
    out=saidas_cpro(p,lado_esperado=ear)
    assert [b["band"] for b in m["bands"]]==list(range(64))
    assert len(out)==sum(a["cruzaram"] for a in m["bands"])
    audit=dict(alistadas=sum(a["origens"] for a in m["bands"]),nascidas=sum(a["nascidas"] for a in m["bands"]),
        saidas=len(out),penetracoes=m["pares_com_penetracao"],pontos=m["pontos_registrados"])
    p.with_suffix(".validado.json").write_text(json.dumps(audit))
    print(side,audit,flush=True)
assert prov[0]==prov[1]
sala=json.loads((base/"sala-v20.4.json").read_text())
assert sala["mic_sha256"]==prov[0]["mic_sha256"] and sala["excerto_s"]==[0,60]
