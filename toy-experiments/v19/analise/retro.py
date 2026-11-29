"""V0.19 — análise retrospectiva da rodada principal (parecer da Clara, 29/11, seção 4). SÓ LEITURA: lê os npz/pkl/json gravados
pela rodada (motor/dados/principal-*), não importa nem roda o motor. Resultado em analise/dados/retro-<braço>.json.
Uso: python retro.py <braço> [<braço> ...]"""
import sys, json, pickle, pathlib
import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components
from scipy.stats import spearmanr

AQUI = pathlib.Path(__file__).resolve().parent; DADOS = AQUI.parent / "motor" / "dados"; OUT = AQUI / "dados"
FORCA0, GANHO, MAXM, MAXVAR, PASSO = 1.5 / 4.6, 0.0065, 32, 8, 12
CUBO_S = 0.02e-3 / 0.3; J_LENTA, J_RAPIDA, LIMIAR = 0.9e-3, 0.3e-3, 1.5
CONT = ["emissões", "incidências que não integraram", "incidências que integraram (desceram por ramo)", "coincidências", "comparações",
        "pares", "ramos que passaram a funcionar", "variantes criadas", "participações (promoções)", "punições",
        "coincidências em pares já integrados (sem novas candidatas)", "sem lugar (território cheio ou capacidade esgotada)",
        "disparos de Uint", "incidências de Uint sem id (capacidade)", "heap cheio", "passos de crescimento registrados",
        "chegadas na janela de observação", "parou no ponto (fibra ainda crescendo)", "marcas de crescimento das fibras",
        "parou numa Uint sem integrar", "parou sem ramo adiante (ponta da fibra ou Uint)", "desceu por ramos", "entrou na fibra",
        "busca sem cubo admissível (sem Uint)", "busca com cubo admissível fora da folha", "Uint escolhida fora da folha"]


def q(a, ps=(0, 5, 25, 50, 75, 95, 100)):
    a = np.asarray(a, float)
    return None if a.size == 0 else {f"p{p}": float(np.percentile(a, p)) for p in ps} | {"media": float(a.mean()), "n": int(a.size)}


def gini(x):
    x = np.sort(np.asarray(x, float)); n = len(x)
    return None if n == 0 or x.sum() == 0 else float((2 * np.arange(1, n + 1) - n - 1).dot(x) / (n * x.sum()))


def entropia_norm(x):
    x = np.asarray(x, float); x = x[x > 0]
    if x.size <= 1: return 0.0
    p = x / x.sum(); return float(-(p * np.log(p)).sum() / np.log(x.size))


def sim(a, b):
    a = np.asarray(a, float); b = np.asarray(b, float)
    cos = float(a.dot(b) / max(1e-300, np.linalg.norm(a) * np.linalg.norm(b)))
    A, B = a > 0, b > 0; jac = float((A & B).sum() / max(1, (A | B).sum()))
    pa = a / max(1e-300, a.sum()); pb = b / max(1e-300, b.sum()); m = (pa + pb) / 2
    kl = lambda p, r: float(np.sum(p[p > 0] * np.log2(p[p > 0] / r[p > 0])))
    return dict(cosseno=cos, jaccard_ativos=jac, jensen_shannon_bits=0.5 * kl(pa, m) + 0.5 * kl(pb, m))


def braco(nome):
    d = np.load(DADOS / f"principal-{nome}-esq.npz"); st = pickle.load(open(DADOS / f"principal-{nome}-estado-esq.pkl", "rb"))
    R = json.loads(str(d["resumo"])); NA = len(R); N = int(d["N"]); banda = d["banda"].astype(np.int64)
    nU = len(d["ex"]); nr = len(d["r_src"]); npar = len(d["p_a"]); res = {"braco": nome, "N": N, "Uints": nU, "ramos": nr, "pares": npar}
    ini = np.array([r["inicio"] for r in R]); fim = ini + np.array([r["dur"] for r in R]) + 0.2
    grav = [r["gravacao"].replace("satie-gymnopedie1-", "") for r in R]; res["apresentacoes"] = grav
    cont = st["cont"]; c_ap = [r["contadores"] for r in R]
    p_a, p_b, p_u, p_cnt, p_dmin, p_dmax, p_r0, p_r1, p_nv, p_vr = st["p_"]
    r_src, r_dst, r_len, r_atr, r_f, r_ok, r_part, r_sem, r_head, r_next, r_born, a_head, a_next = st["r_"]
    ring_t, ring_a, ring_r, ring_i, u_rn, u_refr, u_pend, u_last, u_q, u_s, u_qt, u_nin = st["u_"]
    eu = st["S"]["eu"]; ex = st["S"]["ex"]; mem, nmem, pslot = st["mem"], st["nmem"], st["pslot"]
    NU = len(nmem); ut = d["log_u"][:, 0]; pt = d["p_t"]; r_ch = st["r_ch"]
    # ---------------- A06 capacidades e registros ----------------
    res["A06"] = dict(
        usos={"Uints": [nU, 200_000], "pares": [npar, 2_000_000], "ramos": [nr, 6_000_000], "passos": [int(cont[15]), len(d["log_s"])],
              "disparos": [int(cont[12]), len(d["log_f"])], "ramos_funcionando_registrados": [int(cont[6]), len(d["log_r"])],
              "marcas_do_nervo": [int(cont[18]), len(d["log_t"])], "heap_final": int(st["glob"][0]), "heap_cap": 1 << 22},
        sem_lugar_total=int(cont[11]), heap_cheio=int(cont[14]), sem_id=int(cont[13]), busca_sem_cubo=int(cont[23]),
        registros_completos=bool(cont[15] == len(d["log_s"]) and cont[12] == len(d["log_f"]) and cont[6] == len(d["log_r"])),
        tempo_max_s=float(fim[-1]), ulp_float32_no_fim_ms=float(np.spacing(np.float32(fim[-1])) * 1e3),
        sem_lugar_por_ap=[c["sem lugar (território cheio ou capacidade esgotada)"] for c in c_ap])
    # ---------------- A07/A08 território cheio e invariantes ----------------
    uints = np.arange(N, N + nU); eu_u = eu[N:N + nU]
    membro = np.zeros(N + nU, bool); dono = np.full(N + nU, -1)
    for U in range(NU):
        for s in range(nmem[U]):
            m_ = mem[U, s]
            if m_ >= 0: membro[m_] = True; dono[m_] = U
    fora = np.flatnonzero(~membro[N:N + nU]); fora_disp = u_nin[N + fora]
    sem_ramo = np.array([r_head[N + i] < 0 for i in fora]) if len(fora) else np.zeros(0, bool)
    inv = dict(
        chegadas_fora_do_territorio=int((~membro[:N]).sum()), chegadas_dono_diferente=int((dono[:N] != d["pu"]).sum()),
        uints_sem_ustr=int((eu_u < 0).sum()), uints_fora_de_mem=int(len(fora)),
        uints_fora_de_mem_dono_eu_inconsistente=int(((dono[N:N + nU] != eu_u) & membro[N:N + nU]).sum()),
        territorios_cheios=int((nmem >= MAXM).sum()), territorios=int(NU),
        ocupacao_final=q(nmem), disparos_das_uints_fora=int(fora_disp.sum()),
        uints_fora_sem_ramo_funcional=int(sem_ramo.sum()), disparos_das_fora_sem_ramo=int(fora_disp[sem_ramo].sum()) if len(fora) else 0)
    erros_pslot = 0; n_pslot = 0
    for U in range(NU):
        lo, hi = np.nonzero(pslot[U] >= 0)
        for a_, b_ in zip(lo, hi):
            pi = pslot[U, a_, b_]; n_pslot += 1
            if p_a[pi] != mem[U, a_] or p_b[pi] != mem[U, b_]: erros_pslot += 1
    inv["pslot"] = dict(entradas=n_pslot, inconsistentes=erros_pslot, pares=npar)
    habil = r_ok == 1; inv["r_ok_vs_r_born_inconsistentes"] = int(((r_born >= 0) != habil).sum())
    na_lista = np.zeros(nr, bool)
    for e in range(N + nU):
        r = r_head[e]; k = 0
        while r >= 0 and k < 10_000_000: na_lista[r] = True; r = r_next[r]; k += 1
    inv["habilitados_fora_da_lista"] = int((habil & ~na_lista).sum()); inv["na_lista_nao_habilitados"] = int((~habil & na_lista).sum())
    inv["autolacos"] = int((r_src == r_dst).sum()); inv["pares_com_a_propria_uint"] = int(((p_u == p_a) | (p_u == p_b)).sum())
    # pares que criaram × reusaram Uint
    criador = np.full(nU, -1, np.int64)
    for i in np.argsort(pt, kind="stable"):
        u = p_u[i] - N
        if criador[u] < 0: criador[u] = i
    reuso_estrito = int((pt > ut[p_u - N] + 1e-12).sum()); mesmo_instante = int(((np.abs(pt - ut[p_u - N]) <= 1e-12)).sum() - nU)
    inv["pares_menos_uints"] = npar - nU; inv["reuso_pt_maior"] = reuso_estrito; inv["pares_no_mesmo_instante_da_criacao_nao_criadores"] = mesmo_instante
    res["A07_A08"] = inv
    # ---------------- A09 colisões de id (estimativa) ----------------
    emiss = np.array([c["emissões"] for c in c_ap]); disp_ap = np.array([c["disparos de Uint"] for c in c_ap]); dur = np.array([r["dur"] for r in R])
    taxa_borda = (emiss - disp_ap) / dur
    vida = int(d["nervo"]) * CUBO_S + float(r_atr[habil].max() if habil.any() else 0) + J_LENTA
    frac_anel = taxa_borda * vida / (1 << 24)
    res["A09"] = dict(taxa_borda_por_s=taxa_borda.tolist(), vida_max_incidencia_s=vida, fracao_do_anel_ocupada=frac_anel.tolist(),
                      incidencias_de_uint=disp_ap.tolist(), colisoes_esperadas_uint_borda=(frac_anel * disp_ap).tolist(),
                      nota="limite superior: usa a vida máxima (nervo + ramo mais lento + janela) para todas as incidências")
    # ---------------- A11 integração: uma só origem? (anéis finais, últimas 64 chegadas por Uint) ----------------
    multi = {}
    srcs_por_dst = {}
    for r in np.flatnonzero(habil):
        k_ = (int(r_src[r]), int(r_dst[r])); multi[k_] = multi.get(k_, 0) + 1
    mult = np.array(list(multi.values()))
    n_int = n_uma_origem = n_uma_emissao = 0
    for u in range(nU):
        n = min(int(u_rn[N + u]), 64)
        if n < 2: continue
        t_ = ring_t[u, :n]; a_ = ring_a[u, :n]; rr = ring_r[u, :n]; ii = ring_i[u, :n]; o = np.argsort(t_); t_, a_, rr, ii = t_[o], a_[o], rr[o], ii[o]
        dt = t_[:, None] - t_[None, :]; w = (dt >= 0) & (dt <= J_LENTA)
        v = (w * a_[None, :] * np.where(dt <= J_RAPIDA, 1.0, 0.5)).sum(1)
        so = r_src[rr]
        for j in np.flatnonzero(v >= LIMIAR):
            n_int += 1; ww = w[j]
            n_uma_origem += int(np.unique(so[ww]).size == 1); n_uma_emissao += int(np.unique(ii[ww]).size == 1)
    res["A11_E04_E05"] = dict(
        pares_origem_destino_com_mais_de_um_ramo=int((mult > 1).sum()), pares_origem_destino=int(len(mult)), multiplicidade=q(mult),
        ramos_com_forca_que_dispara_sozinho_m1=int((r_f >= LIMIAR).sum()), forca_max=float(r_f.max()),
        anel_janelas_acima_do_limiar=n_int, anel_janelas_uma_so_origem=n_uma_origem, anel_janelas_uma_so_emissao=n_uma_emissao,
        nota="anéis finais (≤ 64 chegadas por Uint, fim da Chaconne); janelas recalculadas sem refratariedade: estimativa, não o registro das integrações")
    # ---------------- C nervo ----------------
    trp = int(d["tr_passos"]); tr = np.stack([d[f"ap{a + 1}_tr"] for a in range(NA)])
    lt = d["log_t"]; pronta = np.full(N, np.inf); mk = lt[:, 2] >= 1 - 1e-9
    for t_, e in zip(lt[mk, 0], lt[mk, 1].astype(int)): pronta[e] = min(pronta[e], t_)
    k_local = np.arange(N) - np.concatenate(([0], np.cumsum(np.bincount(banda, minlength=64))[:-1]))[banda]
    capb = np.bincount(banda, minlength=64); posto = k_local / np.maximum(1, capb[banda] - 1)
    iniciadas = [int((tr[a] > 0).sum()) for a in range(NA)]; prontas = [int((tr[a] >= trp).sum()) for a in range(NA)]
    ok = np.isfinite(pronta)
    porb = [float(np.mean(ok[banda == b])) for b in range(64)]
    tq = pronta[ok]
    res["C"] = dict(tr_passos=trp, iniciadas_ate_fim_ap=iniciadas, prontas_ate_fim_ap=prontas, nunca_iniciadas=int((tr[-1] == 0).sum()),
                    fracao_pronta_por_banda=porb, tempo_ate_pronta_s=q(tq),
                    spearman_pronta_vs_banda=float(spearmanr(banda[ok], tq)[0]) if ok.sum() > 2 else None,
                    spearman_pronta_vs_sensibilidade=float(spearmanr(posto[ok], tq)[0]) if ok.sum() > 2 else None,
                    fracao_pronta_por_quartil_de_sensibilidade=[float(ok[(posto >= a / 4) & (posto < (a + 1) / 4 + (a == 3))].mean()) for a in range(4)],
                    perdidas_antes_do_nucleo_por_ap=[c["parou no ponto (fibra ainda crescendo)"] for c in c_ap],
                    entraram_na_fibra_por_ap=[c["entrou na fibra"] for c in c_ap])
    pu = d["pu"]; pares_disp = []; pares_prontos = []
    for a in range(NA):
        okA = tr[a] >= trp
        cnt_all = np.bincount(pu, minlength=NU); cnt_ok = np.bincount(pu[okA], minlength=NU)
        pares_disp.append(int((cnt_all * (cnt_all - 1) // 2).sum())); pares_prontos.append(int((cnt_ok * (cnt_ok - 1) // 2).sum()))
    res["C"]["pares_de_chegadas_possiveis"] = pares_disp[0]; res["C"]["pares_de_chegadas_com_as_duas_prontas_ao_fim_ap"] = pares_prontos
    res["C"]["territorios_com_ao_menos_um_par_pronto_ao_fim_ap"] = [int((np.bincount(pu[tr[a] >= trp], minlength=NU) >= 2).sum()) for a in range(NA)]
    # ---------------- D constituição ----------------
    ap_u = np.searchsorted(ini, ut, side="right") - 1
    novas = [int((ap_u == a).sum()) for a in range(NA)]
    por_min = [np.bincount(((ut[ap_u == a] - ini[a]) // 60).astype(int), minlength=4)[:4].tolist() for a in range(NA)]
    unin = d["u_nin"]; lf = d["log_f"]; ft = lf[:, 0].astype(np.float64); fu = lf[:, 1].astype(np.int64)
    prim = np.full(nU, np.inf); ult = np.full(nU, -np.inf)
    np.minimum.at(prim, fu, ft); np.maximum.at(ult, fu, ft)
    nunca = unin == 0
    res["D01"] = dict(novas_por_ap=novas, novas_por_minuto_da_ap=por_min)
    res["D02"] = dict(nunca_dispararam=int(nunca.sum()), fracao=float(nunca.mean()),
                      nunca_por_ap_de_criacao=[int((nunca & (ap_u == a)).sum()) for a in range(NA)],
                      criadas_por_ap=novas, sobrevivencia_observada_s=q((ult - ut)[~nunca]),
                      nota="nada é removido na V0.19: 'sobrevivência' = da criação ao último disparo registrado")
    usado = r_ch > 0; part = r_part > 0
    res["D03"] = dict(candidatos=nr, habilitados=int(habil.sum()), percorridos=int(usado.sum()), participantes=int(part.sum()),
                      base=int((r_sem == 0).sum()), variantes=int((r_sem == 1).sum()),
                      habilitados_base=int((habil & (r_sem == 0)).sum()), habilitados_variantes=int((habil & (r_sem == 1)).sum()))
    cria_r = np.full(nr, np.nan)
    for i in np.argsort(pt, kind="stable")[::-1]:
        cria_r[p_r0[i]] = pt[i]; cria_r[p_r1[i]] = pt[i]
    ls = d["log_s"]; m1 = ls[:, 2] == 1
    pv = np.full(nr, np.nan); np.fmin.at(pv, ls[m1, 1].astype(int), ls[m1, 0])
    cria_r = np.where(r_sem == 1, pv, cria_r)
    dtc = (r_born - cria_r)[habil & np.isfinite(cria_r)]
    res["D04"] = dict(criacao_ate_habilitacao_s=q(dtc), base=q((r_born - cria_r)[habil & (r_sem == 0) & np.isfinite(cria_r)]),
                      variantes=q((r_born - cria_r)[habil & (r_sem == 1) & np.isfinite(cria_r)]),
                      nota="criação do ramo-base = instante do par (p_t); da variante = 1º passo registrado (é registrado na criação)")
    ok5 = np.isfinite(prim); res["D05"] = dict(criacao_ate_primeiro_disparo_s=q((prim - ut)[ok5]), precisao_float32_ms=res["A06"]["ulp_float32_no_fim_ms"])
    nv = p_nv[:npar]
    res["D06"] = dict(variantes_por_par=q(nv), pares_no_teto=int((nv >= MAXVAR).sum()), pares_com_variantes=int((nv > 0).sum()),
                      faixa_de_diferenca_cubos=q(((p_dmax - p_dmin) / CUBO_S)[nv > 0]),
                      ramos_base_compartilhados_por_mais_de_um_par=int((np.bincount(np.r_[p_r0, p_r1], minlength=nr) > 1).sum()))
    res["D07"] = dict(participam_base=float(part[r_sem == 0].mean()), participam_variantes=float(part[r_sem == 1].mean()),
                      percorridos_base=float(usado[r_sem == 0].mean()), percorridos_variantes=float(usado[r_sem == 1].mean()),
                      participam_variantes_habilitadas=float(part[(r_sem == 1) & habil].mean()) if ((r_sem == 1) & habil).any() else None)
    pp = np.bincount(p_u - N, minlength=nU)
    res["D08"] = dict(pares_por_uint=q(pp), uints_com_mais_de_um_par=int((pp > 1).sum()), contagem_exportada=int((pt > ut[p_u - N] + 1e-12).sum()),
                      pares_menos_uints=npar - nU, pares_no_mesmo_instante=mesmo_instante)
    tipo = (p_a >= N).astype(int) + (p_b >= N).astype(int)
    ap_p = np.searchsorted(ini, pt, side="right") - 1
    res["D09"] = dict(entrada_entrada=int((tipo == 0).sum()), entrada_uint=int((tipo == 1).sum()), uint_uint=int((tipo == 2).sum()),
                      por_ap=[[int(((tipo == k) & (ap_p == a)).sum()) for k in range(3)] for a in range(NA)])
    ger = np.zeros(N + nU, np.int64)
    for u in np.argsort(ut, kind="stable"):
        i = criador[u]; ger[N + u] = 1 + max(ger[p_a[i]], ger[p_b[i]])
    gu = ger[N:]
    occ = np.bincount(eu_u[eu_u >= 0], minlength=NU)
    res["D10"] = dict(geracao=q(gu), por_geracao=np.bincount(gu).tolist(), uints_por_territorio=q(occ), territorios_com_uint=int((occ > 0).sum()))
    inc_ap = None
    res["D11"] = dict(novas_por_par_pronto_disponivel=[novas[a] / max(1, pares_prontos[a]) for a in range(NA)])
    res["D12"] = dict(cadeia_por_ap=[{k: c[k] for k in ["incidências que não integraram", "coincidências", "pares", "passos de crescimento registrados",
                                                       "ramos que passaram a funcionar", "participações (promoções)", "disparos de Uint"]} for c in c_ap])
    # ---------------- E integração e plasticidade ----------------
    unin_ap = [np.zeros(nU, np.int64)] + [np.pad(d[f"ap{a + 1}_u_nin"], (0, nU - len(d[f"ap{a + 1}_u_nin"]))) for a in range(NA)]
    du = [unin_ap[a + 1] - unin_ap[a] for a in range(NA)]
    part_ap = [np.zeros(nr, np.int64)] + [np.pad(d[f"ap{a + 1}_r_part"], (0, nr - len(d[f"ap{a + 1}_r_part"]))) for a in range(NA)]
    dp = [part_ap[a + 1] - part_ap[a] for a in range(NA)]
    rch_ap = [np.zeros(nr, np.int64)] + [np.pad(d[f"ap{a + 1}_rch"], (0, nr - len(d[f"ap{a + 1}_rch"]))) for a in range(NA)]
    dc = [rch_ap[a + 1] - rch_ap[a] for a in range(NA)]
    velha_u = [ut < ini[a] for a in range(NA)]; velho_r = [(r_born >= 0) & (r_born < ini[a]) for a in range(NA)]
    res["E01"] = [dict(disparos_antigas=int(du[a][velha_u[a]].sum()), disparos_novas=int(du[a][~velha_u[a]].sum())) for a in range(NA)]
    res["E02"] = [dict(participacoes_antigos=int(dp[a][velho_r[a]].sum()), participacoes_novos=int(dp[a][~velho_r[a]].sum()),
                       passagens_antigos=int(dc[a][velho_r[a]].sum()), passagens_novos=int(dc[a][~velho_r[a]].sum())) for a in range(NA)]
    res["E03_E13"] = [dict(uints_que_dispararam=int((du[a] > 0).sum()), disparos_por_uint_ativa=q(du[a][du[a] > 0]),
                           gini_disparos=gini(du[a][du[a] > 0]), entropia_norm_disparos=entropia_norm(du[a]),
                           fracao_dos_disparos_no_1pct_mais_ativo=float(np.sort(du[a])[::-1][:max(1, int(0.01 * (du[a] > 0).sum()))].sum() / max(1, du[a].sum())),
                           gini_passagens_ramos=gini(dc[a][dc[a] > 0]), gini_participacoes=gini(dp[a][dp[a] > 0])) for a in range(NA)]
    ap_r = np.searchsorted(ini, np.where(r_born >= 0, r_born, np.inf), side="right") - 1
    fonte_uint = r_src >= N
    res["E06"] = dict(forca=q(r_f), por_ap_de_habilitacao=[q(r_f[habil & (ap_r == a)]) for a in range(NA)], nunca_habilitados=q(r_f[~habil]),
                      fonte_chegada=q(r_f[~fonte_uint]), fonte_uint=q(r_f[fonte_uint]), base=q(r_f[r_sem == 0]), variante=q(r_f[r_sem == 1]))
    res["E07"] = [dict(promocoes=int(dp[a].sum()), ganho_total=float(dp[a].sum() * GANHO), ramos_promovidos=int((dp[a] > 0).sum())) for a in range(NA)]
    res["E08"] = dict(punicoes_por_ap=[c["punições"] for c in c_ap], nota="por ramo não foi registrado; só o efeito líquido na força final")
    nunca_p = r_part == 0
    res["E09"] = dict(n=int(nunca_p.sum()), forca=q(r_f[nunca_p]), punidos=int((r_f[nunca_p] < FORCA0 - 1e-12).sum()),
                      habilitados_nunca_participaram=int((nunca_p & habil).sum()), percorridos_nunca_participaram=int((nunca_p & usado).sum()))
    idade = np.where(habil, fim[-1] - r_born, np.nan); h = habil
    fdst = u_nin[r_dst[h]]
    res["E10"] = dict(spearman={k: float(spearmanr(x, y)[0]) for k, (x, y) in {
        "forca_x_participacoes": (r_f[h], r_part[h]), "forca_x_atraso": (r_f[h], r_atr[h]), "forca_x_idade": (r_f[h], idade[h]),
        "participacoes_x_disparos_do_destino": (r_part[h], fdst), "participacoes_x_atraso": (r_part[h], r_atr[h]),
        "passagens_x_participacoes": (r_ch[h], r_part[h])}.items()}, nota="força final; não é a força no momento de cada evento")
    o = np.lexsort((ft, fu)); fuo, fto = fu[o], ft[o]; same = fuo[1:] == fuo[:-1]; isi = np.diff(fto)[same]
    res["E11"] = dict(intervalo_entre_disparos_s=q(isi[isi > 0]), intervalos_zero_float32=int((isi == 0).sum()), abaixo_de_1ms=int(((isi > 0) & (isi < 1e-3)).sum()),
                      nota="tempos em float32: resolução ~0,1 ms no fim; intervalos submilissegundo não são confiáveis")
    # ---------------- F topologia ----------------
    dentro = np.abs(ex[N:N + nU] - int(d["xfolha"]))
    res["F01"] = dict(profundidade_cubos=q(dentro), por_ap=[q(dentro[ap_u == a]) for a in range(NA)],
                      ocupacao_por_fim_ap=[q(np.bincount(eu_u[(ut <= fim[a]) & (eu_u >= 0)], minlength=NU) + np.bincount(pu, minlength=NU)) for a in range(NA)])
    res["F02"] = dict(spearman_profundidade_x_geracao=float(spearmanr(dentro, gu)[0]), profundidade_por_geracao={int(g): q(dentro[gu == g]) for g in np.unique(gu)[:12]})
    res["F03"] = dict(comprimento_cheb=q(r_len), atraso_ms=q(r_atr * 1e3), razao_euclid_cheb=q((r_atr / CUBO_S)[r_len > 0] / r_len[r_len > 0]),
                      alongamento_variantes_cubos=None)
    srcs = [[] for _ in range(nU)]
    for r in np.flatnonzero(habil): srcs[r_dst[r] - N].append(r_src[r])
    conv = np.array([len(set(s)) for s in srcs]); outd = np.bincount(r_src[habil], minlength=N + nU)
    res["F04_F05"] = dict(origens_distintas_por_uint=q(conv), uints_com_2mais_origens=int((conv >= 2).sum()), grau_saida_chegadas=q(outd[:N]),
                          grau_saida_uints=q(outd[N:]), chegadas_sem_ramo=int((outd[:N] == 0).sum()))
    mU = habil & fonte_uint
    G = csr_matrix((np.ones(mU.sum()), (r_src[mU] - N, r_dst[mU] - N)), shape=(nU, nU))
    ncc, lab = connected_components(G, directed=True, connection="strong"); tam = np.bincount(lab)
    em_ciclo = tam[lab] > 1
    ls_ = lab[np.clip(r_src - N, 0, nU - 1)]; ld_ = lab[np.clip(r_dst - N, 0, nU - 1)]
    e_ciclo = mU & (ls_ == ld_) & ((tam[ls_] > 1) | (r_src == r_dst))
    res["F06_F07"] = dict(ramos_uint_uint_habilitados=int(mU.sum()), componentes_fortes_maiores_que_1=int((tam > 1).sum()), maior_componente=int(tam.max()),
                          uints_em_ciclo=int(em_ciclo.sum()), autolacos=int((r_src == r_dst).sum()),
                          ramos_de_ciclo=int(e_ciclo.sum()), ramos_de_ciclo_percorridos=int((e_ciclo & usado).sum()), ramos_de_ciclo_participantes=int((e_ciclo & part).sum()))
    res["F08"] = dict(geracao_max=int(gu.max()), por_geracao=np.bincount(gu).tolist())
    dup = {}
    for r in np.flatnonzero(habil): dup.setdefault((int(r_src[r]), int(r_dst[r])), []).append(r)
    red = [v for v in dup.values() if len(v) > 1]
    res["F09"] = dict(pares_redundantes=len(red), redundantes_todos_percorridos=sum(all(usado[v]) for v in red), redundantes_todos_participam=sum(all(part[v]) for v in red),
                      redundantes_um_so_participa=sum(part[v].sum() == 1 for v in red))
    bmask = np.zeros(N + nU, np.uint64); bmask[:N] = (np.uint64(1) << banda.astype(np.uint64))
    for u in np.argsort(ut, kind="stable"): i = criador[u]; bmask[N + u] = bmask[p_a[i]] | bmask[p_b[i]]
    def span(m):
        bs = [b for b in range(64) if (int(m) >> b) & 1]; return (max(bs) - min(bs)) if bs else -1
    spU = np.array([span(m) for m in bmask[N:]])
    res["F10"] = dict(extensao_de_bandas_por_uint=q(spU), intra_banda=int((spU == 0).sum()), inter_banda=int((spU > 0).sum()),
                      disparos_intra=int(u_nin[N:][spU == 0].sum()), disparos_inter=int(u_nin[N:][spU > 0].sum()),
                      extensao_por_ap=[q(spU[ap_u == a]) for a in range(NA)])
    idade_u = fim[-1] - ut
    res["F11"] = dict(spearman_idade_x_disparos=float(spearmanr(idade_u, u_nin[N:])[0]),
                      spearman_idade_ramo_x_participacoes=float(spearmanr(idade[h], r_part[h])[0]),
                      disparos_na_chaconne_por_ap_de_criacao=[int(du[NA - 1][ap_u == a].sum()) for a in range(NA)])
    # ---------------- G reuso, especificidade ----------------
    coorte_u = ut < ini[2]; coorte_r = velho_r[2]
    G = {}
    for nome_, vec, coorte in (("disparos_uint", du, coorte_u), ("passagens_ramo", dc, coorte_r), ("participacoes_ramo", dp, coorte_r)):
        G[nome_] = {f"{grav[a]}x{grav[b]}": sim(vec[a][coorte], vec[b][coorte]) for a, b in ((2, 3), (2, 4), (3, 4))}
        G[nome_]["coorte"] = int(coorte.sum())
    res["G01_G04"] = G
    # G05: semelhança temporal em janelas de 10 s, Kolodin × Coleman, mesma posição × posições trocadas
    W = 10.0; nw = int(184 // W)
    def janelas(a):
        sel = (ft >= ini[a]) & (ft < ini[a] + 184); k = ((ft[sel] - ini[a]) // W).astype(int); M = np.zeros((nw, nU))
        np.add.at(M, (np.minimum(k, nw - 1), fu[sel]), 1); return M
    def cosm(A, B): return float(np.sum(A * B) / max(1e-300, np.linalg.norm(A) * np.linalg.norm(B)))
    Mk, Mc, Mx = janelas(2), janelas(3), janelas(4)
    mesma = np.mean([cosm(Mk[i], Mc[i]) for i in range(nw)]); trocada = np.mean([cosm(Mk[i], Mc[j]) for i in range(nw) for j in range(nw) if i != j])
    chac = np.mean([cosm(Mk[i], Mx[j]) for i in range(nw) for j in range(nw)])
    res["G05"] = dict(janela_s=W, kolodin_x_coleman_mesma_posicao=float(mesma), kolodin_x_coleman_posicoes_diferentes=float(trocada),
                      kolodin_x_chaconne_todas=float(chac), nota="sem alinhamento musical: as gravações têm andamentos diferentes")
    gym = du[2] + du[3]; cha = du[4]; tot = gym + cha; ativo = tot > 0
    idx = np.where(ativo, (cha / 1.0 - gym / 2.0) / np.maximum(1e-9, cha / 1.0 + gym / 2.0), np.nan)
    res["G06_G08"] = dict(uints_ativas_volta_ou_chaconne=int(ativo.sum()), so_volta=int(((gym > 0) & (cha == 0)).sum()), so_chaconne=int(((cha > 0) & (gym == 0)).sum()),
                          ambas=int(((cha > 0) & (gym > 0)).sum()), indice_chaconne_menos_volta=q(idx[ativo]),
                          extensao_bandas_so_volta=q(spU[(gym > 0) & (cha == 0)]), extensao_bandas_so_chaconne=q(spU[(cha > 0) & (gym == 0)]),
                          extensao_bandas_ambas=q(spU[(cha > 0) & (gym > 0)]),
                          ramos_percorridos_volta=int(((dc[2] + dc[3]) > 0).sum()), ramos_percorridos_chaconne=int((dc[4] > 0).sum()),
                          ramos_percorridos_ambas=int((((dc[2] + dc[3]) > 0) & (dc[4] > 0)).sum()),
                          nota="índice = (Chaconne − média da volta) / soma, por Uint; não corrige pela carga de entrada (ver I06)")
    # máscaras de bandas por Uint (todas as aferências: todos os pares que apontam para ela)
    bmask_all = bmask.copy()
    for i in np.argsort(pt, kind="stable"):
        bmask_all[p_u[i]] |= bmask[p_a[i]] | bmask[p_b[i]]
    res["_bmask_primeiro"] = None
    # G11 territórios virgens
    vir = {}
    for a in range(NA):
        ja = set(eu_u[ut < ini[a]].tolist()); novas_a = np.flatnonzero(ap_u == a)
        tv = [eu_u[u] for u in novas_a if eu_u[u] not in ja]
        i_cri = criador[novas_a]; tipo_n = tipo[i_cri]
        acess = np.bincount(pu[tr[a] >= trp], minlength=NU) >= 2
        vir[grav[a]] = dict(novas=int(len(novas_a)), em_virgem=int(len(tv)), territorios_virgens_ocupados=int(len(set(tv))),
                            virgens_no_inicio=int(NU - len(ja)), virgens_acessiveis_no_fim=int((acess & ~np.isin(np.arange(NU), list(ja))).sum()),
                            tipo_par_das_novas=np.bincount(tipo_n, minlength=3).tolist(),
                            tipo_par_das_novas_em_virgem=np.bincount(tipo[criador[[u for u in novas_a if eu_u[u] not in ja]]], minlength=3).tolist() if len(tv) else [0, 0, 0])
    res["G11"] = vir
    res["_interno"] = dict(bmask=bmask, bmask_all=bmask_all, ut=ut, r_born=r_born, r_src=r_src, dc=dc, du=du, ini=ini, N=N, banda=banda, spU=spU, gu=gu, tipo=tipo, ap_u=ap_u)
    # ---------------- I01: decomposição mecânica do reuso ----------------
    res["I01"] = [dict(passagens=int(dc[a].sum()), por_antigos=int(dc[a][velho_r[a]].sum()), por_habilitados_na_ap=int(dc[a][~velho_r[a]].sum()),
                       ramos_habilitados_na_ap=int(((r_born >= ini[a]) & (r_born <= fim[a])).sum()), ramos_antigos=int(velho_r[a].sum())) for a in range(NA)]
    res["contadores_por_ap"] = c_ap
    return res


def main(bracos):
    OUT.mkdir(exist_ok=True); tudo = {}
    for b in bracos:
        r = braco(b); interno = r.pop("_interno"); r.pop("_bmask_primeiro", None)
        np.savez_compressed(OUT / f"retro-{b}-interno.npz", **{k: v for k, v in interno.items() if isinstance(v, np.ndarray)},
                            **{f"dc{a}": v for a, v in enumerate(interno["dc"])}, **{f"du{a}": v for a, v in enumerate(interno["du"])})
        (OUT / f"retro-{b}.json").write_text(json.dumps(r, ensure_ascii=False, indent=1, default=lambda o: o.tolist() if hasattr(o, "tolist") else str(o)))
        print(b, "ok", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
