"""V0.19 — motor dos três braços do teste de 60 s (autorizado por Paulo em 28/11, 14:52+): faixa 790, faixa 263 e
compacta 263, todos com a regra B (Uint candidata na superfície de entrada ou para dentro da cabeça).
Diferenças em relação a sdom_ab.py (que fica intacto):
- o comprimento do nervo é parâmetro (nervo): TR_PASSOS = 12 × nervo reacessos; atraso = nervo × 66,7 µs (condução, sem
  trajetória discreta);
- modo 0 (faixa): territórios da Uint nova como no histórico (bloco 2 × 2 mais próximo);
  modo 1 (compacta): Ustr numa grade regular 3 × 3 × 3; a Uint nova pertence à Ustr de centro mais próximo; empate na
  distância → menor índice entre as empatadas (mesma regra das chegadas, coordenadas.territorio);
- a regra B usa xlim: na faixa, o primeiro plano atrás das pontas; na compacta, a face plana (n = 0).
O resto (coincidência, criação, crescimento, plasticidade 0,0065 e 1/60) é o do ensaio planar."""

"""V0.19 — comparação A × B (pré-registro em ../preregistro-folha-x-profundidade.md, proposta do responsável de 28/11):
mesmo motor planar do ensaio com o nervo (790 cubos; ganho +0,0065; punição 1/60), mudando SÓ a busca da Uint candidata:
- caixa de busca: em cada eixo, de piso(ponto médio) − 3 a teto(ponto médio) + 3, inclusive (referência: ponto médio dos
  dois emissores);
- condição A (cond = 1), folha fixa: só cubos da caixa no plano da folha (xfolha: primeiro plano de cubos atrás das
  pontas das Upros de entrada, rumo ao centro da cabeça), para todas as gerações;
- condição B (cond = 2), profundidade local: cubos da caixa na folha ou mais para dentro da cabeça;
- mesmas regras de ocupação (Ustr e Uints ocupam cubo; o cubo de uma Uint existente é reutilizado), pontuação e desempate;
- sem cubo admissível: registra e encerra a tentativa sem criar Uint.
Contadores novos: buscas sem cubo admissível; buscas com cubo admissível fora da folha; Uint escolhida fora da folha.
Também guarda o instante de criação de cada par (p_t) para rastrear a origem dos encontros.

[Vocabulário, 28/11: aqui "fibra" quer dizer cada Upro do nervo (sentido neurobiológico de axônio). No oficial, a
fibra é o Cpro, o feixe das Upros de uma faixa. Os nomes dos contadores ficam como estão para ler os dados já gravados.]

V0.19 — motor mínimo do Sdom: formação das primeiras malhas a partir das incidências da borda da V0.18.

Escopo [R 24/11]: só a formação das primeiras malhas, sem processos posteriores (sem poda, sem Utad, sem troca de sinal,
sem crescimento lento). Tudo excita. Determinístico [R 20/11; mantido em 27/11].

Regras usadas (toy-experiments/v19/decisoes-em-construcao.md e estado-e-orientacoes.md):
- espaço em cubos de 20 µm; velocidade basal 0,3 m/s (≈ 66,7 µs por cubo) [R];
- fracasso = incidência que expirou sem integrar; a Ustr registra os fracassos do seu território [R];
- território: partição por proximidade (no instante zero, o bloco 2 × 2 de pontos da Ustr) [R]; condição "sem relações" [R];
- coincidência: dois fracassos na janela de integração da Uint, comparados só dentro do território [R];
- alcance só local [R 27/11];
- Uint candidata no cubo livre mais próximo do par, do lado de dentro, caminhos o mais iguais possível [R 27/11];
- crescimento por coincidência: cada ramo cresce 1 cubo a cada ~12 coincidências do par e só funciona quando chega [R 27/11];
- exuberância pela incerteza: diferença de chegada estável → 1 candidata; variável → variantes espalhadas pela faixa
  observada (≥ 1 cubo entre elas); integrou → o par para de ganhar candidatas [R 27/11];
- Uint: limiar 1,5; 0,6 ms da chegada ao disparo; refratariedade 0,5 ms; um só conjunto de parâmetros [R 24/11];
- regra do ramo: promoção por participação na janela de integração do disparo; punição de uma fração da própria força
  para chegadas até ~34 ms depois do disparo; eliminação após 1.000 disparos sem participar — na V0.19 nem removida nem contada
  (ELIM_N é declarada e não é usada; correção de 02/12, decisoes-rodada-final-podas.md) [R 24/11: "fica estruturalmente, e vemos se será chamada"];
- Upros que saem de Uints: reserva de efeito da V0.18 [R 24/11];
- força inicial do ramo = 1,5 / 4,6 ≈ 0,33 (fibra jovem, Kladisios, Fischer e Felmy 2020); chegada = força × magnitude [R 27/11].

PROVISÓRIO NO PILOTO [A] (não decidido; a levar ao responsável): ver a lista PROVISORIO abaixo.
"""
import numpy as np
from numba import njit, types
from numba.typed import Dict

CUBO_S = 0.02e-3 / 0.3            # s por cubo à velocidade basal (≈ 66,7 µs)
# Nervo [R 27/11]: a fibra é a Upro que nasce no ponto transdutivo (a vaga) quando chega estímulo, e cresce até a zona de
# entrada do núcleo: 790 cubos (15,8 mm, comprimento medido no gato, Rattay et al. 2013), 1 cubo a cada ~12 reacessos do
# ponto (a mesma regra de crescimento dos ramos). Velocidade basal (sem mielina; a Utad fica para a próxima versão): ~53 ms.
NERVO = 790
TR_PASSOS = 12 * NERVO
TR_S = NERVO * CUBO_S

# ---- números aprovados ----
LIMIAR, T_DISPARO, REFR_UINT = 1.5, 0.6e-3, 0.5e-3
TAU_MARCA, MARCA_LIM = 34e-3, 2.0     # [extensão, correção 2; A 30/11, a aprovar] marca na recusa: apaga-se em 34 ms (a janela de punição vigente); a 2ª recusa ainda marcada reduz a entrega
J_RAPIDA, J_LENTA = 0.3e-3, 0.9e-3
PASSO_COINC = 12                  # coincidências por cubo de crescimento [R 27/11]
PUN_JANELA, ELIM_N = 34e-3, 1000

# ---- PROVISÓRIO no piloto [A] ----
PROVISORIO = {
    "janela de coincidência da Ustr": "0,3 ms (a componente rápida)",
    "forma da janela de integração": "chegada vale 1 até 0,3 ms e 0,5 de 0,3 a 0,9 ms",
    "ganho por participação": "+0,0065 (V0.17)",
    "fração da punição": "1/60 da própria força por chegada tardia",
    "Uint no cubo escolhido já ocupado por outra Uint": "reutiliza a mesma Uint (convergência)",
    "variantes": "ramo do emissor que chega antes, alongado em j cubos (j inteiro na faixa observada de diferenças)",
    "teto de variantes por par": "8",
}
import os
FORCA0 = float(os.environ.get("V19_FORCA0", str(1.5 / 4.6)))   # [R 27/11] fibra jovem ≈ 1/4,6 do limiar (Kladisios et al. 2020); variável de ambiente só para ensaios (usar outro NUMBA_CACHE_DIR)
GANHO, FRAC_PUN, MAXVAR = 0.0065, 1.0 / 60.0, 8

# ---- [extensão, correção 3: a marca; R 30/11, A_PART a aprovar] substitui o ganho por participação, a punição da chegada
# tardia e a marca na recusa. Forma de Graupner e Brunel (2012) [L, texto integral, tabela S2, ajuste ao córtex], com a
# participação no lugar do cálcio estimado pelo tempo [R]. Sem camada lenta [R]. Sem supressão entre emissões [R].
TETA_D, TETA_P = 1.0, 1.3                 # [L] fixos nos três ajustes
TAU_C = 34e-3                             # [R] apagamento da marca
A_CH, A_D = 0.13, 0.99                    # [R 30/11] por chegada (0,16 → 0,13 depois da fumaça: no teto do nervo, ~186/s, a marca média
                                          # A_CH·186·τ_c fica em 0,82, longe de θd); do disparo em todos os aferentes (abaixo de θd)
A_PART = 0.68                             # [A, a aprovar] chegada+participação+disparo = 1,80 = Cpre+Cpost do córtex (0,56+1,24)
GAMA_P, GAMA_D, TAU_RHO, RHO_EST = 725.085, 331.909, 346.3615, 0.5   # [R: córtex] γp, γd, τ (s), ρ*
B_UP, RHO0 = 5.40988, 0.5                 # [R] forte/fraco = b do córtex; nasce no meio, com a força atual de nascimento
W0 = 2.0 * FORCA0 / (1.0 + B_UP)          # estado fraco (~0,10)
W1 = B_UP * W0                            # estado forte (~0,55)
RINF = GAMA_P / (GAMA_P + GAMA_D)         # para onde ρ vai enquanto a marca está acima dos dois limiares
KPD = (GAMA_P + GAMA_D) / TAU_RHO
KD = GAMA_D / TAU_RHO
# camada lenta [R 30/11, depois da fumaça]: na Uint, a perda. γd dos aferentes × (ritmo recente da Uint ÷ alvo)²
# (Zenke, Hennequin e Gerstner 2013 [L, texto integral via resumo da ferramenta], eq. 18–19: limiar deslizante na amplitude da perda)
TAU_H = 30.0                              # [R] detector de ritmo (s); no modelo neurobiológico, ~30 min a dias: perda declarada
KAPPA = 0.33                              # [R 30/11] alvo (disparos/s): média da rodada 2 entre as Uints que disparam (0,21; 0,42; 0,38);
                                          # antes 0,1 (média de todas, com as ~75% caladas): na fumaça, toda Uint ativa ficava acima e o uso dava perda

MAXM = 32          # membros por território (pontos + Uints)
RING = 64          # chegadas guardadas por Uint
HCAP = 1 << 22     # capacidade do heap de eventos

# ---------------- heap: (instante, tipo, a, b, c, w) ----------------
@njit(cache=True)
def _push(n, ht, hk, ha, hb, hc, hw, t, k, a, b, c, w):
    j = n
    ht[j] = t; hk[j] = k; ha[j] = a; hb[j] = b; hc[j] = c; hw[j] = w
    while j > 0:
        p = (j - 1) >> 1
        if ht[p] <= ht[j]:
            break
        ht[p], ht[j] = ht[j], ht[p]; hk[p], hk[j] = hk[j], hk[p]; ha[p], ha[j] = ha[j], ha[p]
        hb[p], hb[j] = hb[j], hb[p]; hc[p], hc[j] = hc[j], hc[p]; hw[p], hw[j] = hw[j], hw[p]
        j = p
    return n + 1

@njit(cache=True)
def _pop(n, ht, hk, ha, hb, hc, hw):
    t = ht[0]; k = hk[0]; a = ha[0]; b = hb[0]; c = hc[0]; w = hw[0]
    n -= 1
    ht[0] = ht[n]; hk[0] = hk[n]; ha[0] = ha[n]; hb[0] = hb[n]; hc[0] = hc[n]; hw[0] = hw[n]
    j = 0
    while True:
        l = 2 * j + 1; r = l + 1; m = j
        if l < n and ht[l] < ht[m]: m = l
        if r < n and ht[r] < ht[m]: m = r
        if m == j:
            break
        ht[m], ht[j] = ht[j], ht[m]; hk[m], hk[j] = hk[j], hk[m]; ha[m], ha[j] = ha[j], ha[m]
        hb[m], hb[j] = hb[j], hb[m]; hc[m], hc[j] = hc[j], hc[m]; hw[m], hw[j] = hw[j], hw[m]
        j = m
    return n, t, k, a, b, c, w

@njit(cache=True)
def _chave(x, y, z):
    return ((x + 8192) << 28) | ((y + 8192) << 14) | (z + 8192)

@njit(cache=True)
def _reserva(q, s, dt, P):
    """Reserva de efeito da V0.18 (Q = 1): estado depois de dt sem gastos (mesma fórmula fechada de v18/borda/motor.py)."""
    if dt <= 0.0:
        return q, s
    a11, a12, a21, a22, l1, l2 = P[0], P[1], P[2], P[3], P[4], P[5]
    e1, e2 = np.exp(l1 * dt), np.exp(l2 * dt)
    c0 = (l1 * e2 - l2 * e1) / (l1 - l2); c1 = (e1 - e2) / (l1 - l2)
    y0, y1 = q - 1.0, s - 1.0
    return 1.0 + c0 * y0 + c1 * (a11 * y0 + a12 * y1), 1.0 + c0 * y1 + c1 * (a21 * y0 + a22 * y1)

# ---- [extensão, correção 06: ocupação do espaço; R 01/12] cada unidade é uma esfera do seu tamanho, posições com frações,
# sem dois corpos no mesmo lugar; reutilização quando a posição candidata cai dentro do volume de uma Uint existente.
# Tamanhos [R "Aprovado"; investigacao-tamanhos-e-ocupacao.md]: Uint ~1,0 cubo; Ustr (corpo) ~0,45; ponto de entrada ~0,05–0,1.
R_UINT, R_USTR = 0.5, 0.225               # raios (cubos)
R_PONTO = 0.0375                          # [A] diâmetro 0,075: meio da faixa aprovada (0,05–0,1)
PASSO_POS = 0.25                          # [R "Posição livre mais próxima"] malha da busca em volta do ponto médio (cubos)
NPASSO = 12                               # ±3 cubos, como a caixa de hoje

@njit(cache=True)
def _celula(x, y, z):
    return _chave(int(np.floor(x)), int(np.floor(y)), int(np.floor(z)))

@njit(cache=True)
def _corpo_pos(code, N, ex, ey, ez, ux, uy, uz):
    """Posição e raio de um corpo: code >= 0 é ponto (< N) ou Uint; code <= -2 é a Ustr −2 − code."""
    if code >= 0:
        return ex[code], ey[code], ez[code], (R_PONTO if code < N else R_UINT)
    U = -2 - code
    return float(ux[U]), float(uy[U]), float(uz[U]), R_USTR

@njit(cache=True)
def _por_corpo(code, x, y, z, celas, b_id, b_next, b_n):
    k = _celula(x, y, z); i = b_n[0]; b_n[0] += 1
    b_id[i] = code
    b_next[i] = celas[k] if k in celas else -1
    celas[k] = i

@njit(cache=True)
def _classifica(x, y, z, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next):
    """0 = livre; 1 = dentro de uma Uint (devolve a mais próxima); 2 = sobrepõe um corpo sem estar dentro de uma Uint."""
    cx = int(np.floor(x)); cy = int(np.floor(y)); cz = int(np.floor(z))
    dentro = -1; dmin = 1e18; sob = False
    for ox in range(-1, 2):
        for oy in range(-1, 2):
            for oz in range(-1, 2):
                k = _chave(cx + ox, cy + oy, cz + oz)
                if k not in celas:
                    continue
                i = celas[k]
                while i >= 0:
                    code = b_id[i]
                    bx, by, bz, rb = _corpo_pos(code, N, ex, ey, ez, ux, uy, uz)
                    d = np.sqrt((bx - x) ** 2 + (by - y) ** 2 + (bz - z) ** 2)
                    if code >= N and d < R_UINT:
                        if d < dmin:
                            dmin = d; dentro = code
                    elif d < R_UINT + rb:
                        sob = True
                    i = b_next[i]
    if dentro >= 0:
        return 1, dentro
    if sob:
        return 2, -1
    return 0, -1

# ---- [extensão, correção 07: organização glial; R 01/12] quando a criação de uma Uint "estoura" (a Uint nova não tem onde
# ser registrada: nenhuma Ustr, Ustr mais próxima a mais de 3 cubos, ou registro cheio), nascem Ustr novas a partir da mais
# próxima, na direção da Uint: n = ⌈D/6⌉, espaçadas por igual no segmento (n = 1: meio do caminho). Membros antigos ficam onde
# estão. Sem marca, sem espera, sem freio de proliferação. Teto = proteção de máquina (4× as iniciais), registrado.
ALCANCE_USTR = 3.0                        # [R "3 cubos"]

# ---- [extensão, correção Tiamat; R 01/12; orientacao-tiamat-upro-unica.md] no máximo uma Upro por par dirigido A → B; outro
# percurso vira ramo da mesma Upro (reencontrado, nunca duplicado); a família inteira (ramo-base e cabeças) fica com dispersão
# de atraso estritamente abaixo de 0,2 ms (= 3 cubos à velocidade basal: 2 cubos passam, 3 não) [R "Sim, na criação"];
# cabeças da mesma emissão somam magnitude dentro da janela [R "Manter a soma e documentar"].
DISP_MAX = 0.2e-3

# ---- [rodada final, 02/12; decisoes-rodada-final-podas.md] estabilidade, consolidação e podas ----
# Consolidação C = confiança × estabilidade [R 11/11; R 02/12]; confiança = participações ÷ disparos do alvo [R 02/12, revê o 1a]; a força
# (ρ da correção 3) é o que se transmite, não a confiança. Estabilidade s por
# ramo, nasce quando o ramo passa a funcionar [R 2a] e cresce por recorrência espaçada: +0,3 × (1 − s) por apresentação em que
# participou [A aprovado]. Três classes por C (efêmera < 0,25 ≤ estável < 0,6 ≤ consolidada) mudam a taxa de decaimento e a
# plasticidade, com passagem não linear (logística estreita) entre as faixas [R 1a]; patamares tirados do pacote aprovado.
# No intervalo de tempo estrutural (entre apresentações), só quem não participou decai; o ramo só é podado quando a estabilidade
# chega a zero, isto é, quando não participou de nenhuma integração por tempo suficiente [R 02/12, 15:16: "a poda serve para o que
# realmente não serve pra nada"].
S0, G_S = 0.1, 0.3
C_EST, C_CONS, C_LARG = 0.25, 0.6, 0.02
D_EFE, D_EST, D_CONS = 0.1 / 3.0, 0.027, 0.005   # decaimento de s por intervalo; efêmera recém-nascida: 0,1 → 0 em 3 intervalos [R 2b, 02/12 15:16]
P_EFE, P_EST, P_CONS = 0.92, 0.6, 0.28      # fator sobre ganhos e perdas de ρ provocados pela atividade
S_ZERO = 1e-3                                # extinção em tempo finito: abaixo disso, s = 0 (C = 0)
LOGP_K = 16                                  # [protocolo de especificidade, 03/12] participações gravadas: Uints com índice múltiplo de 16
DIA = 86400.0                                # [R 1b, 02/12] o relógio do motor avança 1 dia em cada intervalo
H_DERIVA = 30.0                              # passo (s) do integrador da deriva de dois estados no intervalo (RK4; τ = 346 s)

C0 = 0.5                                     # [R 02/12] confiança enquanto a Uint-alvo ainda não disparou desde que o ramo funciona

@njit(cache=True)
def _conf(rq, r_part, r_dst, u_nin, r_nin0):
    """[R 02/12, 15:16, "3a"] Confiança do ramo = participações ÷ disparos da Uint-alvo desde que o ramo passou a funcionar
    (limite 1): de todas as vezes que o alvo integrou, em quantas o ramo fez parte (coatividade com a saída). Só define a
    classe (decaimento e plasticidade); não poda [R "1a"]."""
    nd = u_nin[r_dst[rq]] - r_nin0[rq]
    if nd <= 0:
        return C0
    c = r_part[rq] / nd
    return 1.0 if c > 1.0 else c

@njit(cache=True)
def _faixas(C, v0, v1, v2):
    """Valor por classe de C, com passagem não linear (logística de largura C_LARG) nas fronteiras 0,25 e 0,6."""
    a = 1.0 / (1.0 + np.exp(-(C - C_EST) / C_LARG))
    b = 1.0 / (1.0 + np.exp(-(C - C_CONS) / C_LARG))
    return v0 + (v1 - v0) * a + (v2 - v1) * b

@njit(cache=True)
def _tira_corpo(code, x, y, z, celas, b_id, b_next):
    """[rodada final] Tira um corpo do índice de ocupação (a Uint podada libera o lugar)."""
    k = _celula(x, y, z)
    if k not in celas:
        return False
    i = celas[k]; prev = -1
    while i >= 0:
        if b_id[i] == code:
            if prev < 0:
                celas[k] = b_next[i]
            else:
                b_next[prev] = b_next[i]
            return True
        prev = i; i = b_next[i]
    return False

@njit(cache=True)
def _livre(x, y, z, r, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next):
    """Uma esfera de raio r em (x, y, z) não se sobrepõe a nenhum corpo (r + raio do corpo ≤ 1, então bastam os cubos vizinhos)."""
    cx = int(np.floor(x)); cy = int(np.floor(y)); cz = int(np.floor(z))
    for ox in range(-1, 2):
        for oy in range(-1, 2):
            for oz in range(-1, 2):
                k = _chave(cx + ox, cy + oy, cz + oz)
                if k not in celas:
                    continue
                i = celas[k]
                while i >= 0:
                    bx, by, bz, rb = _corpo_pos(b_id[i], N, ex, ey, ez, ux, uy, uz)
                    if (bx - x) ** 2 + (by - y) ** 2 + (bz - z) ** 2 < (r + rb) ** 2:
                        return False
                    i = b_next[i]
    return True

@njit(cache=True)
def _lugar_ustr(tx, ty, tz, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next):
    """Posição livre mais próxima do ponto alvo para uma Ustr (correção 06: fração quando faz falta): o próprio alvo, ou a
    melhor da malha de 0,25 cubo a até ±3 cubos (menor distância ao alvo; empate: ordem fixa). Devolve ok, x, y, z."""
    if _livre(tx, ty, tz, R_USTR, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next):
        return True, tx, ty, tz
    best = 1e18; bx = 0.0; by = 0.0; bz = 0.0; ok = False
    for i in range(-NPASSO, NPASSO + 1):
        for j in range(-NPASSO, NPASSO + 1):
            for k in range(-NPASSO, NPASSO + 1):
                d = (i * i + j * j + k * k) * PASSO_POS * PASSO_POS
                if d >= best:
                    continue
                x = tx + PASSO_POS * i; y = ty + PASSO_POS * j; z = tz + PASSO_POS * k
                if _livre(x, y, z, R_USTR, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next):
                    best = d; bx = x; by = y; bz = z; ok = True
    return ok, bx, by, bz

@njit(cache=True)
def _marca(rq, t, add, de_chegada, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, est, r_part, u_nin, r_nin0):
    """[extensão, correção 3] Marca do ramo rq no instante t. Primeiro aplica à força o que a marca anterior fez desde o último
    evento (tempo acima de θp: ρ vai para RINF; tempo só acima de θd: ρ perde; fórmulas fechadas, a marca decai exponencial);
    depois a deriva lenta de dois estados (Euler, passos ≤ 1 s); por fim soma a nova contribuição. r_cc é o acúmulo só das
    chegadas (para vigiar o ritmo); r_gan e r_per somam ganhos e perdas de ρ do ramo."""
    dt = t - r_ct[rq]
    if dt < 0.0:
        cont[35] += 1
        dt = 0.0
    c = r_c[rq]; rho = r_rho[rq]
    pf = 1.0
    if est:
        pf = _faixas(_conf(rq, r_part, r_dst, u_nin, r_nin0) * r_s[rq], P_EFE, P_EST, P_CONS)   # [rodada final] plasticidade pela classe de C
    if c > TETA_D and dt > 0.0:
        uq = r_dst[rq]
        nu = u_nu[uq] * np.exp(-(t - u_nut[uq]) / TAU_H)
        gd = GAMA_D * (nu / KAPPA) ** 2                 # camada lenta (valor no instante deste evento)
        rinf = GAMA_P / (GAMA_P + gd); kpd = (GAMA_P + gd) / TAU_RHO; kd = gd / TAU_RHO
        td = min(TAU_C * np.log(c / TETA_D), dt)
        tp = 0.0
        if c > TETA_P:
            tp = min(TAU_C * np.log(c / TETA_P), dt)
        if tp > 0.0:
            r0 = rho
            rho = rinf + (rho - rinf) * np.exp(-kpd * tp)
            if est:
                rho = r0 + pf * (rho - r0)
            if rho > r0:
                r_gan[rq] += rho - r0
            else:
                r_per[rq] += r0 - rho
            cont[30] += 1
        if td > tp:
            r0 = rho
            rho = rho * np.exp(-kd * (td - tp))
            if est:
                rho = r0 + pf * (rho - r0)
            r_per[rq] += r0 - rho
            cont[31] += 1
    if dt > 0.0:
        n = int(dt) + 1
        h = dt / n
        for _ in range(n):
            rho -= h * rho * (1.0 - rho) * (RHO_EST - rho) / TAU_RHO
        if rho < 0.0: rho = 0.0
        if rho > 1.0: rho = 1.0
    dec = np.exp(-dt / TAU_C)
    r_c[rq] = c * dec + add
    r_cc[rq] = r_cc[rq] * dec + (add if de_chegada else 0.0)
    r_ct[rq] = t; r_rho[rq] = rho
    r_f[rq] = W0 + rho * (W1 - W0)

@njit(cache=True)
def simular(ev_t, ev_p, ev_m, lado, px, py, pz, pu, ux, uy, uz, BU, by0, bz0, PG, fG,
            nervo, modo, LUT, la0,
            ex, ey, ez, eu, mem, nmem, pslot, lastf, cubos, celas, b_id, b_next, b_n, nu_n, nu0, log_g, log_p,
            p_a, p_b, p_u, p_cnt, p_dmin, p_dmax, p_r0, p_r1, p_nv, p_vr,
            r_src, r_dst, r_len, r_atr, r_f, r_ok, r_part, r_sem, r_head, r_next, r_born, a_head, a_next, r_mk, r_mt, r_mi,
            r_rho, r_c, r_cc, r_ct, r_gan, r_per, d_head, d_next,
            u_ring_t, u_ring_a, u_ring_r, u_ring_i, u_rn, u_refr, u_pend, u_last, u_q, u_s, u_qt, u_nin, u_nu, u_nut,
            integ, cont, ser, log_r, log_u, log_s, log_f, t_fim, W, ht, hk, ha, hb, hc, hw, glob, t_ini, ne0, npar0, nr0, obs, log_c, tr_cnt, log_t, r_ch,
            cond, xfolha, p_t, corr, r_s, r_pa, ustr_dead, r_nin0):
    """Processa um ouvido. Emissores: pontos 0..N-1; Uints N.. . Devolve (n_emissores, n_pares, n_ramos)."""
    N = px.shape[0]
    est = (corr & 128) != 0                   # [rodada final] estabilidade e consolidação
    estp = est and (corr & 4096) == 0         # [protocolo de especificidade, condições C/D] plasticidade por classe (pf); 4096 fixa pf = 1
    TRP = 12 * nervo; TRS = nervo * CUBO_S; MRC = max(1, TRP // 10)
    ne = ne0; npar = npar0; nr = nr0          # o Sdom continua de onde parou (não zera entre apresentações)
    nev = ev_t.shape[0]
    MASK = integ.shape[0] - 1                 # anel de marcas de integração (potência de 2)
    nh = glob[0]
    base_id = glob[1]
    t = 0.0; tipo = 0; a = 0; b = 0; c = 0; w = 0.0; e = 0; m = 0.0; iid = 0; fr_t = 0.0; fr_e = 0
    iu_next = glob[2]              # ids das incidências emitidas por Uints (faixa própria)
    j = 0
    seg = 0
    while t_ini + seg + 1.0 <= (ev_t[0] if nev > 0 else t_ini):
        seg += 1
    while True:
        if nh >= HCAP - 1000:
            cont[14] += 1
            break
        # próximo evento: emissão da borda ou do heap
        tb = ev_t[j] if j < nev else 1e18
        th = ht[0] if nh > 0 else 1e18
        if tb >= 1e17 and th >= 1e17:
            break
        if tb > t_fim and th > t_fim:
            break                  # o resto do heap fica para a próxima chamada
        if tb <= th:
            t = tb; tipo = 9; e = np.int64(ev_p[j]); m = np.float64(ev_m[j]); iid = base_id + j; j += 1
        else:
            nh, t, tk, a, b, c, w = _pop(nh, ht, hk, ha, hb, hc, hw)
            tipo = np.int64(tk)
        while t >= t_ini + seg + 1.0 and seg < ser.shape[0] - 1:      # série por segundo
            ser[seg, 0] = ne - N; ser[seg, 1] = nr; ser[seg, 2] = cont[6]; ser[seg, 3] = cont[3]; ser[seg, 4] = cont[1]
            seg += 1
        if tipo == 9 or tipo == 3:
            # ---- emissão (borda: tipo 9; Uint: tipo 3) ----
            if tipo == 3:
                e = a; m = w; iid = c
                if e >= N:
                    cont[0] += 1
            else:
                integ[iid & MASK] = 0
                cont[0] += 1
                # ---- a fibra (Upro do ponto transdutivo): cresce com os reacessos; depois leva a incidência até a ponta ----
                if tr_cnt[e] < TRP:
                    tr_cnt[e] += 1
                    cont[17] += 1              # incidência que expirou no próprio ponto (a fibra ainda não chegou ao núcleo)
                    if (tr_cnt[e] % MRC == 0 or tr_cnt[e] == TRP) and cont[18] < log_t.shape[0]:   # marca a fibra pronta (1,0) mesmo quando TRP não é múltiplo
                        log_t[cont[18], 0] = t; log_t[cont[18], 1] = e; log_t[cont[18], 2] = tr_cnt[e] / TRP
                        cont[18] += 1
                    continue
                cont[22] += 1                  # incidência que entrou na fibra (caminho percorrido)
                nh = _push(nh, ht, hk, ha, hb, hc, hw, t + TRS, 3, e, 0, iid, m)
                continue
            r = r_head[e]
            if r < 0:
                # sem ramo adiante: a incidência parou aqui (na ponta da fibra, ou na Uint que a emitiu) sem integrar;
                # a Ustr do território registra (incidência que não integrou)
                cont[20] += 1
                fr_t = t; fr_e = e
                tipo = 7
            else:
                dmax = 0.0
                cont[21] += 1                      # incidência que desceu por ramos (caminho percorrido)
                while r >= 0:
                    nh = _push(nh, ht, hk, ha, hb, hc, hw, t + r_atr[r], 0, r_dst[r], r, iid, m * r_f[r])
                    if r_atr[r] > dmax: dmax = r_atr[r]
                    r = r_next[r]
                nh = _push(nh, ht, hk, ha, hb, hc, hw, t + dmax + J_LENTA + 1e-9, 2, e, iid, 0, t)
                continue
        if tipo == 2:
            # ---- verificação de fracasso de uma incidência que desceu por ramos ----
            if integ[b & MASK] != 0:
                cont[2] += 1
                continue
            cont[19] += 1                          # parou numa Uint sem integrar
            fr_t = w; fr_e = a; tipo = 7
        if tipo == 7:
            # ---- fracasso: a Ustr compara com os fracassos vivos dos outros membros do território ----
            cont[1] += 1
            U = eu[fr_e]
            k = -1
            for s0 in range(nmem[U]):
                if mem[U, s0] == fr_e:
                    k = s0
                    break
            if k < 0:
                cont[26] += 1   # fracasso de Uint fora da lista do território (contado nos dois modos)
                if corr & 1:
                    nmem_cmp = 0    # [extensão, correção 1] não compara: não há posição dela no registro
                else:
                    k = 0; nmem_cmp = nmem[U]   # V0.19 original: comparava como se fosse o membro 0
            else:
                nmem_cmp = nmem[U]
            cont[4] += 1   # comparações feitas: uma por fracasso (custo linear)
            for s1 in range(nmem_cmp):
                if s1 == k:
                    continue
                e2 = mem[U, s1]
                if e2 < 0:
                    continue               # [rodada final] vaga de uma Uint podada
                d = fr_t - lastf[e2]
                if d > W or d < -W:
                    continue
                # ---- coincidência do par (fr_e, e2) ----
                cont[3] += 1
                lo = k if k < s1 else s1; hi = s1 if k < s1 else k
                pi = pslot[U, lo, hi]
                ea = mem[U, lo]; eb = mem[U, hi]
                dab = (fr_t - lastf[e2]) if fr_e == eb else (lastf[e2] - fr_t)     # chegada de b − chegada de a
                if pi < 0 and (ne >= ex.shape[0] - 1 or npar >= p_a.shape[0] - 1 or nr >= r_src.shape[0] - 4 - MAXVAR):
                    cont[11] += 1          # capacidade esgotada: não cria (contado)
                    continue
                if pi < 0:
                    # primeira coincidência: Uint candidata no cubo livre mais próximo, do lado de dentro
                    xa = ex[ea]; ya = ey[ea]; za = ez[ea]; xb = ex[eb]; yb = ey[eb]; zb = ez[eb]
                    mx = (xa + xb) * 0.5; my = (ya + yb) * 0.5; mz = (za + zb) * 0.5
                    best = 1e18; bx = np.int64(0); byy = np.int64(0); bzz = np.int64(0); bocc = np.int64(-1)
                    gx = 0.0; gy = 0.0; gz = 0.0
                    fora_adm = False
                    frac9 = False
                    for cx in range(int(np.floor(mx)) - 3, int(np.ceil(mx)) + 4):
                        if cond == 1:
                            if cx != xfolha:
                                continue                 # A: só a folha
                        else:
                            if lado * cx > lado * xfolha:
                                continue                 # B: a folha ou mais para dentro da cabeça
                        for cy in range(int(np.floor(my)) - 3, int(np.ceil(my)) + 4):
                            for cz in range(int(np.floor(mz)) - 3, int(np.ceil(mz)) + 4):
                                occ = np.int64(-1)
                                if corr & 16:
                                    # [extensão, correção 06] ocupação por esferas no centro do cubo (o mesmo resultado de hoje
                                    # enquanto as posições forem inteiras)
                                    st9, u9 = _classifica(float(cx), float(cy), float(cz), N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next)
                                    if st9 == 2:
                                        continue
                                    occ = np.int64(u9)
                                else:
                                    kk = _chave(cx, cy, cz)
                                    if kk in cubos:
                                        occ = np.int64(cubos[kk])
                                if occ >= 0 and occ < N:
                                    continue           # ocupado por ponto (não acontece aqui: as pontas ficam fora da caixa admissível)
                                if occ <= -2:
                                    continue           # ocupado por Ustr
                                if cx != xfolha:
                                    fora_adm = True
                                d1 = np.sqrt((cx - xa) ** 2 + (cy - ya) ** 2 + (cz - za) ** 2)
                                d2 = np.sqrt((cx - xb) ** 2 + (cy - yb) ** 2 + (cz - zb) ** 2)
                                sc = abs(d1 - d2) * 1000.0 + (d1 + d2)
                                if sc < best - 1e-9:
                                    best = sc; bx = cx; byy = cy; bzz = cz; bocc = occ
                    if (corr & 16) and best >= 1e17:
                        # [extensão, correção 06; R "Só quando fazem falta"] nenhum centro de cubo serviu: malha de 0,25 cubo em
                        # volta do ponto médio (±3), x da folha entre as candidatas, mesma pontuação; dentro de Uint = reutiliza
                        cont[36] += 1
                        for ixs in range(-NPASSO, NPASSO + 2):
                            fx = xfolha * 1.0 if ixs == NPASSO + 1 else mx + PASSO_POS * ixs
                            if cond == 1:
                                if abs(fx - xfolha) > 1e-9:
                                    continue
                            else:
                                if lado * fx > lado * xfolha + 1e-9:
                                    continue
                            for iys in range(-NPASSO, NPASSO + 1):
                                fy = my + PASSO_POS * iys
                                for izs in range(-NPASSO, NPASSO + 1):
                                    fz = mz + PASSO_POS * izs
                                    d1 = np.sqrt((fx - xa) ** 2 + (fy - ya) ** 2 + (fz - za) ** 2)
                                    d2 = np.sqrt((fx - xb) ** 2 + (fy - yb) ** 2 + (fz - zb) ** 2)
                                    sc = abs(d1 - d2) * 1000.0 + (d1 + d2)
                                    if sc >= best - 1e-9:
                                        continue
                                    st9, u9 = _classifica(fx, fy, fz, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next)
                                    if st9 == 2:
                                        continue
                                    if abs(fx - xfolha) > 1e-9:
                                        fora_adm = True
                                    best = sc; gx = fx; gy = fy; gz = fz; bocc = u9; frac9 = True
                    if fora_adm:
                        cont[24] += 1          # B: a busca admitiu ao menos um cubo fora da folha
                    if best >= 1e17:
                        cont[23] += 1          # nenhum cubo admissível: encerra a tentativa sem criar Uint
                        continue
                    if not frac9:
                        gx = float(bx); gy = float(byy); gz = float(bzz)
                    else:
                        cont[37] += 1          # [extensão, correção 06] posição com fração (fez falta)
                    if abs(gx - xfolha) > 1e-9:
                        cont[25] += 1          # a escolha caiu fora da folha
                    uint = np.int64(0)
                    if bocc >= N:
                        uint = bocc                     # reutiliza a Uint que já está ali (provisório)
                    else:
                        uint = ne; ne += 1
                        ex[uint] = gx; ey[uint] = gy; ez[uint] = gz
                        if corr & 16:
                            _por_corpo(uint, gx, gy, gz, celas, b_id, b_next, b_n)
                        else:
                            cubos[_chave(bx, byy, bzz)] = uint
                        bu = -1; bd = 1e18
                        if modo == 1:
                            # compacta: Ustr de centro mais próximo na grade 3 x 3 x 3; empate -> menor índice
                            kx = int(np.floor((gx - la0[0]) / 3.0 + 0.5)); ky = int(np.floor((gy - la0[1]) / 3.0 + 0.5)); kz = int(np.floor((gz - la0[2]) / 3.0 + 0.5))
                            for ox in range(-2, 3):
                                for oy in range(-2, 3):
                                    for oz in range(-2, 3):
                                        ix = kx + ox; iy = ky + oy; iz = kz + oz
                                        if ix < 0 or iy < 0 or iz < 0 or ix >= LUT.shape[0] or iy >= LUT.shape[1] or iz >= LUT.shape[2]:
                                            continue
                                        uu = LUT[ix, iy, iz]
                                        if uu < 0:
                                            continue
                                        dd = (ux[uu] - gx) ** 2 + (uy[uu] - gy) ** 2 + (uz[uu] - gz) ** 2
                                        if dd < bd or (dd == bd and uu < bu):
                                            bd = dd; bu = uu
                        bby = int(np.floor((gy - 1) / 2.0)); bbz = int(np.floor((gz - 1) / 2.0))
                        for oy in range(-4 if modo == 0 else 0, 5 if modo == 0 else 0):
                            for oz in range(-4, 5):
                                iy = bby + oy - by0; iz = bbz + oz - bz0
                                if iy < 0 or iz < 0 or iy >= BU.shape[0] or iz >= BU.shape[1]:
                                    continue
                                uu = BU[iy, iz]
                                if uu < 0:
                                    continue
                                dd = (ux[uu] - gx) ** 2 + (uy[uu] - gy) ** 2 + (uz[uu] - gz) ** 2
                                if dd < bd:
                                    bd = dd; bu = uu
                        if corr & 32:
                            # [extensão, correção 07] Ustr novas também concorrem (mais próxima; empate fica com a anterior)
                            cgx = int(np.floor(gx)); cgy = int(np.floor(gy)); cgz = int(np.floor(gz))
                            for ox in range(-3, 4):
                                for oy in range(-3, 4):
                                    for oz in range(-3, 4):
                                        k9 = _chave(cgx + ox, cgy + oy, cgz + oz)
                                        if k9 not in celas:
                                            continue
                                        i9 = celas[k9]
                                        while i9 >= 0:
                                            c9 = b_id[i9]
                                            if c9 <= -2 and (-2 - c9) >= nu0:
                                                uu = -2 - c9
                                                dd = (ux[uu] - gx) ** 2 + (uy[uu] - gy) ** 2 + (uz[uu] - gz) ** 2
                                                if dd < bd:
                                                    bd = dd; bu = uu
                                            i9 = b_next[i9]
                        estouro = False; mot = -1
                        if corr & 32:
                            estouro = bu < 0 or bd > ALCANCE_USTR * ALCANCE_USTR or nmem[bu] >= MAXM
                        if estouro:
                            if bu < 0:
                                cont[38] += 1
                                for uu in range(nu_n[0]):          # raro: a Ustr mais próxima de todas
                                    if (corr & 1024) and ustr_dead[uu] != 0:
                                        continue                   # [rodada final] Ustr podada
                                    dd = (ux[uu] - gx) ** 2 + (uy[uu] - gy) ** 2 + (uz[uu] - gz) ** 2
                                    if dd < bd:
                                        bd = dd; bu = uu
                                mot = 0
                            elif bd > ALCANCE_USTR * ALCANCE_USTR:
                                cont[39] += 1; mot = 1
                            else:
                                cont[40] += 1; mot = 2
                            mae = bu; Dm = np.sqrt(bd)
                            nn = max(1, int(np.ceil(Dm / (2.0 * ALCANCE_USTR) - 1e-12)))
                            if nu_n[0] + nn > ux.shape[0]:
                                cont[42] += 1              # teto de máquina: a Uint fica sem registro (como antes da correção)
                                eu[uint] = bu; cont[11] += 1
                            else:
                                ult = -1
                                for jj9 in range(1, nn + 1):
                                    fr9 = (2.0 * jj9 - 1.0) / (2.0 * nn)
                                    tx = ux[mae] + fr9 * (gx - ux[mae]); ty = uy[mae] + fr9 * (gy - uy[mae]); tz = uz[mae] + fr9 * (gz - uz[mae])
                                    ok9, px9, py9, pz9 = _lugar_ustr(tx, ty, tz, N, ex, ey, ez, ux, uy, uz, celas, b_id, b_next)
                                    if not ok9:
                                        cont[43] += 1
                                        break
                                    U9 = nu_n[0]; nu_n[0] += 1
                                    ux[U9] = px9; uy[U9] = py9; uz[U9] = pz9; nmem[U9] = 0
                                    _por_corpo(-2 - U9, px9, py9, pz9, celas, b_id, b_next, b_n)
                                    cont[41] += 1
                                    lg = U9 - nu0
                                    if lg < log_g.shape[0]:
                                        log_g[lg, 0] = t; log_g[lg, 1] = px9; log_g[lg, 2] = py9; log_g[lg, 3] = pz9
                                        log_g[lg, 4] = mae; log_g[lg, 5] = mot; log_g[lg, 6] = jj9; log_g[lg, 7] = nn
                                    ult = U9
                                if ult >= 0:
                                    eu[uint] = ult; mem[ult, 0] = uint; nmem[ult] = 1
                                else:
                                    eu[uint] = bu; cont[11] += 1
                        else:
                            eu[uint] = bu
                            vg = -1
                            if bu >= 0 and (corr & 512):
                                for s9 in range(nmem[bu]):
                                    if mem[bu, s9] < 0:
                                        vg = s9
                                        break
                            if vg >= 0:
                                mem[bu, vg] = uint             # [rodada final] ocupa a vaga de uma Uint podada
                            elif bu >= 0 and nmem[bu] < MAXM:
                                mem[bu, nmem[bu]] = uint; nmem[bu] += 1
                            else:
                                cont[11] += 1
                        u_q[uint] = 1.0; u_s[uint] = 1.0; u_qt[uint] = 0.0
                        u_refr[uint] = -1.0; u_pend[uint] = -1.0; u_last[uint] = -1.0
                        u_nu[uint] = KAPPA; u_nut[uint] = t        # [extensão, correção 3; A] a Uint nasce no alvo
                        lu = uint - N
                        if lu < log_u.shape[0]:
                            log_u[lu, 0] = t; log_u[lu, 1] = gx; log_u[lu, 2] = gy; log_u[lu, 3] = gz
                            log_u[lu, 4] = 1.0 if (ea >= N or eb >= N) else 0.0
                    pi = npar; npar += 1
                    pslot[U, lo, hi] = pi
                    p_t[pi] = t
                    p_a[pi] = ea; p_b[pi] = eb; p_u[pi] = uint; p_cnt[pi] = 0
                    p_dmin[pi] = dab; p_dmax[pi] = dab; p_nv[pi] = 0
                    # ramos-base (de a e de b para a Uint), compartilhados se já existirem
                    for q2 in range(2):
                        src = ea if q2 == 0 else eb
                        rr = -1
                        # procura ramo-base já existente (src → uint, sem alongamento) entre os ramos do emissor
                        x9 = a_head[src]
                        while x9 >= 0:
                            if r_dst[x9] == uint and r_sem[x9] == 0:
                                rr = x9
                                break
                            x9 = a_next[x9]
                        if rr < 0:
                            rr = nr; nr += 1
                            L = max(abs(ex[src] - ex[uint]), abs(ey[src] - ey[uint]), abs(ez[src] - ez[uint]))
                            de = np.sqrt((ex[src] - ex[uint]) ** 2 + (ey[src] - ey[uint]) ** 2 + (ez[src] - ez[uint]) ** 2)
                            r_src[rr] = src; r_dst[rr] = uint; r_len[rr] = L; r_atr[rr] = de * CUBO_S
                            r_f[rr] = FORCA0; r_ok[rr] = 0; r_part[rr] = 0; r_sem[rr] = 0; r_next[rr] = -1; r_born[rr] = -1.0
                            a_next[rr] = a_head[src]; a_head[src] = rr
                        if q2 == 0:
                            p_r0[pi] = rr
                        else:
                            p_r1[pi] = rr
                    cont[5] += 1
                # ---- crescimento e exuberância ----
                p_cnt[pi] += 1
                if dab < p_dmin[pi]: p_dmin[pi] = dab
                if dab > p_dmax[pi]: p_dmax[pi] = dab
                supr = r_part[p_r0[pi]] > 0 or r_part[p_r1[pi]] > 0
                if supr:
                    cont[10] += 1
                cn = p_cnt[pi]
                if cn % PASSO_COINC == 0:
                    stp = cn // PASSO_COINC
                    for q2 in range(2 + p_nv[pi]):
                        rr = p_r0[pi] if q2 == 0 else (p_r1[pi] if q2 == 1 else p_vr[pi, q2 - 2])
                        if r_ok[rr] == 0 and stp <= r_len[rr] and cont[15] < log_s.shape[0]:
                            log_s[cont[15], 0] = t; log_s[cont[15], 1] = rr; log_s[cont[15], 2] = stp
                            cont[15] += 1
                for q2 in range(2):
                    rr = p_r0[pi] if q2 == 0 else p_r1[pi]
                    if r_ok[rr] == 0 and cn >= PASSO_COINC * max(r_len[rr], 1):
                        r_ok[rr] = 1; r_born[rr] = t
                        r_next[rr] = r_head[r_src[rr]]; r_head[r_src[rr]] = rr
                        d_next[rr] = d_head[r_dst[rr]]; d_head[r_dst[rr]] = rr      # [extensão, correção 3] aferentes da Uint
                        r_rho[rr] = RHO0; r_c[rr] = 0.0; r_cc[rr] = 0.0; r_ct[rr] = t
                        if est:
                            r_s[rr] = S0; r_pa[rr] = 0; r_nin0[rr] = u_nin[r_dst[rr]]     # [rodada final] nasce quando o ramo funciona
                        cont[6] += 1
                        lr = cont[6] - 1
                        if lr < log_r.shape[0]:
                            log_r[lr, 0] = t; log_r[lr, 1] = rr; log_r[lr, 2] = r_src[rr]; log_r[lr, 3] = r_dst[rr]; log_r[lr, 4] = r_len[rr]
                # variantes: só depois dos ramos-base, se a diferença de chegada variou ≥ 1 cubo e o par não integrou
                if (not supr) and r_ok[p_r0[pi]] == 1 and r_ok[p_r1[pi]] == 1 and p_nv[pi] < MAXVAR:
                    jlo = int(np.round(p_dmin[pi] / CUBO_S)); jhi = int(np.round(p_dmax[pi] / CUBO_S))
                    if jhi - jlo >= 1:
                        for jj in range(jlo, jhi + 1):
                            if jj == 0 or p_nv[pi] >= MAXVAR or nr >= r_src.shape[0] - 2:
                                continue
                            src = p_a[pi] if jj > 0 else p_b[pi]     # b chega depois (jj>0): alonga o ramo de a
                            base = p_r0[pi] if jj > 0 else p_r1[pi]
                            Lv = r_len[base] + abs(jj)
                            ja = False
                            for vv in range(p_nv[pi]):
                                x9 = p_vr[pi, vv]
                                if r_src[x9] == src and r_len[x9] == Lv:
                                    ja = True
                                    break
                            if ja:
                                continue
                            if corr & 64:
                                # [extensão, Tiamat] procura na família A → B inteira (todos os pares): reencontro ou garantia temporal
                                atn = r_atr[base] + abs(jj) * CUBO_S
                                fmn = atn; fmx = atn; dup9 = False
                                x9 = a_head[src]
                                while x9 >= 0:
                                    if r_dst[x9] == p_u[pi]:
                                        if r_len[x9] == Lv:
                                            dup9 = True
                                            break
                                        if r_atr[x9] < fmn: fmn = r_atr[x9]
                                        if r_atr[x9] > fmx: fmx = r_atr[x9]
                                    x9 = a_next[x9]
                                if dup9:
                                    cont[44] += 1          # reencontro: o percurso já existe na família
                                    continue
                                if fmx - fmn >= DISP_MAX - 1e-12:
                                    cont[45] += 1          # barrado pela garantia temporal (dispersão ≥ 0,2 ms)
                                    continue
                            rr = nr; nr += 1
                            r_src[rr] = src; r_dst[rr] = p_u[pi]; r_len[rr] = Lv
                            r_atr[rr] = r_atr[base] + abs(jj) * CUBO_S
                            r_f[rr] = FORCA0; r_ok[rr] = 0; r_part[rr] = 0; r_sem[rr] = 1; r_next[rr] = -1; r_born[rr] = -1.0
                            a_next[rr] = a_head[src]; a_head[src] = rr
                            p_vr[pi, p_nv[pi]] = rr; p_nv[pi] += 1
                            cont[7] += 1
                            for stp in range(1, int(np.floor(min(cn // PASSO_COINC, Lv))) + 1):
                                if cont[15] < log_s.shape[0]:
                                    log_s[cont[15], 0] = t; log_s[cont[15], 1] = rr; log_s[cont[15], 2] = stp
                                    cont[15] += 1
                    for vv in range(p_nv[pi]):
                        rr = p_vr[pi, vv]
                        if r_ok[rr] == 0 and cn >= PASSO_COINC * r_len[rr]:
                            r_ok[rr] = 1; r_born[rr] = t
                            r_next[rr] = r_head[r_src[rr]]; r_head[r_src[rr]] = rr
                            d_next[rr] = d_head[r_dst[rr]]; d_head[r_dst[rr]] = rr      # [extensão, correção 3] aferentes da Uint
                            r_rho[rr] = RHO0; r_c[rr] = 0.0; r_cc[rr] = 0.0; r_ct[rr] = t
                            if est:
                                r_s[rr] = S0; r_pa[rr] = 0; r_nin0[rr] = u_nin[r_dst[rr]]     # [rodada final] nasce quando o ramo funciona
                            cont[6] += 1
                            lr = cont[6] - 1
                            if lr < log_r.shape[0]:
                                log_r[lr, 0] = t; log_r[lr, 1] = rr; log_r[lr, 2] = r_src[rr]; log_r[lr, 3] = r_dst[rr]; log_r[lr, 4] = r_len[rr]
            if fr_t > lastf[fr_e]:
                lastf[fr_e] = fr_t
            continue
        if tipo == 0:
            # ---- chegada numa Uint ----
            u = a; r = b; iid = c; amp = w
            if (corr & 256) and r_ok[r] < 0:
                cont[49] += 1                      # [rodada final] chegada por ramo já podado: descartada
                continue
            r_ch[r] += 1                           # chegada por este ramo (para medir quais malhas são percorridas)
            if corr & 8:
                # [extensão, correção 3] marca da chegada; vigia o acúmulo só de chegadas (ritmo)
                _marca(r, t, A_CH, True, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, estp, r_part, u_nin, r_nin0)
                if r_cc[r] >= TETA_D:
                    cont[32] += 1
                    if r_cc[r] >= TETA_P:
                        cont[33] += 1
            # punição: chegada depois do disparo, até 34 ms
            elif u_last[u] >= 0.0 and t > u_last[u] and t - u_last[u] <= PUN_JANELA:
                r_f[r] -= FRAC_PUN * r_f[r]
                cont[9] += 1
            # guarda no anel
            pos = u_rn[u] % RING
            u_ring_t[u - N, pos] = t; u_ring_a[u - N, pos] = amp; u_ring_r[u - N, pos] = r; u_ring_i[u - N, pos] = iid
            u_rn[u] += 1
            # janela de observação (só registro para a página; não muda nada na dinâmica)
            if obs[6] <= t <= obs[7] and obs[0] <= ex[u] <= obs[1] and obs[2] <= ey[u] <= obs[3] and obs[4] <= ez[u] <= obs[5]:
                if cont[16] < log_c.shape[0]:
                    vv = 0.0
                    nn2 = min(u_rn[u], RING)
                    for q4 in range(nn2):
                        dt2 = t - u_ring_t[u - N, q4]
                        if dt2 >= 0.0 and dt2 <= J_LENTA:
                            vv += u_ring_a[u - N, q4] * (1.0 if dt2 <= J_RAPIDA else 0.5)
                    log_c[cont[16], 0] = t; log_c[cont[16], 1] = r; log_c[cont[16], 2] = amp; log_c[cont[16], 3] = vv
                cont[16] += 1
            if t < u_refr[u] or u_pend[u] >= 0.0:
                continue
            v = 0.0
            nn = min(u_rn[u], RING)
            for q3 in range(nn):
                dt = t - u_ring_t[u - N, q3]
                if dt < 0.0 or dt > J_LENTA:
                    continue
                v += u_ring_a[u - N, q3] * (1.0 if dt <= J_RAPIDA else 0.5)
            if v >= LIMIAR and (corr & 2):
                # [extensão, correção 2] regra B: a soma só integra com >= 2 emissões distintas (Upro + emissão) na janela
                e0 = -1; nem = 0
                for q3 in range(nn):
                    dt = t - u_ring_t[u - N, q3]
                    if dt < 0.0 or dt > J_LENTA:
                        continue
                    iq = u_ring_i[u - N, q3]
                    if nem == 0:
                        e0 = iq; nem = 1
                    elif iq != e0:
                        nem = 2
                        break
                if nem < 2:
                    cont[27] += 1          # integração recusada: uma só emissão passou do limiar
                    if corr & 4:
                        # [extensão, correção 2, R 30/11] marca na recusa: cada ramo dessa emissão ganha uma marca que se apaga
                        # (TAU_MARCA); se a Upro insiste sozinha (marca >= MARCA_LIM), a entrega daquele ramo naquela Uint cai
                        for q3 in range(nn):
                            dt = t - u_ring_t[u - N, q3]
                            if dt < 0.0 or dt > J_LENTA:
                                continue
                            rq = u_ring_r[u - N, q3]
                            if r_mi[rq] == e0:
                                continue       # uma marca por emissão (a mesma emissão reavaliada a cada chegada não conta de novo)
                            mk = r_mk[rq] * np.exp(-(t - r_mt[rq]) / TAU_MARCA) + 1.0
                            r_mk[rq] = mk; r_mt[rq] = t; r_mi[rq] = e0
                            cont[28] += 1
                            if mk >= MARCA_LIM:
                                r_f[rq] -= FRAC_PUN * r_f[rq]
                                cont[29] += 1
                    continue
            if v >= LIMIAR:
                if corr & 64:
                    # [extensão, Tiamat] registro: cabeças da mesma emissão somadas; integração com uma origem só (lacuna do nervo)
                    s0 = -1; nsrc = 1; rep9 = False
                    for q3 in range(nn):
                        dt = t - u_ring_t[u - N, q3]
                        if dt < 0.0 or dt > J_LENTA:
                            continue
                        sq = r_src[u_ring_r[u - N, q3]]
                        if s0 < 0:
                            s0 = sq
                        elif sq != s0:
                            nsrc = 2
                        if not rep9:
                            for q5 in range(q3):
                                dt5 = t - u_ring_t[u - N, q5]
                                if dt5 >= 0.0 and dt5 <= J_LENTA and u_ring_i[u - N, q5] == u_ring_i[u - N, q3]:
                                    rep9 = True
                                    break
                    if rep9:
                        cont[46] += 1
                    if nsrc == 1:
                        cont[47] += 1
                # integração: participam as chegadas na janela; disparo 0,6 ms depois
                for q3 in range(nn):
                    dt = t - u_ring_t[u - N, q3]
                    if dt < 0.0 or dt > J_LENTA:
                        continue
                    rq = u_ring_r[u - N, q3]
                    r_part[rq] += 1
                    if est:
                        r_pa[rq] = 1                   # [rodada final] participou nesta apresentação (recorrência espaçada)
                    if corr & 8:
                        _marca(rq, t, A_PART, False, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, estp, r_part, u_nin, r_nin0)   # [extensão, correção 3]
                    else:
                        r_f[rq] += GANHO
                    integ[u_ring_i[u - N, q3] & MASK] = 1
                    cont[8] += 1
                    if corr & 64:
                        # [extensão, Tiamat] registro amostral: episódio (instante, Uint), ramo, emissão, magnitude, instante da chegada
                        # [03/12] amostra determinística por identidade (1 Uint em cada LOGP_K), todas as apresentações; cont[48] segue
                        # contando todas as participações (identidade com os contadores arquivados), cont[50] conta as gravadas
                        if (u - N) % LOGP_K == 0:
                            if cont[50] < log_p.shape[0]:
                                log_p[cont[50], 0] = t; log_p[cont[50], 1] = u; log_p[cont[50], 2] = rq
                                log_p[cont[50], 3] = u_ring_i[u - N, q3]; log_p[cont[50], 4] = u_ring_a[u - N, q3]; log_p[cont[50], 5] = u_ring_t[u - N, q3]
                            cont[50] += 1
                        cont[48] += 1
                u_pend[u] = t + T_DISPARO
                nh = _push(nh, ht, hk, ha, hb, hc, hw, t + T_DISPARO, 1, u, 0, 0, 0.0)
            continue
        if tipo == 1:
            # ---- disparo da Uint: emite pela sua Upro (reserva de efeito da V0.18) ----
            u = a
            u_pend[u] = -1.0; u_refr[u] = t + REFR_UINT; u_last[u] = t; u_nin[u] += 1
            if corr & 8:
                u_nu[u] = u_nu[u] * np.exp(-(t - u_nut[u]) / TAU_H) + 1.0 / TAU_H; u_nut[u] = t   # detector de ritmo
                # [extensão, correção 3] o disparo marca todos os ramos habilitados que chegam nesta Uint
                x9 = d_head[u]
                while x9 >= 0:
                    _marca(x9, t, A_D, False, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, estp, r_part, u_nin, r_nin0)
                    cont[34] += 1
                    x9 = d_next[x9]
            if cont[12] < log_f.shape[0]:
                log_f[cont[12], 0] = t; log_f[cont[12], 1] = u - N
            cont[12] += 1
            q, s = _reserva(u_q[u], u_s[u], t - u_qt[u], PG)
            m = q
            u_q[u] = q - fG * q; u_s[u] = s; u_qt[u] = t
            iid = iu_next; iu_next += 1
            integ[iid & MASK] = 0
            nh = _push(nh, ht, hk, ha, hb, hc, hw, t, 3, u, 0, iid, m)
            continue
    ser[seg, 0] = ne - N; ser[seg, 1] = nr; ser[seg, 2] = cont[6]; ser[seg, 3] = cont[3]; ser[seg, 4] = cont[1]
    glob[0] = nh; glob[1] = base_id + nev; glob[2] = iu_next
    return ne, npar, nr

# ---------------- [rodada final, 02/12] intervalo de tempo estrutural entre apresentações ----------------
# Decisões: decisoes-rodada-final-podas.md. Bits: 128 estabilidade (s, C, classes, plasticidade por classe);
# 256 poda de ramos e Upros (C = 0); 512 poda de Uints totalmente órfãs; 1024 poda de Ustr cujo território ficou sem
# nenhum membro vivo em dois intervalos seguidos [R 02/12: "se novas Uints surgirem, a Ustr já está lá"]. O relógio do motor avança 1 dia no intervalo [R 1b]:
# a marca se apaga, a força segue a deriva de dois estados até o fim do dia (RK4) e só então a estabilidade é avaliada [A];
# o detector de ritmo e as reservas acompanham o tempo pelas próprias fórmulas fechadas.
RES_INTERVALO = ["ramos funcionando avaliados", "participaram (s cresceu)", "não participaram (s decaiu)", "estabilidade chegou a zero",
                 "ramos podados", "Upros que perderam o último ramo", "pares desfeitos (ramo-base podado)",
                 "variantes retiradas de pares", "pares não localizados no território", "Uints podadas (órfãs)",
                 "corpos de Uint não achados no índice", "efêmeros", "estáveis", "consolidados", "eventos no heap no intervalo",
                 "deprimidos e efêmeros (leitura; ficam)", "deprimidos estáveis ou consolidados (leitura; ficam)",
                 "Ustr com território vazio (marcadas)", "Ustr podadas", "Ustr marcadas que voltaram a ter membros",
                 "corpos de Ustr não achados no índice"]

@njit(cache=True)
def _desliga(head, nxt, k, rr):
    """Tira rr da lista ligada que começa em head[k]."""
    i = head[k]; prev = -1
    while i >= 0:
        if i == rr:
            if prev < 0:
                head[k] = nxt[i]
            else:
                nxt[prev] = nxt[i]
            return True
        prev = i; i = nxt[i]
    return False

@njit(cache=True)
def intervalo(corr, N, ne, nr, npar, nh, r_ok, r_s, r_pa, r_rho, r_src, r_dst, r_head, r_next, a_head, a_next, d_head, d_next,
              p_a, p_b, p_u, p_r0, p_r1, p_nv, p_vr, p_morto, pslot, mem, nmem, eu, u_dead, ex, ey, ez, celas, b_id, b_next, res,
              t_fim, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, u_nu, u_nut, r_part, u_nin, r_nin0,
              nu, ux, uy, uz, ustr_dead, ustr_vazia, ustr_teve):
    res[14] = nh
    poda = (corr & 256) != 0
    # [R 02/12, "4a"] marca as Ustr que têm (ou já tiveram) membro vivo, antes de qualquer poda deste intervalo
    if corr & 1024:
        for U in range(nu):
            if ustr_teve[U] == 0 and ustr_dead[U] == 0:
                for k in range(nmem[U]):
                    if mem[U, k] >= 0:
                        ustr_teve[U] = 1
                        break
    # 0) o dia passa [R 1b]: a marca de cada ramo funcionando se apaga (1 s depois do último evento, pela própria regra da
    # marca) e a força segue a deriva de dois estados até o fim do intervalo
    if t_fim > 0.0:
        for rr in range(nr):
            if r_ok[rr] != 1:
                continue
            t1 = r_ct[rr] + 1.0
            if t1 >= t_fim:
                continue
            _marca(rr, t1, 0.0, False, r_rho, r_c, r_cc, r_ct, r_gan, r_per, r_f, cont, r_dst, u_nu, u_nut, r_s, (corr & 4096) == 0, r_part, u_nin, r_nin0)
            rho = r_rho[rr]; dt = t_fim - t1; n = int(dt / H_DERIVA) + 1; h = dt / n
            if corr & 2048:
                n = 0                      # [protocolo, condições B/D] sem a deriva passiva do dia; o relógio do ramo avança igual
            for _ in range(n):
                k1 = -rho * (1.0 - rho) * (RHO_EST - rho) / TAU_RHO
                y = rho + 0.5 * h * k1; k2 = -y * (1.0 - y) * (RHO_EST - y) / TAU_RHO
                y = rho + 0.5 * h * k2; k3 = -y * (1.0 - y) * (RHO_EST - y) / TAU_RHO
                y = rho + h * k3; k4 = -y * (1.0 - y) * (RHO_EST - y) / TAU_RHO
                rho += h * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0
            if rho < 0.0: rho = 0.0
            if rho > 1.0: rho = 1.0
            dec = np.exp(-dt / TAU_C)
            r_rho[rr] = rho; r_c[rr] *= dec; r_cc[rr] *= dec; r_ct[rr] = t_fim; r_f[rr] = W0 + rho * (W1 - W0)
    sai = np.zeros(nr, np.int8)
    # 1) estabilidade: cresce para quem participou; decai (pela classe) para quem não participou; C = 0 → poda
    for rr in range(nr):
        if r_ok[rr] != 1:
            continue                       # crescendo (0) não decai [R 2a]; podado (−1) fica de fora
        res[0] += 1
        sv = r_s[rr]
        if r_pa[rr] != 0:
            sv = sv + G_S * (1.0 - sv); res[1] += 1
        else:
            sv = sv - _faixas(_conf(rr, r_part, r_dst, u_nin, r_nin0) * sv, D_EFE, D_EST, D_CONS); res[2] += 1
            if sv <= S_ZERO:
                sv = 0.0
        r_s[rr] = sv; r_pa[rr] = 0
        if sv <= 0.0:
            res[3] += 1                    # estabilidade zero: não participou de nenhuma integração por tempo suficiente
            if poda:
                sai[rr] = 1
        elif r_rho[rr] < RHO_EST:
            if _conf(rr, r_part, r_dst, u_nin, r_nin0) * sv < C_EST:
                res[15] += 1               # deprimido e efêmero (só leitura: deprimido que ainda participa fica)
            else:
                res[16] += 1               # deprimido estável ou consolidado (leitura)
    # 2) poda dos ramos: sai das três listas (propagação, família, aferentes da Uint)
    vistos = Dict.empty(key_type=types.int64, value_type=types.int64)
    for rr in range(nr):
        if sai[rr] == 0:
            continue
        _desliga(r_head, r_next, r_src[rr], rr)
        _desliga(a_head, a_next, r_src[rr], rr)
        _desliga(d_head, d_next, r_dst[rr], rr)
        r_ok[rr] = -1
        res[4] += 1
    for rr in range(nr):
        if sai[rr] == 0:
            continue
        fam = r_src[rr] * (1 << 32) + r_dst[rr]
        if fam in vistos:
            continue
        vistos[fam] = 1
        x9 = a_head[r_src[rr]]; viva = False
        while x9 >= 0:
            if r_dst[x9] == r_dst[rr] and r_ok[x9] >= 0:
                viva = True
                break
            x9 = a_next[x9]
        if not viva:
            res[5] += 1                    # a Upro A → B perdeu o último ramo e sai junto
    # 3) pares: ramo-base podado desfaz o par (a próxima coincidência recomeça do zero) [R 3a]; variantes podadas saem da lista
    if poda:
        for pi in range(npar):
            if p_morto[pi] != 0:
                continue
            if r_ok[p_r0[pi]] < 0 or r_ok[p_r1[pi]] < 0:
                U = eu[p_a[pi]]; lo = -1; hi = -1
                if U >= 0:
                    for k in range(nmem[U]):
                        if mem[U, k] == p_a[pi] or mem[U, k] == p_b[pi]:
                            if lo < 0:
                                lo = k
                            else:
                                hi = k
                if hi >= 0 and pslot[U, lo, hi] == pi:
                    pslot[U, lo, hi] = -1
                else:
                    res[8] += 1
                p_morto[pi] = 1; res[6] += 1
            else:
                k = 0
                for vv in range(p_nv[pi]):
                    x9 = p_vr[pi, vv]
                    if r_ok[x9] < 0:
                        res[7] += 1
                        continue
                    p_vr[pi, k] = x9; k += 1
                p_nv[pi] = k
    # 4) Uints totalmente órfãs (nenhum aferente e nenhum eferente, contando os que ainda crescem) [R]
    if corr & 512:
        naf = np.zeros(ne, np.int64); nef = np.zeros(ne, np.int64)
        for rr in range(nr):
            if r_ok[rr] >= 0:
                nef[r_src[rr]] += 1; naf[r_dst[rr]] += 1
        for u in range(N, ne):
            if u_dead[u] != 0 or naf[u] > 0 or nef[u] > 0:
                continue
            u_dead[u] = 1; res[9] += 1
            if not _tira_corpo(u, ex[u], ey[u], ez[u], celas, b_id, b_next):
                res[10] += 1
            U = eu[u]
            if U >= 0:
                for k in range(nmem[U]):
                    if mem[U, k] == u:
                        mem[U, k] = -1         # a vaga fica livre para a próxima Uint do território
                        for j in range(MAXM):
                            pslot[U, k, j] = -1; pslot[U, j, k] = -1
                        break
    # 4b) Ustr: território sem nenhum membro vivo; marcada num intervalo, podada no seguinte se continuar vazia [R 2b];
    # registro de fracassos descartado, corpo sai do espaço, lugar livre para Ustr nova [R 3a]
    if corr & 1024:
        for U in range(nu):
            if ustr_dead[U] != 0 or ustr_teve[U] == 0:
                continue                   # a que nunca teve membro fica, esperando [R "4a"]
            vivos = 0
            for k in range(nmem[U]):
                if mem[U, k] >= 0:
                    vivos += 1
            if vivos > 0:
                if ustr_vazia[U] != 0:
                    ustr_vazia[U] = 0; res[19] += 1
                continue
            if ustr_vazia[U] == 0:
                ustr_vazia[U] = 1; res[17] += 1
                continue
            ustr_dead[U] = 1; res[18] += 1
            if not _tira_corpo(-2 - U, float(ux[U]), float(uy[U]), float(uz[U]), celas, b_id, b_next):
                res[20] += 1
            for k in range(MAXM):
                mem[U, k] = -1
                for j in range(MAXM):
                    pslot[U, k, j] = -1
            nmem[U] = 0
    # 5) classes dos ramos que funcionam (leitura)
    for rr in range(nr):
        if r_ok[rr] != 1:
            continue
        C = _conf(rr, r_part, r_dst, u_nin, r_nin0) * r_s[rr]
        if C < C_EST:
            res[11] += 1
        elif C < C_CONS:
            res[12] += 1
        else:
            res[13] += 1
    return res

CONTADORES = ["emissões", "incidências que não integraram", "incidências que integraram (desceram por ramo)", "coincidências", "comparações",
              "pares", "ramos que passaram a funcionar", "variantes criadas", "participações (promoções)", "punições",
              "coincidências em pares já integrados (sem novas candidatas)", "sem lugar (território cheio ou capacidade esgotada)",
              "disparos de Uint", "incidências de Uint sem id (capacidade)", "heap cheio", "passos de crescimento registrados", "chegadas na janela de observação", "parou no ponto (fibra ainda crescendo)", "marcas de crescimento das fibras", "parou numa Uint sem integrar", "parou sem ramo adiante (ponta da fibra ou Uint)", "desceu por ramos", "entrou na fibra", "busca sem cubo admissível (sem Uint)", "busca com cubo admissível fora da folha", "Uint escolhida fora da folha", "fracassos de Uint fora da lista do território", "integrações recusadas (uma só emissão)", "marcas na recusa", "reduções por marca na recusa",
              "intervalos da marca acima de θp", "intervalos da marca só acima de θd", "chegadas com acúmulo só de chegadas ≥ θd", "chegadas com acúmulo só de chegadas ≥ θp", "marcas do disparo nos aferentes", "marcas fora de ordem (dt < 0)",
              "buscas sem centro de cubo livre (correção 06)", "Uints em posição com fração (correção 06)",
              "estouros: sem Ustr (correção 07)", "estouros: fora do alcance (correção 07)", "estouros: registro cheio (correção 07)", "Ustr novas (correção 07)", "teto de Ustr acionado (correção 07)", "Ustr nova sem lugar livre (correção 07)",
              "tentativas de ramo que reencontraram a família (Tiamat)", "tentativas de ramo barradas pela garantia temporal (Tiamat)", "integrações com cabeças da mesma emissão (Tiamat)", "integrações de uma origem só (Tiamat)", "participações registradas (Tiamat)", "chegadas por ramo podado, descartadas (rodada final)", "participações gravadas na amostra (1 Uint em 16)"]
