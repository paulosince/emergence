---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 7: correção Tiamat (Upro única)"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "01/12/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 7

**Estado: APROVADO e CONGELADO (01/12/2026).** Paulo: "As duas volumétricas", "Aprovo as quatro", "Congela e roda agora".

Marcas: [R] decisão do responsável; [A] proposta da Claudia; [M] medido antes desta rodada.

## 0. Lugar no plano

- **O que esta rodada testa:** a correção Tiamat ([orientação](orientacao-tiamat-upro-unica.md); [verificação](verificacao-tiamat.md)). Paulo: "Teremos mais uma correção antes das próximas duas".
- **Acumulativa** sobre o motor da rodada 5: `V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat`, `V19_PREFIXO=ext7`.
- **Configurações** [R 01/12: "As duas volumétricas"]: as duas volumétricas, porque a orientação pede: "Usar as volumétricas 263 e 790 como referências para comparação".
  - Volumétrica encurtada (`compacta263`), comparada com a rodada 5.
  - Volumétrica não encurtada (`compacta790`), comparada com a rodada 6.
- **Fora desta rodada:** a habilitação das variantes depois do teto e da supressão ("Segure tudo relacionado a variantes").

## 1. A regra [R 01/12]

- **Uma Upro por par dirigido A → B.** Outro percurso vira ramo da mesma Upro: reencontrado, nunca duplicado, em todos os pares.
- **A família inteira com dispersão de atraso estritamente abaixo de 0,2 ms**, aplicada na criação.
- **A força fica:** cada ramo com a sua; as cabeças da mesma emissão somam magnitude na janela.
- **A regra B fica.** A lacuna do nervo é registrada e medida (verificação, seção 5).
- **Código:** bit 64 de `corr`. Detalhes na [verificação](verificacao-tiamat.md), seção 1.

## 2. O que já foi medido [M]

- Testes dos casos mínimos no motor de verdade: todos passaram (verificação, seção 3).
- Fumaça de 45 s: 0 ramos duplicados, dispersão máxima de 0,133 ms, 0 emissões em dois episódios. Disparos: 881 contra 3.340 sem a correção (verificação, seção 4).
- Sem o bit: idêntico à configuração da rodada 5.

## 3. Previsões [R 01/12: "Aprovo as quatro"]

Nas duas configurações, ao fim da 5ª apresentação:

- **T1 (unicidade):** nenhum ramo duplicado (mesma origem, destino e comprimento).
- **T2 (garantia temporal):** toda família A → B com dispersão de atraso abaixo de 0,2 ms.
- **T3 (um episódio por emissão):** no registro amostral das participações, nenhuma emissão participa de mais de um episódio da mesma Uint.
- **T4 (organização glial preservada):** G1, G3 (a–d) e G4 da rodada 5 continuam confirmando.

**Relatado, sem previsão** (a direção do efeito fica em aberto):
- Uints, pares, ramos, disparos, integrações com cabeças da mesma emissão, integrações de uma origem só, tentativas reencontradas e barradas;
- as medidas pré-registradas (Previsões 1 e 2);
- a especificidade frente ao nulo;
- comparação com as rodadas 5 e 6;
- como a força se distribui entre os ramos de cada família (a orientação pede "documentar como a força é distribuída antes de interpretar ganho de convergência"): soma das forças por família e parcela do ramo mais forte.

## 4. Execução

- Script `dados/rodar-ext7.sh`: os dois braços em paralelo.
- **Tempo estimado [E]:** ~3 h (rodada 5: 2 h 50 min a Volumétrica encurtada; rodada 6: 2 h 19 min a não encurtada sozinha).
- **Commit congelado:** `1818505` (motor, análise e este pré-registro).

## 5. Análise

- Script versionado `analise/ext7.py` (T1–T3 e a distribuição da força), mais `analise/ext5.py ext7 …` para a T4.
- As medidas pré-registradas e o controle.
- Números sem leitura.
