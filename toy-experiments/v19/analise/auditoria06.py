"""Correção 06 (organização glial), auditoria anterior à implementação. Só leitura.
Reconstrói o território (eu) e o registro (mem, nmem) de cada Uint a partir das posições finais (npz), com a mesma regra
do motor (sdom_c.py, linhas 364–396 no commit da rodada 3), valida contra os estados salvos (.pkl) e mede:
- Uints sem Ustr elegível (eu = −1, índice sentinela) e Uints com Ustr cujo registro já estava cheio (MAXM = 32);
- territórios saturados; distância da Uint ao centro da sua Ustr; onde (no espaço) e quando (no tempo) ocorrem;
- fracassos de Uints fora da lista (contador do motor) por rodada.
Uso: python3 auditoria06.py → analise/dados/auditoria06.json"""
import json, pickle, pathlib, sys
import numpy as np

D = pathlib.Path(__file__).resolve().parents[1] / "motor" / "dados"; OUT = pathlib.Path(__file__).resolve().parent / "dados"
MAXM = 32
BR = ["faixa790", "faixa263", "compacta263"]
NOME = {"faixa790": "Planar", "faixa263": "Planar encurtada", "compacta263": "Volumétrica encurtada"}


def grades(ux, uy, uz):
    bu_y = (uy - 1) // 2; bu_z = (uz - 1) // 2; by0, bz0 = bu_y.min(), bu_z.min()
    BU = np.full((bu_y.max() - by0 + 1, bu_z.max() - bz0 + 1), -1, np.int64); BU[bu_y - by0, bu_z - bz0] = np.arange(len(ux))
    la0 = np.array([ux.min(), uy.min(), uz.min()], np.int64)
    LUT = np.full(((ux.max() - la0[0]) // 3 + 1, (uy.max() - la0[1]) // 3 + 1, (uz.max() - la0[2]) // 3 + 1), -1, np.int64)
    LUT[(ux - la0[0]) // 3, (uy - la0[1]) // 3, (uz - la0[2]) // 3] = np.arange(len(ux))
    return BU, by0, bz0, LUT, la0


def territorio(bx, byy, bzz, modo, ux, uy, uz, BU, by0, bz0, LUT, la0):
    """Cópia da regra do motor (mesma ordem de laços e desempates)."""
    bu = -1; bd = 1e18
    if modo == 1:
        kx = int(np.floor((bx - la0[0]) / 3.0 + 0.5)); ky = int(np.floor((byy - la0[1]) / 3.0 + 0.5)); kz = int(np.floor((bzz - la0[2]) / 3.0 + 0.5))
        for ox in range(-2, 3):
            for oy in range(-2, 3):
                for oz in range(-2, 3):
                    ix, iy, iz = kx + ox, ky + oy, kz + oz
                    if ix < 0 or iy < 0 or iz < 0 or ix >= LUT.shape[0] or iy >= LUT.shape[1] or iz >= LUT.shape[2]:
                        continue
                    uu = LUT[ix, iy, iz]
                    if uu < 0:
                        continue
                    dd = (ux[uu] - bx) ** 2 + (uy[uu] - byy) ** 2 + (uz[uu] - bzz) ** 2
                    if dd < bd or (dd == bd and uu < bu):
                        bd = dd; bu = uu
    bby = (byy - 1) // 2; bbz = (bzz - 1) // 2
    for oy in range(-4 if modo == 0 else 0, 5 if modo == 0 else 0):
        for oz in range(-4, 5):
            iy = bby + oy - by0; iz = bbz + oz - bz0
            if iy < 0 or iz < 0 or iy >= BU.shape[0] or iz >= BU.shape[1]:
                continue
            uu = BU[iy, iz]
            if uu < 0:
                continue
            dd = (ux[uu] - bx) ** 2 + (uy[uu] - byy) ** 2 + (uz[uu] - bzz) ** 2
            if dd < bd:
                bd = dd; bu = uu
    return bu, bd


def reconstruir(z):
    N = int(z["N"]); modo = int(z["modo"]); ux, uy, uz = z["ux"], z["uy"], z["uz"]; pu = z["pu"]
    g = grades(ux, uy, uz)
    nU = len(z["ex"]); eu = np.empty(nU, np.int64); d2 = np.empty(nU)
    for i in range(nU):
        eu[i], d2[i] = territorio(int(z["ex"][i]), int(z["ey"][i]), int(z["ez"][i]), modo, ux, uy, uz, *g)
    nmem = np.bincount(pu, minlength=len(ux)).astype(np.int64)
    na_lista = np.zeros(nU, bool)
    for i in range(nU):                       # ordem de criação = ordem do índice
        b = eu[i]
        if b >= 0 and nmem[b] < MAXM:
            na_lista[i] = True; nmem[b] += 1
    demanda = np.bincount(pu, minlength=len(ux)) + np.bincount(eu[eu >= 0], minlength=len(ux))
    return N, modo, eu, np.sqrt(np.where(d2 < 1e17, d2, np.nan)), na_lista, nmem, demanda


R = {}
for pre in ["principal", "ext1", "ext2", "ext3"]:
    R[pre] = {}
    for b in BR:
        f = D / f"{pre}-{b}-esq.npz"
        if not f.exists():
            continue
        z = np.load(f)
        N, modo, eu, dist, na_lista, nmem, dem = reconstruir(z)
        t = z["log_u"][:, 0]; nU = len(eu)
        sem = eu < 0; cheio = (eu >= 0) & ~na_lista
        out = dict(braco=NOME[b], modo=modo, ustr=int(len(z["ux"])), pontos=N, uints=nU,
                   sem_ustr=int(sem.sum()), ustr_cheia=int(cheio.sum()), fora_do_registro=int((sem | cheio).sum()),
                   fracao_fora=float((sem | cheio).mean()),
                   territorios_saturados=int((nmem >= MAXM).sum()), demanda_max=int(dem.max()),
                   demanda_percentis_50_90_99=[float(x) for x in np.percentile(dem, [50, 90, 99])],
                   distancia_ao_centro_p50_p99_max=[float(x) for x in np.nanpercentile(dist, [50, 99, 100])] if (~sem).any() else None,
                   instante_primeira_fora=float(t[sem | cheio].min()) if (sem | cheio).any() else None,
                   fracao_fora_por_quintil_de_criacao=[float(x.mean()) for x in np.array_split((sem | cheio), 5)],
                   fracassos_fora_da_lista=int(sum(x["contadores"].get("fracassos de Uint fora da lista do território", 0) for x in json.loads(str(z["resumo"])))))
        # posição: fora da caixa das Ustr?
        ux, uy, uz = z["ux"], z["uy"], z["uz"]
        caixa = (z["ex"] < ux.min()) | (z["ex"] > ux.max()) | (z["ey"] < uy.min()) | (z["ey"] > uy.max()) | (z["ez"] < uz.min()) | (z["ez"] > uz.max())
        out["uints_fora_da_caixa_das_ustr"] = int(caixa.sum())
        out["fora_do_registro_e_fora_da_caixa"] = int(((sem | cheio) & caixa).sum())
        # validação contra o estado salvo (Uints existentes naquele instante)
        ck = D / f"{pre}-{b}-estado-esq.pkl"
        if ck.exists():
            st = pickle.load(open(ck, "rb")); ne = st["ne"]; euk = np.asarray(st["S"]["eu"])[N:ne]
            k = len(euk)
            memk = st["mem"]; nmk = st["nmem"]
            listk = np.zeros(k, bool)
            for U in range(len(nmk)):
                for s in range(nmk[U]):
                    e = memk[U, s]
                    if e >= N:
                        listk[e - N] = True
            out["validacao"] = dict(uints_no_estado=int(k), eu_iguais=int((euk == eu[:k]).sum()), lista_iguais=int((listk == na_lista[:k]).sum()),
                                    sentinela_no_estado=int((euk < 0).sum()))
            del st
        R[pre][b] = out
        print(pre, b, {k_: v for k_, v in out.items() if k_ not in ("demanda_percentis_50_90_99",)}, flush=True)
OUT.mkdir(exist_ok=True)
(OUT / "auditoria06.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))


# ---- recorte espacial (rodada 3): onde ficam as Uints fora do registro; onde ficam as Uints fora da caixa das Ustr ----
ESP = {}
for b in BR:
    z = np.load(D / f"ext3-{b}-esq.npz")
    N, modo, eu, dist, na_lista, nmem, dem = reconstruir(z)
    fora = ~na_lista
    ex, ey, ez = z["ex"], z["ey"], z["ez"]; xf = int(z["xfolha"])
    prof = np.abs(ex - xf)
    terc = np.digitize(ey, np.percentile(z["pye"], [33.3, 66.7]))      # terços do eixo tonotópico (pelas chegadas)
    e = dict(fora_por_terco_tonotopico=[float(fora[terc == k].mean()) for k in range(3)],
             profundidade_desde_a_folha_p50_p90_max_todas=[float(x) for x in np.percentile(prof, [50, 90, 100])],
             profundidade_p50_das_fora=float(np.median(prof[fora])) if fora.any() else None,
             ustr_cheias_com_pontos_de_entrada=int(((nmem >= MAXM) & (np.bincount(z["pu"], minlength=len(z["ux"])) > 0)).sum()))
    ux, uy, uz = z["ux"], z["uy"], z["uz"]
    caixa = (ex < ux.min()) | (ex > ux.max()) | (ey < uy.min()) | (ey > uy.max()) | (ez < uz.min()) | (ez > uz.max())
    e["fora_da_caixa_distancia_ao_centro_p50_max"] = [float(x) for x in np.nanpercentile(dist[caixa], [50, 100])] if caixa.any() else None
    ESP[b] = e; print("espaço ext3", b, e, flush=True)
R["espaco_ext3"] = ESP
(OUT / "auditoria06.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))
