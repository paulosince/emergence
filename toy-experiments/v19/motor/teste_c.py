"""V0.19 — TESTE DE 60 s DOS TRÊS BRAÇOS (faixa790 | faixa263 | compacta263; regra B nos três). Autorizado por Paulo em 28/11.
Uso: python teste_c.py <braco> <ouvido> <grav> ; V19_MAXDUR=60.

Texto do executor A × B:
V0.19 — TESTE A × B (folha fixa × profundidade local), para o responsável observar antes do "pra valer".
Uso: python teste_ab.py <A|B> <ouvido> <grav1> ... ; V19_MAXDUR limita a duração (teste: 90 s).
Mesmo executor do ensaio com o nervo (sessoes.py), com o motor sdom_ab.py e registros completos para a página
(nascimento das Uints, cada passo de crescimento dos ramos, chegada dos ramos, disparos, crescimento das Upros do nervo).

Texto do executor original:
V0.19 — apresentações completas, em sequência, no MESMO Sdom (ele não zera entre apresentações) [R 27/11].

Uso: python sessoes.py <ouvido: esq|dir> <grav1> <grav2> ...
- A borda da V0.18 é calculada em blocos de 20 s (com 0,5 s de aquecimento dos filtros, descartado) e consumida na hora:
  a peça inteira não cabe em disco [M, piloto]. O estado da borda continua entre blocos (como na V0.18).
- O Sdom continua de onde parou: mesmas Uints, ramos, pares, heap de eventos.
- Entre apresentações: 1 min de silêncio [R 27/11; o calendário completo ainda não foi decidido]; sem atividade espontânea,
  nada acontece no silêncio (só as reservas se recuperam).
- Retomável: a cada bloco, se passou do tempo-limite (V19_LIMITE, s), grava o estado em dados/estado-<ouvido>.pkl e sai com
  código 3; a próxima execução continua exatamente dali (o Sdom não zera).
- Ganho de calibração: mesma regra da V0.18 (trecho mais forte da peça = 85 dB SPL), calculado aqui e guardado em
  motor/dados (não escreve na pasta da V0.18).
Grava: dados/sessoes-<ouvido>.npz (instantâneos por apresentação) e dados/estado-<ouvido>.npz (para continuar depois)."""
import os, sys, time, json, pathlib, pickle
os.environ.setdefault("NUMBA_CACHE_DIR", "/tmp/numba-v19-c")
import numpy as np
from numba import types
from numba.typed import Dict

AQUI = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI))
import instante_zero as iz, sdom_c as sdom, coordenadas as co
V18 = AQUI.parents[1] / "v18" / "borda"
sys.path.insert(0, str(V18))
import cena, coclea, pontos, motor as m18

DADOS = pathlib.Path(os.environ.get("V19_DADOS", AQUI / "dados")).resolve()
DADOS.mkdir(parents=True, exist_ok=True)
_METRICAS = os.environ.get("V19_METRICAS")
_RAIZ_ESTIMULOS = os.environ.get("V19_RAIZ_ESTIMULOS")


def identidade_gravacao(g):
    return g.relative_to(pathlib.Path(_RAIZ_ESTIMULOS).resolve()).as_posix() if _RAIZ_ESTIMULOS else str(g)


def medir(etapa, inicio, **campos):
    if _METRICAS:
        segundos = time.perf_counter() - inicio
        with open(_METRICAS, "a", encoding="utf-8") as f:
            f.write(json.dumps(dict(etapa=etapa, segundos=segundos, **campos)) + "\n")
OBS0 = np.array([0, 0, 0, 0, 0, 0, 1e18, 1e18], float); LOGC0 = np.zeros((1, 4))   # sem janela de observação aqui
CORRECOES = [c for c in os.environ.get("V19_CORR", "").split(",") if c]          # [R 29/11] extensão: rodadas acumulativas, uma correção por vez
_BITS = {"territorio": 1, "integracao": 2, "marca_recusa": 4, "marca": 8, "ocupacao": 16, "glia": 32, "tiamat": 64,
         "estabilidade": 128, "poda_ramos": 256, "poda_uint": 512, "poda_glia": 1024,
         "sem_deriva": 2048, "pf1": 4096, "sem_dia": 8192}   # [03/12] condições B/D, C/D e E do protocolo de especificidade      # [rodada final, 02/12] decisoes-rodada-final-podas.md
assert all(c in _BITS for c in CORRECOES), f"correção desconhecida: {CORRECOES}"
assert not ("marca_recusa" in CORRECOES and "integracao" not in CORRECOES), "a marca na recusa depende da regra B"
assert not ("glia" in CORRECOES and "ocupacao" not in CORRECOES), "[R 01/12] a correção 07 (glia) usa a 06 (ocupação)"
assert not ("marca" in CORRECOES and "marca_recusa" in CORRECOES), "[R 30/11] a marca substitui a marca na recusa (saem as três regras antigas)"
_R7 = {"territorio", "integracao", "marca", "ocupacao", "glia", "tiamat"}
assert not ({"estabilidade", "poda_ramos", "poda_uint", "poda_glia"} & set(CORRECOES)) or _R7 <= set(CORRECOES), "[R 02/12] a rodada final mantém tudo o que já foi alcançado (as correções da rodada 7)"
assert not ("poda_ramos" in CORRECOES and "estabilidade" not in CORRECOES), "[R 5a] a poda de ramos usa C = confiança × estabilidade"
assert not ("poda_uint" in CORRECOES and "poda_ramos" not in CORRECOES), "[R] a Uint só fica órfã quando os ramos dela são podados"
assert not ("poda_glia" in CORRECOES and "poda_uint" not in CORRECOES), "[R] a Ustr só fica vazia quando as Uints dela são podadas"
assert not ({"sem_deriva", "pf1", "sem_dia"} & set(CORRECOES)) or "estabilidade" in CORRECOES, "[03/12] as condições B–E partem do braço final"
assert not ("sem_dia" in CORRECOES and "sem_deriva" in CORRECOES), "[03/12] sem dia no relógio não há deriva do dia a suspender"
CORR = sum(_BITS[c] for c in CORRECOES)                                               # 0 = V0.19 original, como na rodada principal
BORDA = os.environ.get("V19_BORDA", "blocos")       # [R 28/11] "continua": entrada calculada de uma vez por apresentação + cóclea com
                                                    # continuidade exata (coclea.CocleaContinua, a mesma da bateria da V0.18); "blocos": a anterior
BLOCO = float(os.environ.get("V19_BLOCO", "20")); AQUEC, SILENCIO = 0.5, 60.0          # [M 28/11] no modo "blocos", o bloco MUDA o resultado (a borda reaquece a cada bloco): ver teste-60s-tres-bracos.md, 2.1
MAXU, MAXP, MAXR = int(os.environ.get("V19_MAXU", 200_000)), int(os.environ.get("V19_MAXP", 2_000_000)), int(os.environ.get("V19_MAXR", 6_000_000))

def ganho(grav):
    """Igual a v18/borda/cena.ganho_calibracao, com o cache em motor/dados."""
    cache = DADOS / f"ganho-{pathlib.Path(grav).stem}.txt"
    if cache.exists(): return float(cache.read_text().split()[0])
    L, R = cena.ler(gravacao=grav)
    o = cena.ouvidos([(L, cena.NEAR), (R, cena.FAR)])
    n = int(cena.JANELA_PICO * cena.FS); best = 0.0
    for ear in o:
        x2 = o[ear] ** 2; cs = np.concatenate(([0.0], np.cumsum(x2)))
        best = max(best, np.sqrt((cs[n:] - cs[:-n]) / n).max())
    g = cena.P_REF * 10 ** (cena.PICO_DB / 20) / best
    cache.write_text(f"{float(g)!r} Pa/unidade (regra da V0.18: trecho mais forte = {cena.PICO_DB} dB SPL)\n")
    return g
cena.ganho_calibracao = ganho          # só nesta execução; o arquivo da V0.18 não muda

def duracao(grav):
    import subprocess
    return float(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(grav)],
                                capture_output=True, text=True).stdout)

def entrada_continua(grav, dur):
    """[28/11] Som da apresentação inteira (cena.microfones da V0.18, sem cortes), calculado num processo à parte e guardado em
    disco (float64, igual ao cálculo em memória); o motor lê por mapeamento de memória. Motivo: para a Chaconne (750 s), o
    cálculo sozinho chega a ~4 GB de pico, que somados à memória do motor passariam dos 8 GB da máquina."""
    import subprocess
    pasta = DADOS / "entrada"; pasta.mkdir(exist_ok=True); base = pasta / f"{pathlib.Path(grav).stem}-{dur:.3f}"
    arqs = [base.with_name(base.name + f"-{k}.npy") for k in ("esq", "dir", "nivel")]
    if not all(a.exists() for a in arqs):
        cod = ("import sys, numpy as np; sys.path.insert(0, %r); import teste_c as tc\n"
               "m, _, n = tc.cena.microfones(0.0, %r, %r, cru=True)\n"
               "np.save(%r, m['esq']); np.save(%r, m['dir']); np.save(%r, n)") % (str(AQUI), float(dur), str(grav), *[str(a) for a in arqs])
        subprocess.run([sys.executable, "-c", cod], check=True)
    return {"esq": np.load(arqs[0], mmap_mode="r"), "dir": np.load(arqs[1], mmap_mode="r")}, np.load(arqs[2], mmap_mode="r")


def main(braco, ouvido, gravs):
    inicio_preparo = time.perf_counter()
    identidades = [identidade_gravacao(g) for g in gravs]
    lado = -1 if ouvido == "esq" else 1
    COND = 2                                                  # regra B nos três braços
    # [R 01/12] Volumétrica não encurtada (compacta790): mesma meia-esfera, percurso de 790 cubos
    NERVO = {"faixa790": 790, "faixa263": 263, "compacta263": 263, "compacta790": 790}[braco]; MODO = 1 if braco.startswith("compacta") else 0
    PRE = os.environ.get("V19_PREFIXO", "teste-c") + f"-{braco}"
    P = pontos.construir(); par = json.loads((V18 / "calibracao.json").read_text())["parametros"]
    x, y, z, banda, posto = iz.faixa(P, lado)
    if MODO == 0:                                              # faixa: chegada com o mesmo (y, z), NERVO cubos adiante
        ux, uy, uz = iz.ustr(x, y, z, lado); ux = np.full(len(ux), lado * (iz.MEIA_DIST - NERVO - 1))
        xe, ye, ze = x - lado * NERVO, y.copy(), z.copy(); XFOLHA = int(lado * (iz.MEIA_DIST - NERVO - 1))
    else:                                                      # compacta: meia-esfera, grade 3 x 3 x 3 (coordenadas.py)
        # Na bancada, persistir a geometria do instante zero: arredondamento dos
        # alvos e desempates do KD-tree podem variar entre CPUs. A campanha
        # original, sem V19_GEOMETRIA, mantém o caminho anterior.
        arq_geo = os.environ.get("V19_GEOMETRIA")
        if arq_geo and pathlib.Path(arq_geo).is_file():
            with np.load(arq_geo, allow_pickle=False) as zgeo:
                assert zgeo["disposicao"].item() == braco and zgeo["ouvido"].item() == ouvido
                g = {k: zgeo[k] for k in ("xyz", "ustr", "terr", "xf")}
                assert g["xyz"].shape == (len(x), 3) and g["terr"].shape == (len(x),)
        else:
            g = co.compacta(x, y, z, banda, lado)
            if arq_geo:
                np.savez(arq_geo, disposicao=braco, ouvido=ouvido,
                         **{k:g[k] for k in ("xyz", "ustr", "terr", "xf")})
        assert braco != "compacta263" or co.PERCURSO == NERVO
        xe, ye, ze = g["xyz"][:, 0], g["xyz"][:, 1], g["xyz"][:, 2]; ux, uy, uz = g["ustr"][:, 0], g["ustr"][:, 1], g["ustr"][:, 2]
        XFOLHA = int(g["xf"])
    cap = np.array([len(p["limiar_db"]) for p in P]); off = np.concatenate(([0], np.cumsum(cap)[:-1]))
    N, NU = len(x), len(ux)
    if MODO == 0:
        bu_y = (uy - 1) // 2; bu_z = (uz - 1) // 2; by0, bz0 = bu_y.min(), bu_z.min()
        BU = np.full((bu_y.max() - by0 + 1, bu_z.max() - bz0 + 1), -1, np.int64); BU[bu_y - by0, bu_z - bz0] = np.arange(NU)
        pu = BU[y // 2 - by0, z // 2 - bz0]; LUT = np.full((1, 1, 1), -1, np.int64); la0 = np.zeros(3, np.int64)
    else:
        BU = np.full((1, 1), -1, np.int64); by0 = bz0 = 0; pu = g["terr"].astype(np.int64)
        la0 = np.array([ux.min(), uy.min(), uz.min()], np.int64)
        LUT = np.full(((ux.max() - la0[0]) // 3 + 1, (uy.max() - la0[1]) // 3 + 1, (uz.max() - la0[2]) // 3 + 1), -1, np.int64)
        LUT[(ux - la0[0]) // 3, (uy - la0[1]) // 3, (uz - la0[2]) // 3] = np.arange(NU)
    # [extensão, correção 07] espaço para Ustr novas (teto de máquina: 4× as iniciais [R]); posições com frações
    NU0 = NU; NUMAX = 4 * NU0 if CORR & 32 else NU0
    ux = np.concatenate([np.asarray(ux, float), np.zeros(NUMAX - NU0)]); uy = np.concatenate([np.asarray(uy, float), np.zeros(NUMAX - NU0)])
    uz = np.concatenate([np.asarray(uz, float), np.zeros(NUMAX - NU0)])
    nu_n = np.array([NU0], np.int64); log_g = np.zeros((max(NUMAX - NU0, 1), 8))
    # [extensão, Tiamat] registro amostral das participações (as primeiras V19_LOGP)
    log_p = np.zeros((int(os.environ.get("V19_LOGP", 2_000_000)) if CORR & 64 else 1, 6))   # [03/12] amostra 1 Uint em 16, todas as apresentações
    DIA_ = 0.0 if CORR & 8192 else sdom.DIA     # [03/12, condição E] sem dia no relógio: só os 60 s entre as obras, como na rodada 7
    E = N + MAXU
    S = dict(ex=np.zeros(E), ey=np.zeros(E), ez=np.zeros(E), eu=np.full(E, -1, np.int64))   # [extensão, correção 06] posições aceitam frações
    S["ex"][:N], S["ey"][:N], S["ez"][:N], S["eu"][:N] = xe, ye, ze, pu
    mem = np.full((NUMAX, sdom.MAXM), -1, np.int64); nmem = np.zeros(NUMAX, np.int64)
    for i in range(N): mem[pu[i], nmem[pu[i]]] = i; nmem[pu[i]] += 1
    pslot = np.full((NUMAX, sdom.MAXM, sdom.MAXM), -1, np.int32); lastf = np.full(E, -1e9)
    cubos = Dict.empty(key_type=types.int64, value_type=types.int64)
    for i in range(N): cubos[int(sdom._chave(int(xe[i]), int(ye[i]), int(ze[i])))] = i
    for U in range(NU): cubos[int(sdom._chave(int(ux[U]), int(uy[U]), int(uz[U])))] = -2 - U
    # [extensão, correção 06] corpos (esferas) indexados por cubo de 20 µm: pontos, Ustr e, depois, Uints
    celas = Dict.empty(key_type=types.int64, value_type=types.int64)
    b_id = np.full(E + NUMAX + 16, -1, np.int64); b_next = np.full(E + NUMAX + 16, -1, np.int64); b_n = np.zeros(1, np.int64)
    def corpos_iniciais(ate, ud=None, usd=None):
        # [03/12, correção da retomada] Uints e Ustr podadas (ud, usd) não voltam ao índice: no intervalo o corpo delas saiu do
        # espaço (_tira_corpo); antes, a retomada as recolocava e a busca podia reaproveitar uma Uint morta
        celas.clear(); b_n[0] = 0
        if CORR & 16:
            for i in range(N): sdom._por_corpo(i, float(xe[i]), float(ye[i]), float(ze[i]), celas, b_id, b_next, b_n)
            for U in range(int(nu_n[0])):
                if usd is None or usd[U] == 0:
                    sdom._por_corpo(-2 - U, float(ux[U]), float(uy[U]), float(uz[U]), celas, b_id, b_next, b_n)
            for i in range(N, ate):
                if ud is None or ud[i] == 0:
                    sdom._por_corpo(i, float(S["ex"][i]), float(S["ey"][i]), float(S["ez"][i]), celas, b_id, b_next, b_n)
    corpos_iniciais(N)
    A = lambda n, t=np.int64, v=0: np.full(n, v, t)
    p_ = [A(MAXP), A(MAXP), A(MAXP), A(MAXP), np.zeros(MAXP), np.zeros(MAXP), A(MAXP), A(MAXP), A(MAXP), np.zeros((MAXP, sdom.MAXVAR), np.int64)]
    r_ = [A(MAXR), A(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), A(MAXR, np.int8), A(MAXR), A(MAXR, np.int8),
          A(E, np.int64, -1), A(MAXR, np.int64, -1), np.full(MAXR, -1.0), A(E, np.int64, -1), A(MAXR, np.int64, -1),
          np.zeros(MAXR), np.full(MAXR, -1e9), A(MAXR, np.int64, -1),     # [extensão] marca na recusa: valor, instante, emissão
          np.full(MAXR, sdom.RHO0), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR), np.zeros(MAXR),
          A(E, np.int64, -1), A(MAXR, np.int64, -1)]     # [extensão, correção 3] marca: ρ, marca, acúmulo só de chegadas, instante, ganhos, perdas; aferentes por Uint
    R = sdom.RING
    u_ = [np.full((MAXU, R), -1e9), np.zeros((MAXU, R)), np.zeros((MAXU, R), np.int64), np.zeros((MAXU, R), np.int64),
          A(E), np.full(E, -1.0), np.full(E, -1.0), np.full(E, -1.0), np.ones(E), np.ones(E), np.zeros(E), A(E),
          np.full(E, sdom.KAPPA), np.zeros(E)]     # [extensão, correção 3] ritmo recente da Uint e instante
    integ = np.zeros(1 << 24, np.int8); cont = np.zeros(len(sdom.CONTADORES), np.int64)
    # [rodada final] estabilidade por ramo, participação na apresentação, Uints podadas, pares desfeitos
    r_s = np.zeros(MAXR); r_pa = np.zeros(MAXR, np.int8); u_dead = np.zeros(E, np.int8); p_morto = np.zeros(MAXP, np.int8)
    ustr_dead = np.zeros(NUMAX, np.int8); ustr_vazia = np.zeros(NUMAX, np.int8); ustr_teve = np.zeros(NUMAX, np.int8)
    r_nin0 = np.zeros(MAXR, np.int64)   # disparos do alvo quando o ramo passou a funcionar (base da confiança)
    intervalos = []
    tr_cnt = np.zeros(E, np.int64); log_t = np.zeros((int(os.environ.get("V19_LOGT", 600_000)), 3)); r_ch = np.zeros(MAXR, np.int64)
    log_r = np.zeros((MAXR, 5)); log_u = np.zeros((MAXU, 5)); log_s = np.zeros((int(os.environ.get('V19_LOGS', 8_000_000)), 3)); log_f = np.zeros((int(os.environ.get("V19_LOGF", 4_000_000)), 2), np.float32 if os.environ.get("V19_LOGF32") else np.float64); p_t = np.zeros(MAXP)
    H = sdom.HCAP
    heap = [np.empty(H), np.empty(H, np.int8), np.empty(H, np.int64), np.empty(H, np.int64), np.empty(H, np.int64), np.empty(H)]
    glob = np.array([0, 0, 1 << 40], np.int64)
    PG = m18.lambdas(1.0, par["tcG"], par["tdG"], par["MG"])
    ne, npar, nr = N, 0, 0
    T0 = 0.0; inst = []; t_ini = time.time()
    log = open(DADOS / f"{PRE}-{ouvido}.log", "a")
    medir("preparo", inicio_preparo)
    def chamar(ev_t, ev_p, ev_m, t_fim, **contexto):
        nonlocal ne, npar, nr
        ser = np.zeros((40, 5))
        inicio_sdom = time.perf_counter()
        ne, npar, nr = sdom.simular(ev_t, ev_p, ev_m, lado, x, y, z, pu, ux, uy, uz, BU, by0, bz0, PG, par["fG"], NERVO, MODO, LUT, la0,
                                    S["ex"], S["ey"], S["ez"], S["eu"], mem, nmem, pslot, lastf, cubos, celas, b_id, b_next, b_n, nu_n, NU0, log_g, log_p, *p_, *r_, *u_,
                                    integ, cont, ser, log_r, log_u, log_s, log_f, t_fim, sdom.J_RAPIDA, *heap, glob,
                                    float(ev_t[0]) if len(ev_t) else t_fim, ne, npar, nr, OBS0, LOGC0, tr_cnt, log_t, r_ch, COND, XFOLHA, p_t, CORR, r_s, r_pa, ustr_dead, r_nin0)
        medir("sdom", inicio_sdom, incidencias_borda=len(ev_t), **contexto)
    PAUSA = tuple(float(v) for v in os.environ["V19_PAUSA"].split(",")) if os.environ.get("V19_PAUSA") else None
    PAUSA = None if PAUSA is None else (int(PAUSA[0]), round(PAUSA[1], 3))
    LIMITE = float(os.environ.get("V19_LIMITE", "1e9")); SALVAR_CADA = float(os.environ.get("V19_SALVAR", "300")); ult_salvo = [time.time()]
    CK = DADOS / f"{PRE}-estado-{ouvido}.pkl"
    E_ = ["ex", "ey", "ez", "eu"]
    def salvar(ap, ini, B, c0, ne0, nr0, CC=None):
        inicio_ck = time.perf_counter()
        nU = ne - N; nh = int(glob[0])
        # [04/12] sem cópias: as fatias são vistas e o pickle grava só a parte usada (menos pico de memória ao salvar; mesmo conteúdo)
        st = dict(ne=ne, npar=npar, nr=nr, T0=T0, ap=ap, ini=ini, inst=inst, B=B, c0=c0, ne0=ne0, nr0=nr0, gravs=identidades,
                  S={k: S[k][:ne] for k in E_}, mem=mem, nmem=nmem, pslot=pslot, lastf=lastf[:ne],
                  p_=[a_[:npar] for a_ in p_], r_=[(a_[:ne] if a_.shape[0] == E else a_[:nr]) for a_ in r_],
                  u_=[(a_[:nU] if i < 4 else a_[:ne]) for i, a_ in enumerate(u_)], integ=integ, cont=cont, tr_cnt=tr_cnt[:N], log_t=log_t[:cont[18]], r_ch=r_ch[:nr],
                  log_u=log_u[:nU], heap=[h[:nh] for h in heap], glob=glob, tempo=time.time() - t_ini + t_antes,
                  # [28/11] registros completos e estado da cóclea contínua, para a retomada não perder nada
                  log_s=log_s[:min(cont[15], len(log_s))], log_f=log_f[:min(cont[12], len(log_f))],
                  log_r=log_r[:min(cont[6], len(log_r))], p_t=p_t[:npar], borda=BORDA,
                  ux=ux, uy=uy, uz=uz, nu_n=nu_n, log_g=log_g,
                  r_s=r_s[:nr], r_pa=r_pa[:nr], u_dead=u_dead[:ne], p_morto=p_morto[:npar], intervalos=list(intervalos),
                  ustr_dead=ustr_dead, ustr_vazia=ustr_vazia, ustr_teve=ustr_teve, r_nin0=r_nin0[:nr],
                  log_p=log_p[:min(int(cont[50]), len(log_p))],   # [03/12] o registro de participações entra no estado salvo
                  CC=None if CC is None else dict(hist=CC.hist.copy(), zi=[z.copy() for z in CC.zi]))
        tmp = CK.with_suffix(".tmp")
        with open(tmp, "wb") as f: pickle.dump(st, f, protocol=5)
        os.replace(tmp, CK)
        if _METRICAS:
            medir("salvar", inicio_ck, apresentacao_indice=ap, posicao_s=ini, bytes=CK.stat().st_size)
    ap0, ini0, B0, t_antes, CC0 = 0, 0.0, None, 0.0, None
    PARTIDA = None
    if CK.exists():
        inicio_ck = time.perf_counter()
        with open(CK, "rb") as f: st = pickle.load(f)
        assert st["gravs"] == identidades, "o estado salvo é de outra sequência de gravações"
        ne, npar, nr, T0, inst = st["ne"], st["npar"], st["nr"], st["T0"], st["inst"]
        for k in E_: S[k][:ne] = st["S"][k]
        mem[:] = st["mem"]; nmem[:] = st["nmem"]; pslot[:] = st["pslot"]; lastf[:ne] = st["lastf"]
        for a_, v in zip(p_, st["p_"]): a_[:len(v)] = v
        for a_, v in zip(r_, st["r_"]): a_[:len(v)] = v
        for a_, v in zip(u_, st["u_"]): a_[:len(v)] = v
        integ[:] = st["integ"]; cont[:] = st["cont"]; log_u[:ne - N] = st["log_u"]
        tr_cnt[:N] = st["tr_cnt"]; log_t[:len(st["log_t"])] = st["log_t"]; r_ch[:len(st["r_ch"])] = st["r_ch"]
        for h, v in zip(heap, st["heap"]): h[:len(v)] = v
        glob[:] = st["glob"]
        if "r_s" in st:                                     # [rodada final]
            r_s[:nr] = st["r_s"]; r_pa[:nr] = st["r_pa"]; u_dead[:ne] = st["u_dead"]; p_morto[:npar] = st["p_morto"]; intervalos[:] = st["intervalos"]
            ustr_dead[:] = st["ustr_dead"]; ustr_vazia[:] = st["ustr_vazia"]
            if "ustr_teve" in st: ustr_teve[:] = st["ustr_teve"]; r_nin0[:nr] = st["r_nin0"]
        if "log_p" in st:
            log_p[:len(st["log_p"])] = st["log_p"]
        if "nu_n" in st:
            ux[:] = st["ux"]; uy[:] = st["uy"]; uz[:] = st["uz"]; nu_n[:] = st["nu_n"]; log_g[:] = st["log_g"]
        for i in range(N, ne):
            if u_dead[i] == 0:
                cubos[int(sdom._chave(int(S["ex"][i]), int(S["ey"][i]), int(S["ez"][i])))] = i
        corpos_iniciais(ne, u_dead, ustr_dead)
        for nome_, arr_ in (("log_s", log_s), ("log_f", log_f), ("log_r", log_r), ("p_t", p_t)):
            if nome_ in st: v = st[nome_]; arr_[:len(v)] = v
            else: print(f"{ouvido} aviso: estado antigo sem {nome_}; o registro antes da retomada fica incompleto", file=log, flush=True)
        assert st.get("borda", "blocos") == BORDA, f"o estado salvo é do modo {st.get('borda', 'blocos')}; rode com V19_BORDA={st.get('borda', 'blocos')}"
        ap0, ini0, B0, t_antes = st["ap"], st["ini"], st["B"], st["tempo"]; CC0 = st.get("CC")
        PARTIDA = (int(ap0), round(float(ini0), 3))
        c0_salvo, ne0_salvo, nr0_salvo = st["c0"], st["ne0"], st["nr0"]
        medir("retomar", inicio_ck, apresentacao_indice=ap0, posicao_s=ini0)
        print(f"{ouvido} retomado: apresentação {ap0 + 1}, {ini0:.1f} s | Uints {ne - N} ramos {nr}", file=log, flush=True)
    for ap, grav in enumerate(gravs):
        if ap < ap0:
            continue
        dur = min(duracao(grav), float(os.environ.get("V19_MAXDUR", "1e9")))
        if ap == ap0 and B0 is not None:
            B, ini, c0, ne0, nr0 = B0, ini0, c0_salvo, ne0_salvo, nr0_salvo
        else:
            B = m18.Borda(P, par); c0 = cont.copy(); ne0, nr0 = ne, nr; ini = 0.0
        CC = None
        if BORDA == "continua":
            # som da apresentação inteira (leitura, cabeça, microfone e nível do reflexo sem cortes; refeito igual na retomada,
            # porque depende só do arquivo); cóclea em pedaços com o estado dos filtros guardado
            inicio_entrada = time.perf_counter()
            mic_c, nivel_c = entrada_continua(grav, dur); CC = coclea.CocleaContinua()
            medir("entrada_audio", inicio_entrada, apresentacao=ap + 1)
            if ap == ap0 and B0 is not None:
                assert CC0 is not None, "estado salvo sem a cóclea contínua"
                CC.hist = CC0["hist"].copy(); CC.zi = [z.copy() for z in CC0["zi"]]
        while ini < dur - 1e-6:
            if time.time() - ult_salvo[0] > SALVAR_CADA:
                salvar(ap, ini, B, c0, ne0, nr0, CC); ult_salvo[0] = time.time()
                print(f"{ouvido} estado salvo: apresentação {ap + 1}, {ini:.1f} s", file=log, flush=True)
            if time.time() - t_ini > LIMITE or (PAUSA is not None and (ap, round(ini, 3)) == PAUSA and (ap, round(ini, 3)) != PARTIDA):
                # [03/12] V19_PAUSA="ap,s": pausa forçada uma vez nesse ponto (teste de que a retomada reproduz a execução contínua)
                salvar(ap, ini, B, c0, ne0, nr0, CC)
                print(f"{ouvido} pausa (estado salvo): apresentação {ap + 1}, {ini:.1f} s", file=log, flush=True)
                sys.exit(3)
            inicio_bloco = time.perf_counter()
            fim = min(ini + BLOCO, dur)
            contexto = dict(apresentacao=ap+1, inicio_audio_s=ini, fim_audio_s=fim)
            inicio_borda = time.perf_counter()
            if BORDA == "continua":
                i0, i1 = int(round(ini * cena.FS)), min(int(round(fim * cena.FS)), len(nivel_c))
                D = CC.processar(mic_c[ouvido][i0:i1], reflexo_db=coclea.atenuacao_reflexo(nivel_c[i0:i1]))
            else:
                a0 = max(0.0, ini - AQUEC)
                mic, _, nivel = cena.microfones(a0, fim - a0, str(grav), cru=True)
                aten = coclea.atenuacao_reflexo(nivel)
                Dfull = coclea.comando(mic[ouvido], reflexo_db=aten)
                w = int(round((ini - a0) * cena.FS)); n = int(round((fim - ini) * cena.FS))
                D = Dfull[:, w:w + n]
            ev = B.rodar(D, ini, cap=int(os.environ.get("V19_CAP", 3_000_000)))
            T = np.concatenate([e[0] for e in ev]); F = np.concatenate([np.full(len(e[0]), b) for b, e in enumerate(ev)])
            K = np.concatenate([e[1] for e in ev]).astype(np.int64); M = np.concatenate([e[2] for e in ev]).astype(np.float64)
            o = np.argsort(T, kind="stable")
            medir("borda", inicio_borda, **contexto)
            chamar(T[o] + T0, off[F[o]] + K[o], M[o], T0 + fim, **contexto)
            if _METRICAS:
                medir("bloco", inicio_bloco, razao=round((time.perf_counter()-inicio_bloco)/(fim-ini), 6), **contexto)
            print(f"{ouvido} ap{ap + 1} {pathlib.Path(grav).stem} {fim:6.1f}/{dur:.1f} s | Uints {ne - N} ramos {nr} "
                  f"disparos {cont[12]} | {time.time() - t_ini + t_antes:.0f} s", file=log, flush=True)
            ini = fim
        chamar(np.zeros(0), np.zeros(0, np.int64), np.zeros(0), T0 + dur + 0.2, apresentacao=ap+1, drenagem=True)  # termina o que ficou no heap
        inst.append(dict(apresentacao=ap + 1, correcoes=CORRECOES, gravacao=pathlib.Path(grav).stem, inicio=T0, dur=dur, ne=int(ne), nr=int(nr),
                         uints=int(ne - N), uints_novas=int(ne - ne0), ustr=int(nu_n[0]), ramos=int(nr), ramos_novos=int(nr - nr0),
                         contadores={k: int(v) for k, v in zip(sdom.CONTADORES, cont - c0)},
                         u_nin=u_[11][N:ne].copy(), r_part=r_[6][:nr].copy(), tr=tr_cnt[:N].copy(), rch=r_ch[:nr].copy(),
                         rho=r_[16][:nr].copy(), rgan=r_[20][:nr].copy(), rper=r_[21][:nr].copy(), nu=u_[12][N:ne].copy(), nut=u_[13][N:ne].copy()))
        # [rodada final] eferentes por Uint ao fim da apresentação (contando os que crescem), para a medida do erro
        # "dispara sem eferente" [R 4a]: disparou numa apresentação e terminou a seguinte sem nenhum eferente
        viv = r_[5][:nr] >= 0; srcs = r_[0][:nr][viv]
        inst[-1]["nef"] = np.bincount(srcs[srcs >= N] - N, minlength=ne - N).astype(np.int32)
        if (CORR & 128) and ap < len(gravs) - 1:
            res = np.zeros(len(sdom.RES_INTERVALO), np.int64)
            inicio_intervalo = time.perf_counter()
            sdom.intervalo(CORR, N, ne, nr, npar, int(glob[0]), r_[5], r_s, r_pa, r_[16], r_[0], r_[1], r_[8], r_[9], r_[11], r_[12],
                           r_[22], r_[23], p_[0], p_[1], p_[2], p_[6], p_[7], p_[8], p_[9], p_morto, pslot, mem, nmem, S["eu"], u_dead,
                           S["ex"], S["ey"], S["ez"], celas, b_id, b_next, res,
                           (T0 + dur + SILENCIO + DIA_) if DIA_ > 0 else 0.0, r_[17], r_[18], r_[19], r_[20], r_[21], r_[4], cont, u_[12], u_[13], r_[6], u_[11], r_nin0,
                           int(nu_n[0]), ux, uy, uz, ustr_dead, ustr_vazia, ustr_teve)
            medir("intervalo", inicio_intervalo, apresentacao=ap+1)
            intervalos.append({k: int(v) for k, v in zip(sdom.RES_INTERVALO, res)})
            inst[-1]["intervalo"] = intervalos[-1]
            print(f"{ouvido} intervalo depois da ap{ap + 1}: " + "; ".join(f"{k} {v}" for k, v in intervalos[-1].items()), file=log, flush=True)
        if CORR & 128:
            inst[-1]["rs"] = r_s[:nr].copy(); inst[-1]["rok"] = r_[5][:nr].copy(); inst[-1]["udead"] = u_dead[N:ne].copy()
            inst[-1]["ustrdead"] = ustr_dead[:nu_n[0]].copy()
        T0 += dur + SILENCIO + (DIA_ if ((CORR & 128) and ap < len(gravs) - 1) else 0.0)   # [R 1b] o dia do intervalo passa no relógio (E: não)
        salvar(ap + 1, 0.0, None, cont.copy(), ne, nr)
    for nome_, c_, arr_ in (("passos", cont[15], log_s), ("disparos", cont[12], log_f), ("ramos", cont[6], log_r), ("marcas do nervo", cont[18], log_t), ("participações da amostra", cont[50], log_p)):
        if c_ > len(arr_): print(f"{ouvido} AVISO: registro de {nome_} cheio: {c_} ocorrências, {len(arr_)} guardadas", file=log, flush=True)
    inicio_exportacao = time.perf_counter()
    np.savez_compressed(DADOS / f"{PRE}-{ouvido}.npz", N=N, px=x, py=y, pz=z, cond=COND, xfolha=XFOLHA, log_s=log_s[:min(cont[15], len(log_s))], log_r=log_r[:min(cont[6], len(log_r))], log_f=log_f[:min(cont[12], len(log_f))], p_a=p_[0][:npar], p_b=p_[1][:npar], p_u=p_[2][:npar], p_t=p_t[:npar], u_nin=u_[11][N:ne], r_atr=r_[3][:nr], r_part=r_[6][:nr],
                        ex=S["ex"][N:ne], ey=S["ey"][N:ne], ez=S["ez"][N:ne], log_u=log_u[:ne - N],
                        r_src=r_[0][:nr], r_dst=r_[1][:nr], r_len=r_[2][:nr], r_ok=r_[5][:nr], r_born=r_[10][:nr], r_f=r_[4][:nr],
                        r_sem=r_[7][:nr], log_t=log_t[:cont[18]], nervo=NERVO, tr_passos=12 * NERVO, pxe=xe, pye=ye, pze=ze, banda=banda, modo=MODO, braco=braco, ux=ux[:nu_n[0]], uy=uy[:nu_n[0]], uz=uz[:nu_n[0]], pu=pu,
                        log_g=log_g[:nu_n[0] - NU0], nu0=NU0, eu=S["eu"][N:ne], log_p=log_p[:min(cont[50], len(log_p))],
                        **{f"ap{i['apresentacao']}_tr": i.pop("tr") for i in inst},
                        **{f"ap{i['apresentacao']}_rch": i.pop("rch") for i in inst},
                        **{f"ap{i['apresentacao']}_u_nin": i.pop("u_nin") for i in inst},
                        **{f"ap{i['apresentacao']}_r_part": i.pop("r_part") for i in inst},
                        **{f"ap{i['apresentacao']}_{k}": i.pop(k) for i in inst for k in ("rho", "rgan", "rper", "nu", "nut", "nef", "rs", "rok", "udead", "ustrdead") if k in i},
                        resumo=json.dumps(inst))
    (DADOS / f"{PRE}-{ouvido}.json").write_text(json.dumps(inst, ensure_ascii=False, indent=1))
    medir("exportar", inicio_exportacao)
    print("fim", ouvido, f"{time.time() - t_ini + t_antes:.0f} s", file=log, flush=True)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], [pathlib.Path(g).resolve() for g in sys.argv[3:]])
