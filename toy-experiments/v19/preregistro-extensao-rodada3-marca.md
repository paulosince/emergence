---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 3: a marca (competição e punição), com camada lenta"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "30/11/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 3

**Estado: CONGELADO** em 30/11/2026, por Paulo ("Congela e roda agora"). Propostas A_part = 0,68 e Uint nascendo no alvo: "Aprovo as duas". Previsões M1–M5: "Aprovo as cinco". **Código congelado:** commit `35baab0`.

Marcas: [R] decisão do responsável; [A] proposta da Claudia, a validar; [M] medido antes desta rodada; [L] literatura (com o nível de leitura).

## 0. Lugar no plano [R 29/11]

Terceira das rodadas acumulativas (território → integração → **marca** → variantes). Leva as correções 1 (território) e 2a (regra B). A marca nova **substitui** a marca na recusa (2b) [R 30/11: "Saem as três"].

`V19_CORR=territorio,integracao,marca`, `V19_PREFIXO=ext3`.

Referência de comparação: a [rodada 2](resultado-extensao-rodada2-integracao.md). Também se mostra a principal.

## 1. A pergunta

O que muda na formação do Sdom quando ganhar e perder força deixa de ser "+0,0065 por participação, −1/60 por chegada tardia" e passa a ser consequência de **uma marca por ramo, com dois limiares**? Com a marca, a competição aparece sem regra própria: num disparo, quem participou ganha, e quem chegou tarde perde.

Base: [proposta-regra-da-marca-2026-11-29.md](proposta-regra-da-marca-2026-11-29.md).

## 2. A regra

### 2.1 Camada rápida: a marca [R 30/11]

Cada ramo habilitado tem uma marca *c* que se apaga com **τ_c = 34 ms** [R]. Ela recebe:

| Evento | Contribuição | Número |
|---|---|---|
| Uma chegada pelo ramo | A_ch | **0,13** [R, depois da fumaça 1] |
| A chegada participou da integração que disparou a Uint | A_part | **0,68** [A; R 30/11: "Aprovo"] |
| A Uint disparou (todos os ramos habilitados que chegam nela) | A_d | **0,99** [R], abaixo de θd |

- **A força** (ρ, entre 0 e 1) muda enquanto a marca está acima dos limiares [L: Graupner e Brunel 2012, texto integral, tabela S2]:
  - acima de θp = 1,3: ρ vai para γp/(γp+γd);
  - só acima de θd = 1: ρ perde.
- **Números do ajuste ao córtex** [R: "Córtex"]: γp = 725,085; γd = 331,909; τ = 346,36 s; ρ* = 0,5.
- **Dois estados** [R: "Suaves com dois estados"]: deriva lenta −ρ(1−ρ)(ρ*−ρ)/τ.
- **Força entregue:** w0 + ρ(w1 − w0), com forte/fraco = 5,41 (o *b* do córtex).
- **O ramo nasce no meio** [R: "No meio, ρ = 0,5"], com a força de nascimento atual (1,5/4,6 ≈ 0,33). Então w0 ≈ 0,10 e w1 ≈ 0,55. O forte ainda precisa de outros para integrar.
- **O sinal forte é a participação** [R: "Sim, a participação"]. O motor sabe quem participou; não precisa estimar pelo tempo.
- **Por que A_part = 0,68** [A]: a marca de quem participa soma 0,13 + 0,68 + 0,99 = **1,80**. É o pré + pós do ajuste ao córtex (Cpre 0,56 + Cpost 1,24).
- **Sem supressão entre emissões da mesma Upro** [R: "Fica de fora"].

### 2.2 Camada lenta [R 30/11, depois da fumaça 2]

- **Forma** [R: "Na Uint, a perda"]: cada Uint acompanha o próprio ritmo de disparo, ν̄. O γd de todos os ramos que chegam nela é multiplicado por **(ν̄ / κ)²**.
- **Precedente** [L, texto integral, lido pelo resumo da ferramenta]: Zenke, Hennequin e Gerstner (2013), equações 18–19. É um limiar deslizante, como em BCM, aplicado à amplitude da perda.
- **Detector** [R: "30 s"]: ν̄ decai com 30 s e soma 1/30 a cada disparo.
  - **Perda declarada:** no modelo neurobiológico, a homeostase leva de ~30 min a dias.
  - Zenke e colegas mostram que, para estabilizar, ela precisa reagir em segundos a minutos. Na rede deles, ficou estável abaixo de ~25 s.
- **Alvo κ = 0,33 disparo/s** [R 30/11: "Alvo 0,33/s"]: média da rodada 2 entre as Uints que disparam (0,21; 0,42; 0,38). O primeiro alvo, 0,1/s, era a média de todas, incluindo as ~75% que nunca disparam; na fumaça 3 ele fazia o uso dar perda.
- **A Uint nasce no alvo** (ν̄ = κ) [A; R 30/11: "Aprovo"].
- **Aproximação:** γd é avaliado no instante de cada evento da marca.

### 2.3 O que sai [R 30/11: "Saem as três"]

- Sai o +0,0065 por participação.
- Sai o −1/60 por chegada tardia, com a janela fixa de 34 ms.
- Sai a marca na recusa.
- Fica a regra B: a recusa continua sem disparo; suas chegadas só somam marca, como qualquer chegada sem disparo.

### 2.4 Perdas declaradas da simplificação [A]

- **A janela da chegada tardia vira consequência.** Para uma fibra isolada, ela cai de 34 ms para ~4 ms: 0,99·e^(−Δt/34) + 0,13 ≥ 1. Para fibras em ritmo alto, ela é mais longa, porque a marca de ritmo soma.
- **Sem a não linearidade "chegada × disparo"** do cálcio, manter 34 ms exigiria que o disparo sozinho passasse de θp. Aí ele fortaleceria até os ramos calados.
- **A força é atualizada nos eventos da marca** (chegada, participação, disparo), não a cada emissão. A entrega usa o valor do último evento.

### 2.5 Código

- `motor/sdom_c.py`:
  - bit 8 de `corr`;
  - função `_marca`;
  - lista de aferentes por Uint (`d_head`, `d_next`);
  - por ramo: ρ, marca, acúmulo só de chegadas, instante, ganhos e perdas somados;
  - por Uint: ritmo recente e instante.
- `motor/teste_c.py`:
  - correção `marca`, exclusiva com `marca_recusa`;
  - registro por apresentação de ρ, ganhos e perdas por ramo, e o ritmo das Uints.
- **Contadores novos:**
  - intervalos da marca acima de θp;
  - intervalos só acima de θd;
  - chegadas com acúmulo só de chegadas ≥ θd e ≥ θp (vigia do ritmo);
  - marcas do disparo nos aferentes;
  - marcas fora de ordem (deve ficar em 0).
- Sem a variável, o motor é o da rodada anterior.

## 3. Previsões [A; R 30/11: "Aprovo as cinco"]

Linhas de base da rodada 2 [M, ao fim da 5ª apresentação, ramos habilitados com chegada]:

| | compacta | faixa 263 | faixa 790 |
|---|---|---|---|
| Spearman participações × força | −0,46 | −0,34 | −0,40 |
| Parcela da força do ramo mais forte em cada grupo (mesma origem e mesma Uint, ≥ 2 ramos) | 0,335 | 0,346 | 0,339 |
| A mesma parcela, se as forças fossem iguais | 0,311 | 0,316 | 0,310 |

**M1 (uso dá força):** o Spearman entre participações e força final **sobe** em relação à rodada 2, nos três braços. **M1 forte:** fica positivo.
- Aviso: as previsões foram escritas depois das fumaças. Na fumaça 4 (90 s, um braço, só a 1ª apresentação), o Spearman foi −0,26.

**M2 (seleção dentro do grupo):** a parcela do ramo mais forte em cada grupo **sobe** em relação à rodada 2, nos três braços.

**M3 (sem fortalecimento só por ritmo):** entre os ramos que nunca participaram, menos de 1% termina com ρ > 0,55, nos três braços.

**M4 (estabilidade):** o ritmo médio das Uints que disparam fica entre κ/3 e 3κ (0,11 a 1 disparo/s) da 2ª à 5ª apresentação, nos três braços.

**M5 (vencedoras e perdedoras):** ao fim, há ramos com ρ < 0,1 **e** ramos com ρ > 0,9 nos três braços.

**Relatado, sem previsão:**
- Previsões 1, 2(a), 2(b) e 2(c);
- números de pares, ramos, Uints e ramos habilitados;
- os contadores novos;
- o controle da especificidade (pré-registro da rodada 1, seção 4).

## 4. Fumaças (um braço, compacta263, Alciatore, 90 s; saídas apagadas depois) [M]

Cada fumaça mudou uma decisão. Todas foram levadas ao responsável antes da mudança.

| | Configuração | Disparos | O que mostrou | Decisão |
|---|---|---|---|---|
| Rodada 2 | regra antiga | 46.893 | referência | — |
| 1 | A_ch 0,16, sem camada lenta | 63.933 | 73% das chegadas com acúmulo só de chegadas ≥ θd; 80% dos ramos do nervo no estado fraco | Investigar o teto do nervo (~186/s, calibrado na V0.18; fibras quase binárias e regulares). A_ch → 0,13 [R] |
| 2 | A_ch 0,13, sem camada lenta | 361.384 | Ninguém perde; Spearman participações × ρ = +0,96; disparos ×7,7. Instável por construção (participar leva ρ a ~0,69) | Trazer a camada lenta [R] |
| 3 | + camada lenta, κ = 0,1/s | 24.696 | Estável; 3% dos ramos com ρ < 0,1; nenhum acima de 0,55; Spearman −0,63 (toda Uint ativa acima do alvo) | κ → 0,33/s [R] |
| 4 | + κ = 0,33/s | 54.899 | Estável e perto da rodada 2 (+17%). ρ entre 0,14 e 0,69; 0,3% abaixo de 0,1; nenhum acima de 0,9 (a deriva de dois estados tem τ de 346 s, e 90 s é curto). Spearman −0,26. Nunca participaram e ρ > 0,55: 0,02%. Acúmulo só de chegadas ≥ θp: 0. Marcas fora de ordem: 0 | Esta é a configuração a congelar |

Tempo das fumaças: a regra nova custa ~10–25% a mais por segundo de som.

## 5. Execução

- Script `dados/rodar-ext3.sh`, igual ao da rodada 2, com `ext3` e `V19_CORR=territorio,integracao,marca`.
- **Tempo estimado [E]:** a rodada 2 levou 3 h 44 min; esta deve levar **~4 h 30 min**.
- **Commit congelado:** `35baab0`.

## 6. Análise

- Depois do fim dos três braços.
- As medidas pré-registradas (`medida_principal.py ext3 …`), M1–M5, a comparação com a rodada 2 e a principal, e o controle.
- Os números vão sem leitura.
- **Resultado:** [resultado-extensao-rodada3-marca.md](resultado-extensao-rodada3-marca.md). Tempo real: 5 h 39 min (30/11 20:24 – 01/12 02:03).
