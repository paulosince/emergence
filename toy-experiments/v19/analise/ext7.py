"""Rodada 7 da extensão (correção Tiamat): T1–T3 e a distribuição da força entre os ramos de cada família.
Uso: python3 ext7.py PREFIXO CONFIG [CONFIG ...]   (ex.: ext7 compacta263 compacta790; ext5 compacta263 para referência)
Lê motor/dados/PREFIXO-CONFIG-esq.npz (estado ao fim da 5ª apresentação). Só leitura. Grava analise/dados/PREFIXO-tiamat.json."""
import sys, json, pathlib, collections
import numpy as np

AQUI = pathlib.Path(__file__).resolve().parent
DADOS = AQUI.parent / "motor" / "dados"
DISP_MAX = 0.2e-3


def familias(src, dst, atr):
    key = src.astype(np.int64) * 10 ** 7 + dst
    o = np.argsort(key, kind="stable"); kk = key[o]
    st = np.r_[0, np.flatnonzero(np.diff(kk)) + 1]
    return o, st


def analisa(pre, cfg):
    z = np.load(DADOS / f"{pre}-{cfg}-esq.npz")
    src, dst, ln, atr, ok, f = z["r_src"], z["r_dst"], z["r_len"], z["r_atr"], z["r_ok"], z["r_f"]
    R = dict(ramos=int(len(src)), ramos_habilitados=int((ok == 1).sum()))
    # T1: duplicatas (mesma origem, destino e comprimento)
    k3 = np.stack([src, dst, np.round(ln * 1000).astype(np.int64)], 1)
    _, cnt = np.unique(k3, axis=0, return_counts=True)
    R["T1 ramos duplicados"] = int((cnt - 1)[cnt > 1].sum())
    # T2: dispersão de atraso por família (todos os ramos e só os habilitados)
    o, st = familias(src, dst, atr); aa = atr[o]
    disp = np.maximum.reduceat(aa, st) - np.minimum.reduceat(aa, st)
    R["familias"] = int(len(st))
    R["T2 dispersão máxima (ms)"] = round(float(disp.max()) * 1e3, 4)
    R["T2 famílias com dispersão ≥ 0,2 ms"] = int((disp >= DISP_MAX - 1e-12).sum())
    # T3: emissão em mais de um episódio da mesma Uint (registro amostral de participações)
    if "log_p" in z.files and len(z["log_p"]) > 1:
        lp = z["log_p"]
        ep = np.unique(lp[:, [0, 1]], axis=0, return_inverse=True)[1].ravel()
        d = collections.defaultdict(set)
        for i in range(len(lp)):
            d[(lp[i, 1], lp[i, 3])].add(ep[i])
        R["T3 linhas do registro"] = int(len(lp)); R["T3 episódios no registro"] = int(ep.max() + 1)
        R["T3 emissões em mais de um episódio da mesma Uint"] = int(sum(1 for v in d.values() if len(v) > 1))
    else:
        R["T3"] = "sem registro de participações"
    # Força por família (habilitados): ramos por família, soma das forças, parcela do ramo mais forte
    h = ok == 1
    o, st = familias(src[h], dst[h], atr[h]); ff = f[h][o]
    n = np.diff(np.r_[st, len(ff)]); soma = np.add.reduceat(ff, st); mx = np.maximum.reduceat(ff, st)
    multi = n >= 2
    R["força: famílias habilitadas"] = int(len(st))
    R["força: famílias com ≥ 2 ramos habilitados"] = int(multi.sum())
    R["força: ramos por família (média · máx)"] = [round(float(n.mean()), 3), int(n.max())]
    R["força: soma por família, quartis (todas)"] = [round(float(x), 4) for x in np.percentile(soma, [25, 50, 75])]
    if multi.any():
        R["força: soma por família, quartis (≥ 2 ramos)"] = [round(float(x), 4) for x in np.percentile(soma[multi], [25, 50, 75])]
        R["força: parcela do ramo mais forte, quartis (≥ 2 ramos)"] = [round(float(x), 4) for x in np.percentile((mx / soma)[multi], [25, 50, 75])]
    return R


if __name__ == "__main__":
    pre, cfgs = sys.argv[1], sys.argv[2:]
    out = {c: analisa(pre, c) for c in cfgs}
    for c, r in out.items():
        print(c); [print("  ", k, "=", v) for k, v in r.items()]
    (AQUI / "dados").mkdir(exist_ok=True)
    (AQUI / "dados" / f"{pre}-tiamat.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
