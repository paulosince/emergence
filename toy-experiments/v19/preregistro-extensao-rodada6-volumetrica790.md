---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 6: Volumétrica não encurtada no motor da rodada 5"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "01/12/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 6

**Estado: CONGELADO** em 01/12/2026, por Paulo: "Congela e roda agora". Previsões: "Aprovo". **Código congelado:** commit `60e9844`.

Marcas: [R] decisão do responsável; [C] Clara; [A] proposta da Claudia; [M] medido antes desta rodada.

## 0. Lugar no plano

- **Pedido de Paulo (01/12):** "Vamos rodar a volumétrica 790 nesse motor da rodada 5".
- A diretriz da Clara pedia "preservar a Volumétrica não encurtada (790 cubos) para o teste previsto ao final das correções" [C]. Esta rodada a roda **agora**, com as correções 1, 2, 3, 06 e 07. As variantes ainda não entraram.
- **Configuração:** Volumétrica não encurtada (`compacta790`).
  - A meia-esfera, a grade de Ustr 3 × 3 × 3 e a espiral são as mesmas da Volumétrica encurtada.
  - Muda só o percurso das Upros de entrada: 790 cubos em vez de 263. Isso é comprimento de condução, não trajetória ([auditoria das coordenadas](auditoria-coordenadas.md), seção 5): o atraso vai a ~52,7 ms, e a fibra precisa de 12 × 790 reacessos para ficar pronta.
- **Motor:** o da rodada 5 (`sdom_c.py` sem mudança desde `07863c3`), com `V19_CORR=territorio,integracao,marca,ocupacao,glia` e `V19_PREFIXO=ext6`.
- **Mudança de código:** só em `teste_c.py`, para aceitar o nome `compacta790`. As outras configurações não são tocadas.
- **Comparações:**
  - com a **Planar** da rodada 5: mesmo percurso, outra disposição;
  - com a **Volumétrica encurtada** da rodada 5: mesma disposição, outro percurso.
  - As três configurações da rodada 5 completam o quadrado: disposição (planar ou volumétrica) × percurso (263 ou 790).

## 1. O que já foi medido [M]

Fumaças, gravação de Alciatore:
- **45 s:** nenhuma Uint. As fibras de 790 cubos ainda não estavam prontas, como na Planar.
- **90 s:** 7.193 Uints, 7.730 disparos, nenhum estouro. Contadores de caso-limite em 0 (sem centro de cubo livre, Uints com fração, estouros sem Ustr, teto, Ustr sem lugar).

## 2. Previsões [A; R 01/12: "Aprovo"]

As mesmas da rodada 5, para a nova configuração. A direção dos efeitos nas representações fica em aberto.

- **G1:** nenhuma Uint sem registro e nenhum fracasso de Uint fora da lista (teto não acionado).
- **G3:** da 2ª para a 5ª apresentação, por janela de 10 s:
  - **G3a:** a criação de Uints cai;
  - **G3b:** os estouros caem;
  - **G3c:** a criação de Ustr cai;
  - **G3d:** o teto nunca é acionado.
- **G4:** nenhum estouro sem Ustr e nenhuma Ustr sem lugar livre.

Interpretação: a mesma da rodada 5 (seção 3 do pré-registro dela).

A G2 (expansão na Volumétrica encurtada) não se aplica tal como foi escrita. Aqui, as Ustr novas e quantas ficam fora da grade inicial são relatadas sem previsão.

**Relatado, sem previsão:**
- Uints, pares, ramos, disparos, Ustr novas e estouros por motivo;
- as medidas pré-registradas (Previsões 1 e 2);
- especificidade frente ao nulo;
- as comparações da seção 0;
- tempo e memória.

## 3. Execução

- Um braço só. Script `dados/rodar-ext6.sh`.
- **Tempo estimado [E]:** ~2 h 30 min a 3 h (a Planar levou 2 h 33 min sozinha na rodada 5).
- **Commit congelado:** `60e9844`.

## 4. Análise

`analise/ext5.py ext6 ext5`, o controle (`analise/ext.py`) e `medida_principal.py` para a nova configuração. Números sem leitura.
- **Resultado:** [resultado-extensao-rodada6-volumetrica790.md](resultado-extensao-rodada6-volumetrica790.md). Tempo real: 2 h 19 min (18:17–20:36 UTC).
