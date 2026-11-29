"""V0.19 — análise retrospectiva, itens B01–B10 (entrada). Só leitura: recalcula a ENTRADA do motor (borda da V0.18 com a cóclea
contínua, pedaços de 5 s, os mesmos arquivos de entrada da rodada principal) e guarda estatísticas. Não toca no motor nem nos
dados da rodada. Uso: python entrada.py <gravação> [<gravação> ...]  ->  analise/dados/entrada-<nome>.npz"""
import sys, json, pathlib
import numpy as np
AQUI = pathlib.Path(__file__).resolve().parent; MOTOR = AQUI.parent / "motor"
sys.path.insert(0, str(MOTOR))
import teste_c as tc

OUT = AQUI / "dados"; OUT.mkdir(exist_ok=True)
BIN = 0.010; BIN_FINO = 0.001; NAMOSTRA = 4          # séries por banda a 10 ms; 4 pontos por banda (quartis de limiar) a 1 ms


def main(gravs):
    P = tc.pontos.construir(); par = json.loads((tc.V18 / "calibracao.json").read_text())["parametros"]
    cap = np.array([len(p["limiar_db"]) for p in P]); off = np.concatenate(([0], np.cumsum(cap)[:-1])); N = cap.sum()
    lim = [np.asarray(p["limiar_db"], float) for p in P]
    amostra = [np.unique(np.linspace(0, c - 1, NAMOSTRA).round().astype(int)) for c in cap]
    for g in gravs:
        g = pathlib.Path(g).resolve(); d = min(tc.duracao(g), 184.0); nb = int(np.ceil(d / BIN)); nf = int(np.ceil(d / BIN_FINO))
        mic, niv = tc.entrada_continua(g, d); CC = tc.coclea.CocleaContinua(); B = tc.m18.Borda(P, par)
        por_ponto = np.zeros(N, np.int64); serie = np.zeros((64, nb), np.int32); fino = np.zeros((64, NAMOSTRA, nf), np.int16)
        hm = np.zeros((64, 100), np.int64); edges_m = np.linspace(0, 2.0, 101)              # magnitudes
        hisi = np.zeros((64, 120), np.int64); edges_i = np.logspace(-4.5, 1, 121)          # intervalos entre incidências do mesmo ponto
        ult = np.full(N, -1.0); soma_m = np.zeros(N); ini = 0.0
        while ini < d - 1e-6:
            fim = min(ini + 5.0, d); i0, i1 = int(round(ini * tc.cena.FS)), min(int(round(fim * tc.cena.FS)), len(niv))
            D = CC.processar(mic["esq"][i0:i1], reflexo_db=tc.coclea.atenuacao_reflexo(niv[i0:i1]))
            for b, (t, k, m) in enumerate(B.rodar(D, ini, cap=3_000_000)):
                t = np.asarray(t); k = np.asarray(k, np.int64); m = np.asarray(m, float); idx = off[b] + k
                if len(t) == 0: continue
                np.add.at(por_ponto, idx, 1); np.add.at(soma_m, idx, m)
                serie[b] += np.bincount(np.minimum((t / BIN).astype(np.int64), nb - 1), minlength=nb).astype(np.int32)
                hm[b] += np.histogram(np.clip(m, 0, 1.999), edges_m)[0]
                o = np.lexsort((t, idx)); ti, ii = t[o], idx[o]
                prim = np.r_[True, ii[1:] != ii[:-1]]
                dt = np.where(prim, ti - ult[ii], np.r_[0, np.diff(ti)]); ok = (dt > 0) & ((~prim) | (ult[ii] >= 0))
                hisi[b] += np.histogram(np.clip(dt[ok], edges_i[0], 9.99), edges_i)[0]
                last = np.r_[ii[1:] != ii[:-1], True]; ult[ii[last]] = ti[last]
                for s, kk in enumerate(amostra[b]):
                    sel = k == kk
                    if sel.any(): np.add.at(fino[b, s], np.minimum((t[sel] / BIN_FINO).astype(np.int64), nf - 1), 1)
            ini = fim
        nome = g.stem.replace("satie-gymnopedie1-", "")
        np.savez_compressed(OUT / f"entrada-{nome}.npz", dur=d, por_ponto=por_ponto, soma_m=soma_m, serie=serie, fino=fino,
                            amostra=np.array([np.pad(a, (0, NAMOSTRA - len(a)), constant_values=-1) for a in amostra]),
                            hm=hm, edges_m=edges_m, hisi=hisi, edges_i=edges_i, cap=cap, off=off,
                            lim=np.concatenate(lim), fc=np.array([p["fc"] for p in P]))
        print(nome, int(por_ponto.sum()), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
