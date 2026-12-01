# V0.19 (extensão) — Resultado da rodada 6: Volumétrica não encurtada no motor da rodada 5

**01/12/2026.** Rodada conforme o [pré-registro congelado](preregistro-extensao-rodada6-volumetrica790.md).
- Código `60e9844`; `V19_CORR=territorio,integracao,marca,ocupacao,glia`; configuração `compacta790`.
- Início 18:17:32 UTC; fim 20:36:07 UTC. Total: **2 h 19 min** (estimado: 2 h 30 min a 3 h).
- Um braço; terminou na primeira tentativa (rc = 0).

Números sem leitura, como pré-registrado.
- Medidas: `medida_principal.py ext6 … compacta790`, [`analise/ext5.py`](analise/ext5.py) `ext6 ext5` e o controle de [`analise/ext.py`](analise/ext.py).
- Dados: `analise/dados/ext-ext6-G.json` e `ext-ext6-controle.json`.

## Previsões

| Previsão | Resultado | Veredito |
|---|---|---|
| **G1:** nenhuma Uint sem registro e nenhum fracasso fora da lista | 0 e 0 | **Confirma** |
| **G3a:** criação de Uints por janela cai da 2ª para a 5ª apresentação | 541,1 → 271,8 | **Confirma** |
| **G3b:** estouros por janela caem | 0,37 → 0,11 | **Confirma** |
| **G3c:** criação de Ustr por janela cai | 0,37 → 0,11 | **Confirma** |
| **G3d:** teto nunca acionado | 0 | **Confirma** |
| **G4:** nenhum estouro sem Ustr e nenhuma Ustr sem lugar livre | 0 e 0 | **Confirma** |

**Relatado sem previsão (antiga G2):**
- 15 Ustr novas, todas por alcance; 1 fora da caixa da grade inicial.
- Ustr ao fim de cada apresentação: 6.739 · 6.746 · 6.749 · 6.752 · 6.754 (iniciais: 6.739).
- Correção 06: buscas sem centro de cubo livre 0; Uints com fração 0.

## O quadrado disposição × percurso (motor da rodada 5)

| | Planar (790) | Volumétrica não encurtada (790) | Volumétrica encurtada (263) |
|---|---|---|---|
| Fonte | rodada 5 | **rodada 6** | rodada 5 |
| Uints | 46.995 | **40.519** | 46.213 |
| Pares | 75.375 | **73.492** | 86.874 |
| Ramos habilitados | 188.691 | **142.495** | 162.287 |
| Disparos | 2.733.966 | **1.745.284** | 2.348.805 |
| Participações | 25,47 M | **15,45 M** | 20,58 M |
| Recusas (regra B) | 58.541 | **185.022** | 227.238 |
| Ustr novas | 3.006 | **15** | 22 |
| Estouros por motivo (sem Ustr · alcance · registro cheio) | 0 · 2.764 · 0 | **0 · 15 · 0** | 0 · 22 · 0 |

Disparos por apresentação (rodada 6): 108.482 · 391.787 · 544.615 · 476.987 · 223.413.

Uints ao fim de cada apresentação (rodada 6): 18.979 · 29.260 · 32.462 · 35.354 · 40.519.

## As medidas pré-registradas

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta |
|---|---|---|---|---|
| Planar (rodada 5) | 99,4 / 99,0 | 86,8 | 94,9 × 98,0 (não confirma) | 55,4 × 16,4 |
| **Volumétrica não encurtada (rodada 6)** | **98,9 / 98,5** | **90,9** | **98,6 × 100,0** (não confirma) | **53,3 × 7,5** |
| Volumétrica encurtada (rodada 5) | 99,1 / 98,9 | 95,8 | 98,6 × 93,9 | 41,1 × 4,5 |

- Baiocchi (1ª volta): 93,6% na rodada 6.
- Na rodada 6, a classe "exclusivos" tem 486 passagens, contra 117.608 nos "comuns".

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Real > nulo? |
|---|---|---|---|
| **Volumétrica não encurtada (rodada 6)** | 0,868 − 0,652 = **0,216** | 0,129 | **sim** |
| Planar (rodada 5) | 0,256 | 0,233 | sim |
| Volumétrica encurtada (rodada 5) | 0,241 | 0,127 | sim |
