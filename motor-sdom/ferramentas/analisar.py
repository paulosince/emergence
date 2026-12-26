"""Análises de uma rodada do motor do Sdom (lê só a telemetria). Uso: analisar.py <pasta> <9notas|tocata>"""
import csv, json, sys, os, statistics as st
from collections import Counter, defaultdict
pasta, est = sys.argv[1], sys.argv[2]
def ler(n):
    p = os.path.join(pasta, n + '.csv')
    return list(csv.DictReader(open(p))) if os.path.exists(p) else []
R = {}
res = json.load(open(os.path.join(pasta, 'resumo.json'))); R['resumo'] = res
ev = ler('eventos'); cong = [int(e['t_ns']) for e in ev if e['tipo'] == 'congelado']
t_cong = cong[0] if cong else None
ESP = 86401 * 10**9
off2 = (t_cong + 1 + ESP) if t_cong is not None else ESP
R['t_congelado_s'] = t_cong / 1e9 if t_cong else None
# ---- engenharia
tempos = {r['modulo']: int(r['ns_de_maquina']) for r in ler('tempos')}
R['tempos_s'] = {k: round(v / 1e9, 1) for k, v in tempos.items() if not k.startswith('tempo_')}
d = ler('desvios')
enc = [int(x['encostos']) for x in d]; sem = [int(x['sem_saida']) for x in d]; tent = [int(x['tentativas']) for x in d]
hist = [0] * 13
for x in d:
    for i, v in enumerate(x['sem_saida_e_angulos_15_a_180'].split(';')): hist[i] += int(v)
obst = Counter(x['obstaculo'].split(':')[0] for x in d)
obst_enc = Counter()
for x in d: obst_enc[x['obstaculo'].split(':')[0]] += int(x['encostos'])
import math
desl = []
for x in d:
    dx = [(int(x[a + '1']) - int(x[a + '0'])) for a in 'xyz']; desl.append(math.sqrt(sum(v * v for v in dx)) / 1e4)
R['desvios'] = {'episodios': len(d), 'encostos': sum(enc), 'sem_saida': sum(sem), 'tentativas': sum(tent),
    'ramos_com_desvio': len(set(x['ramo'] for x in d)), 'por_obstaculo_episodios': dict(obst), 'por_obstaculo_encostos': dict(obst_enc),
    'angulo_que_livrou_15_a_180': hist[1:], 'mediana_encostos_por_episodio': st.median(enc) if enc else 0,
    'max_encostos_episodio': max(enc) if enc else 0, 'deslocamento_mediano_um': round(st.median(desl), 3) if desl else 0,
    'deslocamento_p90_um': round(sorted(desl)[int(.9 * len(desl))], 3) if desl else 0}
# ---- estrutura (1ª audição)
ramos = ler('ramos'); rf = ler('ramos_final'); uints = ler('uints'); uf = ler('uints_final')
fases = Counter(r['fase'] for r in rf)
filhos = Counter(r['pai'] for r in rf if r['pai'] != '-1')
lig = ler('ligacoes'); ace = ler('aceites'); rec = ler('recusas')
comp = [int(r['comprimento_q']) / 1e4 for r in rf]
atr = [int(l['atraso_ns']) for l in lig]
lig_por_uint = Counter(l['uint'] for l in lig)
orig_lig = len(set(l['origem'] for l in lig))
t_ace = [int(a['t_ns']) / 1e9 for a in ace]
R['estrutura'] = {'origens_que_emitiram': len(set(r['origem'] for r in ramos if r['pai'] == '-1')), 'ramos': len(rf), 'fases_finais': dict(fases),
    'ramos_que_se_dividiram': len(filhos), 'max_filhos': max(filhos.values()) if filhos else 0,
    'uints': len(uints), 'uints_vivas': sum(1 for u in uf if u['viva'] == 'true'), 'origens_no_grupo_mediana': st.median([int(u['origens_no_grupo']) for u in uints]) if uints else 0,
    'ligacoes': len(lig), 'origens_com_ligacao': orig_lig, 'uints_com_ligacao': len(lig_por_uint),
    'ligacoes_por_uint_mediana': st.median(lig_por_uint.values()) if lig_por_uint else 0, 'ligacoes_por_uint_max': max(lig_por_uint.values()) if lig_por_uint else 0,
    'aceites_ate_61s': sum(1 for t in t_ace if t <= 61.5), 'aceites_depois': sum(1 for t in t_ace if t > 61.5), 'recusas': len(rec),
    'atraso_ns_mediano': st.median(atr) if atr else 0, 'atraso_ns_max': max(atr) if atr else 0,
    'comprimento_um_mediano': round(st.median(comp), 2) if comp else 0, 'comprimento_um_max': round(max(comp), 2) if comp else 0,
    'extravasou': sum(1 for e in ev if e['tipo'] == 'extravasa'), 'inalcancavel': sum(1 for e in ev if e['tipo'] == 'inalcancavel'),
    'regressao': sum(1 for e in ev if e['tipo'] == 'regressao'), 'entradas_ajustadas': len(ler('entradas_ajustadas'))}
# ---- 2ª audição
disp = ler('disparos')
d2 = [(int(x['t_ns']) - off2, int(x['uint'])) for x in disp if int(x['t_ns']) >= off2]
d1 = [x for x in disp if int(x['t_ns']) < off2]
R['disparos'] = {'na_1a_audicao': len(d1), 'na_2a_audicao': len(d2), 'uints_que_dispararam': len(set(u for _, u in d2))}
if est == '9notas':
    off_ac = 0.0027  # atraso acústico da cena: primeira incidência em 2,7 ms
    notas = [('Lá 1', 0, .11), ('Sol 2', .11, .22), ('Lá 3', .22, 1.32), ('pausa 4', 1.32, 1.67), ('Sol 5', 1.67, 1.80), ('Fá 6', 1.80, 1.93),
             ('Mi 7', 1.93, 2.06), ('Ré 8', 2.06, 2.19), ('Dó# 9', 2.19, 3.09), ('Ré 10', 3.09, 5.09)]
    S = {}
    for n, a, b in notas:
        a, b = (a + off_ac) * 1e9, (b + off_ac) * 1e9
        S[n] = Counter(u for t, u in d2 if a <= t < b)
    R['por_nota'] = {n: {'disparos': sum(c.values()), 'uints': len(c)} for n, c in S.items()}
    jac = lambda a, b: round(len(set(a) & set(b)) / len(set(a) | set(b)), 3) if (a or b) else None
    nomes = [n for n, _, _ in notas if 'pausa' not in n]
    M = {f'{x}|{y}': jac(S[x], S[y]) for i, x in enumerate(nomes) for y in nomes[i + 1:]}
    mesma = {k: M[k] for k in ['Lá 1|Lá 3', 'Sol 2|Sol 5', 'Ré 8|Ré 10']}
    outras = [v for k, v in M.items() if k not in mesma and v is not None]
    import math as _m
    dur = {n: b - a for n, a, b in notas}
    def cos(x, y):
        ks = set(S[x]) | set(S[y])
        vx = [S[x].get(k, 0) / dur[x] for k in ks]; vy = [S[y].get(k, 0) / dur[y] for k in ks]
        nx = _m.sqrt(sum(v * v for v in vx)); ny = _m.sqrt(sum(v * v for v in vy))
        return round(sum(a * b for a, b in zip(vx, vy)) / (nx * ny), 3) if nx and ny else None
    C = {f'{x}|{y}': cos(x, y) for i, x in enumerate(nomes) for y in nomes[i + 1:]}
    cm = {k: C[k] for k in ['Lá 1|Lá 3', 'Sol 2|Sol 5', 'Ré 8|Ré 10']}
    co = [v for k, v in C.items() if k not in cm and v is not None]
    R['criterio_taxa_por_uint'] = {'cosseno_mesma_nota': cm, 'cosseno_notas_diferentes_media': round(sum(co) / len(co), 3) if co else None, 'cosseno_todas': C}
    R['criterio_mesma_nota'] = {'jaccard_mesma_nota': mesma, 'jaccard_notas_diferentes_media': round(sum(outras) / len(outras), 3) if outras else None,
                                'jaccard_todas': M}
else:
    pas = Counter(int(t // 1e9) for t, _ in d2)
    R['tocata_disparos_por_segundo'] = [pas.get(s, 0) for s in range(62)]
    R['tocata_uints_por_10s'] = [len(set(u for t, u in d2 if s * 1e10 <= t < (s + 1) * 1e10)) for s in range(7)]
json.dump(R, open(os.path.join(pasta, 'analise.json'), 'w'), ensure_ascii=False, indent=1)
print(json.dumps(R, ensure_ascii=False)[:3000])
