"""V0.19 (extensão) — comparação de uma rodada da extensão com a rodada principal. SÓ LEITURA.
- T1: a compacta é idêntica à principal? (contadores por apresentação e os arrays de pares, ramos e Uints)
- T2: nas faixas, pares com o membro 0 criados no instante de um disparo de Uint de fora da lista (candidatos × controles)
- Controle da especificidade (pré-registro da rodada 1, seção 4): contraste entre obras dos disparos reais × nulo por postos
Uso: python ext.py <prefixo> [<referência>=principal]  ->  analise/dados/ext-<prefixo>.json"""
import sys, json, pickle, pathlib
import numpy as np

AQUI = pathlib.Path(__file__).resolve().parent; DADOS = AQUI.parent / "motor" / "dados"; OUT = AQUI / "dados"
BRACOS = ["faixa790", "faixa263", "compacta263"]
NOVO = "fracassos de Uint fora da lista do território"


def abrir(pre, b):
    d = np.load(DADOS / f"{pre}-{b}-esq.npz"); st = pickle.load(open(DADOS / f"{pre}-{b}-estado-esq.pkl", "rb"))
    return d, st, json.loads(str(d["resumo"]))


def t1(pre, ref, b):
    d1, s1, R1 = abrir(pre, b); d0, s0, R0 = abrir(ref, b); dif = []
    for a, (x, y) in enumerate(zip(R1, R0)):
        for k, v in y["contadores"].items():
            if x["contadores"].get(k) != v: dif.append(dict(ap=a + 1, contador=k, ext=x["contadores"].get(k), ref=v))
    arr = {}
    for k in ("p_a", "p_b", "p_u", "p_t", "r_src", "r_dst", "r_born", "log_u", "log_f", "u_nin"):
        a1, a0 = d1[k], d0[k]; arr[k] = bool(a1.shape == a0.shape and np.array_equal(a1, a0))
    return dict(contadores_diferentes=dif[:50], n_diferencas=len(dif), arrays_iguais=arr,
                novo_contador_por_ap=[x["contadores"].get(NOVO) for x in R1], identica=(len(dif) == 0 and all(arr.values())))


def t2(pre, b):
    d, st, R = abrir(pre, b); N = int(d["N"]); nU = len(d["ex"]); mem, nmem, eu = st["mem"], st["nmem"], st["S"]["eu"]
    membro = np.zeros(N + nU, bool)
    for U in range(len(nmem)):
        m = mem[U, :nmem[U]]; membro[m[m >= 0]] = True
    fora = np.flatnonzero(~membro[N:N + nU]); out = dict(uints_fora=int(len(fora)), fracassos_fora_nao_comparados=[r["contadores"].get(NOVO) for r in R])
    if not len(fora): return out
    lf = d["log_f"]; fu = lf[:, 1].astype(np.int64); sel = np.isin(fu, fora); kt = lf[sel, 0]; kU = eu[N + fu[sel]]
    chave = lambda U, t: U.astype(np.int64) * (1 << 32) + np.asarray(t, np.float32).view(np.uint32).astype(np.int64)
    K = np.unique(chave(kU, kt)); pa, pb, pt = d["p_a"], d["p_b"], d["p_t"]; tp = eu[pa]; m0 = mem[tp, 0]
    afet = np.isin(tp, np.unique(eu[N + fora])); cand = afet & ((pa == m0) | (pb == m0)); ctrl = afet & ~cand
    casa = np.isin(chave(tp, np.asarray(pt, np.float64).astype(np.float32)), K)
    out.update(disparos_das_fora=int(sel.sum()), pares_candidatos=int(cand.sum()), pares_controle=int(ctrl.sum()),
               fracao_candidatos_no_instante=float(casa[cand].mean()) if cand.any() else None,
               fracao_controles_no_instante=float(casa[ctrl].mean()) if ctrl.any() else None)
    return out


def controle(pre, b):
    """contraste = média cos(Gym × Gym, apresentações 2–4) − média cos(Gym × Chaconne); real × nulo por postos."""
    d, st, R = abrir(pre, b); N = int(d["N"]); NA = len(R); nU = len(d["ex"]); nr = len(d["r_src"])
    ac = lambda k, n: [np.zeros(n, np.int64)] + [np.pad(d[f"ap{a + 1}_{k}"], (0, n - len(d[f"ap{a + 1}_{k}"]))) for a in range(NA)]
    rch, nin = ac("rch", nr), ac("u_nin", nU)
    dc = [rch[a + 1] - rch[a] for a in range(NA)]; du = [(nin[a + 1] - nin[a]).astype(float) for a in range(NA)]
    rd = d["r_dst"].astype(np.int64) - N
    aff = [np.bincount(rd, weights=dc[a].astype(float), minlength=nU) for a in range(NA)]
    def nulo(x, y):                       # y com os valores de x, na ordem de y (estável)
        o = np.argsort(y, kind="stable"); z = np.empty_like(x); z[o] = np.sort(x); return z
    sur = [nulo(du[a], aff[a]) for a in range(NA)]
    cos = lambda a, b_: float(a.dot(b_) / max(1e-300, np.linalg.norm(a) * np.linalg.norm(b_)))
    gym, cha = [1, 2, 3], 4
    def contraste(v):
        gg = np.mean([cos(v[i], v[j]) for i in gym for j in gym if i < j]); gc = np.mean([cos(v[i], v[cha]) for i in gym])
        return dict(gym_gym=float(gg), gym_chaconne=float(gc), contraste=float(gg - gc))
    r, n_, e = contraste(du), contraste(sur), contraste(aff)
    return dict(disparos_reais=r, nulo_por_postos=n_, entrada_aferente=e, excede_o_nulo=bool(r["contraste"] > n_["contraste"]))


def main(pre, ref="principal"):
    res = dict(prefixo=pre, referencia=ref)
    res["T1_compacta"] = t1(pre, ref, "compacta263")
    res["T2"] = {b: t2(pre, b) for b in BRACOS[:2]}
    res["T2_referencia"] = {b: t2(ref, b) for b in BRACOS[:2]}
    res["controle"] = {p: {b: controle(p, b) for b in BRACOS} for p in (ref, pre)}
    (OUT / f"ext-{pre}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    print(json.dumps(res, ensure_ascii=False)[:3000])


if __name__ == "__main__":
    main(*sys.argv[1:])
