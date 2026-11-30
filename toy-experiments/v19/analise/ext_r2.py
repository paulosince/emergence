"""V0.19 (extensão) — previsões R1–R4 da rodada 2 e totais lado a lado (principal, rodada 1, rodada 2). SÓ LEITURA.
Uso: python ext_r2.py  ->  analise/dados/ext-r2.json"""
import json, pathlib
import numpy as np

DADOS = pathlib.Path(__file__).resolve().parent.parent / "motor" / "dados"; OUT = pathlib.Path(__file__).resolve().parent / "dados"
BRACOS = ["faixa790", "faixa263", "compacta263"]; PRES = ["principal", "ext1", "ext2"]
K = ["disparos de Uint", "comparações", "coincidências", "pares", "ramos que passaram a funcionar", "variantes criadas", "punições",
     "participações (promoções)", "integrações recusadas (uma só emissão)", "marcas na recusa", "reduções por marca na recusa"]


def main():
    res = {}
    for b in BRACOS:
        res[b] = {}
        for p in PRES:
            d = np.load(DADOS / f"{p}-{b}-esq.npz"); R = json.loads(str(d["resumo"]))
            tot = {k: int(sum(r["contadores"].get(k, 0) for r in R)) for k in K}
            tot["por_ap_disparos"] = [r["contadores"]["disparos de Uint"] for r in R]
            tot["por_ap_recusas"] = [r["contadores"].get("integrações recusadas (uma só emissão)", 0) for r in R]
            tot.update(uints=int(len(d["ex"])), pares_total=int(len(d["p_a"])), ramos_total=int(len(d["r_src"])), ramos_habilitados=int((d["r_born"] >= 0).sum()))
            res[b][p] = tot
        e1, e2 = res[b]["ext1"], res[b]["ext2"]
        rec = e2["integrações recusadas (uma só emissão)"]
        res[b]["previsoes"] = dict(
            R1_recusas=rec, R1_fracao_recusadas=rec / max(1, rec + e2["disparos de Uint"]),
            R2_disparos_caem=e2["disparos de Uint"] < e1["disparos de Uint"], R2_variacao=e2["disparos de Uint"] - e1["disparos de Uint"],
            R3_fracassos_sobem=e2["comparações"] > e1["comparações"], R3_variacao=e2["comparações"] - e1["comparações"],
            R4_reducoes=e2["reduções por marca na recusa"])
    f = {b: res[b]["previsoes"]["R1_fracao_recusadas"] for b in BRACOS}
    res["R1_faixas_maior_que_compacta"] = bool(min(f["faixa790"], f["faixa263"]) > f["compacta263"])
    (OUT / "ext-r2.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    for b in BRACOS: print(b, res[b]["previsoes"])
    print("R1 faixas > compacta:", res["R1_faixas_maior_que_compacta"])


if __name__ == "__main__":
    main()
