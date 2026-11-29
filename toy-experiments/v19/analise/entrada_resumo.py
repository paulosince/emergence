"""V0.19 — resumo dos itens B01–B10 e I03 a partir de analise/dados/entrada-<gravação>.npz (de entrada.py). Só leitura."""
import json, pathlib
import numpy as np
from scipy.stats import spearmanr
AQUI = pathlib.Path(__file__).resolve().parent; D = AQUI / "dados"; MOTOR = AQUI.parent / "motor" / "dados"
GR = ["alciatore", "baiocchi", "kolodin", "coleman", "bach-chaconne-goldstein"]; W = 0.3e-3


def q(a, ps=(0, 5, 25, 50, 75, 95, 100)):
    a = np.asarray(a, float); return {f"p{p}": float(np.percentile(a, p)) for p in ps} | {"media": float(a.mean())}


def gini(x):
    x = np.sort(np.asarray(x, float)); n = len(x); return float((2 * np.arange(1, n + 1) - n - 1).dot(x) / (n * x.sum()))


def main():
    E = {g: np.load(D / f"entrada-{g}.npz") for g in GR}; out = {}
    cap = E[GR[0]]["cap"]; off = E[GR[0]]["off"]; N = int(cap.sum()); banda = np.repeat(np.arange(64), cap)
    k = np.arange(N) - off[banda]; posto = k / np.maximum(1, cap[banda] - 1)
    lim = E[GR[0]]["lim"]; out["B04_limiar_cresce_com_k"] = float(spearmanr(k[banda == 30], lim[banda == 30])[0])
    for g, e in E.items():
        dur = float(e["dur"]); pp = e["por_ponto"]; sb = np.bincount(banda, pp, 64); r = {}
        r["B01"] = dict(total=int(pp.sum()), por_s=float(pp.sum() / dur), fracao_por_banda=(sb / sb.sum()).round(5).tolist())
        taxa = pp / dur
        r["B02"] = dict(pontos_silenciosos=int((pp == 0).sum()), taxa_por_ponto_hz=q(taxa), gini_pontos=gini(pp))
        hm = e["hm"].sum(0); em = e["edges_m"]; c = np.cumsum(hm) / hm.sum(); mid = (em[:-1] + em[1:]) / 2
        r["B03"] = dict(magnitude_quantis={p: float(mid[np.searchsorted(c, p / 100)]) for p in (5, 25, 50, 75, 95)},
                        magnitude_media=float((hm * mid).sum() / hm.sum()), fracao_m_acima_de_1=float(hm[mid > 1].sum() / hm.sum()))
        r["B04"] = dict(fracao_das_incidencias_por_quartil_de_k=[float(pp[(posto >= a / 4) & (posto < (a + 1) / 4 + (a == 3))].sum() / pp.sum()) for a in range(4)],
                        pontos_ativos_por_quartil=[float((pp[(posto >= a / 4) & (posto < (a + 1) / 4 + (a == 3))] > 0).mean()) for a in range(4)])
        hi = e["hisi"].sum(0); ei = e["edges_i"]; ci = np.cumsum(hi) / hi.sum(); midi = np.sqrt(ei[:-1] * ei[1:])
        s = e["serie"].astype(float); tot = s.sum(0)
        r["B05"] = dict(intervalo_mesmo_ponto_s={p: float(midi[np.searchsorted(ci, p / 100)]) for p in (5, 25, 50, 75, 95)},
                        fracao_intervalos_abaixo_5ms=float(hi[midi < 5e-3].sum() / hi.sum()),
                        cv_total_10ms=float(tot.std() / tot.mean()), fracao_janelas_10ms_vazias=float((tot == 0).mean()))
        f = e["fino"].astype(float); am = e["amostra"]; cc1 = []; cc10 = []
        for b in range(64):
            v = [f[b, i] for i in range(f.shape[1]) if am[b, i] >= 0 and f[b, i].sum() > 0]
            for i in range(len(v)):
                for j in range(i + 1, len(v)):
                    cc1.append(np.corrcoef(v[i], v[j])[0, 1])
                    a10 = v[i][: len(v[i]) // 10 * 10].reshape(-1, 10).sum(1); b10 = v[j][: len(v[j]) // 10 * 10].reshape(-1, 10).sum(1)
                    cc10.append(np.corrcoef(a10, b10)[0, 1])
        r["B06"] = dict(correlacao_intrabanda_1ms=q(cc1), correlacao_intrabanda_10ms=q(cc10), nota="4 pontos por banda (quartis de limiar); pares do mesmo ponto não incluídos")
        ativo = s.sum(1) > 0; z = s[ativo]; z = (z - z.mean(1, keepdims=True)) / np.maximum(1e-12, z.std(1, keepdims=True)); C = z @ z.T / z.shape[1]
        idx = np.flatnonzero(ativo); viz = [C[i, i + 1] for i in range(len(idx) - 1) if idx[i + 1] == idx[i] + 1]
        dist = np.abs(idx[:, None] - idx[None, :]); longe = C[(dist >= 12)]
        lags = []
        for i in range(len(idx) - 1):
            a_, b_ = z[i], z[i + 1]; xc = [np.mean(a_[max(0, -L):len(a_) - max(0, L)] * b_[max(0, L):len(b_) - max(0, -L)]) for L in range(-5, 6)]
            lags.append(int(np.argmax(xc)) - 5)
        r["B07"] = dict(correlacao_bandas_vizinhas_10ms=q(viz), correlacao_bandas_a_12_ou_mais=q(longe), defasagem_de_pico_vizinhas_10ms=np.bincount(np.array(lags) + 5, minlength=11).tolist(),
                        nota="resolução de 10 ms: não mede atrasos submilissegundo")
        teto = 212.0; ativo_b = s > 0
        r["B08"] = dict(pontos_com_taxa_media_acima_de_50pct_do_teto=int((taxa > 0.5 * teto).sum()), taxa_max_ponto_hz=float(taxa.max()), teto_teorico_hz=teto,
                        nota="teto teórico da V0.18 (212 incidências/s por ponto); discriminação preservada não foi medida aqui")
        out[g] = r
    # B09: semelhança entre gravações (por ponto e por banda), B10: carga
    V = {g: E[g]["por_ponto"].astype(float) for g in GR}; Vb = {g: np.bincount(banda, V[g], 64) for g in GR}
    cos = lambda a, b: float(a.dot(b) / np.linalg.norm(a) / np.linalg.norm(b))
    out["B09"] = dict(por_ponto={f"{a}x{b}": cos(V[a], V[b]) for i, a in enumerate(GR) for b in GR[i + 1:]},
                      por_banda={f"{a}x{b}": cos(Vb[a], Vb[b]) for i, a in enumerate(GR) for b in GR[i + 1:]})
    gan = {g: (MOTOR / f"ganho-{p}.txt").read_text().split()[0] for g, p in zip(GR, ["satie-gymnopedie1-alciatore", "satie-gymnopedie1-baiocchi", "satie-gymnopedie1-kolodin", "satie-gymnopedie1-coleman", "bach-chaconne-goldstein"]) if (MOTOR / f"ganho-{p}.txt").exists()}
    out["B10"] = dict(incidencias_por_s={g: out[g]["B01"]["por_s"] for g in GR}, ganho_de_calibracao_pa_por_unidade=gan,
                      nota="todas calibradas pelo trecho mais forte = 85 dB SPL; instrumento (piano × violino), intérprete, tomada e duração variam juntos")
    # I03: espera até a primeira coincidência de pares entre chegadas × nulo de Poisson independente (Alciatore)
    rate = E["alciatore"]["por_ponto"] / float(E["alciatore"]["dur"])
    for b in ["faixa790", "faixa263", "compacta263"]:
        d = np.load(MOTOR / f"principal-{b}-esq.npz"); NN = int(d["N"]); lt = d["log_t"]; pr = np.full(NN, np.inf); mk = lt[:, 2] >= 1 - 1e-9
        for t_, e_ in zip(lt[mk, 0], lt[mk, 1].astype(int)): pr[e_] = min(pr[e_], t_)
        pa, pb, pt = d["p_a"], d["p_b"], d["p_t"]; s = (pa < NN) & (pb < NN) & (pt < 184)
        espera = pt[s] - np.maximum(pr[pa[s]], pr[pb[s]]); esper = 1.0 / np.maximum(1e-12, 2 * W * rate[pa[s]] * rate[pb[s]])
        out[f"I03_{b}"] = dict(pares=int(s.sum()), espera_observada_s=q(espera), espera_esperada_poisson_s=q(esper),
                               razao_mediana=float(np.median(espera) / np.median(esper)),
                               nota="taxas médias da Alciatore inteira; após os ramos existirem, nem toda incidência fracassa (o nulo superestima as coincidências)")
    (D / "entrada-resumo.json").write_text(json.dumps(out, ensure_ascii=False, indent=1)); print(json.dumps(out, ensure_ascii=False)[:6000])


if __name__ == "__main__":
    main()
