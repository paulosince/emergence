#!/usr/bin/env python3
"""T24 — caixas de presença (AABB). PROTOCOLO-T24-AABB-PRESENCA.md (22/12/2026) e T24-RODADA-2-DESENHO.md.

Instrumento de auditoria. Não importa código Rust e não lê settings.rs: os tamanhos vêm das decisões
S-04, S-10, S-39, S-62 e S-67 a S-72, escritos aqui de novo, e a geometria é reconstruída do zero a cada evento.

Rodada 2 (revisão de Paulo, 22/12/2026):
  - caixa de BUSCA (envelope: o trecho inteiro do avanço desde o início) separada da OCUPAÇÃO efetiva em cada
    tick: a ponta avança em passos de no máximo uma unidade, um a cada k ticks, N = teto do comprimento,
    posição exata a + (b - a) * s / N; para cada par, o primeiro tick de contato pela ocupação;
  - incerteza da grade em S-65 contada como "indeterminado";
  - identidades das caixas lidas conferidas; custo com Cpro e ramos de tamanhos diferentes (caracterização);
  - estado comparado ao fim de cada instante na permutação.

  gen                     -> fx/casos.csv, fx/contatos.jsonl, fx/desempenho.csv, conversao.jsonl, manifesto.json
  verify TRACE            -> eixo obrigatório. Falha = código 1.
  verify-defeito TRACE    -> o traço de um defeito plantado PRECISA reprovar; reprova = código 0.
  carac TRACE             -> caracterização sem meta.
  perf ARQ...             -> resumo do custo por tipo de evento.

Unidades: 1 unidade = 100 pm (S-02); 1 tick = 1 ns (S-01). Intervalos fechados. Tangência conta como toque.
Pares verificados: corpos vivos de unidades diferentes (segmentos da mesma Upro não são comparados entre si).
"""
import json, sys, random, math, hashlib, statistics
from fractions import Fraction as Q
from pathlib import Path

SEED = 0x7240_2212  # fixada antes de qualquer execução (rodada 1); a rodada 2 mantém a semente
UM = 10_000         # unidades por µm (S-02)
I64_MIN, I64_MAX = -2**63, 2**63 - 1

# Decisões (diâmetros em µm, convertidos aqui):
R_UINT = 15 * UM // 2                  # S-68: 15 µm
R_TERR = 50 * UM // 2                  # S-62: território de 50 µm (presença, decisão de 19/12)
R_USTR_CORPO = 8 * UM // 2             # S-72: 8 µm (dentro do território)
R2_UPRO0 = (8 * UM // 10 // 2) ** 2    # S-69: 0,8 µm na origem
R2_UPROMIN = (2 * UM // 10 // 2) ** 2  # S-70: mínimo 0,2 µm
R2_FILO = (2 * UM // 10 // 2) ** 2     # S-71: 0,2 µm
FILO_MAX = 3 * UM                      # S-39: 3 µm
K_MIN = 6_206_897                      # S-10: teto de 58 µm/h, em ticks por unidade
K_MAX = 7_500_000                      # S-04: basal de 0,8 µm/min
assert (R_UINT, R_TERR, R2_UPRO0, R2_UPROMIN, R2_FILO) == (75_000, 250_000, 16_000_000, 1_000_000, 1_000_000)
assert R_USTR_CORPO < R_TERR

def out(**k): print(json.dumps(k, ensure_ascii=False)); sys.stdout.flush()

# ------------------------------------------------------------------ geometria exata
def ceil_sqrt(s):
    r = math.isqrt(s)
    return r if r * r == s else r + 1

def piso_menos(q, s):
    """Maior inteiro L com L <= q - raiz(s), q racional."""
    L = math.floor(q) - ceil_sqrt(s)
    x = q - (L + 1)
    return L + 1 if x >= 0 and x * x >= s else L

def teto_mais(q, s):
    """Menor inteiro H com H >= q + raiz(s)."""
    H = math.ceil(q) + ceil_sqrt(s)
    x = (H - 1) - q
    return H - 1 if x >= 0 and x * x >= s else H

def caixa_min(a, b, s):
    """Menor caixa inteira que contém a cápsula (segmento a-b, pontas racionais ou inteiras, raio² s)."""
    return tuple(piso_menos(min(a[k], b[k]), s) for k in range(3)) + tuple(teto_mais(max(a[k], b[k]), s) for k in range(3))

def cabe_i64(bx): return all(I64_MIN <= v <= I64_MAX for v in bx)

def uniao(bs):
    bs = list(bs)
    if not bs: return None
    return tuple(min(b[k] for b in bs) for k in range(3)) + tuple(max(b[k + 3] for b in bs) for k in range(3))

def cruzam(x, y): return all(x[k] <= y[k + 3] and y[k] <= x[k + 3] for k in range(3))
def contem(x, y): return all(x[k] <= y[k] and y[k + 3] <= x[k + 3] for k in range(3))

def sub(a, b): return tuple(a[k] - b[k] for k in range(3))
def dot(a, b): return sum(a[k] * b[k] for k in range(3))

def d2_ponto_seg(p, a, b):
    ab = sub(b, a); ap = sub(p, a); L = dot(ab, ab)
    if L == 0: return Q(dot(ap, ap))
    t = Q(dot(ap, ab), L); t = min(max(t, Q(0)), Q(1))
    v = tuple(Q(ap[k]) - t * ab[k] for k in range(3))
    return dot(v, v)

def d2_seg_seg(p1, q1, p2, q2):
    """Distância² exata (racional) entre dois segmentos: mínimo da quadrática no quadrado [0,1]²."""
    cands = [d2_ponto_seg(p1, p2, q2), d2_ponto_seg(q1, p2, q2), d2_ponto_seg(p2, p1, q1), d2_ponto_seg(q2, p1, q1)]
    d1, d2_, r = sub(q1, p1), sub(q2, p2), sub(p1, p2)
    a, e, b, c, f = dot(d1, d1), dot(d2_, d2_), dot(d1, d2_), dot(d1, r), dot(d2_, r)
    den = a * e - b * b
    if den > 0:
        s = Q(b * f - c * e, den); t = Q(a * f - b * c, den)
        if 0 <= s <= 1 and 0 <= t <= 1:
            v = tuple(Q(r[k]) + s * d1[k] - t * d2_[k] for k in range(3))
            cands.append(dot(v, v))
    return min(cands)

def tocam(g1, g2):
    """Fechado: distância <= r1 + r2, com r = raiz exata de s (sem raiz: compara quadrados com sinal conhecido)."""
    (a1, b1, s1), (a2, b2, s2) = g1[:3], g2[:3]
    d2 = d2_seg_seg(a1, b1, a2, b2)
    k = d2 - s1 - s2
    return k <= 0 or k * k <= 4 * s1 * s2

def folga(g, bx):
    a, b, s = g[:3]
    r = math.sqrt(s); L = math.sqrt(dot(sub(b, a), sub(b, a)))
    vol = math.pi * s * L + 4 / 3 * math.pi * r ** 3   # só caracterização
    vb = 1.0
    for k in range(3): vb *= (bx[k + 3] - bx[k])
    return vb / vol

def passos(a, b): return ceil_sqrt(dot(sub(b, a), sub(b, a)))   # N = teto do comprimento (decisão de 22/12)

def ocup(g, t):
    """Geometria ocupada no tick t: g = (a, b, s2, t0, k, N) para segmentos que crescem; esferas e filopódios inteiros."""
    a, b, s2 = g[:3]
    if len(g) == 3 or g[5] == 0: return (a, b, s2)
    t0, k, N = g[3:]
    s = 0 if t < t0 else min(N, (t - t0) // k)
    return (a, tuple(a[i] + Q((b[i] - a[i]) * s, N) for i in range(3)), s2)

# ------------------------------------------------------------------ mundo de referência (independente do Rust)
class Ref:
    def __init__(s):
        s.folhas = {}     # chave -> geometria (a, b, raio²[, t0, k, N])
        s.dono = {}       # chave de folha -> identidade da unidade (para excluir pares internos da mesma Upro)
        s.ramos = {}      # b -> dict(upro, pai, filhos, segs, ponta, r2, filos)
        s.upros = {}      # id -> cpro
        s.cpros = {}      # c -> set(upros)
        s.filo = {}       # f -> ramo
        s.uints, s.ustrs = set(), set()

    def folhas_ramo(s, b):
        r = s.ramos[b]
        ks = [f"G:{b}:{i}" for i in r["segs"]] + [f"F:{f}" for f in sorted(r["filos"])]
        for c in r["filhos"]: ks += s.folhas_ramo(c)
        return ks

    def esperado(s):
        """Caixas de busca esperadas: folhas mínimas (envelope) e grupos como união exata das folhas da subárvore."""
        e = {k: caixa_min(*g[:3]) for k, g in s.folhas.items()}
        for b in s.ramos: e[f"B:{b}"] = uniao(e[k] for k in s.folhas_ramo(b))
        raiz = {r["upro"]: b for b, r in s.ramos.items() if r["pai"] is None}
        for u in s.upros: e[f"P:{u}"] = e[f"B:{raiz[u]}"]
        for c, us in s.cpros.items():
            if us: e[f"C:{c}"] = uniao(e[f"P:{u}"] for u in us)
        return e

    def partes(s, k):
        """Partes diretas de uma caixa de grupo (o que a recomposição local pode ler)."""
        if k.startswith("B:"):
            b = int(k[2:]); r = s.ramos.get(b)
            if r is None: return set()
            return {f"G:{b}:{i}" for i in r["segs"]} | {f"F:{f}" for f in r["filos"]} | {f"B:{c}" for c in r["filhos"]}
        if k.startswith("P:"):
            u = int(k[2:])
            return {f"B:{b}" for b, r in s.ramos.items() if r["pai"] is None and r["upro"] == u}
        if k.startswith("C:"):
            return {f"P:{u}" for u in s.cpros.get(int(k[2:]), ())}
        return set()

    def caminho(s, b):
        ks = []
        while b is not None:
            ks.append(f"B:{b}"); up = s.ramos[b]["upro"]; b = s.ramos[b]["pai"]
        return ks + [f"P:{up}", f"C:{s.upros[up]}"]

    def novo_seg(s, a, z, s2, t, k):
        g = (tuple(a), tuple(z), s2, t, k, passos(a, z))
        if dot(sub(z, a), sub(z, a)) >= 2**64 or not cabe_i64(caixa_min(*g[:3])): raise OverflowError
        return g

    def aplicar(s, t, c):
        """Retorna (novas folhas, chaves que o evento pode escrever) ou levanta OverflowError antes de mudar o estado."""
        P = lambda i: (int(c[i]), int(c[i + 1]), int(c[i + 2]))
        N = lambda i: int(c[i])
        tipo = c[0]
        if tipo in ("UINT", "USTR"):
            i, x = N(1), P(2); r = R_UINT if tipo == "UINT" else R_TERR
            k = ("U:" if tipo == "UINT" else "S:") + str(i)
            g = (x, x, r * r)
            if not cabe_i64(caixa_min(*g)): raise OverflowError
            s.folhas[k] = g; s.dono[k] = k
            (s.uints if tipo == "UINT" else s.ustrs).add(i)
            return [k], {k}
        if tipo == "SOME":
            i = N(1); s.uints.remove(i); k = f"U:{i}"
            del s.folhas[k]; del s.dono[k]
            return [], {k}
        if tipo == "UPRO":
            i, cp, b, a, z, kk = N(1), N(2), N(3), P(4), P(7), N(10)
            g = s.novo_seg(a, z, R2_UPRO0, t, kk)
            s.upros[i] = cp; s.cpros.setdefault(cp, set()).add(i)
            s.ramos[b] = dict(upro=i, pai=None, filhos=[], segs=[0], ponta=z, r2=R2_UPRO0, filos=set())
            k = f"G:{b}:0"; s.folhas[k] = g; s.dono[k] = f"P:{i}"
            return [k], {k} | set(s.caminho(b))
        if tipo == "CRESCE":
            b, z, kk = N(1), P(2), N(5); r = s.ramos[b]
            g = s.novo_seg(r["ponta"], z, r["r2"], t, kk)
            i = len(r["segs"]); r["segs"].append(i); r["ponta"] = z
            k = f"G:{b}:{i}"; s.folhas[k] = g; s.dono[k] = f"P:{r['upro']}"
            return [k], {k} | set(s.caminho(b))
        if tipo == "DIVIDE":
            b, c1, z1, c2, z2, kk = N(1), N(2), P(3), N(6), P(7), N(10); r = s.ramos[b]
            r2 = R2_UPROMIN if r["r2"] // 2 <= R2_UPROMIN else r["r2"] // 2
            assert r2 == R2_UPROMIN or r["r2"] == 2 * r2     # metade exata da área (S-70)
            gs = [s.novo_seg(r["ponta"], z1, r2, t, kk), s.novo_seg(r["ponta"], z2, r2, t, kk)]
            novas, esc = [], set(s.caminho(b))
            for cid, g in zip((c1, c2), gs):
                s.ramos[cid] = dict(upro=r["upro"], pai=b, filhos=[], segs=[0], ponta=g[1], r2=r2, filos=set())
                r["filhos"].append(cid)
                k = f"G:{cid}:0"; s.folhas[k] = g; s.dono[k] = f"P:{r['upro']}"
                novas.append(k); esc |= {k, f"B:{cid}"}
            return novas, esc
        if tipo == "PODA":
            b = N(1); r = s.ramos[b]; pai, up = r["pai"], r["upro"]
            esc = set(s.caminho(b))
            def remover(x):
                rr = s.ramos.pop(x)
                for i in rr["segs"]: k = f"G:{x}:{i}"; del s.folhas[k]; del s.dono[k]; esc.add(k)
                for f in rr["filos"]: k = f"F:{f}"; del s.folhas[k]; del s.dono[k]; del s.filo[f]; esc.add(k)
                for c2 in rr["filhos"]: esc.add(f"B:{c2}"); remover(c2)
            remover(b)
            if pai is not None: s.ramos[pai]["filhos"].remove(b)
            else:
                cp = s.upros.pop(up); s.cpros[cp].discard(up)
                if not s.cpros[cp]: del s.cpros[cp]
            return [], esc
        if tipo == "FILO":
            f, b, z = N(1), N(2), P(3); r = s.ramos[b]
            g = (tuple(r["ponta"]), z, R2_FILO)
            assert d2_ponto_seg(z, r["ponta"], r["ponta"]) <= FILO_MAX ** 2
            if not cabe_i64(caixa_min(*g)): raise OverflowError
            r["filos"].add(f); s.filo[f] = b
            k = f"F:{f}"; s.folhas[k] = g; s.dono[k] = f"P:{r['upro']}"
            return [k], {k} | set(s.caminho(b))
        if tipo == "FRECOLHE":
            f = N(1); b = s.filo.pop(f); s.ramos[b]["filos"].discard(f)
            k = f"F:{f}"; del s.folhas[k]; del s.dono[k]
            return [], {k} | set(s.caminho(b))
        if tipo == "FTODOS":
            b = N(1); r = s.ramos[b]; esc = set(s.caminho(b))
            for f in sorted(r["filos"]):
                k = f"F:{f}"; del s.folhas[k]; del s.dono[k]; del s.filo[f]; esc.add(k)
            r["filos"] = set()
            return [], esc
        raise ValueError(tipo)

# ------------------------------------------------------------------ geração dos casos
def vetor(rng, L):
    """Vetor inteiro de comprimento <= L em direção sorteada (dado da bancada, não é a regra S-40)."""
    while True:
        v = [rng.randint(-1000, 1000) for _ in range(3)]
        n2 = sum(x * x for x in v)
        if 0 < n2 <= 10**6: break
    n = math.isqrt(n2) + 1
    return [(1 if x >= 0 else -1) * (abs(x) * L // n) for x in v]   # trunca para zero: comprimento <= L

def mais(p, v): return [p[k] + v[k] for k in range(3)]
def dur(a, b, k): return passos(a, b) * k

class Hist:
    """Construtor de histórias com relógio: um ramo só divide, cresce ou emite filopódio depois de terminar o avanço."""
    def __init__(s, rng=None, base_id=0):
        s.ev, s.T, s.ocup, s.ponta = [], 0, {}, {}
        s.rng = rng or random.Random(0)
        s.ids = iter(range(base_id + 1, base_id + 10**7))
    def nid(s): return next(s.ids)
    def k(s): return s.rng.randint(K_MIN, K_MAX)
    def passo(s, dt=None): s.T += s.rng.randint(1, 10**9) if dt is None else dt
    def livre(s, b): s.T = max(s.T, s.ocup.get(b, 0))
    def add(s, *e): s.ev.append([s.T, *e])
    def uint(s, i, p): s.add("UINT", i, *p)
    def ustr(s, i, p): s.add("USTR", i, *p)
    def upro(s, u, cp, b, a, z, k=None):
        k = k or s.k(); s.add("UPRO", u, cp, b, *a, *z, k); s.ocup[b] = s.T + dur(a, z, k); s.ponta[b] = list(z)
    def cresce(s, b, z, k=None):
        s.livre(b); k = k or s.k(); a = s.ponta[b]; s.add("CRESCE", b, *z, k); s.ocup[b] = s.T + dur(a, z, k); s.ponta[b] = list(z)
    def divide(s, b, c1, z1, c2, z2, k=None):
        s.livre(b); k = k or s.k(); a = s.ponta[b]; s.add("DIVIDE", b, c1, *z1, c2, *z2, k)
        for c, z in ((c1, z1), (c2, z2)): s.ocup[c] = s.T + dur(a, z, k); s.ponta[c] = list(z)
    def filo(s, f, b, z): s.livre(b); s.add("FILO", f, b, *z)

def historia(rng, nome, n_eventos, regiao, n_ustr=3, n_uint=4, n_upro=4, base_id=0):
    h = Hist(rng, base_id)
    def pt(): return [rng.randint(-regiao, regiao) for _ in range(3)]
    ustrs = []
    for _ in range(n_ustr):
        p = pt(); ustrs.append(p); h.ustr(h.nid(), p); h.passo()
    uints = []
    for j in range(n_uint):
        i = h.nid(); p = ustrs[j % len(ustrs)] if j % 2 == 0 else pt()   # metade nasce na posição de uma Ustr (S-51)
        uints.append(i); h.uint(i, p); h.passo()
    folhas, filos, raizes, filhos = [], {}, {}, {}
    cpro = h.nid()
    def nova_upro():
        u, b = h.nid(), h.nid(); a = pt(); z = mais(a, vetor(rng, rng.randint(5, 20) * UM))
        h.upro(u, cpro, b, a, z); folhas.append(b); filos[b] = []; raizes[b] = u; h.passo()
    for _ in range(n_upro): nova_upro()
    while len(h.ev) < n_eventos:
        x = rng.random()
        if not folhas: nova_upro(); continue
        b = rng.choice(folhas)
        if x < 0.35:
            h.cresce(b, mais(h.ponta[b], vetor(rng, rng.randint(2, 20) * UM)))
        elif x < 0.47:
            c1, c2 = h.nid(), h.nid(); p0 = h.ponta[b]
            h.divide(b, c1, mais(p0, vetor(rng, rng.randint(3, 12) * UM)), c2, mais(p0, vetor(rng, rng.randint(3, 12) * UM)))
            folhas.remove(b); folhas += [c1, c2]; filos[c1] = []; filos[c2] = []; filhos[b] = [c1, c2]
        elif x < 0.67:
            if len(filos[b]) >= 6: continue
            f = h.nid(); h.filo(f, b, mais(h.ponta[b], vetor(rng, FILO_MAX))); filos[b].append(f)
        elif x < 0.75:
            if not filos[b]: continue
            f = filos[b].pop(rng.randrange(len(filos[b]))); h.add("FRECOLHE", f)
        elif x < 0.80:
            h.add("FTODOS", b); filos[b] = []
        elif x < 0.88:
            if b in raizes and rng.random() < 0.7: continue
            h.add("PODA", b)
            pilha = [b]
            while pilha:
                y = pilha.pop()
                if y in folhas: folhas.remove(y)
                filos.pop(y, None); pilha += filhos.get(y, [])
            raizes.pop(b, None)
            for p_, fs in filhos.items():
                if b in fs and p_ in filos and not any(f_ in filos for f_ in fs) and p_ not in folhas: folhas.append(p_)
        elif x < 0.92:
            if not uints: continue
            i = uints.pop(rng.randrange(len(uints))); h.add("SOME", i)
        elif x < 0.96:
            i = h.nid(); p = rng.choice(ustrs) if rng.random() < 0.5 else pt(); uints.append(i); h.uint(i, p)
        else:
            nova_upro(); continue
        h.passo()
    return nome, h.ev

def casos_fixos():
    C = []
    R = R_UINT
    def H(): return Hist()
    # 01 origem: cria e remove
    h = H(); h.uint(1, (0, 0, 0)); h.passo(1); h.add("SOME", 1); h.passo(1)
    h.upro(2, 9, 3, (0, 0, 0), (5 * UM, 0, 0), K_MIN); h.passo(1); h.add("PODA", 3)
    C.append(("01-origem", h.ev))
    # 02 sinais: coordenadas negativas e mínimo negativo
    h = H(); h.upro(1, 9, 2, (-2500, -1, -7), (-4000, -3, -9), K_MIN); h.filo(3, 2, (-4001, -2, -30008)); h.passo(1)
    h.uint(4, (-75_000, 0, 0)); h.uint(5, (75_000, 0, 0))
    C.append(("02-sinais", h.ev))
    # 03 igualdades: esferas a 2R-1, 2R, 2R+1; territórios a 50 µm ± 1 unidade; cápsula tangente à Uint
    h = H(); i = 100
    for dx in (2 * R - 1, 2 * R, 2 * R + 1):
        h.uint(i, (0, 1_000_000 * (i - 99), 0)); h.passo(1); h.uint(i + 1, (dx, 1_000_000 * (i - 99), 0)); h.passo(1); i += 2
    for dx in (2 * R_TERR - 1, 2 * R_TERR, 2 * R_TERR + 1):
        h.ustr(i, (0, 0, 1_000_000 * (i - 99))); h.passo(1); h.ustr(i + 1, (dx, 0, 1_000_000 * (i - 99))); h.passo(1); i += 2
    for d in (R + 4000 - 1, R + 4000, R + 4000 + 1):   # raio² 16e6 => raio exato 4000
        y = 5_000_000 + 1_000_000 * i
        h.uint(i, (0, y, 0)); h.passo(1); h.upro(i + 1, 9, i + 2, (-50_000, y + d, 0), (50_000, y + d, 0), K_MIN); h.passo(1); i += 3
    C.append(("03-igualdades", h.ev))
    # 04 caixas excedentes: esferas separadas cujas caixas se cruzam
    h = H(); h.uint(1, (0, 0, 0)); h.passo(1); h.uint(2, (2 * R - 1000, 2 * R - 1000, 0)); C.append(("04-excedente", h.ev))
    # 05 extremos compartilhados: dois filhos com o mesmo máximo em x; poda um, depois o outro
    h = H(); h.upro(1, 9, 2, (0, 0, 0), (10 * UM, 0, 0), K_MIN)
    h.divide(2, 3, (30 * UM, 5 * UM, 0), 4, (30 * UM, -5 * UM, 0), K_MIN); h.passo(1); h.add("PODA", 3); h.passo(1); h.add("PODA", 4)
    C.append(("05-extremos", h.ev))
    # 06 ciclo: cresce, divide até o mínimo, filopódios, recolhe, poda a Upro e renasce na mesma posição com nova identidade
    h = H(); h.upro(1, 9, 2, (0, 0, 0), (10 * UM, 0, 0), K_MIN); h.cresce(2, (15 * UM, 2 * UM, 0), K_MIN)
    h.divide(2, 3, (20 * UM, 6 * UM, 0), 4, (20 * UM, -6 * UM, 0), K_MIN)
    h.divide(3, 5, (25 * UM, 9 * UM, 0), 6, (25 * UM, 3 * UM, 0), K_MIN)
    h.divide(5, 7, (28 * UM, 12 * UM, 0), 8, (28 * UM, 9 * UM, 0), K_MIN)
    h.divide(7, 9, (30 * UM, 14 * UM, 0), 10, (30 * UM, 12 * UM, 0), K_MIN)
    h.divide(9, 11, (31 * UM, 15 * UM, 0), 12, (31 * UM, 14 * UM, 0), K_MIN)
    h.filo(13, 11, (31 * UM + 29_000, 15 * UM, 0)); h.passo(1); h.filo(14, 11, (31 * UM, 15 * UM + 29_000, 0)); h.passo(1)
    h.add("FRECOLHE", 13); h.passo(1); h.add("FTODOS", 11); h.passo(1); h.add("PODA", 2); h.passo(1)
    h.upro(15, 9, 16, (0, 0, 0), (10 * UM, 0, 0), K_MIN)
    C.append(("06-ciclo", h.ev))
    # 07 instante comum: eventos independentes simultâneos em duas ordens (o estado deve coincidir ao fim de cada instante)
    for nm, rev in (("07-perm-a", False), ("07-perm-b", True)):
        h = H()
        base = [lambda: h.upro(1, 9, 2, (0, 0, 0), (10 * UM, 0, 0), K_MIN), lambda: h.upro(3, 8, 4, (0, 50 * UM, 0), (10 * UM, 50 * UM, 0), K_MIN),
                lambda: h.uint(5, (0, -50 * UM, 0))]
        for f in (base[::-1] if rev else base): f()
        h.T = max(h.ocup.values()) + 1
        seg = [lambda: h.add("CRESCE", 2, 20 * UM, 0, 0, K_MIN), lambda: h.add("FILO", 6, 4, 10 * UM, 50 * UM + 29_000, 0), lambda: h.add("SOME", 5)]
        for f in (seg[::-1] if rev else seg): f()
        C.append((nm, h.ev))
    # 09 composição: o mesmo evento local com poucas e com muitas unidades remotas (Uints)
    for nm, n in (("09-comp-pequeno", 3), ("09-comp-grande", 400)):
        h = H(); h.upro(1, 9, 2, (0, 0, 0), (10 * UM, 0, 0), K_MIN); h.divide(2, 3, (15 * UM, 3 * UM, 0), 4, (15 * UM, -3 * UM, 0), K_MIN)
        for j in range(n): h.passo(1); h.uint(1000 + j, (10**9 + 400_000 * j, 0, 0))
        h.cresce(3, (20 * UM, 5 * UM, 0), K_MIN); C.append((nm, h.ev))
    # 09 Cpro: o mesmo evento local com 3, 30 e 400 Upros na mesma Cpro (caracterização)
    for n in (3, 30, 400):
        h = H()
        for j in range(n): h.upro(10 + 2 * j, 9, 11 + 2 * j, (10**8 * j, 0, 0), (10**8 * j + 10 * UM, 0, 0), K_MIN); h.passo(1)
        h.cresce(11, (20 * UM, 5 * UM, 0), K_MIN); C.append((f"09-cpro-{n:03d}", h.ev))
    # 09 ramo: o mesmo evento local com 1, 10 e 50 segmentos no ramo (caracterização)
    for n in (1, 10, 50):
        h = H(); h.upro(1, 9, 2, (0, 0, 0), (UM, 0, 0), K_MIN)
        for j in range(1, n): h.cresce(2, ((j + 1) * UM, (j % 2) * UM, 0), K_MIN)
        h.filo(3, 2, (h.ponta[2][0] + 20_000, h.ponta[2][1], 0)); C.append((f"09-ramo-{n:03d}", h.ev))
    # 10 capacidade: limites de i64; deve haver recusa explícita, sem mutação
    h = H()
    for e in (("UINT", 1, I64_MIN + R, 0, 0), ("UINT", 2, I64_MIN + R - 1, 0, 0), ("UINT", 3, 0, I64_MAX - R, 0), ("UINT", 4, 0, I64_MAX - R + 1, 0),
              ("USTR", 5, 0, 0, I64_MAX - R_TERR + 1), ("UPRO", 6, 9, 7, I64_MAX - 4000, 0, 0, I64_MAX - 4000, 1, 0, K_MIN)):
        h.add(*e); h.passo(1)
    h.T += K_MIN; h.add("CRESCE", 7, I64_MAX - 3999, 1, 0, K_MIN); h.passo(1); h.uint(8, (0, 0, 0))
    C.append(("10-capacidade", h.ev))
    # 12 ocupação: a ponta só encontra a Uint no passo 50.000; outra Uint fica perto do envelope e nunca é tocada
    h = H(); h.uint(1, (129_000, 0, 0)); h.passo(1)
    h.upro(2, 9, 3, (0, 0, 0), (200_000, 0, 0), K_MIN); h.passo(1)
    h.uint(4, (257_000, 57_000, 0)); h.passo(1)            # caixas cruzam perto da ponta; corpos separados (80.610 > 79.000)
    h.T = h.ocup[3] + 1; h.add("PODA", 3)
    C.append(("12-ocupacao", h.ev))
    return C

def transformar(ev, f):
    """Aplica f a todos os pontos (translação, reflexão, troca de eixos); ids, tempos e k ficam iguais."""
    pos = {"UINT": [3], "USTR": [3], "UPRO": [5, 8], "CRESCE": [3], "DIVIDE": [4, 8], "FILO": [4]}
    out_ = []
    for e in ev:
        e = list(e)
        for p in pos.get(e[1], []): e[p:p + 3] = f(e[p:p + 3])
        out_.append(e)
    return out_

def contatos(ev, rng, aleatorias=40):
    """Primeiro tick de contato pela ocupação, para cada par que se toca durante a vida comum. Insere consultas OCUP."""
    ref, nasc, morte, geo, dono = Ref(), {}, {}, {}, {}
    for e in ev:
        antes = set(ref.folhas)
        try: ref.aplicar(e[0], [str(x) for x in e[1:]])
        except OverflowError: continue
        for k in set(ref.folhas) - antes: nasc[k] = e[0]; geo[k] = ref.folhas[k]; dono[k] = ref.dono[k]
        for k in antes - set(ref.folhas): morte[k] = e[0]
    fim = max(e[0] for e in ev) + 1
    ks = sorted(geo)
    cs, novas = [], []
    for i, k1 in enumerate(ks):
        for k2 in ks[i + 1:]:
            if dono[k1] == dono[k2]: continue
            lo = max(nasc[k1], nasc[k2]); hi = min(morte.get(k1, fim), morte.get(k2, fim)) - 1
            if hi < lo: continue
            g1, g2 = geo[k1], geo[k2]
            if not cruzam(caixa_min(*g1[:3]), caixa_min(*g2[:3])): continue
            if not tocam(ocup(g1, hi), ocup(g2, hi)):
                cs.append(dict(k1=k1, k2=k2, nasc=lo, contato=None)); continue
            a, b = lo, hi
            while a < b:
                m = (a + b) // 2
                if tocam(ocup(g1, m), ocup(g2, m)): b = m
                else: a = m + 1
            cs.append(dict(k1=k1, k2=k2, nasc=lo, contato=a))
            for t in sorted({a, a - 1} if a > lo else {a}):
                novas += [[t, "OCUP", k1], [t, "OCUP", k2]]
    segs = [k for k in sorted(geo) if len(geo[k]) == 6]
    for _ in range(aleatorias if segs else 0):   # consultas sorteadas dentro de avanços
        k = rng.choice(segs); g = geo[k]; t = rng.randint(g[3], g[3] + g[4] * g[5])
        novas.append([t, "OCUP", k])
    tudo = [(e[0], 0, n, e) for n, e in enumerate(ev)] + [(e[0], 1, n, e) for n, e in enumerate(novas)]
    tudo.sort(key=lambda x: (x[0], x[1], x[2]))
    return [x[3] for x in tudo], cs

def gen():
    rng = random.Random(SEED)
    casos = casos_fixos()
    for j in range(10):
        casos.append(historia(rng, f"hist-{j:02d}", 160, 40 * UM, base_id=100_000 * j))
    nome, base = historia(rng, "11-inv-base", 120, 30 * UM)
    casos.append((nome, base))
    casos.append(("11-inv-trans", transformar(base, lambda p: [p[0] + 1_234_567, p[1] - 7_654_321, p[2] + 42])))
    casos.append(("11-inv-refl", transformar(base, lambda p: [-p[0], p[1], p[2]])))
    casos.append(("11-inv-perm", transformar(base, lambda p: [p[1], p[2], p[0]])))
    rq = random.Random(SEED ^ 0x0C)
    finais, todos = [], {}
    for nm, ev in casos:
        if nm == "10-capacidade": finais.append((nm, ev)); continue
        ev2, cs = contatos(ev, rq); finais.append((nm, ev2)); todos[nm] = cs
    Path("fx").mkdir(exist_ok=True)
    def escrever(path, cs):
        with open(path, "w") as fh:
            for nm, ev in cs:
                fh.write(f"CASO,{nm}\n")
                for e in ev: fh.write(",".join(str(x) for x in e) + "\n")
    escrever("fx/casos.csv", finais)
    with open("fx/contatos.jsonl", "w") as fh:
        for nm, cs in todos.items():
            for c in cs: fh.write(json.dumps(dict(caso=nm, **c)) + "\n")
    perf = [historia(random.Random(SEED + k), f"perf-{k}", 3000, 400 * UM, n_ustr=40, n_uint=60, n_upro=80, base_id=10**7 * (k + 1)) for k in range(4)]
    escrever("fx/desempenho.csv", perf)
    conversao()
    man = {"seed": SEED, "casos": [n for n, _ in finais], "linhas": sum(len(e) for _, e in finais),
           "sha256": {p: hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in ("fx/casos.csv", "fx/contatos.jsonl", "fx/desempenho.csv", "conversao.jsonl")}}
    Path("manifesto.json").write_text(json.dumps(man, indent=1, ensure_ascii=False))
    out(kind="gen", casos=len(finais), linhas=man["linhas"], contatos=sum(1 for v in todos.values() for c in v if c["contato"] is not None),
        so_busca=sum(1 for v in todos.values() for c in v if c["contato"] is None), perf_eventos=sum(len(e) for _, e in perf))

def conversao():
    """Herança do T23 (caracterização): relação de S-65 antes e depois de converter a distância física à grade de 100 pm.
    Depois da conversão, a relação só é decidida se todo o intervalo de distâncias que arredonda para aquele valor fica
    do mesmo lado da fronteira; senão, é "indeterminado" (rodada 2, ressalva 2 de Paulo)."""
    rng = random.Random(SEED ^ 0x65)
    pm = Q(1, 10**12); passo = 100 * pm; D = Q(50, 10**6)   # 50 µm em metros
    def classe(d): return "sobrepoe" if d < D else ("tangente" if d == D else "separa")
    def na_grade(g):
        lo, hi = (g - Q(1, 2)) * passo, (g + Q(1, 2)) * passo   # distâncias físicas que arredondam para g
        if hi < D: return "sobrepoe"
        if lo > D: return "separa"
        return "indeterminado"
    exemplos = [D - 10 * pm, D, D + 10 * pm] + [D + Q(rng.randint(-200_000, 200_000), 10**15) for _ in range(997)]
    cont = {}
    for d in exemplos:
        g = round(d / passo)
        k = (classe(d), na_grade(g), classe(g * passo))
        cont[k] = cont.get(k, 0) + 1
    with open("conversao.jsonl", "w") as fh:
        for (a, b, c), n in sorted(cont.items()):
            fh.write(json.dumps(dict(kind="conversao-S65", antes=a, grade_com_incerteza=b, grade_direta=c, n=n,
                                     supressao_se_usar_grade_direta=(a == "sobrepoe" and c != "sobrepoe")), ensure_ascii=False) + "\n")
        fh.write(json.dumps(dict(kind="conversao-exemplo", casos=["50µm-10pm", "50µm", "50µm+10pm"],
                                 antes=[classe(d) for d in exemplos[:3]], grade_com_incerteza=[na_grade(round(d / passo)) for d in exemplos[:3]]),
                            ensure_ascii=False) + "\n")

# ------------------------------------------------------------------ leitura do traço
def ler_fx(path="fx/casos.csv"):
    cs, cur = [], None
    for l in Path(path).read_text().splitlines():
        if l.startswith("CASO,"): cur = (l[5:], []); cs.append(cur)
        elif l: cur[1].append(l.split(","))
    return cs

def ler_traco(path):
    cs, cur = {}, None
    for l in Path(path).read_text().splitlines():
        c = l.split(",")
        if c[0] == "CASO": cur = []; cs[c[1]] = cur
        elif c[0] == "E": cur.append(dict(tipo="E", i=int(c[1]), t=int(c[2]), ev=c[3], lidas=int(c[4]), escritas=int(c[5]), ops=[], rd=[]))
        elif c[0] == "X": cur.append(dict(tipo="X", i=int(c[1]), t=int(c[2]), ev=c[3], motivo=c[4], ops=[], rd=[]))
        elif c[0] == "O": cur.append(dict(tipo="O", i=int(c[1]), t=int(c[2]), ev="OCUP", key=c[3],
                                          box=None if c[4] in ("-", "estouro") else tuple(int(x) for x in c[4:10]), bruto=c[4]))
        elif c[0] == "R": cur[-1]["rd"].append(c[1])
        elif c[0] == "W": cur[-1]["ops"].append((c[1], tuple(int(x) for x in c[2:8])))
        elif c[0] == "D": cur[-1]["ops"].append((c[1], None))
    return cs

# ------------------------------------------------------------------ verificação (eixo obrigatório)
def verificar(path, carac=False):
    fx, tr = ler_fx(), ler_traco(path)
    cont = {}
    if Path("fx/contatos.jsonl").exists():
        for l in Path("fx/contatos.jsonl").read_text().splitlines():
            c = json.loads(l); cont.setdefault(c["caso"], []).append(c)
    falhas, stats, finais, custos, por_instante = [], {}, {}, {}, {}
    oc_stats = dict(consultas=0, parciais=0, pares_ocupacao_conferidos=0)
    fp = {"candidatos": 0, "tocam": 0, "por_tipo": {}}
    folgas = {}
    def falha(caso, i, msg): falhas.append(dict(caso=caso, evento=i, motivo=msg))
    for nome, evs in fx:
        t_ = tr.get(nome)
        if t_ is None: falha(nome, -1, "caso ausente no traço"); continue
        if len(t_) != len(evs): falha(nome, -1, f"{len(t_)} linhas no traço, {len(evs)} na entrada"); continue
        ref, est = Ref(), {}
        recusas, snaps, ocx = 0, {}, {}
        n0 = len(falhas)
        for i, (e, r) in enumerate(zip(evs, t_)):
            t = int(e[0])
            if r["i"] != i or r["ev"] != e[1] or r["t"] != t: falha(nome, i, "linha fora de ordem ou instante divergente"); break
            if e[1] == "OCUP":
                key = e[2]; g = ref.folhas.get(key)
                if g is None:
                    if r["bruto"] != "-": falha(nome, i, f"ocupação de folha inexistente {key}"); break
                    continue
                og = ocup(g, t); esp = caixa_min(*og)
                oc_stats["consultas"] += 1; oc_stats["parciais"] += og[1] != tuple(g[1])
                if r["box"] != esp: falha(nome, i, f"ocupação de {key} em t={t}: {r['box']}, esperado {esp}"); break
                if not contem(est[key], r["box"]): falha(nome, i, f"caixa de busca de {key} não contém a ocupação"); break
                ocx[(t, key)] = r["box"]
                # zero falso negativo pela ocupação no instante: contra todas as folhas vivas de outras unidades
                for k, g2 in ref.folhas.items():
                    if k == key or ref.dono[k] == ref.dono[key] or not cruzam(est[key], est[k]): continue
                    o2 = ocup(g2, t)
                    if tocam(og, o2):
                        oc_stats["pares_ocupacao_conferidos"] += 1
                        if not cruzam(r["box"], caixa_min(*o2)): falha(nome, i, f"FALSO NEGATIVO pela ocupação {key} x {k} em t={t}"); break
                if len(falhas) > n0: break
                continue
            try:
                novas, permitidas = ref.aplicar(t, e[1:]); ok_ref = True
            except OverflowError:
                ok_ref = False
            if not ok_ref:
                if r["tipo"] != "X": falha(nome, i, "capacidade excedida sem recusa explícita"); break
                recusas += 1; snaps[t] = dict(est); continue
            if r["tipo"] == "X": falha(nome, i, f"recusa indevida ({r['motivo']})"); break
            for k, b in r["ops"]:
                if b is None: est.pop(k, None)
                else: est[k] = b
            escritas = {k for k, _ in r["ops"]}
            fora = sorted(escritas - permitidas)
            if fora: falha(nome, i, f"escrita fora do caminho local: {fora[:3]}"); break
            lidas_ok = escritas.union(*[ref.partes(k) for k in escritas])
            fora_l = sorted(set(r["rd"]) - lidas_ok)
            if fora_l: falha(nome, i, f"leitura fora do caminho local: {fora_l[:3]}"); break
            if len(r["rd"]) != r["lidas"]: falha(nome, i, "contagem de leituras não confere com as identidades"); break
            custos.setdefault(e[1], []).append((r["lidas"], r["escritas"]))
            esp = ref.esperado()
            if set(est) != set(esp):
                falha(nome, i, f"chaves divergem: sobra {sorted(set(est) - set(esp))[:3]}, falta {sorted(set(esp) - set(est))[:3]}"); break
            dif = [k for k in esp if est[k] != esp[k]]
            if dif:
                k = dif[0]; ok = contem(est[k], esp[k])
                falha(nome, i, f"caixa {k} = {est[k]}, esperado {esp[k]} ({'folga a mais' if ok else 'NÃO CONTÉM o corpo'})"); break
            # zero falso negativo da busca: cada folha nova (envelope inteiro) contra todas as folhas vivas de outras unidades
            for kn in novas:
                gn = ref.folhas[kn]
                for k, g in ref.folhas.items():
                    if k == kn or ref.dono[k] == ref.dono[kn]: continue
                    cx = cruzam(est[kn], est[k])
                    if not cx and not carac: continue
                    tc = tocam(gn, g)
                    if tc and not cx: falha(nome, i, f"FALSO NEGATIVO {kn} x {k}"); break
                    if carac and cx:
                        fp["candidatos"] += 1; fp["tocam"] += tc
                        par = "-".join(sorted((kn[0], k[0])))
                        d = fp["por_tipo"].setdefault(par, [0, 0]); d[0] += 1; d[1] += tc
                if len(falhas) > n0: break
                if carac: folgas.setdefault(kn[0], []).append(folga(gn, est[kn]))
            if len(falhas) > n0: break
            snaps[t] = dict(est)
        if len(falhas) > n0: continue
        # contatos pela ocupação: no tick do primeiro contato as ocupações se tocam e as caixas de busca já se cruzam
        for c in cont.get(nome, []):
            if c["contato"] is None: continue
            tc = c["contato"]
            b1, b2 = ocx.get((tc, c["k1"])), ocx.get((tc, c["k2"]))
            if b1 is None or b2 is None: falha(nome, -1, f"consulta ausente no contato {c['k1']} x {c['k2']} em t={tc}"); break
            if not cruzam(b1, b2): falha(nome, -1, f"FALSO NEGATIVO pela ocupação no primeiro contato {c['k1']} x {c['k2']} em t={tc}"); break
            env = max((tt for tt in snaps if tt <= tc), default=None)
            if env is None or not cruzam(snaps[env][c["k1"]], snaps[env][c["k2"]]):
                falha(nome, -1, f"par não era candidato pela busca no primeiro contato {c['k1']} x {c['k2']}"); break
        stats[nome] = dict(linhas=len(evs), recusas=recusas, caixas_finais=len(est))
        finais[nome] = (est, t_); por_instante[nome] = snaps
    if "10-capacidade" in stats and stats["10-capacidade"]["recusas"] == 0: falha("10-capacidade", -1, "nenhuma recusa")
    # caso 07: mesmo estado ao fim de cada instante nas duas ordens
    if "07-perm-a" in por_instante:
        a, b = por_instante["07-perm-a"], por_instante.get("07-perm-b", {})
        if a != b: falha("07-perm", -1, f"estado depende da ordem em {sorted(t for t in set(a) | set(b) if a.get(t) != b.get(t))[:3]}")
        out(kind="permutacao", instantes_comparados=len(a), iguais=a == b)
    # caso 09: o último evento custa o mesmo com 3 e com 400 Uints remotas; Cpro e ramos são só caracterização
    if "09-comp-pequeno" in finais:
        x = [l for l in finais["09-comp-pequeno"][1] if l["tipo"] == "E"][-1]
        y = [l for l in finais["09-comp-grande"][1] if l["tipo"] == "E"][-1]
        if (x["lidas"], x["escritas"]) != (y["lidas"], y["escritas"]): falha("09-comp", -1, "custo depende de unidades remotas")
        out(kind="composicao-uints-remotas", pequeno=(x["lidas"], x["escritas"]), grande=(y["lidas"], y["escritas"]))
    for pref, rot in (("09-cpro-", "composicao-upros-na-cpro"), ("09-ramo-", "composicao-segmentos-no-ramo")):
        lin = []
        for nm in sorted(n for n in finais if n.startswith(pref)):
            l = [l for l in finais[nm][1] if l["tipo"] == "E"][-1]; lin.append(dict(caso=nm, lidas=l["lidas"], escritas=l["escritas"]))
        if lin: out(kind=rot, medidas=lin)
    if "11-inv-base" in finais:
        B = finais["11-inv-base"][0]
        inv = {"11-inv-trans": lambda x: (x[0] - 1_234_567, x[1] + 7_654_321, x[2] - 42, x[3] - 1_234_567, x[4] + 7_654_321, x[5] - 42),
               "11-inv-refl": lambda x: (-x[3], x[1], x[2], -x[0], x[4], x[5]),
               "11-inv-perm": lambda x: (x[2], x[0], x[1], x[5], x[3], x[4])}
        for nm, f in inv.items():
            if {k: f(v) for k, v in finais[nm][0].items()} != B: falha(nm, -1, "traço não coincide depois de desfazer a transformação")
    return falhas, stats, custos, fp, folgas, oc_stats, cont

def verify():
    falhas, stats, custos, _, _, oc, cont = verificar(sys.argv[2])
    for nm, s in stats.items(): out(kind="caso", caso=nm, **s)
    for tp, v in sorted(custos.items()):
        out(kind="localidade", evento=tp, n=len(v), lidas_max=max(x[0] for x in v), escritas_max=max(x[1] for x in v),
            lidas_media=round(statistics.mean(x[0] for x in v), 2), escritas_media=round(statistics.mean(x[1] for x in v), 2))
    out(kind="ocupacao", **oc, contatos=sum(1 for v in cont.values() for c in v if c["contato"] is not None),
        so_busca=sum(1 for v in cont.values() for c in v if c["contato"] is None))
    for f in falhas: out(kind="falha", **f)
    out(kind="aceite-T24", aprovado=not falhas, falhas=len(falhas))
    sys.exit(0 if not falhas else 1)

def verify_defeito():
    falhas, *_ = verificar(sys.argv[2])
    out(kind="defeito", traco=sys.argv[2], detectado=bool(falhas), primeira=falhas[0] if falhas else None)
    sys.exit(0 if falhas else 1)

def carac():
    falhas, _, _, fp, folgas, _, cont = verificar(sys.argv[2], carac=True)
    c = fp["candidatos"]
    out(kind="falsos-positivos", candidatos=c, tocam=fp["tocam"], fracao_sem_toque=round((c - fp["tocam"]) / c, 4) if c else "sem casos",
        por_par={k: dict(candidatos=v[0], tocam=v[1]) for k, v in sorted(fp["por_tipo"].items())})
    nomes = {"U": "Uint", "S": "Ustr (território)", "G": "segmento de Upro (envelope)", "F": "filopódio"}
    for k, v in sorted(folgas.items()):
        out(kind="folga", corpo=nomes[k], n=len(v), mediana=round(statistics.median(v), 3), minimo=round(min(v), 3), maximo=round(max(v), 3))
    ant = [c_["contato"] - c_["nasc"] for v in cont.values() for c_ in v if c_["contato"] is not None]
    if ant:
        out(kind="antecipacao-da-busca", pares_com_contato=len(ant), contato_ja_no_inicio=sum(1 for a in ant if a == 0),
            mediana_ticks=statistics.median(ant), maximo_ticks=max(ant),
            so_busca_sem_contato=sum(1 for v in cont.values() for c_ in v if c_["contato"] is None))
    if falhas: out(kind="aviso", texto="caracterização sobre traço reprovado", falhas=len(falhas))

def perf():
    linhas = {}
    for p in sys.argv[2:]:
        for l in Path(p).read_text().splitlines()[1:]:
            c = l.split(","); linhas.setdefault(c[0], []).append(dict(arquivo=Path(p).name, n=int(c[1]), p10=int(c[2]), mediana=int(c[3]), p90=int(c[4])))
    for k, v in sorted(linhas.items()): out(kind="custo", evento=k, medidas=v)

if __name__ == "__main__":
    {"gen": gen, "verify": verify, "verify-defeito": verify_defeito, "carac": carac, "perf": perf}[sys.argv[1]]()
