"""V0.19, campanha de especificidade: medidas da rodada 7 (mesmos scripts) para os 12 braços. SÓ LEITURA, SEM LEITURA CIENTÍFICA.
- controle da especificidade (ext.controle: disparos reais × nulo por postos × entrada aferente);
- populações por apresentação e resumos dos intervalos (do JSON de cada braço).
As quatro partes da malha percorrida (adendo-especificidade-malha-percorrida.md) ficam para depois do congelamento dos nulos.
Uso: python campanha_medidas.py  ->  analise/dados/esp-medidas-gerais.json"""
import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import ext

AQUI = pathlib.Path(__file__).resolve().parent; DADOS = AQUI.parent / "motor" / "dados"; OUT = AQUI / "dados"
CONDS = ["r7", "a", "b", "c", "d", "e"]; GEOM = ["compacta263", "compacta790"]

res = {}
for c in CONDS:
    for g in GEOM:
        pre = f"esp-{c}"; js = DADOS / f"{pre}-{g}-esq.json"
        if not js.exists():
            res[f"{pre} {g}"] = None; continue
        R = json.loads(js.read_text())
        res[f"{pre} {g}"] = dict(controle=ext.controle(pre, g),
                                 uints_por_ap=[r["uints"] for r in R], ramos_por_ap=[r["ramos"] for r in R],
                                 ustr_ao_fim=R[-1]["ustr"],
                                 intervalos=[r.get("intervalo") for r in R if r.get("intervalo") is not None])
        print(pre, g, json.dumps(res[f"{pre} {g}"]["controle"]), flush=True)
(OUT / "esp-medidas-gerais.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
