"""Correção Tiamat (orientacao-tiamat-upro-unica.md): testes dos casos mínimos no motor de verdade (sdom_c.simular), num mundo
pequeno montado à mão: Uints de origem A, C, D emitem (eventos de emissão injetados no heap) para a Uint B por ramos montados
à mão; nada mais existe. Mede chegadas, integrações e disparos de B. Só leitura do motor; não muda dados.

Uso: python3 teste_tiamat.py → imprime cada caso e o veredito; grava analise/dados/teste-tiamat.json
Correções ligadas: territorio, integracao, marca, ocupacao, glia, tiamat (o motor da rodada 5 + Tiamat)."""
import sys, json, pathlib
import numpy as np
from numba import types
from numba.typed import Dict

AQUI = pathlib.Path(__file__).resolve().parent
MOT = AQUI.parent / "motor"; sys.path.insert(0, str(MOT))
import sdom_c as sdom
V18 = AQUI.parents[1] / "v18" / "borda"; sys.path.insert(0, str(V18))
import motor as m18

par = json.loads((V18 / "calibracao.json").read_text())["parametros"]
PG = m18.lambdas(1.0, par["tcG"], par["tdG"], par["MG"])
CORR = 1 | 2 | 8 | 16 | 32 | 64
CUBO = sdom.CUBO_S
A_, C_, D_, B_ = 1, 2, 3, 4          # índices das Uints (0 é um ponto de entrada inerte)


def mundo(ramos):
    """ramos: lista de (origem, atraso em s). Todos chegam em B, habilitados, com a força de nascimento."""
    N = 1; NU = 1; E = 8; MAXR = 16; MAXP = 8; MAXU = E - N; R = sdom.RING
    A = lambda n, t=np.int64, v=0: np.full(n, v, t)
    px = np.array([100], np.int64); py = np.array([100], np.int64); pz = np.array([100], np.int64); pu = np.array([0], np.int64)
    ux = np.array([0.0]); uy = np.array([0.0]); uz = np.array([0.0])
    BU = np.full((1, 1), -1, np.int64); LUT = np.full((1, 1, 1), 0, np.int64); la0 = np.zeros(3, np.int64)
    ex = np.zeros(E); ey = np.zeros(E); ez = np.zeros(E); eu = np.full(E, -1, np.int64)
    ex[0], ey[0], ez[0] = 100, 100, 100; eu[0] = 0
    for i, u in enumerate([A_, C_, D_, B_]):
        ex[u] = 10 * i; ey[u] = 0; ez[u] = 0; eu[u] = 0     # território 0, fora do registro: não compara (correção 1)
    mem = np.full((NU, sdom.MAXM), -1, np.int64); nmem = np.zeros(NU, np.int64); mem[0, 0] = 0; nmem[0] = 1
    pslot = np.full((NU, sdom.MAXM, sdom.MAXM), -1, np.int32); lastf = np.full(E, -1e9)
    cubos = Dict.empty(key_type=types.int64, value_type=types.int64); celas = Dict.empty(key_type=types.int64, value_type=types.int64)
    b_id = A(E + NU + 4, np.int64, -1); b_next = A(E + NU + 4, np.int64, -1); b_n = np.zeros(1, np.int64)
    nu_n = np.array([NU], np.int64); log_g = np.zeros((1, 8)); log_p = np.zeros((1000, 6))
    p_ = [A(MAXP), A(MAXP), A(MAXP), A(MAXP), np.zeros(MAXP), np.zeros(MAXP), A(MAXP), A(MAXP), A(MAXP), np.zeros((MAXP, sdom.MAXVAR), np.int64)]
    r_ = [A(MAXR), A(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), A(MAXR, np.int8), A(MAXR), A(MAXR, np.int8),
          A(E, np.int64, -1), A(MAXR, np.int64, -1), np.full(MAXR, -1.0), A(E, np.int64, -1), A(MAXR, np.int64, -1),
          np.zeros(MAXR), np.full(MAXR, -1e9), A(MAXR, np.int64, -1),
          np.full(MAXR, sdom.RHO0), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR),
          A(E, np.int64, -1), A(MAXR, np.int64, -1)]
    (r_src, r_dst, r_len, r_atr, r_f, r_ok, r_part, r_sem, r_head, r_next, r_born, a_head, a_next) = r_[:13]
    d_head, d_next = r_[22], r_[23]
    base_de = {}
    for k, (src, atr) in enumerate(ramos):
        r_src[k] = src; r_dst[k] = B_; r_atr[k] = atr; r_len[k] = round(atr / CUBO, 6); r_f[k] = sdom.FORCA0; r_ok[k] = 1
        r_sem[k] = 1 if src in base_de else 0; base_de.setdefault(src, k); r_born[k] = 0.0
        r_next[k] = r_head[src]; r_head[src] = k; a_next[k] = a_head[src]; a_head[src] = k
        d_next[k] = d_head[B_]; d_head[B_] = k
    nr = len(ramos)
    u_ = [np.full((MAXU, R), -1e9), np.zeros((MAXU, R)), np.zeros((MAXU, R), np.int64), np.zeros((MAXU, R), np.int64),
          A(E), np.full(E, -1.0), np.full(E, -1.0), np.full(E, -1.0), np.ones(E), np.ones(E), np.zeros(E), A(E),
          np.full(E, sdom.KAPPA), np.zeros(E)]
    integ = np.zeros(1 << 10, np.int8); cont = np.zeros(len(sdom.CONTADORES), np.int64)
    tr_cnt = np.zeros(E, np.int64); log_t = np.zeros((10, 3)); r_ch = np.zeros(MAXR, np.int64)
    log_r = np.zeros((MAXR, 5)); log_u = np.zeros((MAXU, 5)); log_s = np.zeros((10, 3)); log_f = np.zeros((100, 2)); p_t = np.zeros(MAXP)
    H = sdom.HCAP
    heap = [np.empty(H), np.empty(H, np.int8), np.empty(H, np.int64), np.empty(H, np.int64), np.empty(H, np.int64), np.empty(H)]
    glob = np.array([0, 0, 1 << 40], np.int64)
    return locals()


def rodar(ramos, emissoes, t_fim=0.02):
    """emissoes: lista de (instante, origem, magnitude). Cada uma vira um evento de emissão (tipo 3) com identidade própria."""
    w = mundo(ramos)
    nh = 0
    for k, (t, src, m) in enumerate(emissoes):
        nh = sdom._push(nh, *w["heap"], t, 3, src, 0, (1 << 41) + k, m)
    w["glob"][0] = nh
    ev_t = np.zeros(0); ev_p = np.zeros(0, np.int64); ev_m = np.zeros(0)
    sdom.simular(ev_t, ev_p, ev_m, 1, w["px"], w["py"], w["pz"], w["pu"], w["ux"], w["uy"], w["uz"], w["BU"], 0, 0, PG, par["fG"], 263, 1,
                 w["LUT"], w["la0"], w["ex"], w["ey"], w["ez"], w["eu"], w["mem"], w["nmem"], w["pslot"], w["lastf"], w["cubos"], w["celas"],
                 w["b_id"], w["b_next"], w["b_n"], w["nu_n"], 1, w["log_g"], w["log_p"], *w["p_"], *w["r_"], *w["u_"],
                 w["integ"], w["cont"], np.zeros((40, 5)), w["log_r"], w["log_u"], w["log_s"], w["log_f"], t_fim, sdom.J_RAPIDA, *w["heap"], w["glob"],
                 0.0, 5, 0, w["nr"], np.array([0, 0, 0, 0, 0, 0, 1e18, 1e18], float), np.zeros((1, 4)), w["tr_cnt"], w["log_t"], w["r_ch"], 2, 0, w["p_t"], CORR,
                 np.zeros(w["MAXR"]), np.zeros(w["MAXR"], np.int8), np.zeros(1, np.int8), np.zeros(w["MAXR"], np.int64))   # [rodada final] estabilidade e participação (sem efeito sem o bit 128)
    c = w["cont"]; K = sdom.CONTADORES
    disparos_B = int(w["u_"][11][B_])
    chegadas_B = int(w["r_ch"][:w["nr"]].sum())
    return dict(disparos_B=disparos_B, chegadas_B=chegadas_B, integracoes=int(c[K.index("disparos de Uint")]),
                recusas_uma_emissao=int(c[K.index("integrações recusadas (uma só emissão)")]),
                cabecas_mesma_emissao=int(c[K.index("integrações com cabeças da mesma emissão (Tiamat)")]),
                participacoes=w["log_p"][:min(int(c[K.index("participações gravadas na amostra (1 Uint em 16)")]), 1000)].tolist())   # [03/12] amostra 1 Uint em 16


R = {}
d0 = 1.0e-3
# Caso 2: só A emite, uma vez, com duas (e três) cabeças cuja soma passaria do limiar → uma emissão, várias chegadas, zero disparos
for nome, cab in [("duas cabeças", [0, 1]), ("três cabeças", [0, 1, 2])]:
    r = rodar([(A_, d0 + j * CUBO) for j in cab], [(0.0, A_, 3.0)])
    r["esperado"] = "chegadas = %d, disparos de B = 0" % len(cab)
    r["passou"] = r["disparos_B"] == 0 and r["chegadas_B"] == len(cab)
    R["caso 2 · " + nome] = r
# Caso 3: A emite duas vezes no intervalo mínimo de uma Uint (1,1 ms); ramo longo do 1º e curto do 2º; dispersão abaixo, na e acima
for nome, dc in [("dispersão 2 cubos (0,133 ms)", 2), ("dispersão 3 cubos (0,200 ms, fronteira)", 3), ("dispersão 4 cubos (0,267 ms)", 4)]:
    r = rodar([(A_, d0), (A_, d0 + dc * CUBO)], [(0.0, A_, 4.0), (1.1e-3, A_, 4.0)])
    r["esperado"] = "nenhuma janela de B com as duas emissões: 0 disparos" if dc == 2 else "fora da garantia: as duas emissões podem se juntar"
    r["passou"] = (r["disparos_B"] == 0) if dc == 2 else None
    R["caso 3 · " + nome] = r
# Caso 4: cabeça curta de A + C iniciam uma integração; D chega quando B se recupera (1,1 ms depois); a cabeça longa de A não pode
# entrar no 2º episódio
for nome, dc in [("dispersão 2 cubos", 2), ("dispersão 3 cubos (fronteira)", 3), ("dispersão 4 cubos", 4)]:
    tC = 0.0; tA = 0.0; tD = 1.1e-3 + 1e-6
    r = rodar([(A_, d0), (A_, d0 + dc * CUBO), (C_, d0), (D_, d0)], [(tA, A_, 2.0), (tC, C_, 3.0), (tD, D_, 4.0)])
    r["esperado"] = "1 disparo (só o 1º episódio)" if dc == 2 else "fora da garantia: a cabeça longa pode entrar no 2º episódio"
    r["passou"] = (r["disparos_B"] == 1) if dc == 2 else None
    R["caso 4 · " + nome] = r
# Caso 5: A e C independentes, dentro da janela, com força suficiente → o disparo legítimo continua possível
r = rodar([(A_, d0), (C_, d0)], [(0.0, A_, 3.0), (0.05e-3, C_, 3.0)])
r["esperado"] = "1 disparo"; r["passou"] = r["disparos_B"] == 1
R["caso 5 · A e C independentes"] = r
# Caso 6 (critério de criação): a mesma conta do motor (fmx − fmn ≥ DISP_MAX − 1e-12 barra)
cr = {}
for dc in (2, 3, 4):
    disp = (d0 + dc * CUBO) - d0
    cr[f"{dc} cubos ({disp * 1e3:.4f} ms)"] = "admitido" if not (disp >= sdom.DISP_MAX - 1e-12) else "barrado"
R["caso 6 · criação na fronteira"] = dict(resultado=cr, esperado="2 admitido; 3 e 4 barrados", passou=list(cr.values()) == ["admitido", "barrado", "barrado"])

for k, v in R.items():
    print(k, "→", {x: v[x] for x in v if x not in ("participacoes",)})
(AQUI / "dados").mkdir(exist_ok=True)
(AQUI / "dados" / "teste-tiamat.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))
