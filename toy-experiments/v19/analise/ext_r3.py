"""Rodada 3 da extensão: totais e disparos por apresentação, rodada 2 → rodada 3. Só leitura. → analise/dados/ext-r3.json"""
import json, pathlib
import numpy as np
D = pathlib.Path(__file__).resolve().parents[1] / "motor" / "dados"; OUT = pathlib.Path(__file__).resolve().parent / "dados"
BR = ["faixa790", "faixa263", "compacta263"]
K = ["disparos de Uint", "comparações", "participações (promoções)", "punições", "integrações recusadas (uma só emissão)",
     "intervalos da marca acima de θp", "intervalos da marca só acima de θd", "chegadas com acúmulo só de chegadas ≥ θd",
     "chegadas com acúmulo só de chegadas ≥ θp", "marcas do disparo nos aferentes", "marcas fora de ordem (dt < 0)"]
R = {}
for b in BR:
    R[b] = {}
    for p in ("ext2", "ext3"):
        z = np.load(D / f"{p}-{b}-esq.npz"); res = json.loads(str(z["resumo"]))
        R[b][p] = dict(uints=int(len(z["ex"])), pares=int(len(z["p_a"])), ramos_habilitados=int((z["r_ok"] == 1).sum()),
                       disparos_por_apresentacao=[x["contadores"]["disparos de Uint"] for x in res],
                       totais={k: int(sum(x["contadores"].get(k, 0) for x in res)) for k in K})
(OUT / "ext-r3.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))
for b in BR:
    for p in ("ext2", "ext3"):
        r = R[b][p]; print(b, p, r["uints"], r["pares"], r["ramos_habilitados"], r["disparos_por_apresentacao"], r["totais"])
