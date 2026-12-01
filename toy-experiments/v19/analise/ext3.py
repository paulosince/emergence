"""Rodada 3 da extensão (a marca): previsões M1–M5 do pré-registro (preregistro-extensao-rodada3-marca.md, seção 3).
Só leitura. Uso: python3 ext3.py [prefixo=ext3] [ref=ext2]  → analise/dados/ext-<prefixo>-M.json
Ramos considerados: habilitados (r_ok = 1) com ao menos uma chegada até o fim da 5ª apresentação (como nas linhas de base).
Força: r_f final (na rodada 3, r_f = w0 + ρ(w1 − w0)); ρ: ap5_rho."""
import sys, json, pathlib
import numpy as np
from scipy.stats import spearmanr

D = pathlib.Path(__file__).resolve().parents[1] / "motor" / "dados"
PRE = sys.argv[1] if len(sys.argv) > 1 else "ext3"
REF = sys.argv[2] if len(sys.argv) > 2 else "ext2"
BRACOS = ["compacta263", "faixa263", "faixa790"]
KAPPA = 0.33


def grupos_parcela(src, dst, f):
    """Parcela da força do ramo mais forte em cada grupo (mesma origem, mesma Uint, >= 2 ramos) e a parcela uniforme."""
    key = src.astype(np.int64) * 10**7 + dst
    o = np.argsort(key, kind="stable"); k = key[o]; ff = f[o]
    br = np.flatnonzero(np.diff(k)) + 1; st = np.r_[0, br]; en = np.r_[br, len(k)]
    m = (en - st) >= 2
    sh = np.array([ff[s:e].max() / ff[s:e].sum() for s, e in zip(st[m], en[m])])
    return float(sh.mean()), float((1.0 / (en - st)[m]).mean()), int(m.sum())


def base(z):
    ok = z["r_ok"] == 1
    a = ok & (z["ap5_rch"] > 0)
    return a


def ritmos(z, res):
    """Ritmo médio (disparos/s) das Uints que dispararam, por apresentação."""
    out, prev = [], None
    for i, ap in enumerate(res, 1):
        n = z[f"ap{i}_u_nin"].astype(float)
        if prev is not None:
            n[:len(prev)] -= prev
        prev = z[f"ap{i}_u_nin"].astype(float)
        r = n / ap["dur"]
        out.append(float(r[r > 0].mean()) if (r > 0).any() else 0.0)
    return out


R = {}
for b in BRACOS:
    z = np.load(D / f"{PRE}-{b}-esq.npz"); res = json.loads(str(z["resumo"]))
    zr = np.load(D / f"{REF}-{b}-esq.npz")
    a = base(z); ar = base(zr)
    part, f, rho = z["ap5_r_part"], z["r_f"], z["ap5_rho"]
    sp = float(spearmanr(part[a], f[a])[0]); sp_r = float(spearmanr(zr["ap5_r_part"][ar], zr["r_f"][ar])[0])
    ok = z["r_ok"] == 1; okr = zr["r_ok"] == 1
    sh, un, ng = grupos_parcela(z["r_src"][ok], z["r_dst"][ok], f[ok])
    sh_r, un_r, ng_r = grupos_parcela(zr["r_src"][okr], zr["r_dst"][okr], zr["r_f"][okr])
    nunca = a & (part == 0)
    m3 = float(np.mean(rho[nunca] > 0.55)) if nunca.any() else float("nan")
    rit = ritmos(z, res)
    m4 = all(KAPPA / 3 <= x <= 3 * KAPPA for x in rit[1:])
    lo, hi = float(np.mean(rho[a] < 0.1)), float(np.mean(rho[a] > 0.9))
    R[b] = dict(
        M1=dict(spearman=sp, spearman_ref=sp_r, sobe=sp > sp_r, forte_positivo=sp > 0),
        M2=dict(parcela=sh, parcela_ref=sh_r, uniforme=un, uniforme_ref=un_r, grupos=ng, grupos_ref=ng_r, sobe=sh > sh_r),
        M3=dict(fracao_nunca_participaram_rho_maior_055=m3, n_nunca=int(nunca.sum()), confirma=m3 < 0.01),
        M4=dict(ritmo_medio_das_que_disparam_por_apresentacao=rit, faixa=[KAPPA / 3, 3 * KAPPA], confirma=m4),
        M5=dict(fracao_rho_menor_01=lo, fracao_rho_maior_09=hi, confirma=lo > 0 and hi > 0),
        rho_percentis_1_10_50_90_99=[float(x) for x in np.percentile(rho[a], [1, 10, 50, 90, 99])],
        ramos_considerados=int(a.sum()),
        contadores_totais={k: int(sum(x["contadores"][k] for x in res)) for k in res[0]["contadores"]},
    )
(pathlib.Path(__file__).resolve().parent / "dados" / f"ext-{PRE}-M.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))
for b, r in R.items():
    print(b, {k: (v.get("confirma", v.get("sobe")) if isinstance(v, dict) else None) for k, v in r.items() if k.startswith("M")},
          "| Spearman", round(r["M1"]["spearman"], 3), "ref", round(r["M1"]["spearman_ref"], 3),
          "| parcela", round(r["M2"]["parcela"], 3), "ref", round(r["M2"]["parcela_ref"], 3),
          "| M3", round(r["M3"]["fracao_nunca_participaram_rho_maior_055"], 4),
          "| ritmos", [round(x, 3) for x in r["M4"]["ritmo_medio_das_que_disparam_por_apresentacao"]],
          "| ρ<0,1", round(r["M5"]["fracao_rho_menor_01"], 4), "ρ>0,9", round(r["M5"]["fracao_rho_maior_09"], 4))
