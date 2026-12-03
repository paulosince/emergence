"""Rodada final (decisoes-rodada-final-podas.md): testes dos casos mínimos das funções novas do motor (sdom_c), em mundos
pequenos montados à mão. Não roda o experimento; não muda dados do experimento. Autorizado por Paulo em 02/12 ("5a").

Uso: python3 teste_podas.py → imprime cada caso e o veredito; grava analise/dados/teste-podas.json"""
import sys, json, pathlib
import numpy as np
from numba import types
from numba.typed import Dict

AQUI = pathlib.Path(__file__).resolve().parent
MOT = AQUI.parent / "motor"; sys.path.insert(0, str(MOT))
import sdom_c as sdom

R7 = 1 | 2 | 8 | 16 | 32 | 64
EST, PODA, PUINT, PGLIA = 128, 256, 512, 1024
RES = sdom.RES_INTERVALO


class Mundo:
    """Pontos 0..N-1 e Uints N.. num território só (Ustr 0). Ramos montados à mão: (origem, destino, ok)."""

    def __init__(self, N=2, NU_=3, MAXR=32, MAXP=8):
        self.N = N; E = N + NU_; self.ne = E; self.E = E
        self.r_src = np.zeros(MAXR, np.int64); self.r_dst = np.zeros(MAXR, np.int64); self.r_ok = np.zeros(MAXR, np.int8)
        self.r_s = np.zeros(MAXR); self.r_pa = np.zeros(MAXR, np.int8); self.r_rho = np.full(MAXR, sdom.RHO0)
        self.r_c = np.zeros(MAXR); self.r_cc = np.zeros(MAXR); self.r_ct = np.zeros(MAXR); self.r_gan = np.zeros(MAXR)
        self.r_per = np.zeros(MAXR); self.r_f = np.full(MAXR, sdom.FORCA0); self.cont = np.zeros(len(sdom.CONTADORES), np.int64)
        self.u_nu = np.full(E, sdom.KAPPA); self.u_nut = np.zeros(E)
        self.r_part = np.zeros(MAXR, np.int64); self.r_ch = np.zeros(MAXR, np.int64)
        self.u_nin = np.zeros(E, np.int64); self.r_nin0 = np.zeros(MAXR, np.int64)
        self.r_head = np.full(E, -1, np.int64); self.r_next = np.full(MAXR, -1, np.int64)
        self.a_head = np.full(E, -1, np.int64); self.a_next = np.full(MAXR, -1, np.int64)
        self.d_head = np.full(E, -1, np.int64); self.d_next = np.full(MAXR, -1, np.int64)
        self.nr = 0
        self.p_a = np.zeros(MAXP, np.int64); self.p_b = np.zeros(MAXP, np.int64); self.p_u = np.zeros(MAXP, np.int64)
        self.p_r0 = np.zeros(MAXP, np.int64); self.p_r1 = np.zeros(MAXP, np.int64); self.p_nv = np.zeros(MAXP, np.int64)
        self.p_vr = np.zeros((MAXP, sdom.MAXVAR), np.int64); self.p_morto = np.zeros(MAXP, np.int8); self.npar = 0
        self.mem = np.full((2, sdom.MAXM), -1, np.int64); self.nmem = np.zeros(2, np.int64)   # Ustr 0: todos; Ustr 1: nova, vazia
        self.pslot = np.full((2, sdom.MAXM, sdom.MAXM), -1, np.int32)
        self.ux = np.array([0.0, 40.0]); self.uy = np.array([0.0, 40.0]); self.uz = np.array([0.0, 40.0])
        self.ustr_dead = np.zeros(2, np.int8); self.ustr_vazia = np.zeros(2, np.int8); self.ustr_teve = np.zeros(2, np.int8)
        self.eu = np.zeros(E, np.int64); self.u_dead = np.zeros(E, np.int8)
        self.ex = np.arange(E, dtype=float) * 5.0; self.ey = np.zeros(E); self.ez = np.zeros(E)
        self.celas = Dict.empty(key_type=types.int64, value_type=types.int64)
        self.b_id = np.full(E + 8, -1, np.int64); self.b_next = np.full(E + 8, -1, np.int64); self.b_n = np.zeros(1, np.int64)
        for i in range(E):
            self.mem[0, i] = i; self.nmem[0] += 1
            sdom._por_corpo(i, self.ex[i], self.ey[i], self.ez[i], self.celas, self.b_id, self.b_next, self.b_n)
        for U in range(2):
            sdom._por_corpo(-2 - U, self.ux[U], self.uy[U], self.uz[U], self.celas, self.b_id, self.b_next, self.b_n)

    def ramo(self, src, dst, ok=1, s=sdom.S0, rho=sdom.RHO0, part=0, ch=0, disparos=0):
        rr = self.nr; self.nr += 1
        self.r_part[rr] = part; self.r_ch[rr] = ch; self.r_nin0[rr] = self.u_nin[dst] - disparos   # disparos do alvo desde que funciona
        self.r_src[rr] = src; self.r_dst[rr] = dst; self.r_ok[rr] = ok; self.r_s[rr] = s; self.r_rho[rr] = rho
        self.a_next[rr] = self.a_head[src]; self.a_head[src] = rr
        if ok == 1:
            self.r_next[rr] = self.r_head[src]; self.r_head[src] = rr
            self.d_next[rr] = self.d_head[dst]; self.d_head[dst] = rr
        return rr

    def par(self, a, b, u, r0, r1, variantes=()):
        pi = self.npar; self.npar += 1
        self.p_a[pi] = a; self.p_b[pi] = b; self.p_u[pi] = u; self.p_r0[pi] = r0; self.p_r1[pi] = r1
        for v in variantes:
            self.p_vr[pi, self.p_nv[pi]] = v; self.p_nv[pi] += 1
        lo, hi = sorted((a, b)); self.pslot[0, lo, hi] = pi
        return pi

    def intervalo(self, corr, nh=0, t_fim=0.0):
        res = np.zeros(len(RES), np.int64)
        sdom.intervalo(corr, self.N, self.ne, self.nr, self.npar, nh, self.r_ok, self.r_s, self.r_pa, self.r_rho, self.r_src,
                       self.r_dst, self.r_head, self.r_next, self.a_head, self.a_next, self.d_head, self.d_next, self.p_a, self.p_b,
                       self.p_u, self.p_r0, self.p_r1, self.p_nv, self.p_vr, self.p_morto, self.pslot, self.mem, self.nmem, self.eu,
                       self.u_dead, self.ex, self.ey, self.ez, self.celas, self.b_id, self.b_next, res,
                       t_fim, self.r_c, self.r_cc, self.r_ct, self.r_gan, self.r_per, self.r_f, self.cont, self.u_nu, self.u_nut,
                       self.r_part, self.u_nin, self.r_nin0, 2, self.ux, self.uy, self.uz, self.ustr_dead, self.ustr_vazia, self.ustr_teve)
        return dict(zip(RES, res.tolist()))

    def lista(self, head, nxt, k):
        out = []; i = head[k]
        while i >= 0:
            out.append(int(i)); i = nxt[i]
        return out

    def no_indice(self, code):
        if code <= -2:
            U = -2 - code; k = sdom._celula(self.ux[U], self.uy[U], self.uz[U])
        else:
            k = sdom._celula(self.ex[code], self.ey[code], self.ez[code])
        if k not in self.celas:
            return False
        i = self.celas[k]
        while i >= 0:
            if self.b_id[i] == code:
                return True
            i = self.b_next[i]
        return False


casos = []
def caso(nome, ok, detalhe):
    casos.append(dict(caso=nome, passou=bool(ok), detalhe=detalhe))
    print(("PASSOU " if ok else "FALHOU ") + nome + " | " + json.dumps(detalhe, ensure_ascii=False))


# 1. Faixas: patamares por classe e passagem não linear
v = {C: round(float(sdom._faixas(C, sdom.D_EFE, sdom.D_EST, sdom.D_CONS)), 4) for C in (0.05, 0.2, 0.25, 0.3, 0.42, 0.55, 0.6, 0.65, 0.9)}
p = {C: round(float(sdom._faixas(C, sdom.P_EFE, sdom.P_EST, sdom.P_CONS)), 4) for C in (0.05, 0.42, 0.9)}
caso("1 faixas: patamares nos centros e meio do caminho nas fronteiras",
     abs(v[0.05] - sdom.D_EFE) < 1e-3 and abs(v[0.42] - 0.027) < 1e-3 and abs(v[0.9] - 0.005) < 1e-3
     and abs(v[0.25] - (sdom.D_EFE + 0.027) / 2) < 1e-3 and abs(v[0.6] - (0.027 + 0.005) / 2) < 1e-3
     and abs(p[0.05] - 0.92) < 1e-3 and abs(p[0.42] - 0.6) < 1e-3 and abs(p[0.9] - 0.28) < 1e-3,
     dict(decaimento=v, plasticidade=p))

TUDO = R7 | EST | PODA | PUINT | PGLIA
def n_int(w, corr, k, participa=()):
    res = None
    for _ in range(k):
        for r in participa:
            w.r_pa[r] = 1
        res = w.intervalo(corr)
    return res

# 2. Estabilidade: quem participou cresce; recém-nascido sem participar chega a 0 em 3 intervalos [R 2b]; sem o bit de poda nada sai
w = Mundo(); A, B, U = 2, 3, 4
r_p = w.ramo(A, U); r_n = w.ramo(B, U)
ss = []
for k in range(3):
    w.r_pa[r_p] = 1; res = w.intervalo(R7 | EST); ss.append((round(float(w.r_s[r_p]), 4), round(float(w.r_s[r_n]), 4)))
caso("2 estabilidade: cresce com participação; 0,1 → 0 em 3 intervalos sem participar (não antes); sem o bit de poda nada sai",
     ss[0][0] == round(0.1 + 0.3 * 0.9, 4) and ss[1][1] > 0 and ss[2][1] == 0.0 and w.r_ok[r_n] == 1
     and res["estabilidade chegou a zero"] == 1 and res["ramos podados"] == 0, dict(s_por_intervalo=ss, res3=res))

# 3. Poda de ramo: sai das três listas; a Upro com outro ramo vivo continua; a Upro sem ramo sai
w = Mundo(); A, B, U = 2, 3, 4
r1 = w.ramo(A, U); r2 = w.ramo(A, U); r3 = w.ramo(B, U)
r2a = n_int(w, R7 | EST | PODA, 2, participa=[r2])
res = n_int(w, R7 | EST | PODA, 1, participa=[r2])
caso("3 poda de ramo: só no 3º intervalo sem participar; sai de propagação, família e aferentes; conta a Upro sem ramo",
     r2a["ramos podados"] == 0 and w.r_ok[r1] == -1 and w.r_ok[r3] == -1 and w.r_ok[r2] == 1 and w.lista(w.r_head, w.r_next, A) == [r2]
     and w.lista(w.a_head, w.a_next, A) == [r2] and w.lista(w.d_head, w.d_next, U) == [r2] and w.lista(w.r_head, w.r_next, B) == []
     and res["ramos podados"] == 2 and res["Upros que perderam o último ramo"] == 1,
     dict(res=res, r_ok=w.r_ok[:3].tolist()))

# 4. Ramo crescendo não decai nem sai [R 2a]
w = Mundo(); r = w.ramo(2, 4, ok=0, s=0.0)
res = n_int(w, R7 | EST | PODA, 4)
caso("4 ramo crescendo não decai nem é podado", w.r_ok[r] == 0 and res["ramos funcionando avaliados"] == 0, dict(res=res))

# 5. Par: variante podada sai da lista; ramo-base podado desfaz o par
w = Mundo(); A, B, U = 2, 3, 4
b0 = w.ramo(A, U); b1 = w.ramo(B, U); v1 = w.ramo(A, U); v2 = w.ramo(A, U)
pi = w.par(A, B, U, b0, b1, variantes=(v1, v2))
res_a = n_int(w, R7 | EST | PODA, 3, participa=[b0, b1, v2])
caso("5a variante podada sai da lista do par; o par continua",
     w.p_morto[pi] == 0 and w.p_nv[pi] == 1 and w.p_vr[pi, 0] == v2 and w.pslot[0, A, B] == pi and res_a["variantes retiradas de pares"] == 1,
     dict(res=res_a, p_nv=int(w.p_nv[pi])))
w.r_s[b0] = sdom.S0
res_b = n_int(w, R7 | EST | PODA, 3, participa=[b1, v2])
caso("5b ramo-base podado desfaz o par (vaga do par livre para recomeçar do zero)",
     w.r_ok[b0] == -1 and w.p_morto[pi] == 1 and w.pslot[0, A, B] == -1 and res_b["pares desfeitos (ramo-base podado)"] == 1
     and res_b["pares não localizados no território"] == 0, dict(res=res_b))

# 6. Uint órfã: sai do índice de ocupação e do território; com aferente crescendo, fica
w = Mundo(); A, U, V = 2, 3, 4
w.ramo(A, U); w.ramo(A, V, ok=0, s=0.0)
w.pslot[0, A, U] = 7; w.pslot[0, U, V] = 6
res = n_int(w, R7 | EST | PODA | PUINT, 3)
caso("6 Uint totalmente órfã é podada; a que tem aferente crescendo fica",
     w.u_dead[U] == 1 and not w.no_indice(U) and w.mem[0, U] == -1 and w.pslot[0, A, U] == -1 and w.pslot[0, U, V] == -1
     and w.u_dead[V] == 0 and w.no_indice(V) and w.mem[0, V] == V and res["Uints podadas (órfãs)"] == 1 and res["corpos de Uint não achados no índice"] == 0,
     dict(res=res))

# 7. Sem o bit de Uint, a órfã fica
w = Mundo(); w.ramo(2, 3)
res = n_int(w, R7 | EST | PODA, 3)
caso("7 sem o bit 512 a Uint órfã fica", w.u_dead[3] == 0 and w.no_indice(3) and res["Uints podadas (órfãs)"] == 0, dict(res=res))

# 8. Uint que perde só os eferentes, mas ainda tem aferente vivo, fica; a que fica sem nada sai
w = Mundo(); A, U, V = 2, 3, 4
ra = w.ramo(A, U); w.ramo(U, V)
res = n_int(w, R7 | EST | PODA | PUINT, 3, participa=[ra])
caso("8 Uint sem eferentes mas com aferente vivo fica; V (sem nada) sai",
     w.r_ok[1] == -1 and w.u_dead[U] == 0 and w.u_dead[V] == 1, dict(res=res))

# 9. Plasticidade por classe na marca: o bit escala ganhos e perdas pela classe; sem o bit, igual a antes
def delta_rho(s_val, rho0, est, conf1=False):
    n = 2
    r_rho = np.full(n, rho0); r_c = np.full(n, 2.0); r_cc = np.zeros(n); r_ct = np.zeros(n); r_gan = np.zeros(n); r_per = np.zeros(n)
    r_f = np.zeros(n); cont = np.zeros(len(sdom.CONTADORES), np.int64); r_dst = np.zeros(n, np.int64)
    u_nu = np.full(n, sdom.KAPPA); u_nut = np.zeros(n); r_s = np.full(n, s_val)
    r_part = np.full(n, 10 if conf1 else 0, np.int64); u_nin = np.full(n, 10 if conf1 else 0, np.int64); r_nin0 = np.zeros(n, np.int64)
    sdom._marca(0, 0.01, 0.0, False, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, est, r_part, u_nin, r_nin0)
    return float(r_rho[0] - rho0)
d_e = delta_rho(0.1, 0.5, True); d_e_sem = delta_rho(0.1, 0.5, False)
d_c = delta_rho(1.0, 0.9, True, conf1=True); d_c_sem = delta_rho(1.0, 0.9, False, conf1=True)
caso("9 plasticidade: o bit escala ganhos e perdas pela classe; sem o bit, igual a antes",
     abs(d_e / d_e_sem - float(sdom._faixas(0.05, sdom.P_EFE, sdom.P_EST, sdom.P_CONS))) < 1e-3
     and abs(d_c / d_c_sem - float(sdom._faixas(1.0, sdom.P_EFE, sdom.P_EST, sdom.P_CONS))) < 1e-3,
     dict(efemera=(d_e, d_e_sem), consolidada=(d_c, d_c_sem)))

# 10. O dia passa [R 1b]: a força segue a deriva de dois estados; o recém-nascido no ponto instável (ρ = 0,5) fica
w = Mundo(); A, U = 2, 3
w.ramo(A, U, rho=0.6); w.ramo(A, U, rho=0.4); w.ramo(A, U, rho=0.5)
w.r_pa[:3] = 1
res = w.intervalo(R7 | EST, t_fim=sdom.DIA)
rho = w.r_rho[:3].round(4).tolist(); f = w.r_f[:3].round(4).tolist()
caso("10 o dia passa: ρ 0,6 → forte, 0,4 → fraco, 0,5 fica; força acompanha; relógio do ramo no fim do dia",
     rho[0] > 0.999 and rho[1] < 1e-3 and rho[2] == 0.5 and abs(f[0] - sdom.W1) < 1e-3 and abs(f[1] - sdom.W0) < 1e-3
     and all(w.r_ct[:3] == sdom.DIA), dict(rho=rho, forca=f, res=res))

# 11. Confiança = participações ÷ disparos do alvo; deprimido que participa fica; confiança só muda a classe, não poda [R 1a, 3a]
w = Mundo(); A, U = 2, 3
w.u_nin[U] = 100
r_raro = w.ramo(A, U, s=0.37, rho=0.4, part=1, disparos=100)    # participou de 1 em 100 disparos, deprimido: fica
r_conf = w.ramo(A, U, s=0.7, rho=0.9, part=90, disparos=100)    # confiança 0,9 × s 0,7 = 0,63: consolidado
r_novo = w.ramo(A, U, s=0.1, disparos=0)                        # o alvo ainda não disparou desde que funciona: confiança 0,5
w.r_pa[[r_raro, r_conf]] = 1
res = w.intervalo(R7 | EST | PODA, t_fim=sdom.DIA)
c = [round(float(sdom._conf(r, w.r_part, w.r_dst, w.u_nin, w.r_nin0)), 3) for r in (r_raro, r_conf, r_novo)]
caso("11 confiança pelos disparos do alvo; deprimido que participa fica; a confiança não poda",
     c == [0.01, 0.9, 0.5] and all(w.r_ok[:3] == 1) and res["ramos podados"] == 0 and res["consolidados"] == 1
     and res["deprimidos e efêmeros (leitura; ficam)"] == 1, dict(confianca=c, res=res))

# 12. Ustr nova que teve membro: a Uint dela é podada → vazia, marcada; continua vazia no intervalo seguinte → podada [R 2b]
w = Mundo(); A, U = 2, 3
w.mem[0, U] = -1; w.mem[1, 0] = U; w.nmem[1] = 1; w.eu[U] = 1
w.ramo(A, U); w.ramo(A, 4, ok=0, s=0.0)
w.pslot[1, 0, 0] = 5
r3 = n_int(w, TUDO, 3); r4 = w.intervalo(TUDO)
caso("12 Ustr que perdeu todos os membros é marcada e podada no intervalo seguinte; sai do índice; Ustr inicial fica",
     r3["Uints podadas (órfãs)"] == 1 and r3["Ustr com território vazio (marcadas)"] == 1 and r4["Ustr podadas"] == 1
     and w.ustr_dead[1] == 1 and not w.no_indice(-3) and w.nmem[1] == 0 and w.pslot[1, 0, 0] == -1
     and w.ustr_dead[0] == 0 and w.no_indice(-2), dict(r3={k: v for k, v in r3.items() if "Ustr" in k or "Uint" in k}, r4={k: v for k, v in r4.items() if "Ustr" in k}))

# 13. Ustr que nunca teve membro fica, esperando [R 4a]; ao ganhar membro, passa a valer a regra
w = Mundo(); w.mem[0, 4] = -1; w.ramo(2, 4, ok=0, s=0.0)
r = n_int(w, TUDO, 4)
caso("13 Ustr que nunca teve membro não é marcada nem podada", w.ustr_dead[1] == 0 and w.ustr_vazia[1] == 0 and w.ustr_teve[1] == 0
     and r["Ustr com território vazio (marcadas)"] == 0, dict(r={k: v for k, v in r.items() if "Ustr" in k}))

# 14. [protocolo 03/12, B/D] sem deriva passiva: ρ abaixo, igual e acima de 0,5 não muda no dia; relógio do ramo avança; marca se apaga
w = Mundo(); A, U = 2, 3
for rho0 in (0.4, 0.5, 0.6):
    w.ramo(A, U, rho=rho0)
w.r_c[:3] = 0.5; w.r_ct[:3] = 10.0; w.r_pa[:3] = 1
res = w.intervalo(R7 | EST | 2048, t_fim=sdom.DIA)
rho = w.r_rho[:3].round(6).tolist()
caso("14 sem deriva passiva: ρ 0,4 / 0,5 / 0,6 não derivam no dia (só o resíduo de 1 s da marca); relógio no fim do dia; marca abaixo dos limiares se apaga sem mexer em ρ",
     max(abs(rho[0] - 0.4), abs(rho[2] - 0.6)) < 1e-4 and rho[1] == 0.5 and all(w.r_ct[:3] == sdom.DIA) and w.r_c[:3].max() < 1e-12,
     dict(rho=rho, r_c=w.r_c[:3].tolist(), nota="só o resíduo de 1 s da marca (preservado pelo protocolo); o dia não deriva"))

# 15. [protocolo 03/12, C/D] pf = 1: o escoamento de uma marca acima de θp muda ρ igual a sem plasticidade por classe
def escoa(corr):
    w = Mundo(); w.u_nin[3] = 10; w.ramo(2, 3, rho=0.5, s=0.9, part=10, disparos=10)   # confiança 1, C = 0,9
    w.r_c[0] = 2.0; w.r_ct[0] = 10.0; w.r_pa[0] = 1
    w.intervalo(corr, t_fim=sdom.DIA)
    return float(w.r_rho[0])
r_pf, r_pf1 = escoa(R7 | EST | 2048), escoa(R7 | EST | 2048 | 4096)
d_ref = delta_rho(0.9, 0.5, False, conf1=True)   # referência sem fator, mesma marca (teste 9)
caso("15 pf = 1 no escoamento da marca dentro do intervalo: o ganho de ρ fica maior que com a classe (consolidado, pf ≈ 0,28)",
     r_pf1 - 0.5 > r_pf - 0.5 > 0 and abs((r_pf - 0.5) / (r_pf1 - 0.5) - float(sdom._faixas(0.9, sdom.P_EFE, sdom.P_EST, sdom.P_CONS))) < 0.05,
     dict(com_classe=r_pf, pf1=r_pf1))

(AQUI / "dados").mkdir(exist_ok=True)
(AQUI / "dados" / "teste-podas.json").write_text(json.dumps(casos, ensure_ascii=False, indent=1))
print(f"{sum(c['passou'] for c in casos)}/{len(casos)} casos passaram")
