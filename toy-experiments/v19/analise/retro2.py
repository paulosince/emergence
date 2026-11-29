"""V0.19 — análise retrospectiva, parte 2 (exploratória; NÃO substitui as medidas pré-registradas): G09, G10, I02, I04.
Só leitura: analise/dados/retro-<braço>-interno.npz (de retro.py) e motor/dados/bandas-incidencias.json.
- G09: (b) com as bandas de TODAS as aferências da Uint (todos os pares que apontam para ela), não só do par que a criou;
- G10: classificação simétrica: bandas exclusivas da Chaconne (>= 0,5% na Chaconne, < 0,1% na Gymnopédie) e o que se formou nelas;
- I04: medidas alternativas da (b): fração das PASSAGENS (não de ramos usados) e limiar de uso >= 10 passagens;
- I02: semelhança da entrada por banda entre as obras × semelhança interna (passagens por ramo)."""
import json, pathlib
import numpy as np
AQUI = pathlib.Path(__file__).resolve().parent; D = AQUI / "dados"; MOTOR = AQUI.parent / "motor" / "dados"


def classes(inc, gA, gB, lim=0.005, aus=0.001):
    fa = np.sum([inc[g] for g in gA], 0).astype(float); fa /= fa.sum(); fb = np.array(inc[gB], float); fb /= fb.sum()
    return (fa >= lim) & (fb >= lim), (fa >= lim) & (fb < aus), (fb >= lim) & (fa < aus), fa, fb


def mascara(bs): return sum(1 << int(b) for b in np.flatnonzero(bs))


def main():
    inc = {k.replace("satie-gymnopedie1-", ""): v["incidencias"] for k, v in json.loads((MOTOR / "bandas-incidencias.json").read_text()).items()}
    gym = ["alciatore", "baiocchi", "kolodin", "coleman"]; cha = "bach-chaconne-goldstein"
    comum, exG, exC, fa, fb = classes(inc, gym, cha); mc, me, mx = mascara(comum), mascara(exG), mascara(exC)
    out = dict(bandas_exclusivas_chaconne=np.flatnonzero(exC).tolist(), bandas_exclusivas_gymnopedie=np.flatnonzero(exG).tolist(), comuns=int(comum.sum()))
    vb = lambda g: np.array(inc[g], float) / np.sum(inc[g])
    cosb = lambda a, b: float(a.dot(b) / np.linalg.norm(a) / np.linalg.norm(b))
    out["I02_entrada_por_banda_cosseno"] = {"kolodin_x_coleman": cosb(vb("kolodin"), vb("coleman")), "kolodin_x_chaconne": cosb(vb("kolodin"), vb(cha)),
                                            "coleman_x_chaconne": cosb(vb("coleman"), vb(cha)), "gymnopedie_x_chaconne": cosb(fa, fb)}
    for b in ["faixa790", "faixa263", "compacta263"]:
        z = np.load(D / f"retro-{b}-interno.npz"); N = int(np.load(MOTOR / f"principal-{b}-esq.npz")["N"]); ini = z["ini"]; r_born = z["r_born"]; r_src = z["r_src"]
        antes = (r_born >= 0) & (r_born < ini[4]); dc4 = z["dc4"]
        res = {}
        for nome, bm in (("primeiro_par", z["bmask"]), ("todas_as_afericias", z["bmask_all"])):
            m = bm[r_src].astype(object)
            cls = np.zeros(len(r_src), np.int8)
            for i in np.flatnonzero(antes):
                mm = int(m[i])
                cls[i] = 1 if mm and (mm & ~mc) == 0 else (2 if mm and (mm & ~me) == 0 else 3)
            r = {}
            for k, nm in ((1, "comuns"), (2, "exclusivos"), (3, "mistos")):
                s = antes & (cls == k)
                r[nm] = dict(ramos=int(s.sum()), usados_ge1=float((dc4[s] > 0).mean()) if s.any() else None,
                             usados_ge10=float((dc4[s] >= 10).mean()) if s.any() else None,
                             passagens_por_ramo_mediana=float(np.median(dc4[s])) if s.any() else None)
            res[nome] = r
        # G10: estruturas cujas bandas são todas exclusivas da Chaconne, por ap de criação
        ut, ap_u = z["ut"], z["ap_u"]; bmU = z["bmask"][N:].astype(object)
        so_chac = np.array([bool(int(x)) and (int(x) & ~mx) == 0 for x in bmU])
        toca_chac = np.array([(int(x) & mx) != 0 for x in bmU])
        res["G10"] = dict(uints_so_em_bandas_exclusivas_da_chaconne_por_ap=[int((so_chac & (ap_u == a)).sum()) for a in range(5)],
                          uints_que_tocam_essas_bandas_por_ap=[int((toca_chac & (ap_u == a)).sum()) for a in range(5)])
        # I02: semelhança interna (passagens por ramo antigo) × entrada
        dcs = [z[f"dc{a}"] for a in range(5)]; co = antes
        c = lambda a, b_: float(dcs[a][co].dot(dcs[b_][co]) / np.linalg.norm(dcs[a][co]) / np.linalg.norm(dcs[b_][co]))
        res["I02_interno_passagens_cosseno"] = {"kolodin_x_coleman": c(2, 3), "kolodin_x_chaconne": c(2, 4), "coleman_x_chaconne": c(3, 4)}
        out[b] = res
    (D / "retro2.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
    print(json.dumps(out, ensure_ascii=False)[:4000])


if __name__ == "__main__":
    main()
