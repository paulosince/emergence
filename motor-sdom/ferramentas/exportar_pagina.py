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
def c(x, y, z): return [round(int(x) / UM, 3), round((int(y) - y0_q) / UM, 3), round(int(z) / UM, 3)]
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
desv = []
for r in ler('desvios'):
    desv += c(r['x0'], r['y0'], r['z0']) + c(r['x1'], r['y1'], r['z1']) + [s(r['t_inicio_ns']), s(r['t_fim_ns']), tipo[r['obstaculo'].split(':')[0]], int(r['encostos']), int(r['sem_saida'])]
filo = []
for r in ler('filopodios'):
    filo += c(r['x0'], r['y0'], r['z0']) + c(r['x1'], r['y1'], r['z1']) + [s(r['t_ns']), round(int(r['vida_ns']) / 1e9, 3), int(r['tocou_uint'])]
rec = [[s(r['t_ns']), int(r['ramo']), int(r['uint'])] for r in ler('recusas')]
ace = [[s(a['t_ns']), int(a['ramo']), int(a['uint']), int(a['atraso_ns'])] for a in aceites]
disp = [[s(r['t_ns']), int(r['uint']), int(r['origens'])] for r in ler('disparos')]
fotos = ler('fotografias')
saida_j = {'estimulo': estimulo, 'orelha': orelha, 'resumo': res, 't_congelado_s': t_cong, 'regiao_um': [lo, hi],
           'ustr': ustr, 'tubos': tubos, 'uints': uints, 'ramos': ramos, 'desvios': desv, 'filopodios': filo,
           'aceites': ace, 'recusas': rec, 'disparos': disp, 'fotografias': fotos}
json.dump(saida_j, open(saida, 'w'), separators=(',', ':'))
print(saida, os.path.getsize(saida) // 1024, 'KB', len(ramos), 'ramos', len(ustr), 'ustr', len(tubos), 'tubos', len(desv) // 11, 'desvios', len(disp), 'disparos')
