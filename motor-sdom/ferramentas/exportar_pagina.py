"""Exporta a telemetria de uma rodada do motor do Sdom para a página 3D. Só lê CSVs da rodada; não calcula nada novo
além de mudar unidades (quanta -> µm, ns -> s) e recortar a região onde houve atividade."""
import csv, json, sys, os, math
from collections import defaultdict
pasta, saida, estimulo, orelha, y0_q = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5])
UM = 10000.0
def ler(n):
    p = os.path.join(pasta, n + '.csv')
    if not os.path.exists(p): return []
    with open(p) as f: return list(csv.DictReader(f))
def c(x, y, z): return [round(int(x) / UM, 2), round((int(y) - y0_q) / UM, 2), round(int(z) / UM, 2)]
def s(t): return round(int(t) / 1e9, 6)
res = json.load(open(os.path.join(pasta, 'resumo.json')))
eventos = ler('eventos')
t_cong = None
for e in eventos:
    if e['tipo'] == 'congelado': t_cong = s(e['t_ns']); break
traj = defaultdict(list)
for r in ler('trajetoria'): traj[int(r['ramo'])].append((int(r['t_ns']), r['x'], r['y'], r['z']))
ramos_n = {int(r['ramo']): r for r in ler('ramos')}
fim = {int(r['ramo']): r for r in ler('ramos_final')}
aceites = ler('aceites'); t_lig = {int(a['ramo']): s(a['t_ns']) for a in aceites}
t_fim_h1 = t_cong if t_cong is not None else max([s(r['t_ns']) for r in ler('fotografias')] or [0])
ramos = []; xs = []
for b in sorted(fim):
    f = fim[b]; n = ramos_n.get(b)
    pts = []
    for (t, x, y, z) in sorted(traj.get(b, [])): pts += c(x, y, z) + [s(t)]
    pf = c(f['x'], f['y'], f['z'])
    if not pts or pts[-4:-1] != pf: pts += pf + [t_lig.get(b, t_fim_h1)]
    for i in range(0, len(pts), 4): xs.append(pts[i:i+3])
    ramos.append({'o': int(f['origem']), 'p': int(f['pai']), 'r': round(int(f['raio_q']) / UM, 4), 'r0': round(int(n['raio_q']) / UM, 4) if n else None,
                  'f': f['fase'], 'u': int(f['alvo']), 'tl': t_lig.get(b), 'pts': pts})
lo = [min(p[i] for p in xs) - 40 for i in range(3)]; hi = [max(p[i] for p in xs) + 40 for i in range(3)]
dentro = lambda p: all(lo[i] <= p[i] <= hi[i] for i in range(3))
ustr_idx = {}; ustr = []
for r in ler('ustr'):
    p = c(r['x'], r['y'], r['z'])
    if dentro(p): ustr_idx[int(r['ustr'])] = len(ustr); ustr.append(p)
tubos = [[ustr_idx[int(r['ustr_a'])], ustr_idx[int(r['ustr_b'])]] for r in ler('ligacoes_ustr') if int(r['ustr_a']) in ustr_idx and int(r['ustr_b']) in ustr_idx]
uf = {int(r['uint']): r for r in ler('uints_final')}
uints = [c(r['x'], r['y'], r['z']) + [s(r['t_ns']), int(r['origens_no_grupo']), uf[int(r['uint'])]['viva'] == 'true'] for r in ler('uints')]
tipo = {'ligacao_ustr': 0, 'upro': 1, 'uint_recusada': 2, 'ustr': 3, 'disputa': 4}
LIM_DESV = 40000  # episódios desenhados no máximo; os contadores usam todos
todos_d = ler('desvios')
fim_ep = sorted((int(r['t_fim_ns']), int(r['encostos'])) for r in todos_d)
passo_d = max(1, math.ceil(len(todos_d) / LIM_DESV))
desv = []
for i, r in enumerate(todos_d):
    if i % passo_d: continue
    desv += c(r['x0'], r['y0'], r['z0']) + c(r['x1'], r['y1'], r['z1']) + [s(r['t_inicio_ns']), s(r['t_fim_ns']), tipo[r['obstaculo'].split(':')[0]], int(r['encostos']), int(r['sem_saida'])]
filo = []
for r in ler('filopodios'):
    filo += c(r['x0'], r['y0'], r['z0']) + c(r['x1'], r['y1'], r['z1']) + [s(r['t_ns']), round(int(r['vida_ns']) / 1e9, 3), int(r['tocou_uint'])]
rec = [[s(r['t_ns']), int(r['ramo']), int(r['uint'])] for r in ler('recusas')]
ace = [[s(a['t_ns']), int(a['ramo']), int(a['uint']), int(a['atraso_ns'])] for a in aceites]
# disparos: um registro por Uint a cada 5 ms (quantos disparos houve nela); os contadores usam o total exato
todos_disp = sorted(int(r['t_ns']) for r in ler('disparos'))
caixa = defaultdict(int)
for r in ler('disparos'): caixa[(int(r['t_ns']) // 10_000_000, int(r["uint"]))] += 1
disp = [[round((k[0] * 10_000_000 + 5_000_000) / 1e9, 4), k[1], v] for k, v in sorted(caixa.items())]
# séries exatas para os contadores: encostos acumulados e disparos acumulados em instantes de amostra
import bisect
amostras = sorted(set([0.0] + [10 ** (e / 50) for e in range(-150, 175)] + ([] if t_cong is None else [t_cong]) + [t_cong + 86401 + i * 0.05 for i in range(1300)] if t_cong is not None else [0.0] + [10 ** (e / 50) for e in range(-150, 175)]))
ac_t = [t for t, _ in fim_ep]; ac_c = []; soma = 0
for _, e in fim_ep: soma += e; ac_c.append(soma)
def acum(tns): i = bisect.bisect_right(ac_t, tns); return ac_c[i - 1] if i else 0
serie = {'t': [round(a, 4) for a in amostras], 'encostos': [acum(int(a * 1e9)) for a in amostras], 'disparos': [bisect.bisect_right(todos_disp, int(a * 1e9)) for a in amostras],
         'episodios_total': len(todos_d), 'episodios_desenhados': len(desv) // 11}
fotos = ler('fotografias')
saida_j = {'estimulo': estimulo, 'orelha': orelha, 'resumo': res, 't_congelado_s': t_cong, 'regiao_um': [lo, hi],
           'ustr': ustr, 'tubos': tubos, 'uints': uints, 'ramos': ramos, 'desvios': desv, 'filopodios': filo,
           'aceites': ace, 'recusas': rec, 'disparos': disp, 'serie': serie, 'fotografias': fotos}
json.dump(saida_j, open(saida, 'w'), separators=(',', ':'))
print(saida, os.path.getsize(saida) // 1024, 'KB', len(ramos), 'ramos', len(ustr), 'ustr', len(tubos), 'tubos', len(desv) // 11, 'desvios', len(disp), 'caixas de disparo', serie['episodios_desenhados'], 'de', serie['episodios_total'], 'episódios')
