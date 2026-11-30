# V0.19 (extensão) — Resultado da rodada 1: atribuição de origem nos territórios saturados

**30/11/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada1-territorio.md) (código `40e309d`, `V19_CORR=territorio`).
- Início 23:31:26 (29/11); fim 04:22:37. Total: 4 h 51 min (estimado: ~4 h).
- Compacta 2 h 25 min, faixa 263 2 h 42 min, faixa 790 2 h 26 min (depois da compacta).
- Os três braços terminaram na primeira tentativa (rc = 0). Nenhum desvio de código.

Números sem leitura, como pré-registrado. Medidas: `medida_principal.py ext1 1,2 3,4 5 …` e [`analise/ext.py`](analise/ext.py). Dados em `motor/dados/ext1-medidas.json` e `analise/dados/ext-ext1.json`.

## Previsões

| Previsão | Resultado | Veredito |
|---|---|---|
| **T1:** a compacta reproduz exatamente a principal | 0 contadores diferentes em 5 apresentações. Arrays de pares, ramos, Uints, disparos e participações idênticos. Contador novo = 0 em todas | **Confirma** |
| **T2:** nas faixas, pares com o membro 0 criados no instante de disparo de Uint de fora caem ao nível do controle (≤ 2%) | 790: **0,00%** (principal 14,4%; controle 1,10%). 263: **0,03%** (principal 13,3%; controle 0,95%) | **Confirma** |
| **T3:** os quatro vereditos pré-registrados não mudam | Mesmos vereditos nos três braços (tabela abaixo) | **Confirma** |

## As medidas pré-registradas, lado a lado

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| 790 principal | 98,3 / 99,1 | 87,1 | 97,5 × 98,8 (não confirma) | 41,4 × 5,4 |
| 790 rodada 1 | 98,3 / 99,1 | 87,1 | 97,5 × 98,8 (não confirma) | 41,6 × 5,5 |
| 263 principal | 98,5 / 99,3 | 94,6 | 97,8 × 89,3 | 34,7 × 2,7 |
| 263 rodada 1 | 98,5 / 99,3 | 94,7 | 97,8 × 89,3 | 34,8 × 2,8 |
| compacta | idêntica | idêntica | 98,7 × 94,4 | 43,7 × 7,4 |

## O que a correção removeu (rodada 1 − principal)

| | Faixa 790 | Faixa 263 |
|---|---:|---:|
| Fracassos de Uint de fora que deixaram de ser comparados | 77.621 (= todos os disparos delas) | 49.785 (idem) |
| Uints fora da lista | 9.122 (principal 9.285) | 10.386 (principal 10.553) |
| Pares candidatos (com o membro 0, em território afetado) | 5.104 (principal 5.789) | 5.968 (principal 6.714) |
| Uints; pares; ramos | −172; −693; −1.366 | −176; −761; −1.563 |
| Ramos habilitados | −78 (de 213.664) | −100 (de 231.692) |
| Disparos | +302 (de 4,86 M) | −219 (de 6,42 M) |
| Coincidências | −8.068 (de 667 M) | −6.210 (de 740 M) |

A AC02 tinha estimado ≈ 770 e ≈ 830 pares nascidos da atribuição incorreta. A rodada removeu 693 e 761.

## Controle da especificidade (seção 4 do pré-registro)

Contraste = média do cosseno entre as Gymnopédies (Baiocchi, Kolodin, Coleman) − média do cosseno delas com a Chaconne, nos disparos por Uint.

| | Disparos reais | Nulo por postos | Entrada aferente | Real > nulo? |
|---|---|---|---|---|
| 790 (principal = rodada 1) | 0,745 − 0,360 = **0,385** | 0,942 − 0,637 = **0,305** | 0,982 − 0,813 = 0,169 | **sim** |
| 263 (principal = rodada 1) | 0,738 − 0,368 = **0,370** | 0,938 − 0,652 = **0,286** | 0,980 − 0,821 = 0,160 | **sim** |
| compacta (principal = rodada 1) | 0,725 − 0,384 = **0,342** | 0,971 − 0,842 = **0,129** | 0,983 − 0,882 = 0,101 | **sim** |

Os valores da principal e da rodada 1 coincidem até a terceira casa nos três braços.
