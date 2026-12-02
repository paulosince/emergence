# V0.19 (extensão) — Resultado da rodada 7: correção Tiamat (Upro única)

**02/12/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada7-tiamat.md).
- Código `1818505`; `V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat`.
- Configurações: Volumétrica encurtada (`compacta263`) e Volumétrica não encurtada (`compacta790`), em paralelo.
- Início 01/12 23:12:28 UTC; fim 02/12 01:40:50 UTC. Total: **2 h 28 min** (estimado: ~3 h). A não encurtada terminou às 01:28:27.
- Os dois braços terminaram na primeira tentativa (rc = 0).

Números sem leitura, como pré-registrado.
- Medidas: `medida_principal.py ext7 1,2 3,4 5 compacta263 compacta790`, [`analise/ext7.py`](analise/ext7.py) (T1–T3 e a força), [`analise/ext5.py`](analise/ext5.py) `ext7 ext5` (T4) e o controle de [`analise/ext.py`](analise/ext.py).
- Dados: `motor/dados/ext7-medidas.json`, `analise/dados/ext7-tiamat.json`, `ext-ext7-G.json` e `ext-ext7-controle.json`.

## Previsões

| Previsão | Volumétrica encurtada | Volumétrica não encurtada | Veredito |
|---|---|---|---|
| **T1:** nenhum ramo duplicado | 0 | 0 | **Confirma** |
| **T2:** toda família com dispersão < 0,2 ms | máx. 0,133 ms; 0 famílias ≥ 0,2 ms | máx. 0,133 ms; 0 | **Confirma** |
| **T3:** nenhuma emissão em dois episódios da mesma Uint (registro amostral) | 0 | 0 | **Confirma** |
| **T4 · G1:** nenhuma Uint sem registro, nenhum fracasso fora da lista | 0 e 0 | 0 e 0 | **Confirma** |
| **T4 · G3a:** criação de Uints por janela cai da 2ª para a 5ª apresentação | 611,7 → 231,1 | 837,4 → 281,5 | **Confirma** |
| **T4 · G3b:** estouros por janela caem | 0,42 → 0,21 | 0,37 → 0,21 | **Confirma** |
| **T4 · G3c:** criação de Ustr por janela cai | 0,42 → 0,21 | 0,37 → 0,21 | **Confirma** |
| **T4 · G3d:** teto nunca acionado | 0 | 0 | **Confirma** |
| **T4 · G4:** nenhum estouro sem Ustr, nenhuma Ustr sem lugar livre | 0 e 0 | 0 e 0 | **Confirma** |

**Limite do T3:** o registro guarda as 2 milhões de participações mais antigas, de 19,6 M (encurtada) e 13,7 M (não encurtada). Isso dá 232.483 e 277.123 episódios, quase todos nas duas primeiras apresentações. O resto da rodada não foi conferido por esse registro.

## Totais (relatado sem previsão)

| | Encurtada, rodada 5 | **Encurtada, rodada 7** | Não encurtada, rodada 6 | **Não encurtada, rodada 7** |
|---|---|---|---|---|
| Uints | 46.213 | **56.658** | 40.519 | **47.705** |
| Pares | 86.874 | **122.085** | 73.492 | **99.289** |
| Ramos (todos) | 411.055 | **367.465** | 353.224 | **303.808** |
| Ramos habilitados | 162.287 | **182.578** | 142.495 | **159.502** |
| Variantes criadas | 252.849 | **147.247** | 218.724 | **123.979** |
| Disparos | 2.348.805 | **2.691.730** | 1.745.284 | **1.863.419** |
| Participações | 20,58 M | **19,63 M** | 15,45 M | **13,73 M** |
| Recusas (regra B, uma só emissão) | 227.238 | **26** | 185.022 | **14** |
| Ustr novas | 22 | **26** | 15 | **17** |

**Contadores da Tiamat (rodada 7):**

| | Encurtada | Não encurtada |
|---|---|---|
| Tentativas de ramo que reencontraram a família | 5.166.097 | 4.514.237 |
| Tentativas barradas pela garantia temporal | 153.045.988 | 133.553.212 |
| Integrações com cabeças da mesma emissão | 2.689.544 (de 2.691.730) | 1.861.882 (de 1.863.419) |
| **Integrações de uma origem só** (lacuna do nervo) | **101.081** | **58.845** |

Integrações de uma origem só por apresentação: encurtada 1.086 · 25.911 · 31.667 · 29.921 · 12.496; não encurtada 18 · 11.146 · 19.814 · 18.528 · 9.339. Na fumaça de 45 s tinha dado 0.

Disparos por apresentação: encurtada 224.247 · 669.381 · 755.857 · 747.944 · 294.301; não encurtada 51.428 · 413.341 · 605.723 · 552.990 · 239.937.

Uints ao fim de cada apresentação: encurtada 33.959 · 45.581 · 49.052 · 52.267 · 56.658; não encurtada 17.436 · 33.346 · 38.548 · 42.356 · 47.705.

Ustr ao fim de cada apresentação: encurtada 6.748 · 6.756 · 6.758 · 6.761 · 6.765; não encurtada 6.739 · 6.746 · 6.749 · 6.752 · 6.756. Todos os estouros foram por alcance. Correção 06: buscas sem centro livre 0; Uints com fração 0.

## Como a força se distribui entre os ramos (habilitados)

| | Encurtada, rodada 5 | **Encurtada, rodada 7** | **Não encurtada, rodada 7** |
|---|---|---|---|
| Famílias habilitadas | 74.238 | **82.392** | **68.924** |
| Com 2 ramos ou mais | 34.441 | **55.048** | **48.747** |
| Ramos por família (média · máx.) | 2,19 · 12 | **2,22 · 3** | **2,31 · 3** |
| Soma das forças por família, quartis (todas) | 0,33 · 0,37 · 0,72 | **0,33 · 0,65 · 0,98** | **0,34 · 0,68 · 0,98** |
| Soma, quartis (2 ramos ou mais) | 0,65 · 0,75 · 0,99 | **0,65 · 0,88 · 1,05** | **0,65 · 0,92 · 1,04** |
| Parcela do ramo mais forte, quartis (2 ou mais) | 0,20 · 0,33 · 0,50 | **0,334 · 0,334 · 0,338** | **0,333 · 0,334 · 0,336** |

## As medidas pré-registradas

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| Encurtada, rodada 5 | 99,1 / 98,9 | 95,8 | 98,6 × 93,9 | 41,1 × 4,5 |
| **Encurtada, rodada 7** | **99,0 / 98,7** | **92,9** | **99,2 × 94,9** | **36,9 × 3,1** |
| Não encurtada, rodada 6 | 98,9 / 98,5 | 90,9 | 98,6 × 100,0 (não confirma) | 53,3 × 7,5 |
| **Não encurtada, rodada 7** | **99,1 / 98,3** | **86,4** | **99,2 × 99,7** (não confirma) | **48,6 × 6,0** |

- Baiocchi (1ª volta): 98,1% (encurtada) e 94,0% (não encurtada).
- Passagens na classe "exclusivos": 1.028 (encurtada) e 704 (não encurtada); nos "comuns": 144.160 e 121.502.

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Entrada aferente | Real > nulo? |
|---|---|---|---|---|
| **Encurtada, rodada 7** | 0,908 − 0,640 = **0,268** | 0,213 | 0,192 | **sim** |
| Encurtada, rodada 5 | 0,241 | 0,127 | — | sim |
| **Não encurtada, rodada 7** | 0,868 − 0,631 = **0,237** | 0,226 | 0,184 | **sim** |
| Não encurtada, rodada 6 | 0,216 | 0,129 | 0,114 | sim |
