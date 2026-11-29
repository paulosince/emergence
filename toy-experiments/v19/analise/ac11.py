"""V0.19 — AC11: reconciliar o tempo até a primeira coincidência dos pares de chegadas e seus nulos. SÓ LEITURA: recalcula a
entrada da Alciatore (borda da V0.18, cóclea contínua, pedaços de 5 s, os mesmos arquivos da rodada) e REPETE, fora do motor,
a regra de coincidência para cada par de chegadas que divide território:
- uma Upro fica pronta na TRP-ésima incidência do seu ponto (essa incidência ainda para no ponto); as seguintes entram na
  fibra e chegam à ponta TRS depois;
- sem ramo adiante, a chegada fracassa na hora; o fracasso de A coincide com B se |t_A − último fracasso de B| <= W (0,3 ms);
  o par nasce na primeira coincidência (p_t = instante da chegada que fecha a coincidência).
Compara o previsto com o p_t gravado (validação), mede a espera desde a primeira chegada possível e aplica dois nulos:
(i) Poisson independente com as taxas médias; (ii) o trem real de B deslocado 3 s (mesma estatística, sem o alinhamento comum).
Uso: python ac11.py  ->  analise/dados/ac11.json"""
import sys, json, pathlib
import numpy as np
AQUI = pathlib.Path(__file__).resolve().parent; MOTOR = AQUI.parent / "motor"; DADOS = MOTOR / "dados"
sys.path.insert(0, str(MOTOR))
import teste_c as tc

W = 0.3e-3; J_LENTA = 0.9e-3; CUBO_S = 0.02e-3 / 0.3; HOR, DESL, BIN = 3.0, 3.0, 0.1
BRACOS = {"faixa790": 790, "faixa263": 263, "compacta263": 263}


def borda(g, d, P, par):
    mic, niv = tc.entrada_continua(g, d); CC = tc.coclea.CocleaContinua(); B = tc.m18.Borda(P, par); ini = 0.0
    while ini < d - 1e-6:
        fim = min(ini + 5.0, d); i0, i1 = int(round(ini * tc.cena.FS)), min(int(round(fim * tc.cena.FS)), len(niv))
        D = CC.processar(mic["esq"][i0:i1], reflexo_db=tc.coclea.atenuacao_reflexo(niv[i0:i1]))
        yield B.rodar(D, ini, cap=3_000_000); ini = fim


def main():
    cache = AQUI / "dados" / "ac11-cache.npz"
    if cache.exists():
        z = np.load(cache); return replay(z["tt"], z["pp"], {T: z[f"pronta{T}"] for T in sorted({12 * n for n in BRACOS.values()})}, z["cnt"], float(z["d"]))
    P = tc.pontos.construir(); par = json.loads((tc.V18 / "calibracao.json").read_text())["parametros"]
    cap = np.array([len(p["limiar_db"]) for p in P]); off = np.concatenate(([0], np.cumsum(cap)[:-1])); N = int(cap.sum())
    g = (AQUI.parent / "estimulos/satie-gymnopedie1-alciatore.ogg").resolve(); d = min(tc.duracao(g), 184.0)
    trps = sorted({12 * n for n in BRACOS.values()})
    # passagem 1: instante da TRP-ésima incidência de cada ponto (Upro pronta)
    cnt = np.zeros(N, np.int64); pronta = {T: np.full(N, np.inf) for T in trps}
    for ev in borda(g, d, P, par):
        tt = np.concatenate([np.asarray(e[0]) for e in ev]); pp = np.concatenate([off[b] + np.asarray(e[1], np.int64) for b, e in enumerate(ev)])
        o = np.lexsort((tt, pp)); tt, pp = tt[o], pp[o]
        prim = np.r_[0, np.flatnonzero(np.diff(pp)) + 1]; rank = np.arange(len(pp)) - np.repeat(prim, np.diff(np.r_[prim, len(pp)]))
        idx = cnt[pp] + rank + 1
        for T in trps:
            s = idx == T; pronta[T][pp[s]] = tt[s]
        np.add.at(cnt, pp, 1)
    print("passagem 1 ok", flush=True)
    # pares de chegadas por braço e janelas necessárias
    arm = {}; nb = int(np.ceil(d / BIN)) + 1; mask = np.zeros((N, nb), bool)
    for b, nerv in BRACOS.items():
        z = np.load(DADOS / f"principal-{b}-esq.npz"); pu = z["pu"]; T = 12 * nerv; pr = pronta[T]
        ordem = np.argsort(pu, kind="stable"); cortes = np.flatnonzero(np.diff(pu[ordem])) + 1; pares = []
        for grp in np.split(ordem, cortes):
            for i in range(len(grp)):
                for j in range(i + 1, len(grp)):
                    a_, b_ = sorted((int(grp[i]), int(grp[j])))
                    ts = max(pr[a_], pr[b_])
                    if np.isfinite(ts) and ts < d - 0.01: pares.append((a_, b_, ts))
        arm[b] = (pares, T)
        for a_, b_, ts in pares:
            k0 = max(0, int((ts - 0.01) / BIN)); k1 = min(nb - 1, int((ts + HOR + DESL + 3.0) / BIN) + 1)
            mask[a_, k0:k1 + 1] = True; mask[b_, k0:k1 + 1] = True
    print("janelas ok", int(mask.sum()), flush=True)
    # passagem 2: guarda as incidências dentro das janelas
    T_, P_ = [], []
    for ev in borda(g, d, P, par):
        tt = np.concatenate([np.asarray(e[0]) for e in ev]); pp = np.concatenate([off[b] + np.asarray(e[1], np.int64) for b, e in enumerate(ev)])
        s = mask[pp, np.minimum((tt / BIN).astype(np.int64), nb - 1)]; T_.append(tt[s]); P_.append(pp[s].astype(np.int32))
    tt = np.concatenate(T_); pp = np.concatenate(P_); o = np.lexsort((tt, pp)); tt, pp = tt[o], pp[o]
    ini = np.searchsorted(pp, np.arange(N)); fim = np.searchsorted(pp, np.arange(N), side="right")
    print("passagem 2 ok", len(tt), flush=True)
    np.savez(cache, tt=tt, pp=pp, cnt=cnt, d=d, **{f"pronta{T}": v for T, v in pronta.items()})
    return replay(tt, pp, pronta, cnt, d)


def replay(tt, pp, pronta, cnt, d):
    N = len(cnt); ini = np.searchsorted(pp, np.arange(N)); fim = np.searchsorted(pp, np.arange(N), side="right")
    taxa = cnt / d; out = {}
    for b, nerv in BRACOS.items():
        T = 12 * nerv; zz = np.load(DADOS / f"principal-{b}-esq.npz"); pu = zz["pu"]; pr = pronta[T]
        ordem = np.argsort(pu, kind="stable"); cortes = np.flatnonzero(np.diff(pu[ordem])) + 1; pares = []
        for grp in np.split(ordem, cortes):
            for i in range(len(grp)):
                for j in range(i + 1, len(grp)):
                    a_, b_ = sorted((int(grp[i]), int(grp[j]))); ts = max(pr[a_], pr[b_])
                    if np.isfinite(ts) and ts < d - 0.01: pares.append((a_, b_, ts))
        import pickle
        z = np.load(DADOS / f"principal-{b}-esq.npz"); TRS = nerv * CUBO_S
        st = pickle.load(open(DADOS / f"principal-{b}-estado-esq.pkl", "rb")); r_atr = st["r_"][3]; del st
        pa, pb, pt = z["p_a"], z["p_b"], z["p_t"]; NN = int(z["N"]); rb = z["r_born"]; rs = z["r_src"]
        h = (rb >= 0) & (rs < NN); o = np.lexsort((rb[h], rs[h])); hs, hb, ha = rs[h][o], rb[h][o], r_atr[:len(rb)][h][o]
        r_ini = np.searchsorted(hs, np.arange(NN)); r_fim = np.searchsorted(hs, np.arange(NN), side="right")
        def eventos(arr, e):
            """fracasso de cada chegada: sem ramo funcional, na hora; com ramos, verificado em t + dmax + 0,9 ms (supõe que não integrou)."""
            bo = hb[r_ini[e]:r_fim[e]]; dm = np.maximum.accumulate(ha[r_ini[e]:r_fim[e]]) if r_fim[e] > r_ini[e] else np.zeros(0)
            k = np.searchsorted(bo, arr, side="right") - 1
            proc = np.where(k >= 0, arr + (dm[np.maximum(k, 0)] if len(dm) else 0.0) + J_LENTA + 1e-9, arr)
            return proc, arr, (k >= 0)
        def primeira(A, B, lim):
            pr_ = np.r_[A[0], B[0]]; fr_ = np.r_[A[1], B[1]]; qu = np.r_[np.zeros(len(A[0]), np.int8), np.ones(len(B[0]), np.int8)]
            o_ = np.argsort(pr_, kind="stable"); ult = [-np.inf, -np.inf]
            for x, f, q_ in zip(pr_[o_], fr_[o_], qu[o_]):
                if x > lim: return None
                if abs(f - ult[1 - q_]) <= W: return x
                if f > ult[q_]: ult[q_] = f
            return None
        gravado = {(int(a), int(c)): float(t) for a, c, t in zip(pa, pb, pt) if a < NN and c < NN}
        res = dict(pares_com_as_duas_prontas_na_alciatore=len(pares), iguais=0, diferentes=0, previsto_sem_par=0, censurados_no_horizonte=0,
                   com_ramo_funcional_antes=0, iguais_entre_os_com_ramo=0, iguais_entre_os_sem_ramo=0, sem_ramo=0)
        L_ = {k: [] for k in ("espera_gravada_s", "espera_deslocado_s", "pit_poisson_local", "difs_s", "taxa_local_a", "taxa_local_b")}
        menor_que_deslocado = empate_desl = comp_desl = 0
        for a_, b_, ts in pares:
            ta = tt[ini[a_]:fim[a_]]; tb = tt[ini[b_]:fim[b_]]
            ca = ta[ta > pr[a_]] + TRS; cb = tb[tb > pr[b_]] + TRS
            if not len(ca) or not len(cb): res["censurados_no_horizonte"] += 1; continue
            t0 = max(ca[0], cb[0]); lim = t0 + HOR
            if t0 > ts + 3.0: res['t0_mais_de_3s_depois_de_prontas_(dados_truncados)'] = res.get('t0_mais_de_3s_depois_de_prontas_(dados_truncados)', 0) + 1
            A = eventos(ca[ca <= lim + 0.01], a_); B = eventos(cb[cb <= lim + 0.01], b_)
            prev = primeira(A, B, lim); gr = gravado.get((a_, b_))
            if prev is None: res["censurados_no_horizonte"] += 1
            else:
                comramo = bool(A[2].any() or B[2].any()) and (prev >= min(hb[r_ini[a_]] if r_fim[a_] > r_ini[a_] else np.inf, hb[r_ini[b_]] if r_fim[b_] > r_ini[b_] else np.inf))
                res["com_ramo_funcional_antes"] += int(comramo); res["sem_ramo"] += int(not comramo)
                if gr is None: res["previsto_sem_par"] += 1
                elif abs(gr - prev) < 2e-6:
                    res["iguais"] += 1; res["iguais_entre_os_com_ramo" if comramo else "iguais_entre_os_sem_ramo"] += 1
                else: res["diferentes"] += 1; L_["difs_s"].append(gr - prev)
            if gr is None or gr > lim: continue
            w = gr - t0; la = ((ca >= t0) & (ca <= lim)).sum() / HOR; lb = ((cb >= t0) & (cb <= lim)).sum() / HOR
            L_["espera_gravada_s"].append(w); L_["taxa_local_a"].append(la); L_["taxa_local_b"].append(lb)
            L_["pit_poisson_local"].append(1.0 - np.exp(-2 * W * la * lb * max(w, 0.0)))
            # nulo: o trem real de B deslocado DESL s (mesma estatística e autocorrelação, sem o alinhamento comum)
            cb2 = tb[tb > pr[b_] + DESL] + TRS
            if len(cb2):
                B2 = eventos(cb2[cb2 <= lim + DESL + 0.01], b_); B2 = (B2[0] - DESL, B2[1] - DESL, B2[2])
                sh = primeira(A, B2, lim); ws = np.inf if sh is None else sh - t0
                L_["espera_deslocado_s"].append(ws); comp_desl += 1; menor_que_deslocado += int(w < ws); empate_desl += int(w == ws)
        def resumo(a):
            a = np.array(a, float); fin = a[np.isfinite(a)]
            return dict(n=int(a.size), finitos=int(fin.size), **({f"p{p}": float(np.percentile(fin, p)) for p in (5, 25, 50, 75, 95)} if fin.size else {}))
        res.update({k: resumo(v) for k, v in L_.items()})
        pit = np.array(L_["pit_poisson_local"]); res["pit_fracao_abaixo_0_1"] = float((pit < 0.1).mean()); res["pit_fracao_abaixo_0_5"] = float((pit < 0.5).mean())
        res["fracao_espera_gravada_menor_que_deslocada"] = menor_que_deslocado / max(1, comp_desl); res["comparacoes_deslocado"] = comp_desl
        out[b] = res; print(b, json.dumps(res)[:900], flush=True)
    (AQUI / "dados" / "ac11.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
