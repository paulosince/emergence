# V0.19 (extensão) — Resultado da rodada 5: correção 07, organização glial

**01/12/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada5-glia.md) (código `07863c3`, `V19_CORR=territorio,integracao,marca,ocupacao,glia`).
- Início 12:07:11 UTC; fim 17:29:54 UTC. Total: **5 h 23 min** (estimado: ~6 h).
- Volumétrica encurtada 2 h 50 min; Planar encurtada 3 h 04 min; Planar 2 h 33 min (depois da Volumétrica).
- Os três braços terminaram na primeira tentativa (rc = 0). Código igual ao congelado. Pico de memória: ~5,9 GB.

Números sem leitura, como pré-registrado.
- Medidas: `medida_principal.py ext5 …`, [`analise/ext5.py`](analise/ext5.py) (G1–G4 e séries por janela de 10 s) e o controle de [`analise/ext.py`](analise/ext.py).
- Dados: `analise/dados/ext-ext5-G.json` e `ext-ext5-controle.json`.
- Referência estática: a rodada 3.
- **Correção registrada:** o primeiro cálculo da regra de interpretação comparou a reutilização (uma fração de 0 a 1) com −1,0, em vez de −0,01 (1 ponto percentual). Corrigido no script antes deste documento. O veredito não muda.

## Previsões

Ordem nas células: Planar / Planar encurtada / Volumétrica encurtada.

| Previsão | Resultado | Veredito |
|---|---|---|
| **G1:** nenhuma Uint sem registro e nenhum fracasso de Uint fora da lista (teto não acionado) | Uints fora do registro: **0 / 0 / 0**. Fracassos fora da lista: **0 / 0 / 0** | **Confirma** |
| **G2:** Ustr novas na Volumétrica encurtada, ao menos uma fora da caixa da grade inicial | **22** Ustr novas, **4** fora da caixa | **Confirma** |
| **G3a:** criação de Uints por janela cai da 2ª para a 5ª apresentação | 697,4 → 344,2 / 436,7 → 233,6 / 346,5 → 187,0 | **Confirma** |
| **G3b:** estouros por janela caem | 34,6 → 16,5 / 22,0 → 11,6 / 0,32 → 0,16 | **Confirma** |
| **G3c:** criação de Ustr por janela cai | 39,5 → 17,1 / 25,1 → 12,1 / 0,32 → 0,16 | **Confirma** |
| **G3d:** teto nunca acionado | **0 / 0 / 0** | **Confirma** |
| **G4:** nenhum estouro sem Ustr e nenhuma Ustr sem lugar livre | **0 / 0 / 0** e **0 / 0 / 0** | **Confirma** |

**Regra de interpretação, reutilização (Previsão 1):** em nenhuma configuração ela caiu mais de 1 ponto percentual sobre a rodada 3.

| Diferença (rodada 5 − rodada 3) | Baiocchi | Kolodin | Coleman | Chaconne |
|---|---|---|---|---|
| Planar | +0,03 | +0,15 | +0,29 | −0,03 |
| Planar encurtada | +0,04 | +0,10 | +0,22 | +0,05 |
| Volumétrica encurtada | 0,00 | 0,00 | 0,00 | 0,00 |

(pontos percentuais)

## Estouros e Ustr

| | Planar | Planar encurtada | Volumétrica encurtada |
|---|---|---|---|
| Estouros por motivo (sem Ustr · fora do alcance · registro cheio) | 0 · 2.764 · 0 | 0 · 3.047 · 0 | 0 · 22 · 0 |
| Ustr novas (todas fora da caixa da grade inicial na Planar e na Planar encurtada) | 3.006 | 3.243 | 22 (4 fora da caixa) |
| Ustr ao fim de cada apresentação (iniciais: 5.552 / 5.552 / 6.739) | 7.230 · 7.980 · 8.138 · 8.234 · 8.558 | 7.947 · 8.423 · 8.480 · 8.566 · 8.795 | 6.746 · 6.752 · 6.756 · 6.758 · 6.761 |
| Correção 06: buscas sem centro de cubo livre · Uints com fração | 0 · 0 | 0 · 0 | 0 · 0 |

As séries completas por janela de 10 s estão em `ext-ext5-G.json` (campos `uints_por_janela`, `estouros_por_janela`, `ustr_por_janela`).

## Totais (rodada 3 → rodada 5)

| | Uints | Pares | Ramos habilitados | Disparos | Participações | Recusas (regra B) |
|---|---|---|---|---|---|---|
| Planar | 55.947 → 46.995 | 105.374 → 75.375 | 201.006 → 188.691 | 2.759.754 → 2.733.966 | 25,65 M → 25,47 M | 63.352 → 58.541 |
| Planar encurtada | 63.928 → 54.702 | 127.155 → 92.971 | 224.377 → 211.072 | 3.862.943 → 3.831.268 | 35,53 M → 35,31 M | 82.825 → 80.046 |
| Volumétrica encurtada | 46.219 → 46.213 | 86.881 → 86.874 | 162.287 → 162.287 | 2.348.805 → 2.348.805 | 20.575.186 → 20.575.184 | 227.238 → 227.238 |

Disparos por apresentação na rodada 5:
- Planar: 190.447 · 639.506 · 816.691 · 696.059 · 391.263
- Planar encurtada: 489.077 · 932.003 · 1.005.044 · 944.655 · 460.489
- Volumétrica encurtada: 274.894 · 560.223 · 649.714 · 598.009 · 265.965

## As medidas pré-registradas

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| Planar rodada 3 | 99,3 / 98,7 | 86,8 | 94,0 × 95,7 (não confirma) | 41,3 × 6,1 |
| Planar rodada 5 | 99,4 / 99,0 | 86,8 | 94,9 × 98,0 (não confirma) | 55,4 × 16,4 |
| Planar encurtada rodada 3 | 99,1 / 98,8 | 94,5 | 94,7 × 84,6 | 33,9 × 4,1 |
| Planar encurtada rodada 5 | 99,2 / 99,0 | 94,5 | 95,3 × 84,4 | 49,9 × 11,5 |
| Volumétrica encurtada rodada 3 | 99,1 / 98,9 | 95,8 | 98,6 × 93,9 | 41,0 × 4,4 |
| Volumétrica encurtada rodada 5 | 99,1 / 98,9 | 95,8 | 98,6 × 93,9 | 41,1 × 4,5 |

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Real > nulo? |
|---|---|---|---|
| Planar | 0,872 − 0,617 = **0,256** (rodada 3: 0,254) | 0,233 (rodada 3: 0,230) | **sim** |
| Planar encurtada | 0,905 − 0,634 = **0,271** (rodada 3: 0,270) | 0,207 (rodada 3: 0,205) | **sim** |
| Volumétrica encurtada | 0,910 − 0,668 = **0,241** (rodada 3: 0,241) | 0,127 (rodada 3: 0,127) | **sim** |
