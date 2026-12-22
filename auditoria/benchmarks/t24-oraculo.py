#!/usr/bin/env python3
"""T24 — caixas de presença (AABB). PROTOCOLO-T24-AABB-PRESENCA.md (22/12/2026).

Instrumento de auditoria. Não importa código Rust e não lê settings.rs: os tamanhos vêm das decisões
S-62 e S-67 a S-72, escritos aqui de novo, e a geometria é reconstruída do zero a cada evento.

  gen                     -> fx/casos.csv, fx/desempenho.csv, conversao.jsonl, manifesto.json
  verify TRACE            -> eixo obrigatório: contenção, zero falso negativo, sem fantasma, atualização local,
                             recusa explícita de capacidade, invariâncias, permutação, composição. Falha = código 1.
  verify-defeito TRACE    -> o traço de um defeito plantado PRECISA reprovar; reprova = código 0.
  carac TRACE             -> caracterização sem meta: falsos positivos, folga das caixas.
  perf ARQ...             -> resumo do custo por tipo de evento.

Unidades: 1 unidade = 100 pm (S-02). Intervalos fechados. Tangência conta como toque para a busca.
Pares verificados: corpos vivos de unidades diferentes (segmentos da mesma Upro não são comparados entre si).
"""
import json, sys, random, math, hashlib, statistics
from fractions import Fraction as Q
from pathlib import Path

SEED = 0x7240_2212  # fixada antes de qualquer execução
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
assert (R_UINT, R_TERR, R2_UPRO0, R2_UPROMIN, R2_FILO) == (75_000, 250_000, 16_000_000, 1_000_000, 1_000_000)
assert R_USTR_CORPO < R_TERR

def out(**k): print(json.dumps(k, ensure_ascii=False)); sys.stdout.flush()

# ------------------------------------------------------------------ geometria exata
def ceil_sqrt(s):
    r = math.isqrt(s)
    return r if r * r == s else r + 1

def caixa_min(a, b, s):
    """Menor caixa inteira que contém a cápsula (segmento a-b com raio² s)."""
    r = ceil_sqrt(s)
    return tuple(min(a[k], b[k]) - r for k in range(3)) + tuple(max(a[k], b[k]) + r for k in range(3))

def cabe_i64(bx): return all(I64_MIN <= v <= I64_MAX for v in bx)

def uniao(bs):
    bs = list(bs)
    if not bs: return None
    return tuple(min(b[k] for b in bs) for k in range(3)) + tuple(max(b[k + 3] for b in bs) for k in range(3))

def cruzam(x, y): return all(x[k] <= y[k + 3] and y[k] <= x[k + 3] for k in range(3))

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
    (a1, b1, s1), (a2, b2, s2) = g1, g2
    d2 = d2_seg_seg(a1, b1, a2, b2)
    k = d2 - s1 - s2
    return k <= 0 or k * k <= 4 * s1 * s2

def folga(g, bx):
    a, b, s = g
    r = math.sqrt(s); L = math.sqrt(dot(sub(b, a), sub(b, a)))
    vol = math.pi * s * L + 4 / 3 * math.pi * r ** 3   # só caracterização
    vb = 1.0
    for k in range(3): vb *= (bx[k + 3] - bx[k])
    return vb / vol

# ------------------------------------------------------------------ mundo de referência (independente do Rust)
class Ref:
    def __init__(s):
        s.folhas = {}     # chave -> (a, b, raio²) da geometria exata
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
        """Todas as caixas esperadas: folhas mínimas e grupos como união exata das folhas da subárvore."""
        e = {k: caixa_min(*g) for k, g in s.folhas.items()}
        for b in s.ramos: e[f"B:{b}"] = uniao(e[k] for k in s.folhas_ramo(b))
        raiz = {}
        for b, r in s.ramos.items():
            if r["pai"] is None: raiz[r["upro"]] = b
        for u in s.upros: e[f"P:{u}"] = e[f"B:{raiz[u]}"]
        for c, us in s.cpros.items():
            if us: e[f"C:{c}"] = uniao(e[f"P:{u}"] for u in us)
        return e

    def caminho(s, b):
        ks = []
        while b is not None:
            ks.append(f"B:{b}"); up = s.ramos[b]["upro"]; b = s.ramos[b]["pai"]
        return ks + [f"P:{up}", f"C:{s.upros[up]}"]

    def aplicar(s, c):
        """Retorna (novas folhas, chaves que o evento pode escrever) ou levanta OverflowError."""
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
            i, cp, b, a, z = N(1), N(2), N(3), P(4), P(7)
            g = (a, z, R2_UPRO0)
            if not cabe_i64(caixa_min(*g)): raise OverflowError
            s.upros[i] = cp; s.cpros.setdefault(cp, set()).add(i)
            s.ramos[b] = dict(upro=i, pai=None, filhos=[], segs=[0], ponta=z, r2=R2_UPRO0, filos=set())
            k = f"G:{b}:0"; s.folhas[k] = g; s.dono[k] = f"P:{i}"
            return [k], {k} | set(s.caminho(b))
        if tipo == "CRESCE":
            b, z = N(1), P(2); r = s.ramos[b]
            g = (r["ponta"], z, r["r2"])
            if not cabe_i64(caixa_min(*g)): raise OverflowError
            i = len(r["segs"]); r["segs"].append(i); r["ponta"] = z
            k = f"G:{b}:{i}"; s.folhas[k] = g; s.dono[k] = f"P:{r['upro']}"
            return [k], {k} | set(s.caminho(b))
        if tipo == "DIVIDE":
            b, c1, z1, c2, z2 = N(1), N(2), P(3), N(6), P(7); r = s.ramos[b]
            r2 = max(r["r2"] // 2, R2_UPROMIN) if r["r2"] // 2 > R2_UPROMIN else R2_UPROMIN
            assert r2 == R2_UPROMIN or r["r2"] == 2 * r2     # metade exata da área (S-70)
            gs = [(r["ponta"], z1, r2), (r["ponta"], z2, r2)]
            if not all(cabe_i64(caixa_min(*g)) for g in gs): raise OverflowError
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
            g = (r["ponta"], z, R2_FILO)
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

def historia(rng, nome, n_eventos, regiao, n_ustr=3, n_uint=4, n_upro=4, base_id=0, t0=0):
    ev, t = [], t0
    ids = iter(range(base_id + 1, base_id + 10**6))
    nid = lambda: next(ids)
    def pt(): return [rng.randint(-regiao, regiao) for _ in range(3)]
    ustrs = []
    for _ in range(n_ustr):
        i, p = nid(), pt(); ustrs.append(p); ev.append([t, "USTR", i, *p]); t += 1
    uints = []
    for j in range(n_uint):
        i = nid(); p = ustrs[j % len(ustrs)] if j % 2 == 0 else pt()   # metade nasce na posição de uma Ustr (S-51)
        uints.append(i); ev.append([t, "UINT", i, *p]); t += 1
    folhas = []   # ramos sem filhos (pontas que crescem)
    ramos = {}    # b -> filopódios vivos
    upro_raiz = {}
    cpro = nid()
    def nova_upro():
        nonlocal t
        u, b = nid(), nid(); a = pt(); z = mais(a, vetor(rng, rng.randint(5, 20) * UM))
        ev.append([t, "UPRO", u, cpro, b, *a, *z]); t += 1
        folhas.append(b); ramos[b] = []; upro_raiz[u] = b
        return b
    for _ in range(n_upro): nova_upro()
    pontas = {}
    while len(ev) < n_eventos:
        x = rng.random()
        if not folhas: nova_upro(); continue
        b = rng.choice(folhas)
        if x < 0.35:
            ev.append([t, "CRESCE", b, *mais(ponta_de(ev, b), vetor(rng, rng.randint(2, 20) * UM))])
        elif x < 0.47:
            c1, c2 = nid(), nid(); p0 = ponta_de(ev, b)
            ev.append([t, "DIVIDE", b, c1, *mais(p0, vetor(rng, rng.randint(3, 12) * UM)), c2, *mais(p0, vetor(rng, rng.randint(3, 12) * UM))])
            folhas.remove(b); folhas += [c1, c2]; ramos[c1] = []; ramos[c2] = []
        elif x < 0.67:
            if len(ramos[b]) < 6:
                f = nid(); ev.append([t, "FILO", f, b, *mais(ponta_de(ev, b), vetor(rng, FILO_MAX))]); ramos[b].append(f)
            else: continue
        elif x < 0.75:
            if ramos[b]: f = ramos[b].pop(rng.randrange(len(ramos[b]))); ev.append([t, "FRECOLHE", f])
            else: continue
        elif x < 0.80:
            ev.append([t, "FTODOS", b]); ramos[b] = []
        elif x < 0.88:
            # poda de ramo folha não-raiz, ou da Upro inteira (raiz) às vezes
            raizes = set(upro_raiz.values())
            if b in raizes and rng.random() < 0.7: continue
            ev.append([t, "PODA", b]); remover_rastreio(ev, b, folhas, ramos, upro_raiz)
        elif x < 0.92:
            vivos = uints
            if vivos: i = vivos.pop(rng.randrange(len(vivos))); ev.append([t, "SOME", i])
            else: continue
        elif x < 0.96:
            i = nid(); p = rng.choice(ustrs) if rng.random() < 0.5 else pt(); uints.append(i); ev.append([t, "UINT", i, *p])
        else:
            nova_upro(); continue
        t += 1
    return nome, ev

def ponta_de(ev, b):
    """Ponta atual do ramo b, lida da própria lista de eventos."""
    p = None
    for e in ev:
        if e[1] == "UPRO" and e[4] == b: p = e[8:11]
        elif e[1] == "CRESCE" and e[2] == b: p = e[3:6]
        elif e[1] == "DIVIDE":
            if e[3] == b: p = e[4:7]
            if e[7] == b: p = e[8:11]
    return p

def remover_rastreio(ev, b, folhas, ramos, upro_raiz):
    # O ramo podado e seus descendentes deixam de ser folhas; mapeia filhos pelos eventos DIVIDE.
    filhos = {}
    for e in ev:
        if e[1] == "DIVIDE": filhos.setdefault(e[2], []).extend([e[3], e[7]])
    pilha = [b]
    while pilha:
        x = pilha.pop()
        if x in folhas: folhas.remove(x)
        ramos.pop(x, None); pilha += filhos.get(x, [])
    for u, r in list(upro_raiz.items()):
        if r == b: del upro_raiz[u]
    # o pai volta a ser folha se ficou sem filhos vivos
    for p, fs in filhos.items():
        if b in fs and p in ramos and not any(f in ramos for f in fs) and p not in folhas: folhas.append(p)

def casos_fixos():
    C = []
    R = R_UINT
    # 01 origem: cria e remove
    C.append(("01-origem", [[0, "UINT", 1, 0, 0, 0], [1, "SOME", 1], [2, "UPRO", 2, 9, 3, 0, 0, 0, 5 * UM, 0, 0], [3, "PODA", 3]]))
    # 02 sinais: coordenadas negativas e mínimo negativo
    C.append(("02-sinais", [[0, "UPRO", 1, 9, 2, -2500, -1, -7, -4000, -3, -9], [1, "FILO", 3, 2, -4001, -2, -30008],
                            [2, "UINT", 4, -75_000, 0, 0], [3, "UINT", 5, 75_000, 0, 0]]))
    # 03 igualdades: esferas a 2R-1, 2R, 2R+1; territórios a 50 µm ± 1 unidade; cápsula tangente à Uint
    ev = []; t = 0; i = 100
    for dx in (2 * R - 1, 2 * R, 2 * R + 1):
        ev += [[t, "UINT", i, 0, 1_000_000 * (i - 99), 0], [t + 1, "UINT", i + 1, dx, 1_000_000 * (i - 99), 0]]; t += 2; i += 2
    for dx in (2 * R_TERR - 1, 2 * R_TERR, 2 * R_TERR + 1):
        ev += [[t, "USTR", i, 0, 0, 1_000_000 * (i - 99)], [t + 1, "USTR", i + 1, dx, 0, 1_000_000 * (i - 99)]]; t += 2; i += 2
    for d in (R + 4000 - 1, R + 4000, R + 4000 + 1):   # raio² 16e6 => raio exato 4000
        y = 5_000_000 + 1_000_000 * i
        ev += [[t, "UINT", i, 0, y, 0], [t + 1, "UPRO", i + 1, 9, i + 2, -50_000, y + d, 0, 50_000, y + d, 0]]; t += 2; i += 3
    C.append(("03-igualdades", ev))
    # 04 caixas excedentes: esferas separadas cujas caixas se cruzam
    C.append(("04-excedente", [[0, "UINT", 1, 0, 0, 0], [1, "UINT", 2, 2 * R - 1000, 2 * R - 1000, 0]]))
    # 05 extremos compartilhados: dois filhos com o mesmo máximo em x; poda um, depois o outro
    C.append(("05-extremos", [[0, "UPRO", 1, 9, 2, 0, 0, 0, 10 * UM, 0, 0],
                              [1, "DIVIDE", 2, 3, 30 * UM, 5 * UM, 0, 4, 30 * UM, -5 * UM, 0],
                              [2, "PODA", 3], [3, "PODA", 4]]))
    # 06 ciclo: cresce, divide, filopódios, recolhe, poda a Upro e renasce na mesma posição com nova identidade
    C.append(("06-ciclo", [[0, "UPRO", 1, 9, 2, 0, 0, 0, 10 * UM, 0, 0], [1, "CRESCE", 2, 15 * UM, 2 * UM, 0],
                           [2, "DIVIDE", 2, 3, 20 * UM, 6 * UM, 0, 4, 20 * UM, -6 * UM, 0], [3, "DIVIDE", 3, 5, 25 * UM, 9 * UM, 0, 6, 25 * UM, 3 * UM, 0],
                           [4, "DIVIDE", 5, 7, 28 * UM, 12 * UM, 0, 8, 28 * UM, 9 * UM, 0], [5, "DIVIDE", 7, 9, 30 * UM, 14 * UM, 0, 10, 30 * UM, 12 * UM, 0],
                           [6, "DIVIDE", 9, 11, 31 * UM, 15 * UM, 0, 12, 31 * UM, 14 * UM, 0],
                           [7, "FILO", 13, 11, 31 * UM + 29_000, 15 * UM, 0], [8, "FILO", 14, 11, 31 * UM, 15 * UM + 29_000, 0],
                           [9, "FRECOLHE", 13], [10, "FTODOS", 11], [11, "PODA", 2],
                           [12, "UPRO", 15, 9, 16, 0, 0, 0, 10 * UM, 0, 0]]))
    # 07 instante comum: eventos independentes simultâneos em duas ordens (o estado final deve coincidir)
    base = [[0, "UPRO", 1, 9, 2, 0, 0, 0, 10 * UM, 0, 0], [0, "UPRO", 3, 8, 4, 0, 50 * UM, 0, 10 * UM, 50 * UM, 0], [0, "UINT", 5, 0, -50 * UM, 0]]
    C.append(("07-perm-a", base + [[1, "CRESCE", 2, 20 * UM, 0, 0], [1, "FILO", 6, 4, 10 * UM, 50 * UM + 29_000, 0], [1, "SOME", 5]]))
    C.append(("07-perm-b", base[::-1] + [[1, "SOME", 5], [1, "FILO", 6, 4, 10 * UM, 50 * UM + 29_000, 0], [1, "CRESCE", 2, 20 * UM, 0, 0]]))
    # 09 composição: o mesmo evento local com poucas e com muitas unidades remotas
    local = [[0, "UPRO", 1, 9, 2, 0, 0, 0, 10 * UM, 0, 0], [1, "DIVIDE", 2, 3, 15 * UM, 3 * UM, 0, 4, 15 * UM, -3 * UM, 0]]
    remoto = [[2 + j, "UINT", 1000 + j, 10**9 + 400_000 * j, 0, 0] for j in range(400)]
    C.append(("09-comp-pequeno", local + remoto[:3] + [[999, "CRESCE", 3, 20 * UM, 5 * UM, 0]]))
    C.append(("09-comp-grande", local + remoto + [[999, "CRESCE", 3, 20 * UM, 5 * UM, 0]]))
    # 10 capacidade: limites de i64; deve haver recusa explícita, sem mutação
    C.append(("10-capacidade", [[0, "UINT", 1, I64_MIN + R, 0, 0], [1, "UINT", 2, I64_MIN + R - 1, 0, 0],
                                [2, "UINT", 3, 0, I64_MAX - R, 0], [3, "UINT", 4, 0, I64_MAX - R + 1, 0],
                                [4, "USTR", 5, 0, 0, I64_MAX - R_TERR + 1], [5, "UPRO", 6, 9, 7, I64_MAX - 4000, 0, 0, I64_MAX - 4000, 1, 0],
                                [6, "CRESCE", 7, I64_MAX - 3999, 1, 0], [7, "UINT", 8, 0, 0, 0]]))
    return C

def transformar(ev, f):
    """Aplica f a todos os pontos (translação, reflexão, troca de eixos); ids e tempos ficam iguais."""
    pos = {"UINT": [3], "USTR": [3], "UPRO": [5, 8], "CRESCE": [3], "DIVIDE": [4, 8], "FILO": [4]}
    out_ = []
    for e in ev:
        e = list(e)
        for p in pos.get(e[1], []): e[p:p + 3] = f(e[p:p + 3])
        out_.append(e)
    return out_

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
    Path("fx").mkdir(exist_ok=True)
    def escrever(path, cs):
        with open(path, "w") as fh:
            for nm, ev in cs:
                fh.write(f"CASO,{nm}\n")
                for e in ev: fh.write(",".join(str(x) for x in e) + "\n")
    escrever("fx/casos.csv", casos)
    perf = [historia(random.Random(SEED + k), f"perf-{k}", 3000, 400 * UM, n_ustr=40, n_uint=60, n_upro=80, base_id=10**7 * (k + 1)) for k in range(4)]
    escrever("fx/desempenho.csv", perf)
    conversao()
    man = {"seed": SEED, "casos": [n for n, _ in casos], "eventos": sum(len(e) for _, e in casos),
           "sha256": {p: hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in ("fx/casos.csv", "fx/desempenho.csv", "conversao.jsonl")}}
    Path("manifesto.json").write_text(json.dumps(man, indent=1, ensure_ascii=False))
    out(kind="gen", casos=len(casos), eventos=man["eventos"], perf_eventos=sum(len(e) for _, e in perf))

def conversao():
    """Herança do T23 (caracterização): relação de S-65 (estrita) antes e depois de converter a fonte física à grade."""
    rng = random.Random(SEED ^ 0x65)
    pm = Q(1, 10**12); passo = 100 * pm; D = Q(50, 10**6)   # 50 µm em metros
    def classe(d, estrita=True): return "sobrepoe" if d < D else ("tangente" if d == D else "separa")
    exemplos = [D - 10 * pm, D, D + 10 * pm] + [D + Q(rng.randint(-200_000, 200_000), 10**15) for _ in range(997)]
    cont = {}
    for d in exemplos:
        g = round(d / passo)                     # conversão por arredondamento ao múltiplo de 100 pm mais próximo
        antes, depois = classe(d), classe(g * passo)
        cont[(antes, depois)] = cont.get((antes, depois), 0) + 1
    with open("conversao.jsonl", "w") as fh:
        for (a, b), n in sorted(cont.items()):
            fh.write(json.dumps(dict(kind="conversao-S65", antes=a, depois=b, n=n, igual=a == b), ensure_ascii=False) + "\n")
        fh.write(json.dumps(dict(kind="conversao-exemplo", casos=["50µm-10pm", "50µm", "50µm+10pm"],
                                 antes=[classe(d) for d in exemplos[:3]], depois=[classe(round(d / passo) * passo) for d in exemplos[:3]]),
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
        elif c[0] in ("E", "X"): cur.append(dict(tipo=c[0], i=int(c[1]), ev=c[3], lidas=int(c[4]) if c[0] == "E" else None,
                                                  escritas=int(c[5]) if c[0] == "E" else None, motivo=c[4] if c[0] == "X" else None, ops=[]))
        elif c[0] == "W": cur[-1]["ops"].append((c[1], tuple(int(x) for x in c[2:8])))
        elif c[0] == "D": cur[-1]["ops"].append((c[1], None))
    return cs

# ------------------------------------------------------------------ verificação (eixo obrigatório)
def verificar(path, carac=False):
    fx, tr = ler_fx(), ler_traco(path)
    falhas, stats, finais, custos = [], {}, {}, {}
    fp = {"candidatos": 0, "tocam": 0, "por_tipo": {}}
    folgas = {}
    def falha(caso, i, msg):
        falhas.append(dict(caso=caso, evento=i, motivo=msg))
    for nome, evs in fx:
        t = tr.get(nome)
        if t is None: falha(nome, -1, "caso ausente no traço"); continue
        if len(t) != len(evs): falha(nome, -1, f"{len(t)} eventos no traço, {len(evs)} na entrada"); continue
        ref, est = Ref(), {}
        recusas = 0
        for i, (e, r) in enumerate(zip(evs, t)):
            if r["i"] != i or r["ev"] != e[1]: falha(nome, i, "evento fora de ordem"); break
            try:
                novas, permitidas = ref.aplicar(e[1:])
                ok_ref = True
            except OverflowError:
                ok_ref = False
            if not ok_ref:
                if r["tipo"] != "X": falha(nome, i, "capacidade excedida sem recusa explícita"); break
                recusas += 1; continue
            if r["tipo"] == "X": falha(nome, i, f"recusa indevida ({r['motivo']})"); break
            # aplica o traço
            for k, b in r["ops"]:
                if b is None: est.pop(k, None)
                else: est[k] = b
            # localidade: só o corpo afetado e seus ancestrais
            fora = sorted({k for k, _ in r["ops"]} - permitidas)
            if fora: falha(nome, i, f"escrita fora do caminho local: {fora[:3]}"); break
            custos.setdefault(e[1], []).append((r["lidas"], r["escritas"]))
            # contenção, tightness e ausência de fantasmas: igualdade com a reconstrução independente
            esp = ref.esperado()
            if set(est) != set(esp):
                falha(nome, i, f"chaves divergem: sobra {sorted(set(est) - set(esp))[:3]}, falta {sorted(set(esp) - set(est))[:3]}"); break
            dif = [k for k in esp if est[k] != esp[k]]
            if dif:
                k = dif[0]; g = ref.folhas.get(k)
                contem = g is None or all(est[k][j] <= min(g[0][j], g[1][j]) - math.isqrt(g[2]) for j in range(3))
                falha(nome, i, f"caixa {k} = {est[k]}, esperado {esp[k]} ({'folga a mais' if contem else 'NÃO CONTÉM o corpo'})"); break
            # zero falso negativo: cada folha nova contra todas as folhas vivas de outras unidades
            for kn in novas:
                gn = ref.folhas[kn]
                for k, g in ref.folhas.items():
                    if k == kn or ref.dono[k] == ref.dono[kn]: continue
                    tc = tocam(gn, g); cx = cruzam(est[kn], est[k])
                    if tc and not cx: falha(nome, i, f"FALSO NEGATIVO {kn} x {k}"); break
                    if carac and cx:
                        fp["candidatos"] += 1; fp["tocam"] += tc
                        par = "-".join(sorted((kn[0], k[0])))
                        d = fp["por_tipo"].setdefault(par, [0, 0]); d[0] += 1; d[1] += tc
                if falhas and falhas[-1]["caso"] == nome and falhas[-1]["evento"] == i: break
                if carac: folgas.setdefault(kn[0], []).append(folga(gn, est[kn]))
            if falhas and falhas[-1]["caso"] == nome: break
        stats[nome] = dict(eventos=len(evs), recusas=recusas, caixas_finais=len(est))
        finais[nome] = (est, t)
    # caso 10: recusas esperadas exatamente nos eventos fora de i64
    if "10-capacidade" in stats and stats["10-capacidade"]["recusas"] == 0: falha("10-capacidade", -1, "nenhuma recusa")
    # caso 07: mesma configuração final nas duas ordens
    if "07-perm-a" in finais and finais["07-perm-a"][0] != finais.get("07-perm-b", ({},))[0]: falha("07-perm", -1, "estado final depende da ordem")
    # caso 09: o último evento custa o mesmo com 3 e com 400 unidades remotas
    if "09-comp-pequeno" in finais:
        a, b = finais["09-comp-pequeno"][1][-1], finais["09-comp-grande"][1][-1]
        if (a["lidas"], a["escritas"]) != (b["lidas"], b["escritas"]): falha("09-comp", -1, f"custo depende de unidades remotas: {a['lidas'],a['escritas']} vs {b['lidas'],b['escritas']}")
        out(kind="composicao", pequeno=(a["lidas"], a["escritas"]), grande=(b["lidas"], b["escritas"]))
    # caso 11: invariância depois de desfazer a transformação
    if "11-inv-base" in finais:
        B = finais["11-inv-base"][0]
        inv = {"11-inv-trans": lambda x: (x[0] - 1_234_567, x[1] + 7_654_321, x[2] - 42, x[3] - 1_234_567, x[4] + 7_654_321, x[5] - 42),
               "11-inv-refl": lambda x: (-x[3], x[1], x[2], -x[0], x[4], x[5]),
               "11-inv-perm": lambda x: (x[2], x[0], x[1], x[5], x[3], x[4])}
        for nm, f in inv.items():
            T = {k: f(v) for k, v in finais[nm][0].items()}
            if T != B: falha(nm, -1, "traço não coincide depois de desfazer a transformação")
    return falhas, stats, custos, fp, folgas

def verify():
    falhas, stats, custos, _, _ = verificar(sys.argv[2])
    for nm, s in stats.items(): out(kind="caso", caso=nm, **s)
    for tp, v in sorted(custos.items()):
        out(kind="localidade", evento=tp, n=len(v), lidas_max=max(x[0] for x in v), escritas_max=max(x[1] for x in v),
            lidas_media=round(statistics.mean(x[0] for x in v), 2), escritas_media=round(statistics.mean(x[1] for x in v), 2))
    for f in falhas: out(kind="falha", **f)
    out(kind="aceite-T24", aprovado=not falhas, falhas=len(falhas))
    sys.exit(0 if not falhas else 1)

def verify_defeito():
    falhas, *_ = verificar(sys.argv[2])
    out(kind="defeito", traco=sys.argv[2], detectado=bool(falhas), primeira=falhas[0] if falhas else None)
    sys.exit(0 if falhas else 1)

def carac():
    falhas, _, _, fp, folgas = verificar(sys.argv[2], carac=True)
    c = fp["candidatos"]
    out(kind="falsos-positivos", candidatos=c, tocam=fp["tocam"], fracao_sem_toque=round((c - fp["tocam"]) / c, 4) if c else "sem casos",
        por_par={k: dict(candidatos=v[0], tocam=v[1]) for k, v in sorted(fp["por_tipo"].items())})
    nomes = {"U": "Uint", "S": "Ustr (território)", "G": "segmento de Upro", "F": "filopódio"}
    for k, v in sorted(folgas.items()):
        out(kind="folga", corpo=nomes[k], n=len(v), mediana=round(statistics.median(v), 3), minimo=round(min(v), 3), maximo=round(max(v), 3))
    if falhas: out(kind="aviso", texto="caracterização sobre traço reprovado", falhas=len(falhas))

def perf():
    linhas = {}
    for p in sys.argv[2:]:
        for l in Path(p).read_text().splitlines()[1:]:
            c = l.split(","); linhas.setdefault(c[0], []).append(dict(arquivo=Path(p).name, n=int(c[1]), p10=int(c[2]), mediana=int(c[3]), p90=int(c[4])))
    for k, v in sorted(linhas.items()): out(kind="custo", evento=k, medidas=v)

if __name__ == "__main__":
    {"gen": gen, "verify": verify, "verify-defeito": verify_defeito, "carac": carac, "perf": perf}[sys.argv[1]]()
