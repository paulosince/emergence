# V0.19 (extensão) — Resultado da rodada 2: regra B com marca na recusa

**30/11/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada2-integracao.md) (código `4011c86`, `V19_CORR=territorio,integracao,marca_recusa`).
- Início 09:20:27; fim 13:03:56. Total: 3 h 44 min (estimado: ~5 h).
- Compacta 1 h 52 min, faixa 263 2 h 03 min, faixa 790 1 h 52 min (depois da compacta).
- Os três braços terminaram na primeira tentativa (rc = 0). Nenhum desvio de código além do registrado no teste de fumaça.

Números sem leitura, como pré-registrado. Medidas: `medida_principal.py ext2 …`, [`analise/ext_r2.py`](analise/ext_r2.py) e o controle de [`analise/ext.py`](analise/ext.py). Dados em `analise/dados/ext-r2.json` e `ext-ext2-controle.json`.

## Previsões

| Previsão | Resultado | Veredito |
|---|---|---|
| **R1:** há recusas nos três braços, **e** a fração recusadas ÷ (recusadas + disparos) é maior nas faixas que na compacta | Recusas: 10.584 / 13.561 / 12.162. Fração: **0,22% / 0,21% / 0,69%**. A compacta é a **maior** | **Primeira parte confirma; segunda refuta** |
| **R2:** os disparos de Uint caem nos três braços (contra a rodada 1) | 4.857.750 → 4.767.560 (−1,9%); 6.420.713 → 6.311.953 (−1,7%); 1.961.241 → 1.759.245 (**−10,3%**) | **Confirma** |
| **R3:** os fracassos (comparações) sobem nos três braços | 790: −15.301; 263: −19.862; compacta: +12.839 | **Refuta nas faixas; confirma na compacta** |
| **R4:** há reduções por marca na recusa nos três braços | 8.246 / 9.830 / 19.096 | **Confirma** |
| **R5:** Previsão 1 e 2(a) mantêm o veredito | Confirmam nos três braços (tabela abaixo) | **Confirma** |

**Registro honesto sobre a base da R1** (Claudia). A AC01 estimava que 23,6% / 22,5% / 7,1% das janelas acima do limiar eram de uma emissão só. A rodada mostra 0,2–0,7% de recusas. A estimativa recalculava a janela a cada chegada dos anéis finais, sem refratariedade nem disparo pendente, e contava várias vezes a mesma situação. **Não mediu o que o motor teria recusado.** O erro de método é meu, e a leitura da AC01 sobre o peso da regra B precisa ser corrigida.

## Recusas e disparos por apresentação

| | Alciatore | Baiocchi | Kolodin | Coleman | Chaconne |
|---|---:|---:|---:|---:|---:|
| 790: recusas | 0 | 3.257 | 4.065 | 2.555 | 707 |
| 790: disparos rodada 1 → 2 | 281.326 → 281.326 | 1.248.767 → 1.237.869 | 1.732.349 → 1.698.178 | 1.016.504 → 980.558 | 578.804 → 569.629 |
| 263: recusas | 549 | 3.648 | 4.539 | 2.954 | 1.871 |
| 263: disparos rodada 1 → 2 | 1.016.755 → 1.014.971 | 1.530.433 → 1.515.477 | 1.891.235 → 1.856.195 | 1.307.353 → 1.264.467 | 674.937 → 660.843 |
| compacta: recusas | 2.091 | 4.552 | 2.949 | 942 | 1.628 |
| compacta: disparos rodada 1 → 2 | 300.209 → 289.945 | 502.676 → 458.761 | 533.185 → 460.179 | 348.229 → 292.156 | 276.942 → 258.204 |

## As medidas pré-registradas

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| 790 rodada 1 | 98,3 / 99,1 | 87,1 | 97,5 × 98,8 (não confirma) | 41,6 × 5,5 |
| 790 rodada 2 | 98,3 / 99,2 | 87,1 | 97,5 × 99,1 (não confirma) | 41,9 × 5,6 |
| 263 rodada 1 | 98,5 / 99,3 | 94,7 | 97,8 × 89,3 | 34,8 × 2,8 |
| 263 rodada 2 | 98,5 / 99,3 | 94,7 | 97,8 × 89,3 | 35,0 × 2,9 |
| compacta rodada 1 | 98,9 / 99,4 | 95,8 | 98,7 × 94,4 | 43,7 × 7,4 |
| compacta rodada 2 | 98,9 / 99,4 | 95,8 | 99,0 × 94,4 | 43,9 × 7,4 |

## Totais (principal → rodada 1 → rodada 2)

| | Uints | Pares | Ramos (habilitados) | Participações | Punições |
|---|---|---|---|---|---|
| 790 | 55.030 → 54.858 → 54.693 | 103.298 → 102.605 → 101.953 | 213.664 → 213.586 → 212.977 | 37,26 M → 37,27 M → 36,82 M | 69,54 M → 69,54 M → 68,85 M |
| 263 | 62.032 → 61.856 → 61.658 | 119.304 → 118.543 → 117.717 | 231.692 → 231.592 → 230.861 | 49,65 M → 49,65 M → 49,12 M | 92,14 M → 92,13 M → 91,32 M |
| compacta | 41.588 → 41.588 → 41.341 | 71.733 → 71.733 → 71.105 | 144.088 → 144.088 → 142.432 | 15,85 M → 15,85 M → 14,73 M | 32,84 M → 32,84 M → 30,82 M |

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Real > nulo? |
|---|---|---|---|
| 790 | 0,750 − 0,360 = **0,390** (rodada 1: 0,385) | 0,303 | **sim** |
| 263 | 0,741 − 0,370 = **0,371** (rodada 1: 0,370) | 0,286 | **sim** |
| compacta | 0,723 − 0,413 = **0,310** (rodada 1: 0,342) | 0,129 | **sim** |
