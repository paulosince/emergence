"""V0.19 — análises adicionais AC01–AC10 da rodada principal (pedido do responsável, 29/11). SÓ LEITURA: lê os npz/pkl gravados
pela rodada (motor/dados/principal-*), os internos de retro.py e a entrada recalculada por entrada.py. Não importa nem roda o motor.
A AC11 está em ac11.py. Resultado em analise/dados/ac-<braço>.json.
Uso: python ac.py <braço> [<braço> ...]"""
import sys, json, pickle, pathlib
import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components
from scipy.stats import spearmanr, mannwhitneyu

AQUI = pathlib.Path(__file__).resolve().parent; DADOS = AQUI.parent / "motor" / "dados"; OUT = AQUI / "dados"
FORCA0, GANHO, FRAC_PUN, MAXM, MAXVAR, PASSO = 1.5 / 4.6, 0.0065, 1.0 / 60.0, 32, 8, 12
CUBO_S = 0.02e-3 / 0.3; J_LENTA, J_RAPIDA, LIMIAR = 0.9e-3, 0.3e-3, 1.5
ARQ_ENTRADA = {"alciatore": "alciatore", "baiocchi": "baiocchi", "kolodin": "kolodin", "coleman": "coleman", "bach-chaconne-goldstein": "bach-chaconne-goldstein"}


def q(a, ps=(5, 25, 50, 75, 95)):
    a = np.asarray(a, float); a = a[np.isfinite(a)]
    return None if a.size == 0 else {f"p{p}": float(np.percentile(a, p)) for p in ps} | {"media": float(a.mean()), "n": int(a.size)}


def cos(a, b):
    a = np.asarray(a, float); b = np.asarray(b, float); return float(a.dot(b) / max(1e-300, np.linalg.norm(a) * np.linalg.norm(b)))


def jac(a, b):
    A, B = np.asarray(a) > 0, np.asarray(b) > 0; return float((A & B).sum() / max(1, (A | B).sum()))


def bits(m):
    return [b for b in range(64) if (int(m) >> b) & 1]


def span(m):
    bs = bits(m); return (max(bs) - min(bs)) if bs else -1


def carregar(nome):
    d = np.load(DADOS / f"principal-{nome}-esq.npz"); st = pickle.load(open(DADOS / f"principal-{nome}-estado-esq.pkl", "rb"))
    it = np.load(OUT / f"retro-{nome}-interno.npz")
    R = json.loads(str(d["resumo"])); NA = len(R); N = int(d["N"]); nU = len(d["ex"]); nr = len(d["r_src"]); npar = len(d["p_a"])
    ini = np.array([r["inicio"] for r in R]); fim = ini + np.array([r["dur"] for r in R]) + 0.2
    grav = [r["gravacao"].replace("satie-gymnopedie1-", "") for r in R]
    X = dict(d=d, st=st, it=it, R=R, NA=NA, N=N, nU=nU, nr=nr, npar=npar, ini=ini, fim=fim, grav=grav)
    X["p"] = dict(zip(["p_a", "p_b", "p_u", "p_cnt", "p_dmin", "p_dmax", "p_r0", "p_r1", "p_nv", "p_vr"], st["p_"]))
    X["r"] = dict(zip(["r_src", "r_dst", "r_len", "r_atr", "r_f", "r_ok", "r_part", "r_sem", "r_head", "r_next", "r_born", "a_head", "a_next"], st["r_"]))
    X["u"] = dict(zip(["ring_t", "ring_a", "ring_r", "ring_i", "u_rn", "u_refr", "u_pend", "u_last", "u_q", "u_s", "u_qt", "u_nin"], st["u_"]))
    acum = lambda k, n: [np.zeros(n, np.int64)] + [np.pad(d[f"ap{a + 1}_{k}"], (0, n - len(d[f"ap{a + 1}_{k}"]))) for a in range(NA)]
    X["rch_ac"] = acum("rch", nr); X["part_ac"] = acum("r_part", nr); X["nin_ac"] = acum("u_nin", nU)
    X["dc"] = [X["rch_ac"][a + 1] - X["rch_ac"][a] for a in range(NA)]; X["dp"] = [X["part_ac"][a + 1] - X["part_ac"][a] for a in range(NA)]
    X["du"] = [X["nin_ac"][a + 1] - X["nin_ac"][a] for a in range(NA)]
    X["tr"] = np.stack([d[f"ap{a + 1}_tr"] for a in range(NA)]); X["trp"] = int(d["tr_passos"])
    X["ut"] = d["log_u"][:, 0]; X["pt"] = d["p_t"]
    pa, pu, pt = X["p"]["p_a"][:npar], X["p"]["p_u"][:npar], X["pt"]
    criador = np.full(nU, -1, np.int64)
    for i in np.argsort(pt, kind="stable"):
        if criador[pu[i] - N] < 0: criador[pu[i] - N] = i
    X["criador"] = criador
    eu = st["S"]["eu"]; X["eu"] = eu; X["eu_u"] = eu[N:N + nU]
    X["bmask"] = it["bmask"]; X["spU"] = it["spU"]; X["gu"] = it["gu"]; X["ap_u"] = it["ap_u"]; X["tipo"] = it["tipo"]
    X["habil"] = X["r"]["r_ok"][:nr] == 1
    rb = X["r"]["r_born"][:nr]; X["ap_r"] = np.where(rb >= 0, np.searchsorted(ini, rb, side="right") - 1, -1)
    lf = d["log_f"]; X["ft32"] = lf[:, 0]; X["fu"] = lf[:, 1].astype(np.int64)
    cl = json.loads((DADOS / "principal-medidas.json").read_text())["bandas"]
    X["mc"] = sum(1 << b for b in cl["comuns"]); X["me"] = sum(1 << b for b in cl["exclusivas_da_primeira"])
    return X


# ------------------------------------------------------------------ medidas pré-registradas, com exclusão opcional
def medidas(X, excl_r=None, excl_u=None, mascara_fonte=None):
    """P1/P2a (fração das passagens por ramos antigos), P2b (comuns × exclusivos) e P2c (virgens), como medida_principal.py.
    excl_r / excl_u: ramos e Uints removidos da contagem. mascara_fonte: bandas da origem de cada entidade (padrão: constitutiva)."""
    N, nr, nU, R = X["N"], X["nr"], X["nU"], X["R"]; rb = X["r"]["r_born"][:nr]; src = X["r"]["r_src"][:nr].astype(np.int64)
    er = np.zeros(nr, bool) if excl_r is None else excl_r; eu_ = np.zeros(nU, bool) if excl_u is None else excl_u
    frac = []
    for a, r in enumerate(R):
        ok = ~er; ant = (rb >= 0) & (rb < r["inicio"]) & ok; tot = int(X["dc"][a][ok].sum())
        frac.append(float(X["dc"][a][ant].sum() / max(1, tot)))
    bm = X["bmask"] if mascara_fonte is None else mascara_fonte
    dif = 4; antes = (rb >= 0) & (rb < R[dif]["inicio"]) & ~er; usado = X["dc"][dif] > 0
    m = bm[src].astype(np.uint64); mc, me = np.uint64(X["mc"]), np.uint64(X["me"])
    com = antes & (m != 0) & ((m & ~mc) == 0); exc = antes & (m != 0) & ((m & ~me) == 0) & ~com; mis = antes & ~com & ~exc
    fr = lambda s: dict(ramos=int(s.sum()), usados=int((s & usado).sum()), fracao=float((s & usado).sum() / max(1, s.sum())))
    b = dict(comuns=fr(com), exclusivos=fr(exc), mistos=fr(mis))
    ut, eu = X["ut"], X["eu_u"]
    def virg(aps):
        nov = tot = 0
        for a in aps:
            ja = set(eu[ut < R[a]["inicio"]].tolist()); novas = np.flatnonzero((ut >= R[a]["inicio"]) & (ut <= R[a]["inicio"] + R[a]["dur"] + 0.2) & ~eu_)
            tot += len(novas); nov += sum(1 for u in novas if eu[u] not in ja)
        return dict(novas=tot, virgem=nov, fracao=nov / max(1, tot))
    return dict(P1_P2a_por_ap=frac, P2b=b, P2c=dict(diferente=virg([4]), volta=virg([2, 3])))


# ------------------------------------------------------------------ AC01: regras de distinção, avaliadas nos anéis finais
def ac01(X):
    N, nU = X["N"], X["nU"]; U = X["u"]; src = X["r"]["r_src"]
    cont = dict(janelas_acima_do_limiar_codigo=0, passam_regra_B=0, passam_fontes_distintas_09_11=0, passam_D17_D17a=0,
                uma_so_emissao=0, uma_so_origem=0, varias_emissoes_mesma_origem_somente=0)
    for u in range(nU):
        n = min(int(U["u_rn"][N + u]), 64)
        if n < 2: continue
        t_ = U["ring_t"][u, :n]; a_ = U["ring_a"][u, :n]; rr = U["ring_r"][u, :n]; ii = U["ring_i"][u, :n]; o = np.argsort(t_)
        t_, a_, rr, ii = t_[o], a_[o], rr[o], ii[o]; so = src[rr]
        DT = t_[:, None] - t_[None, :]; WW = (DT >= 0) & (DT <= J_LENTA); FF = np.where(DT <= J_RAPIDA, 1.0, 0.5)
        V = (WW * FF * a_[None, :]).sum(1)
        for j in np.flatnonzero(V >= LIMIAR):
            w = WW[j]; fat = FF[j]
            cont["janelas_acima_do_limiar_codigo"] += 1
            idx = np.flatnonzero(w); origens = so[idx]; chaves = set(zip(origens.tolist(), ii[idx].tolist()))
            n_or = len(set(origens.tolist())); n_em = len(set(ii[idx].tolist()))
            cont["uma_so_emissao"] += int(n_em == 1); cont["uma_so_origem"] += int(n_or == 1)
            cont["varias_emissoes_mesma_origem_somente"] += int(n_or == 1 and n_em > 1)
            cont["passam_regra_B"] += int(len(chaves) >= 2)
            cont["passam_fontes_distintas_09_11"] += int(n_or >= 2)
            # D17/D17a: por origem, só a chegada mais recente conta; ≥ 2 origens
            ult = {}
            for k in idx: ult[int(so[k])] = k      # idx está em ordem de tempo
            v2 = float(sum(a_[k] * fat[k] for k in ult.values()))
            cont["passam_D17_D17a"] += int(len(ult) >= 2 and v2 >= LIMIAR)
    cont["nota"] = "anéis finais (≤ 64 chegadas por Uint, estado ao fim da Chaconne), janelas recalculadas sem refratariedade: estimativa, não o registro das integrações"
    return cont


# ------------------------------------------------------------------ AC02: exposição às atribuições incorretas de origem
def ac02(X):
    N, nU, nr, npar = X["N"], X["nU"], X["nr"], X["npar"]; st = X["st"]; mem, nmem = st["mem"], st["nmem"]
    P = X["p"]; pa, pb, pu = P["p_a"][:npar], P["p_b"][:npar], P["p_u"][:npar]; pt = X["pt"]
    membro = np.zeros(N + nU, bool)
    for Ut in range(len(nmem)):
        m_ = mem[Ut, :nmem[Ut]]; membro[m_[m_ >= 0]] = True
    fora = np.flatnonzero(~membro[N:N + nU])
    if len(fora) == 0:
        return dict(uints_fora=0, nota="sem Uints fora do registro do território: nenhuma atribuição incorreta possível"), None, None
    eu = X["eu"]; terr_fora = eu[N + fora]
    sel = np.isin(X["fu"], fora); kt = X["ft32"][sel]; kU = eu[N + X["fu"][sel]]
    chave = lambda U_, t32: U_.astype(np.int64) * (1 << 32) + np.asarray(t32, np.float32).view(np.uint32).astype(np.int64)
    K = np.unique(chave(kU, kt)); t_primeiro = {}
    for U_, t_ in zip(kU, kt.astype(np.float64)): t_primeiro[int(U_)] = min(t_primeiro.get(int(U_), np.inf), t_)
    terr_p = eu[pa]; mem0 = mem[terr_p, 0]; com_fora = np.isin(terr_p, np.unique(terr_fora))
    cand = com_fora & ((pa == mem0) | (pb == mem0)); ctrl = com_fora & ~cand
    tp = np.array([t_primeiro.get(int(U_), np.inf) for U_ in terr_p])
    casa = lambda U_, t_: np.isin(chave(U_, np.asarray(t_, np.float64).astype(np.float32)), K)
    nulo = lambda U_, t_: float(np.mean([casa(U_, t_ + dd).mean() for dd in (-0.2, -0.1, -0.05, 0.05, 0.1, 0.2)]))
    cria = casa(terr_p, pt)
    res = dict(uints_fora=int(len(fora)), territorios_com_fora=int(len(np.unique(terr_fora))), disparos_das_fora=int(sel.sum()),
               pares_no_territorio_com_fora=int(com_fora.sum()), pares_candidatos_membro0=int(cand.sum()),
               pares_candidatos_ativos_depois_da_1a_fora=int((cand & (pt >= tp)).sum()),
               criacao_no_instante_de_disparo_de_fora=dict(candidatos=int((cria & cand).sum()), controles=int((cria & ctrl).sum()),
                                                           taxa_nula_candidatos=nulo(terr_p[cand], pt[cand]) if cand.any() else None))
    # passos: amostra sem viés das coincidências (registrados a cada 12, enquanto o ramo não funciona)
    ramo_par = {}
    for i in range(npar):
        for rr in [P["p_r0"][i], P["p_r1"][i]] + list(P["p_vr"][i, :P["p_nv"][i]]): ramo_par.setdefault(int(rr), []).append(i)
    rc = np.zeros(nr, np.int8)         # 1 candidato, 2 controle
    for rr, ps in ramo_par.items():
        if any(cand[i] for i in ps): rc[rr] = 1
        elif all(ctrl[i] for i in ps): rc[rr] = 2
    ls = X["d"]["log_s"]; lr = ls[:, 1].astype(np.int64); lt = ls[:, 0]; Ur = eu[X["r"]["r_src"][lr]]
    passos = {}
    for k, nome in ((1, "candidatos"), (2, "controles")):
        s = rc[lr] == k; ev = np.unique(np.c_[Ur[s], lt[s]], axis=0) if s.any() else np.zeros((0, 2))
        if len(ev) == 0: passos[nome] = None; continue
        m_ = casa(ev[:, 0].astype(np.int64), ev[:, 1])
        passos[nome] = dict(eventos=int(len(ev)), no_instante_de_fora=int(m_.sum()), fracao=float(m_.mean()),
                            taxa_nula=nulo(ev[:, 0].astype(np.int64), ev[:, 1]))
    res["passos_de_crescimento"] = passos
    rb = X["r"]["r_born"][:nr]; hab = rb >= 0
    hb = casa(eu[X["r"]["r_src"][:nr]], rb)
    res["habilitacoes_no_instante_de_fora"] = dict(candidatos=int((hb & hab & (rc == 1)).sum()), de=int((hab & (rc == 1)).sum()),
                                                  controles=int((hb & hab & (rc == 2)).sum()), de_controles=int((hab & (rc == 2)).sum()))
    # conjunto exposto identificado: pares com criação, passo ou habilitação no instante de disparo de uma Uint fora
    s1 = rc[lr] == 1; m1 = np.zeros(len(lr), bool); m1[s1] = casa(Ur[s1], lt[s1])
    ram_exp = np.zeros(nr, bool); ram_exp[np.unique(lr[m1])] = True; ram_exp |= hb & hab & (rc == 1)
    par_id = cria & cand
    for rr in np.flatnonzero(ram_exp):
        for i in ramo_par.get(int(rr), []):
            if cand[i]: par_id[i] = True
    def fechar(pares):
        ramos = np.zeros(nr, bool)
        for i in np.flatnonzero(pares):
            ramos[[P["p_r0"][i], P["p_r1"][i]]] = True; ramos[P["p_vr"][i, :P["p_nv"][i]]] = True
        uex = np.zeros(nU, bool); cr = X["criador"]
        for u in np.argsort(X["ut"], kind="stable"):
            i = cr[u]
            if i < 0: continue
            if pares[i] or (pa[i] >= N and uex[pa[i] - N]) or (pb[i] >= N and uex[pb[i] - N]): uex[u] = True
        rs, rd = X["r"]["r_src"][:nr], X["r"]["r_dst"][:nr]
        ramos |= ((rs >= N) & uex[np.clip(rs - N, 0, nU - 1)]) | uex[rd - N]
        return ramos, uex
    saida = {}
    for nome, pares in (("identificado", par_id), ("potencial", cand)):
        ramos, uex = fechar(pares)
        por_ap = [dict(passagens=float(X["dc"][a][ramos].sum() / max(1, X["dc"][a].sum())), participacoes=float(X["dp"][a][ramos].sum() / max(1, X["dp"][a].sum())),
                       disparos=float(X["du"][a][uex].sum() / max(1, X["du"][a].sum()))) for a in range(X["NA"])]
        saida[nome] = dict(pares=int(pares.sum()), ramos=int(ramos.sum()), ramos_habilitados=int((ramos & X["habil"]).sum()), uints=int(uex.sum()),
                           uints_criadas_por_par_exposto=int(pares[X["criador"][X["criador"] >= 0]].sum()),
                           parcela_por_ap=por_ap, medidas_sem_eles=medidas(X, ramos, uex))
    saida["medidas_completas"] = medidas(X)
    res["conjuntos"] = saida
    return res, par_id, cand


# ------------------------------------------------------------------ AC03: variantes não habilitadas (teto e supressão)
def ac03(X):
    P, Rr = X["p"], X["r"]; npar, nr = X["npar"], X["nr"]
    nv = P["p_nv"][:npar]; cnt = P["p_cnt"][:npar]; r0, r1 = P["p_r0"][:npar], P["p_r1"][:npar]
    supr = (Rr["r_part"][r0] > 0) | (Rr["r_part"][r1] > 0); base_ok = (Rr["r_ok"][r0] == 1) & (Rr["r_ok"][r1] == 1)
    ls = X["d"]["log_s"]; mx = np.zeros(nr, np.int64); np.maximum.at(mx, ls[:, 1].astype(np.int64), ls[:, 2].astype(np.int64))
    cat = {}
    linhas = []
    for i in np.flatnonzero(nv > 0):
        for v in P["p_vr"][i, :nv[i]]:
            linhas.append((i, int(v)))
    L = np.array(linhas); pi_, v_ = L[:, 0], L[:, 1]
    ok = Rr["r_ok"][v_] == 1; Lv = Rr["r_len"][v_]; bastaria = cnt[pi_] >= PASSO * Lv
    teto = nv[pi_] >= MAXVAR; sp = supr[pi_]
    for nome, s in (("todas", np.ones(len(v_), bool)), ("par_no_teto", teto), ("par_suprimido", sp), ("teto_e_suprimido", teto & sp),
                    ("so_teto", teto & ~sp), ("so_suprimido", sp & ~teto), ("nenhum_portao_fechado", ~teto & ~sp)):
        nh = s & ~ok
        cat[nome] = dict(variantes=int(s.sum()), habilitadas=int((s & ok).sum()), nao_habilitadas=int(nh.sum()),
                         nao_habilitadas_com_contagem_suficiente=int((nh & bastaria).sum()),
                         nao_habilitadas_cujo_passo_chegou_a_Uint=int((nh & (mx[v_] >= Lv)).sum()),
                         excesso_de_contagem_sobre_12xL=q((cnt[pi_] - PASSO * Lv)[nh & bastaria]))
    consist = int((~teto & ~sp & base_ok[pi_] & ~ok & bastaria).sum())
    jlo = np.round(P["p_dmin"][:npar] / CUBO_S).astype(int); jhi = np.round(P["p_dmax"][:npar] / CUBO_S).astype(int)
    possiveis = np.maximum(0, jhi - jlo + 1 - ((jlo <= 0) & (jhi >= 0)))
    # passagens/participações perdidas não são mensuráveis (o ramo não funcionou); mede-se o potencial pelo par
    return dict(por_portao=cat, inconsistentes_portao_aberto_com_contagem_suficiente=consist,
                pares_no_teto=int((nv >= MAXVAR).sum()), pares_com_variantes=int((nv > 0).sum()),
                diferencas_possiveis_no_fim_nos_pares_no_teto=q(possiveis[nv >= MAXVAR]),
                variantes_nao_criadas_pelo_teto_limite_superior=int(np.maximum(0, possiveis - nv)[nv >= MAXVAR].sum()),
                nota="supressão = algum ramo-base com participação > 0 no fim (é monotônica: uma vez fechada, fica fechada). 'Cujo passo chegou à Uint' = o registro de crescimento chegou a L (o passo continua sendo registrado fora do portão).")


def exposicao_som(X, t0):
    """segundos de som (apresentações) desde t0 até o fim da rodada."""
    s = np.zeros_like(t0, dtype=float)
    for a in range(X["NA"]): s += np.clip(X["fim"][a] - np.maximum(t0, X["ini"][a]), 0, None)
    return s


# ------------------------------------------------------------------ AC04: ramos-base × variantes com denominadores equivalentes
def ac04(X):
    Rr = X["r"]; nr = X["nr"]; h = X["habil"]; sem = Rr["r_sem"][:nr]; rch = X["d"]["ap5_rch"]; rch = np.pad(rch, (0, nr - len(rch)))
    part = Rr["r_part"][:nr]; rb = Rr["r_born"][:nr]; ex = exposicao_som(X, np.where(rb >= 0, rb, np.inf)); N = X["N"]
    res = {}
    for nome, s in (("base", h & (sem == 0)), ("variante", h & (sem == 1))):
        res[nome] = dict(n=int(s.sum()), participacoes_por_passagem=q(part[s] / np.maximum(1, rch[s])),
                         passagens_por_s_de_som=q(rch[s] / np.maximum(1e-9, ex[s])), participacoes_por_s_de_som=q(part[s] / np.maximum(1e-9, ex[s])),
                         fracao_que_participa=float((part[s] > 0).mean()) if s.any() else None,
                         soma_participacoes_sobre_soma_passagens=float(part[s].sum() / max(1, rch[s].sum())))
    # por coorte de habilitação
    res["por_coorte"] = {X["grav"][a]: {nm: (lambda s: dict(n=int(s.sum()), part_por_passagem=float(part[s].sum() / max(1, rch[s].sum())),
                                                           fracao_participa=float((part[s] > 0).mean()) if s.any() else None))(h & (sem == k) & (X["ap_r"] == a))
                                        for nm, k in (("base", 0), ("variante", 1))} for a in range(X["NA"])}
    # pareado: no mesmo par e da mesma origem, variante habilitada × ramo-base habilitado
    P = X["p"]; dif = []; dif_p = []
    for i in np.flatnonzero(P["p_nv"][:X["npar"]] > 0):
        for v in P["p_vr"][i, :P["p_nv"][i]]:
            if not h[v]: continue
            b = P["p_r0"][i] if Rr["r_src"][v] == P["p_a"][i] else P["p_r1"][i]
            if not h[b]: continue
            pv = part[v] / max(1, rch[v]); pb_ = part[b] / max(1, rch[b]); dif.append(pv - pb_); dif_p.append((part[v] > 0, part[b] > 0))
    dif = np.array(dif); dp_ = np.array(dif_p) if dif_p else np.zeros((0, 2), bool)
    res["pareado_mesmo_par_mesma_origem"] = dict(n=int(len(dif)), diferenca_part_por_passagem_variante_menos_base=q(dif),
                                                variante_maior=int((dif > 0).sum()), base_maior=int((dif < 0).sum()), iguais=int((dif == 0).sum()),
                                                so_variante_participa=int((dp_[:, 0] & ~dp_[:, 1]).sum()) if len(dp_) else 0,
                                                so_base_participa=int((~dp_[:, 0] & dp_[:, 1]).sum()) if len(dp_) else 0)
    res["por_tipo_de_origem"] = {f"{nm}_origem_{o}": dict(n=int(s.sum()), part_por_passagem=float(part[s].sum() / max(1, rch[s].sum())))
                                 for nm, k in (("base", 0), ("variante", 1)) for o, so in (("chegada", Rr["r_src"][:nr] < N), ("uint", Rr["r_src"][:nr] >= N))
                                 for s in [h & (sem == k) & so]}
    return res


# ------------------------------------------------------------------ AC05: força, idade, participação e punição por coortes
def ac05(X):
    Rr = X["r"]; nr = X["nr"]; h = X["habil"]; f = Rr["r_f"][:nr]; p = Rr["r_part"][:nr].astype(float); sem = Rr["r_sem"][:nr]
    rch = np.pad(X["d"]["ap5_rch"], (0, nr - len(X["d"]["ap5_rch"]))); rb = Rr["r_born"][:nr]; idade = X["fim"][-1] - rb
    esperado = FORCA0 + GANHO * p; deficit = esperado - f; lg = np.log(60.0 / 59.0)
    k_min = np.log(np.maximum(esperado, 1e-12) / np.maximum(f, 1e-12)) / lg                 # punições todas depois das promoções
    resto = f - GANHO * p; k_max = np.where(resto > 0, np.log(FORCA0 / np.maximum(resto, 1e-300)) / lg, np.inf)   # todas antes
    pun_tot = [c["punições"] for c in (r["contadores"] for r in X["R"])]
    res = dict(punicoes_registradas_por_ap=pun_tot, punicoes_total=int(sum(pun_tot)),
               limite_inferior_de_punicoes_somado=float(k_min[h].sum()),
               ramos_sem_limite_superior=int((h & ~np.isfinite(k_max)).sum()),
               limite_superior_somado_so_onde_existe=float(k_max[h & np.isfinite(k_max)].sum()),
               nunca_habilitados_com_deficit=int((~h & (deficit > 1e-12)).sum()))
    coortes = {}
    for a in range(X["NA"]):
        for nm, k in (("base", 0), ("variante", 1)):
            s = h & (X["ap_r"] == a) & (sem == k)
            if not s.any(): continue
            coortes[f"{X['grav'][a]}_{nm}"] = dict(n=int(s.sum()), forca=q(f[s]), participacoes=q(p[s]), passagens=q(rch[s]), idade_s=q(idade[s]),
                                                  deficit_por_punicao=q(deficit[s]), fracao_punida=float((deficit[s] > 1e-12).mean()),
                                                  punicoes_estimadas_min=q(k_min[s]), part_por_passagem=float(p[s].sum() / max(1, rch[s].sum())),
                                                  abaixo_da_forca_inicial=float((f[s] < FORCA0 - 1e-12).mean()))
    res["coortes_por_ap_de_habilitacao"] = coortes
    res["spearman_habilitados"] = {k: float(spearmanr(x[h], y[h])[0]) for k, (x, y) in
                                   {"idade_x_forca": (idade, f), "idade_x_participacoes": (idade, p), "idade_x_deficit": (idade, deficit),
                                    "participacoes_x_deficit": (p, deficit), "passagens_x_deficit": (rch, deficit)}.items()}
    res["nota"] = ("punição multiplicativa (força × 59/60) e promoção aditiva (+0,0065); a ordem não foi registrada, então o número de "
                   "punições por ramo só tem limites: mínimo se todas vieram depois das promoções, máximo se todas vieram antes")
    return res


# ------------------------------------------------------------------ AC06: ancestralidade, aferências atuais e integração funcional
def propagar(X, ativos):
    """bandas por Uint pelas fontes dos ramos 'ativos' que chegam nela, recursivamente (ponto fixo). Chegadas: a própria banda."""
    N, nU = X["N"], X["nU"]; rs = X["r"]["r_src"][:X["nr"]].astype(np.int64); rd = X["r"]["r_dst"][:X["nr"]].astype(np.int64)
    m = np.zeros(N + nU, np.uint64); m[:N] = X["bmask"][:N]; s = np.flatnonzero(ativos)
    for _ in range(200):
        nov = m.copy(); np.bitwise_or.at(nov, rd[s], m[rs[s]])
        if np.array_equal(nov, m): break
        m = nov
    return m


def ac06(X):
    N, nU, nr = X["N"], X["nU"], X["nr"]; rb = X["r"]["r_born"][:nr]; ini4 = X["ini"][4]
    p4 = X["part_ac"][4]; const = X["bmask"]
    cls = dict(constitutiva=const, aferente_antes_da_chaconne=propagar(X, (rb >= 0) & (rb < ini4)), funcional_antes_da_chaconne=propagar(X, p4 > 0),
               aferente_no_fim=propagar(X, rb >= 0), funcional_no_fim=propagar(X, X["r"]["r_part"][:nr] > 0))
    res = {}
    sp = {k: np.array([span(x) for x in v[N:]]) for k, v in cls.items()}
    for k in cls:
        res[k] = dict(sem_banda=int((sp[k] < 0).sum()), monobanda=int((sp[k] == 0).sum()), multibanda=int((sp[k] > 0).sum()), extensao=q(sp[k][sp[k] >= 0]))
    def concord(a, b):
        A, B = cls[a][N:], cls[b][N:]; ok = (A != 0) & (B != 0)
        ig = (A == B) & ok; inter = np.array([bin(int(x)).count("1") for x in (A & B)[ok]]); uni = np.array([bin(int(x)).count("1") for x in (A | B)[ok]])
        return dict(com_as_duas=int(ok.sum()), mascaras_iguais=int(ig.sum()), jaccard_medio=float((inter / np.maximum(1, uni)).mean()) if ok.any() else None,
                    mono_em_a_multi_em_b=int(((sp[a] == 0) & (sp[b] > 0)).sum()), multi_em_a_mono_em_b=int(((sp[a] > 0) & (sp[b] == 0)).sum()))
    res["concordancia"] = {f"{a}_x_{b}": concord(a, b) for a, b in (("constitutiva", "aferente_antes_da_chaconne"), ("constitutiva", "funcional_antes_da_chaconne"),
                                                                      ("aferente_antes_da_chaconne", "funcional_antes_da_chaconne"), ("constitutiva", "funcional_no_fim"))}
    res["P2b_por_classificacao_da_origem"] = {k: medidas(X, mascara_fonte=cls[k])["P2b"] for k in ("constitutiva", "aferente_antes_da_chaconne", "funcional_antes_da_chaconne")}
    res["nota"] = ("P2b refeita só para leitura (o critério pré-registrado usa a constitutiva). As versões 'antes da Chaconne' usam ramos habilitados / "
                   "participações acumuladas até o fim da Coleman, para não usar a própria obra diferente na classificação.")
    return res, cls


# ------------------------------------------------------------------ AC07: Uints monobanda × multibanda, controlando idade e oportunidade
def ac07(X, cls):
    N, nU, nr = X["N"], X["nU"], X["nr"]; rd = X["r"]["r_dst"][:nr].astype(np.int64) - N; rb = X["r"]["r_born"][:nr]
    res = {}
    for nome in ("constitutiva", "funcional_antes_da_chaconne"):
        sp = np.array([span(x) for x in cls[nome][N:]]); mono, multi = sp == 0, sp > 0
        por_ap = {}
        for a in range(1, X["NA"]):
            viva = X["ut"] < X["ini"][a]; ok_r = (rb >= 0) & (rb < X["ini"][a])
            grau = np.bincount(rd[ok_r], minlength=nU); aff = np.bincount(rd, weights=X["dc"][a].astype(float), minlength=nU)
            dur = X["R"][a]["dur"]; fz = X["du"][a] / dur
            linhas = {}
            for gnome, gs in (("grau_1", grau == 1), ("grau_2", grau == 2), ("grau_3_4", (grau >= 3) & (grau <= 4)), ("grau_5_8", (grau >= 5) & (grau <= 8)), ("grau_9+", grau >= 9)):
                for cnome, cs in (("criadas_alciatore", X["ap_u"] == 0), ("criadas_depois", X["ap_u"] >= 1)):
                    s = viva & gs & cs; a_, b_ = s & mono, s & multi
                    if a_.sum() < 5 or b_.sum() < 5: continue
                    da = X["du"][a][a_] / np.maximum(1, aff[a_]); db = X["du"][a][b_] / np.maximum(1, aff[b_])
                    linhas[f"{gnome}|{cnome}"] = dict(mono=int(a_.sum()), multi=int(b_.sum()),
                                                      disparos_por_s_mono=float(fz[a_].mean()), disparos_por_s_multi=float(fz[b_].mean()),
                                                      disparos_por_passagem_aferente_mono=float(X["du"][a][a_].sum() / max(1, aff[a_].sum())),
                                                      disparos_por_passagem_aferente_multi=float(X["du"][a][b_].sum() / max(1, aff[b_].sum())),
                                                      fracao_que_dispara_mono=float((X["du"][a][a_] > 0).mean()), fracao_que_dispara_multi=float((X["du"][a][b_] > 0).mean()),
                                                      mann_whitney_p_disparos_por_passagem=float(mannwhitneyu(da, db).pvalue))
            por_ap[X["grav"][a]] = linhas
        res[nome] = dict(monobanda=int(mono.sum()), multibanda=int(multi.sum()), por_apresentacao=por_ap)
    res["nota"] = "Uints vivas no início da apresentação; grau = ramos habilitados que chegam nela até o início; 'passagem aferente' = chegadas por esses ramos na apresentação"
    return res


# ------------------------------------------------------------------ AC08: componentes recorrentes
def ac08(X):
    N, nU, nr = X["N"], X["nU"], X["nr"]; Rr = X["r"]; h = X["habil"]; rs = Rr["r_src"][:nr].astype(np.int64); rd = Rr["r_dst"][:nr].astype(np.int64)
    mU = h & (rs >= N)
    G = csr_matrix((np.ones(mU.sum()), (rs[mU] - N, rd[mU] - N)), shape=(nU, nU))
    ncc, lab = connected_components(G, directed=True, connection="strong"); tam = np.bincount(lab); cic = tam[lab] > 1
    lsr = lab[np.clip(rs - N, 0, nU - 1)]; ldr = lab[np.clip(rd - N, 0, nU - 1)]; e_c = mU & (lsr == ldr) & (tam[lsr] > 1)
    comps = np.flatnonzero(tam > 1); rb = Rr["r_born"][:nr]; ut = X["ut"]
    P = X["p"]; npar = X["npar"]; criador_p = np.zeros(npar, bool); criador_p[X["criador"][X["criador"] >= 0]] = True
    de_criador = np.zeros(nr, bool)
    for i in np.flatnonzero(criador_p):
        de_criador[[P["p_r0"][i], P["p_r1"][i]]] = True; de_criador[P["p_vr"][i, :P["p_nv"][i]]] = True
    origem_ciclo = dict(ramos_de_ciclo=int(e_c.sum()), vindos_de_par_que_criou_a_uint=int((e_c & de_criador).sum()),
                        so_de_pares_que_reusaram_uint_existente=int((e_c & ~de_criador).sum()))
    fecha = np.full(len(tam), -np.inf); np.maximum.at(fecha, lsr[e_c], rb[e_c])
    abre = np.full(len(tam), np.inf); np.minimum.at(abre, lab, ut)
    lista = []
    for c in comps:
        us = np.flatnonzero(lab == c)
        lista.append(dict(tamanho=int(len(us)), criacao_primeira_s=float(ut[us].min()), criacao_ultima_s=float(ut[us].max()), ciclo_fechado_s=float(fecha[c]),
                          ap_do_fechamento=int(np.searchsorted(X["ini"], fecha[c], side="right") - 1), geracoes=sorted(set(X["gu"][us].tolist())),
                          tipos_de_par_criador=np.bincount(X["tipo"][X["criador"][us]], minlength=3).tolist(), territorios=int(len(set(X["eu_u"][us].tolist()))),
                          extensao_bandas=[span(X["bmask"][N + u]) for u in us], ramos_do_ciclo=int((e_c & (lsr == c)).sum()),
                          passagens_nos_ramos_do_ciclo=int(np.pad(X["d"]["ap5_rch"], (0, nr - len(X["d"]["ap5_rch"])))[e_c & (lsr == c)].sum()),
                          participacoes_nos_ramos_do_ciclo=int(Rr["r_part"][:nr][e_c & (lsr == c)].sum()),
                          disparos=int(X["u"]["u_nin"][N + us].sum())))
    # silêncio: disparos entre as apresentações (do fim de uma ao início da seguinte)
    ft = X["ft32"].astype(np.float64); fu = X["fu"]; sil = np.zeros(len(ft), bool)
    for a in range(X["NA"] - 1): sil |= (ft > X["fim"][a]) & (ft < X["ini"][a + 1])
    ds = np.bincount(fu[sil], minlength=nU); dtot = X["u"]["u_nin"][N:N + nU]; seg_sil = sum(X["ini"][a + 1] - X["fim"][a] for a in range(X["NA"] - 1))
    comp = {}
    for nome, s in (("em_ciclo", cic), ("fora_de_ciclo", ~cic)):
        comp[nome] = dict(uints=int(s.sum()), disparos_por_uint=q(dtot[s]), disparos_no_silencio=int(ds[s].sum()), uints_que_disparam_no_silencio=int((ds[s] > 0).sum()),
                          geracao=q(X["gu"][s]), extensao_bandas=q(X["spU"][s]), criacao_s=q(ut[s]))
    # pareado por apresentação de criação
    par = {}
    for a in range(X["NA"]):
        s1, s0 = cic & (X["ap_u"] == a), ~cic & (X["ap_u"] == a)
        if s1.sum() == 0: continue
        par[X["grav"][a]] = dict(em_ciclo=int(s1.sum()), disparos_medios_ciclo=float(dtot[s1].mean()), disparos_medios_fora=float(dtot[s0].mean()) if s0.any() else None,
                                 silencio_por_uint_ciclo=float(ds[s1].mean()), silencio_por_uint_fora=float(ds[s0].mean()) if s0.any() else None)
    return dict(componentes=lista, origem_dos_ramos_de_ciclo=origem_ciclo, comparacao=comp, por_ap_de_criacao=par, segundos_de_silencio=float(seg_sil), disparos_no_silencio_total=int(sil.sum()),
                nota="ciclo = componente fortemente conexo (> 1 Uint) no grafo dos ramos habilitados Uint→Uint; silêncio = do fim de uma apresentação ao início da seguinte")


# ------------------------------------------------------------------ AC09: matrizes de semelhança entre as apresentações
def ac09(X, ent):
    N, nr, nU, NA = X["N"], X["nr"], X["nU"], X["NA"]; rs = X["r"]["r_src"][:nr]; rb = X["r"]["r_born"][:nr]
    pp = [ent[g]["por_ponto"] for g in X["grav"]]
    off, cap = ent[X["grav"][0]]["off"], ent[X["grav"][0]]["cap"]
    pb = [np.add.reduceat(v, off) for v in pp]
    def mat(vs, f=cos):
        return [[round(f(vs[i], vs[j]), 4) for j in range(len(vs))] for i in range(len(vs))]
    chega = rs < N; coorte1 = (rb >= 0) & (rb < X["ini"][1]); vivo1 = X["ut"] < X["ini"][1]
    M = dict(entrada_por_ponto=mat(pp), entrada_por_banda=mat(pb),
             passagens_todos=mat(X["dc"]), passagens_origem_chegada=mat([v[chega] for v in X["dc"]]), passagens_origem_uint=mat([v[~chega] for v in X["dc"]]),
             participacoes_todos=mat(X["dp"]), disparos_todos=mat(X["du"]),
             jaccard_ativos_passagens=mat(X["dc"], jac), jaccard_ativos_disparos=mat(X["du"], jac), jaccard_ativos_participacoes=mat(X["dp"], jac))
    M4 = dict(passagens_coorte=mat([X["dc"][a][coorte1] for a in range(1, NA)]), participacoes_coorte=mat([X["dp"][a][coorte1] for a in range(1, NA)]),
              disparos_coorte=mat([X["du"][a][vivo1] for a in range(1, NA)]), entrada_por_ponto=mat(pp[1:]))
    tri = lambda m: np.array([m[i][j] for i in range(len(m)) for j in range(i + 1, len(m))])
    corr = {k: float(spearmanr(tri(M["entrada_por_ponto"]), tri(v))[0]) for k, v in M.items() if k != "entrada_por_ponto"}
    # previsão mecânica: passagem por ramo de origem chegada ≈ incidências do ponto de origem (todos os ramos que funcionaram a apresentação inteira)
    prev = {}
    for a in range(1, NA):
        s = chega & (rb >= 0) & (rb < X["ini"][a]); prev[X["grav"][a]] = dict(ramos=int(s.sum()), cosseno_passagens_x_incidencias_da_origem=cos(X["dc"][a][s], pp[a][rs[s]]),
                                                                            razao_soma=float(X["dc"][a][s].sum() / max(1, pp[a][rs[s]].sum())))
    return dict(ordem=X["grav"], matrizes_5x5_cosseno=M, matrizes_4x4_coorte_viva_antes_da_baiocchi=M4,
                spearman_triangulo_entrada_x_outras=corr, previsao_mecanica_origem_chegada=prev,
                nota="Spearman entre triângulos: 10 valores por matriz, só descritivo. Coorte 4×4: ramos habilitados / Uints vivas antes da Baiocchi")


# ------------------------------------------------------------------ AC10: expansão em territórios virgens normalizada pelas Upros disponíveis
def ac10(X, ent):
    N, nU, NA = X["N"], X["nU"], X["NA"]; pu = X["d"]["pu"]; NT = int(max(pu.max(), X["eu_u"].max()) + 1); trp = X["trp"]
    ut, eu_u, cr = X["ut"], X["eu_u"], X["criador"]; terr_par = X["eu"][X["p"]["p_a"][cr]]
    res = {}
    for a in range(NA):
        tr0 = X["tr"][a - 1] if a > 0 else np.zeros(N, np.int64); ing = ent[X["grav"][a]]["por_ponto"].astype(np.int64)
        efet = np.maximum(0, ing - np.maximum(0, trp - tr0))            # incidências que entram na fibra durante a apresentação
        pronta_fim = X["tr"][a] >= trp
        ja = np.zeros(NT, bool); ja[np.unique(eu_u[ut < X["ini"][a]])] = True; vir = ~ja
        n_pr = np.bincount(pu[pronta_fim], minlength=NT); inc_t = np.bincount(pu, weights=efet.astype(float), minlength=NT)
        disp = vir & (n_pr >= 2)
        novas = np.flatnonzero(X["ap_u"] == a); nv_vir = vir[eu_u[novas]]; nv_vir_par = vir[terr_par[novas]]
        pares_prontos = (n_pr * (n_pr - 1) // 2)
        res[X["grav"][a]] = dict(
            virgens_no_inicio=int(vir.sum()), virgens_com_2_ou_mais_upros_prontas_no_fim=int(disp.sum()),
            pares_de_upros_prontas_em_virgens=int(pares_prontos[vir].sum()), pares_de_upros_prontas_em_ocupados=int(pares_prontos[ja].sum()),
            incidencias_efetivas_em_virgens=float(inc_t[vir].sum()), incidencias_efetivas_em_ocupados=float(inc_t[ja].sum()),
            novas=int(len(novas)), novas_em_virgem=int(nv_vir.sum()), novas_cujo_par_criador_esta_em_virgem=int(nv_vir_par.sum()),
            novas_em_virgem_por_territorio_virgem_disponivel=float(nv_vir.sum() / max(1, disp.sum())),
            novas_em_virgem_por_milhao_de_incidencias_em_virgens=float(nv_vir.sum() / max(1, inc_t[vir].sum()) * 1e6),
            novas_em_ocupado_por_milhao_de_incidencias_em_ocupados=float((~nv_vir).sum() / max(1, inc_t[ja].sum()) * 1e6),
            novas_com_par_criador_em_virgem_por_milhao_de_incidencias_em_virgens=float(nv_vir_par.sum() / max(1, inc_t[vir].sum()) * 1e6),
            novas_em_virgem_por_mil_pares_prontos_em_virgens=float(nv_vir.sum() / max(1, pares_prontos[vir].sum()) * 1e3),
            novas_em_ocupado_por_mil_pares_prontos_em_ocupados=float((~nv_vir).sum() / max(1, pares_prontos[ja].sum()) * 1e3),
            territorios_virgens_que_receberam_uint=int(len(set(eu_u[novas][nv_vir].tolist()))))
    res["nota"] = ("incidências efetivas = incidências do ponto na gravação menos as que ainda faltavam para a fibra ficar pronta no início da apresentação "
                   "(a contagem da fibra no fim da anterior); aproximação: ignora as incidências espontâneas no silêncio. Território da Uint = o registrado (eu); "
                   "o do par criador vem do membro a do par.")
    return res


def main(bracos):
    ent = {}
    for g in ARQ_ENTRADA:
        z = np.load(OUT / f"entrada-{ARQ_ENTRADA[g]}.npz"); ent[g] = dict(por_ponto=z["por_ponto"], off=z["off"], cap=z["cap"])
    for b in bracos:
        X = carregar(b); res = dict(braco=b)
        res["AC01"] = ac01(X); print(b, "AC01", flush=True)
        r2, _, _ = ac02(X); res["AC02"] = r2; print(b, "AC02", flush=True)
        res["AC03"] = ac03(X); res["AC04"] = ac04(X); res["AC05"] = ac05(X); print(b, "AC03-05", flush=True)
        r6, cls = ac06(X); res["AC06"] = r6; res["AC07"] = ac07(X, cls); print(b, "AC06-07", flush=True)
        res["AC08"] = ac08(X); res["AC09"] = ac09(X, ent); res["AC10"] = ac10(X, ent)
        (OUT / f"ac-{b}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1, default=lambda o: o.tolist() if hasattr(o, "tolist") else str(o)))
        print(b, "ok", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
