---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 2: regra de integração (regra B) com marca na recusa"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "30/11/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 2

**Estado: CONGELADO** em 30/11/2026 (Lisboa), por Paulo ("Congela e roda agora"). Números da marca: "Aprovo". Previsões R1–R5: "Aprovo as cinco". **Código congelado:** commit `4011c86` (o seguinte, `68232e4`, só corrige um comentário do script).

Marcas: [R] decisão do responsável; [A] proposta da Claudia, a validar; [M] medido antes desta rodada.

## 0. Lugar no plano [R 29/11]

Segunda das rodadas acumulativas (território → **integração** → marca → variantes). Ela leva a correção 1 (território) **e** a correção 2.

Referência de comparação: a [rodada 1](resultado-extensao-rodada1-territorio.md). Também se mostra a principal.

## 1. A pergunta

O que muda na formação do Sdom quando a Uint **só integra contribuições distintas** (regra B), e a Upro que insiste em passar do limiar sozinha passa a ter a entrega reduzida naquela Uint?

## 2. O desenho

Igual à rodada 1 (sequência, braços, modo contínuo, ganho, punição, registros), com `V19_CORR=territorio,integracao,marca_recusa` e `V19_PREFIXO=ext2`.

**Correção 2a: regra B [R 30/11: "Regra B"].**

| | Rodada 1 | Rodada 2 |
|---|---|---|
| A soma das chegadas na janela passa de 1,5 | Integra e dispara | Integra e dispara **só se houver ≥ 2 emissões distintas** na janela. Distinta = outra Upro, ou outra emissão da mesma Upro (15/11 + errata de 16/11). A mesma emissão por vários ramos soma, mas conta como uma |
| Recusa | — | Sem disparo e sem promoção. As chegadas ficam no anel e podem somar com outra emissão que chegue dentro da janela |

**Correção 2b: marca na recusa [R 30/11].**
- O texto do responsável: "Nada, sem disparo nem promoção… mas deveria ficar uma marca, para redução das entregas daquela Upro naquela Uint, se continuar ultrapassando o limiar sozinha."
- Entra **nesta** rodada, por decisão dele ("Já na rodada 2").
- **Base no modelo neurobiológico [L]:** no modelo de cálcio de Graupner e Brunel (2012, texto integral), uma entrada pré-sináptica forte sozinha, em dendrito distal, provoca depressão. É específica daquela sinapse.

**Implementação** [A; R 30/11: "Aprovo"]:
1. Em cada recusa, cada ramo daquela emissão que está na janela recebe uma marca (+1), que se apaga com constante **34 ms**.
2. Uma marca por emissão: a mesma emissão, reavaliada a cada nova chegada, não marca de novo.
3. Se a marca do ramo chega a **2** (a Upro passou do limiar sozinha de novo enquanto a marca anterior ainda não tinha se apagado), a entrega daquele ramo cai **1/60** da sua força.

Por que esses números:
- 34 ms e 1/60 são a janela e a fração da punição já em vigor na V0.19. Nenhuma escala nova.
- 34 ms também fica dentro da faixa de apagamento do cálcio nos ajustes de Graupner e Brunel (12–49 ms).
- "2" traduz o "se continuar".

**Código:**
- `motor/sdom_c.py`: bits 2 e 4 de `corr`; constantes `TAU_MARCA` e `MARCA_LIM`; três vetores por ramo (marca, instante, emissão).
- `motor/teste_c.py`.
- Contadores novos: integrações recusadas; marcas na recusa; reduções por marca na recusa.
- Sem as variáveis, o motor é o da rodada anterior.

## 3. Previsões [A; R 30/11: "Aprovo as cinco"]

**R1 (a regra age):** há integrações recusadas nos três braços. A fração recusadas ÷ (recusadas + disparos) é **maior nas faixas que na compacta**.
- Base [M, AC01]: das janelas acima do limiar nos anéis finais, 23,6% / 22,5% / 7,1% eram de uma emissão só.

**R2 (menos disparos):** o total de disparos de Uint cai nos três braços, em relação à rodada 1.

**R3 (mais fracassos):** a emissão recusada não integra, então fracassa e entra nas comparações da Ustr. O número de fracassos sobe nos três braços.

**R4 (a marca age):** há reduções por marca na recusa nos três braços.

**R5 (a propagação não muda de veredito):** a Previsão 1 (Kolodin, Coleman) e a 2(a) (Chaconne) mantêm o veredito da rodada 1.
- Motivo [M, AC09]: as passagens pelos ramos de chegada são a própria entrada.

**Relatado, sem previsão:** Previsões 2(b) e 2(c); números de pares, ramos, Uints e ramos habilitados; o controle da especificidade (pré-registro da rodada 1, seção 4).

## 4. Execução

- Mesmo script, com `ext2`.
- **Teste de fumaça de 30 s** num braço, para exercitar a regra nova (nos primeiros 2 s ainda não há Uint). Sem olhar resultado além de conferir que os contadores novos se movem.
- **Tempo estimado [E]:** a rodada 1 levou 4 h 51 min. Esta deve levar **~5 h**; pode ser um pouco mais, se a recusa aumentar os fracassos.
- **Commit congelado:** `4011c86`.
- **Teste de fumaça [M] e desvio:**
  - 30 s e 60 s da Alciatore na faixa 263, com as correções: compilou e terminou (rc = 0).
  - Os contadores novos **não se moveram**: 0 recusas em 60 s, com 22.072 disparos.
  - Conferido nos anéis: a maior soma de uma só emissão em 60 s foi 0,659, abaixo do limiar de 1,5. A recusa ainda não pode ocorrer nesse trecho: as variantes, que somam a mesma emissão, ainda não habilitaram.
  - O ramo novo do código compilou (o Numba compila a função inteira), mas não foi exercitado. A Previsão R1 decide se ele age.
  - Saídas apagadas.

## 5. Análise

- Depois do fim dos três braços.
- As medidas pré-registradas (`medida_principal.py ext2 …`), R1–R5, a comparação com a rodada 1 e a principal, e o controle.
- Os números vão sem leitura.
- **Resultado:** [resultado-extensao-rodada2-integracao.md](resultado-extensao-rodada2-integracao.md). Tempo real: 3 h 44 min (09:20–13:04).
