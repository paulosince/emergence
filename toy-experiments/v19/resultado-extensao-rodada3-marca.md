# V0.19 (extensão) — Resultado da rodada 3: a marca, com camada lenta

**01/12/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada3-marca.md) (código `35baab0`, `V19_CORR=territorio,integracao,marca`).
- Início 30/11 20:24:04; fim 01/12 02:03:33. Total: **5 h 39 min** (estimado: ~4 h 30 min).
- Compacta 2 h 47 min; faixa 263 3 h 02 min; faixa 790 2 h 52 min (depois da compacta).
- Os três braços terminaram na primeira tentativa (rc = 0). Código igual ao congelado (conferido com `git diff`). Nenhum desvio além das fumaças registradas no pré-registro.

Números sem leitura, como pré-registrado.
- Medidas: `medida_principal.py ext3 …`, [`analise/ext3.py`](analise/ext3.py) (M1–M5), [`analise/ext_r3.py`](analise/ext_r3.py) (totais) e o controle de [`analise/ext.py`](analise/ext.py).
- Dados: `analise/dados/ext-ext3-M.json`, `ext-r3.json`, `ext-ext3-controle.json`.

## Previsões

Ordem dos braços nas células: compacta / faixa 263 / faixa 790.

| Previsão | Resultado | Veredito |
|---|---|---|
| **M1:** o Spearman participações × força final sobe sobre a rodada 2 (forte: fica positivo) | −0,461 → **−0,411** / −0,344 → **−0,419** / −0,402 → **−0,457** | **Sobe na compacta; cai nas faixas. Forte: refuta nos três** |
| **M2:** a parcela do ramo mais forte em cada grupo sobe | 0,335 → **0,329** / 0,346 → **0,320** / 0,339 → **0,310** | **Refuta nos três** |
| **M3:** entre os que nunca participaram, < 1% com ρ > 0,55 | **0,24% / 0,34% / 0,29%** | **Confirma** |
| **M4:** ritmo médio das Uints ativas entre 0,11 e 1/s, da 2ª à 5ª apresentação | compacta 0,273 · 0,343 · 0,296 · 0,124; faixa 263 0,328 · 0,409 · 0,370 · 0,167; faixa 790 0,271 · 0,421 · 0,349 · 0,170 (1ª apresentação: 0,166 / 0,204 / 0,124) | **Confirma** |
| **M5:** ao fim, há ρ < 0,1 e ρ > 0,9 | ρ < 0,1: **21,0% / 30,8% / 30,0%**. ρ > 0,9: **0,24% / 0,02% / 0,01%** | **Confirma** |

Parcela uniforme de referência (forças iguais) na rodada 3: em `ext-ext3-M.json`.

## Disparos por apresentação (rodada 2 → rodada 3)

| | Alciatore | Baiocchi | Kolodin | Coleman | Chaconne | Total |
|---|---:|---:|---:|---:|---:|---:|
| 790 | 281.326 → 190.326 | 1.237.869 → 637.473 | 1.698.178 → 820.510 | 980.558 → 709.659 | 569.629 → 401.786 | 4.767.560 → **2.759.754** (−42%) |
| 263 | 1.014.971 → 488.525 | 1.515.477 → 929.772 | 1.856.195 → 1.012.713 | 1.264.467 → 960.940 | 660.843 → 470.993 | 6.311.953 → **3.862.943** (−39%) |
| compacta | 289.945 → 274.894 | 458.761 → 560.223 | 460.179 → 649.714 | 292.156 → 598.009 | 258.204 → 265.965 | 1.759.245 → **2.348.805** (+34%) |

## As medidas pré-registradas

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| 790 rodada 2 | 98,3 / 99,2 | 87,1 | 97,5 × 99,1 (não confirma) | 41,9 × 5,6 |
| 790 rodada 3 | 99,3 / 98,7 | 86,8 | 94,0 × 95,7 (não confirma) | 41,3 × 6,1 |
| 263 rodada 2 | 98,5 / 99,3 | 94,7 | 97,8 × 89,3 | 35,0 × 2,9 |
| 263 rodada 3 | 99,1 / 98,8 | 94,5 | 94,7 × 84,6 | 33,9 × 4,1 |
| compacta rodada 2 | 98,9 / 99,4 | 95,8 | 99,0 × 94,4 | 43,9 × 7,4 |
| compacta rodada 3 | 99,1 / 98,9 | 95,8 | 98,6 × 93,9 | 41,0 × 4,4 |

## Totais (rodada 2 → rodada 3)

| | Uints | Pares | Ramos habilitados | Participações | Comparações | Recusas (regra B) |
|---|---|---|---|---|---|---|
| 790 | 54.693 → 55.947 | 101.953 → 105.374 | 212.977 → 201.006 | 36,82 M → 25,65 M | 898,5 M → 900,1 M | 10.584 → 63.352 |
| 263 | 61.658 → 63.928 | 117.717 → 127.155 | 230.861 → 224.377 | 49,12 M → 35,53 M | 995,6 M → 997,8 M | 13.561 → 82.825 |
| compacta | 41.341 → 46.219 | 71.105 → 86.881 | 142.432 → 162.287 | 14,73 M → 20,58 M | 1.000,0 M → 999,4 M | 12.162 → 227.238 |

**Contadores novos (rodada 3):**

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Intervalos da marca acima de θp | 119,9 M | 164,1 M | 106,1 M |
| Intervalos só acima de θd | 34,7 M | 49,2 M | 36,3 M |
| Chegadas com acúmulo só de chegadas ≥ θd | 30.646 | 27.281 | 15.480 |
| Chegadas com acúmulo só de chegadas ≥ θp | 7.154 | 6.996 | 3.565 |
| Marcas do disparo nos aferentes | 28,2 M | 38,7 M | 23,9 M |
| Marcas fora de ordem | 0 | 0 | 0 |

ρ ao fim (percentis 1 / 10 / 50 / 90 / 99) e demais detalhes: `ext-ext3-M.json`.

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Real > nulo? | Entrada aferente |
|---|---|---|---|---|
| 790 | 0,873 − 0,619 = **0,254** (rodada 2: 0,390) | 0,230 (rodada 2: 0,303) | **sim** | 0,174 |
| 263 | 0,905 − 0,635 = **0,270** (rodada 2: 0,371) | 0,205 (rodada 2: 0,286) | **sim** | 0,166 |
| compacta | 0,910 − 0,668 = **0,241** (rodada 2: 0,310) | 0,127 (rodada 2: 0,129) | **sim** | 0,106 |
