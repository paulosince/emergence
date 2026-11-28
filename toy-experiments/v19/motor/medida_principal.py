"""V0.19 — medidas pré-registradas da rodada principal (preregistro-rodada-principal.md, congelado em 28/11, 22:08).

Por braço (dados/<prefixo>-<braço>-esq.npz e o estado final .pkl, que guarda o território de cada Uint):
- Previsão 1 e 2(a): por apresentação, fração das passagens por ramos que já funcionavam antes dela começar
  (como medida_maioria.py: cada chegada de incidência por um ramo conta uma).
- 2(b): bandas comuns e exclusivas pelas incidências de cada obra (dados/bandas-incidencias.json; comum: >= 0,5% nas duas;
  exclusiva da Gymnopédie: >= 0,5% na Gymnopédie e < 0,1% na Chaconne). Cada ramo formado antes da obra diferente recebe as
  bandas das chegadas na sua origem (Uint: bandas dos membros do par que a criou, recursivamente). Fração de ramos usados
  (>= 1 passagem) durante a obra diferente, nos comuns e nos exclusivos (mistos à parte).
- 2(c): fração das Uints novas que nascem em territórios virgens (sem nenhuma Uint antes daquela apresentação), na obra
  diferente e na volta da obra (as apresentações de volta juntas).
Uso: python medida_principal.py <prefixo> <aprender> <volta> <diferente> <braço> [<braço> ...]
     aprender/volta/diferente: números das apresentações (1-based) separados por vírgula, por exemplo 1,2 3,4 5"""
import sys, json, pickle, pathlib
import numpy as np

AQUI = pathlib.Path(__file__).resolve().parent; DADOS = AQUI / "dados"
LIM_COMUM, LIM_AUSENTE = 0.005, 0.001


def classes_de_banda(inc, obraA, obraB):
    fa = np.array(inc[obraA], float); fa /= fa.sum(); fb = np.array(inc[obraB], float); fb /= fb.sum()
    comum = (fa >= LIM_COMUM) & (fb >= LIM_COMUM); excl = (fa >= LIM_COMUM) & (fb < LIM_AUSENTE)
    return comum, excl, fa, fb


def medir(pre, braco, aprender, volta, dif, comum, excl):
    d = np.load(DADOS / f"{pre}-{braco}-esq.npz"); st = pickle.load(open(DADOS / f"{pre}-{braco}-estado-esq.pkl", "rb"))
    R = json.loads(str(d["resumo"])); N = int(d["N"]); banda = d["banda"].astype(np.int64)
    born = d["r_born"]; src = d["r_src"].astype(np.int64); nr = len(born); nU = len(d["ex"])
    # passagens por apresentação (contagens acumuladas ao fim de cada uma)
    prev = np.zeros(nr, np.int64); passa = []
    for a in range(len(R)):
        c = np.zeros(nr, np.int64); x = d[f"ap{a + 1}_rch"]; c[:len(x)] = x; passa.append(c - prev); prev = c
    frac = []
    for a, r in enumerate(R):
        ant = (born >= 0) & (born < r["inicio"]); tot = int(passa[a].sum())
        frac.append(dict(apresentacao=a + 1, gravacao=r["gravacao"], passagens=tot, por_ramos_antigos=float(passa[a][ant].sum() / max(1, tot))))
    # bandas de cada Uint (par que a criou, recursivamente; membros < N são chegadas)
    pa, pb, pu, pt = d["p_a"].astype(np.int64), d["p_b"].astype(np.int64), d["p_u"].astype(np.int64) - N, d["p_t"]
    ut = d["log_u"][:, 0]; criador = np.full(nU, -1, np.int64)
    for i in np.argsort(pt, kind="stable"):
        u = pu[i]
        if 0 <= u < nU and criador[u] < 0: criador[u] = i
    bandas_u = [None] * nU
    def bandas_de(m):
        if m < N: return 1 << int(banda[m])
        u = m - N
        if bandas_u[u] is None:
            i = criador[u]; bandas_u[u] = 0 if i < 0 else (bandas_de(pa[i]) | bandas_de(pb[i]))
        return bandas_u[u]
    sys.setrecursionlimit(100000)
    for u in np.argsort(ut, kind="stable"): bandas_de(N + int(u))
    mc = sum(1 << b for b in range(64) if comum[b]); me = sum(1 << b for b in range(64) if excl[b])
    ini_dif = R[dif - 1]["inicio"]; antes = (born >= 0) & (born < ini_dif); usado = passa[dif - 1] > 0
    cls = np.zeros(nr, np.int8)   # 1 comum, 2 exclusivo, 3 misto, 0 sem banda classificada
    for r_ in np.flatnonzero(antes):
        m = bandas_de(int(src[r_]))
        cls[r_] = 1 if m and (m & ~mc) == 0 else (2 if m and (m & ~me) == 0 else 3)
    def fr(k):
        s = antes & (cls == k); return dict(ramos=int(s.sum()), usados=int((s & usado).sum()), fracao_usados=float((s & usado).sum() / max(1, s.sum())))
    b = dict(comuns=fr(1), exclusivos=fr(2), mistos=fr(3))
    b["razao_comuns_sobre_exclusivos"] = b["comuns"]["fracao_usados"] / max(1e-12, b["exclusivos"]["fracao_usados"]) if b["exclusivos"]["ramos"] else None
    # 2(c): territórios virgens
    eu = st["S"]["eu"][N:N + nU].astype(np.int64)
    def virgens(aps):
        nov = tot = 0
        for a in aps:
            r = R[a - 1]; ini, fim = r["inicio"], r["inicio"] + r["dur"] + 0.2
            ja = set(eu[ut < ini].tolist()); novas = np.flatnonzero((ut >= ini) & (ut <= fim))
            tot += len(novas); nov += sum(1 for u in novas if eu[u] not in ja)
        return dict(uints_novas=tot, em_territorio_virgem=nov, fracao=nov / max(1, tot))
    c = dict(obra_diferente=virgens([dif]), volta=virgens(volta))
    return dict(braco=braco, passagens=frac, b=b, c=c)


if __name__ == "__main__":
    pre = sys.argv[1]; apr, vol, dif = ([int(x) for x in s.split(",")] for s in sys.argv[2:5]); bracos = sys.argv[5:]
    inc = {k: v["incidencias"] for k, v in json.loads((DADOS / "bandas-incidencias.json").read_text()).items()}
    R0 = json.loads(str(np.load(DADOS / f"{pre}-{bracos[0]}-esq.npz")["resumo"]))
    obraA = [R0[a - 1]["gravacao"] for a in apr + vol]; obraB = R0[dif[0] - 1]["gravacao"]
    gA = np.sum([inc[g] for g in obraA], 0)                      # a obra "Gymnopédie": todas as gravações dela juntas
    comum, excl, fa, fb = classes_de_banda({"A": gA, "B": inc[obraB]}, "A", "B")
    res = dict(prefixo=pre, bandas=dict(comuns=np.flatnonzero(comum).tolist(), exclusivas_da_primeira=np.flatnonzero(excl).tolist(),
               fracao_primeira=fa.round(5).tolist(), fracao_diferente=fb.round(5).tolist()),
               bracos=[medir(pre, b, apr, vol, dif[0], comum, excl) for b in bracos])
    (DADOS / f"{pre}-medidas.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    print("bandas comuns", len(res["bandas"]["comuns"]), "exclusivas", len(res["bandas"]["exclusivas_da_primeira"]))
    for b in res["bracos"]:
        print(b["braco"], [(p["gravacao"][-9:], round(100 * p["por_ramos_antigos"], 1)) for p in b["passagens"]])
        print("  (b)", {k: (v["ramos"], round(v["fracao_usados"], 3)) for k, v in b["b"].items() if isinstance(v, dict)}, "razão", b["b"]["razao_comuns_sobre_exclusivos"])
        print("  (c)", b["c"])
