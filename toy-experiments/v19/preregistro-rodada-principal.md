---
title: "EMERGENCE V0.19 — Pré-registro da rodada principal"
subtitle: "Três braços · Gymnopédie ×4 e Chaconne · ouvido esquerdo"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "28/11/2026"
lang: pt-BR
---

# EMERGENCE V0.19 — Pré-registro da rodada principal

**Estado: CONGELADO** em 28/11/2026, 22:08 (Paris), por Paulo ("Tudo certo. Congela e roda"). O código congelado é o do commit `965cb88` (branch `claude/v19`). Qualquer mudança depois disso fica na seção 8, como desvio.

Marcas:
- [R] decisão do responsável, com a data;
- [A] proposta da Claudia (todas as desta versão foram validadas por Paulo);
- [M] medido antes da rodada.

Este documento fixa o que se espera e como se mede **antes** de ver qualquer dado da rodada. A sondagem de 60 s da Chaconne (28/11) mediu só custo e memória; as medidas da previsão não foram olhadas.

## 1. A pergunta

O programa é sobre consciência (CLEAR). Esta rodada testa uma condição de base do domínio representacional: **uma malha que nasce vazia e se forma só com o som (o Sdom) passa a ser reutilizada**.
- Quando a mesma obra volta, as incidências percorrem sobretudo o que já existe.
- Quando uma obra diferente chega, ela reaproveita o que é comum entre as obras e constitui novo no que é específico.

## 2. O desenho

### 2.1 Sequência [R 21–22/11, 24/11; duração R 28/11: "Use 3:04 para todos"]
No mesmo Sdom, sem zerar, com 1 min de silêncio entre as obras. **Cada gravação é tocada do início até 3:04** (184 s, a duração da Alciatore, que fica inteira com 183,6 s):
1. Satie, Gymnopédie n.º 1, Alciatore (183,6 s), para **aprender**;
2. Satie, Gymnopédie n.º 1, Baiocchi (primeiros 184 s de 191,3 s), para **aprender**;
3. Satie, Gymnopédie n.º 1, Kolodin (primeiros 184 s de 228,0 s), **de volta**;
4. Satie, Gymnopédie n.º 1, Coleman (primeiros 184 s de 195,6 s), **de volta**;
5. Bach, Chaconne BWV 1004, Goldstein (primeiros 184 s de 750,3 s), **obra diferente**.

Ouvido esquerdo [R]. Som total: ~919,6 s (15,3 min).
- Efeito declarado: a Chaconne entra com 1/4 da obra. As comparações da previsão 2 ficam entre trechos de mesma duração.

### 2.2 Os três braços [R 28/11: "Os três"]
A mesma cóclea em espiral nos três [R 28/11: "Todas com espiral. Iguais."]; o motor não usa a posição das origens. Só a chegada muda:

| Braço | Nervo (condução) | Chegadas e territórios de Ustr |
|---|---|---|
| **Faixa 790** | 790 cubos | plano paralelo à faixa; Ustr em blocos 2 × 2 (4 Upros por Ustr) |
| **Faixa 263** | 263 cubos (percurso comum) | idem |
| **Compacta 263** | 263 cubos | meia-esfera (R = 44), face a 50 cubos além da base da espiral; grade de Ustr 3 × 3 × 3 (~3,2 Upros por Ustr) [R 28/11] |

- Faixa 790 × faixa 263 mostra o efeito de encurtar o nervo.
- Faixa 263 × compacta 263 mostra o efeito de reorganizar as chegadas.
- A diferença de densidade de Ustr (4 × 3,2) faz parte do efeito conjunto [R 28/11].

### 2.3 Motor (igual nos três) [R]
- Regra B: a Uint candidata nasce na superfície de entrada ou mais para dentro.
- Coincidência e criação como no ensaio planar.
- Crescimento de 1 cubo por ~12 coincidências.
- Ganho de 0,0065 e punição de 1/60.
- Entrada pela borda da V0.18, em **modo contínuo, com retomada** [R 28/11], em pedaços de 5 s. No modo contínuo, o tamanho do pedaço não muda o resultado [M].
- Código: `motor/sdom_c.py` e `motor/teste_c.py`, no commit indicado na seção 8.

## 3. Previsão 1: a volta da Gymnopédie [R 27/11]

**Em cada braço, nas duas gravações de volta (Kolodin e Coleman), pelo menos 2/3 das passagens de incidências por ramos são por ramos que já funcionavam antes daquela apresentação começar.**

- **Medida:** cada chegada de uma incidência por um ramo conta uma passagem (`medida_maioria.py`, a mesma da linha de base planar).
- **Confirma** se as duas apresentações de volta ficam em pelo menos 2/3. **Refuta** se alguma ficar abaixo. Resultado por braço.
- **Linha de base conhecida [M]:** no desenho planar antigo (nervo de 790), 98,1% e 99,3% (ouvido E).
- **Cuidado declarado:** parte do reuso pode ser só "acenderam as mesmas bandas". Por isso existe a previsão 2.

## 4. Previsão 2: a Chaconne [R 28/11]

Nas palavras de Paulo: **"Generaliza, abstrai, reutiliza. E constitui novo no que é específico."** E também: "toda música tem construção em notas… algumas representações deveriam ser generalizadas, como notas, timbres, até frases e melodias. Fora isso, há construção nova."

Leitura validada [R]: **genérico** é o que a Gymnopédie formou e a Chaconne também usa.

- **(a) Reutiliza:** em cada braço, pelo menos **2/3** das passagens da Chaconne são por ramos que já funcionavam antes dela [R: "Mantém"].
- **(b) Generaliza no que é comum:** o reuso se concentra nas bandas das notas que as duas obras tocam. O que a Gymnopédie formou em bandas que a Chaconne não ocupa fica sem uso [R].
- **(c) Constitui novo no específico:** as Uints novas da Chaconne nascem onde a Gymnopédie não tinha formado nada [R].

## 5. Como medir (b) e (c) [R 28/11, 22:08: "Tudo certo"]

**5.1 Bandas comuns e exclusivas.**
- Para cada obra, a fração das incidências do ouvido E que cai em cada banda (a entrada do motor, somada na obra toda).
- **Comum:** as duas obras têm pelo menos 0,5% das suas incidências naquela banda.
- **Exclusiva da Gymnopédie:** a Gymnopédie tem pelo menos 0,5% e a Chaconne menos de 0,1%.
- As demais bandas ficam fora da comparação e são relatadas.
- Referência: 0,5% é cerca de 1/3 da parte de uma banda numa distribuição uniforme (1/64 = 1,56%).

**5.2 Medida de (b).**
- Cada ramo formado antes da Chaconne recebe as bandas das chegadas na sua origem. Ramos que saem de uma Uint herdam as bandas dos membros do par, recursivamente.
- O ramo é **comum** se todas as suas bandas são comuns, **exclusivo** se todas são exclusivas, e **misto** nos outros casos (relatado à parte).
- **Previsão:** a fração de ramos usados durante a Chaconne é **maior nos comuns que nos exclusivos**. Usado quer dizer pelo menos uma passagem.
- **Confirma** se for maior em cada braço. Relatam-se as duas frações e a razão entre elas.

**5.3 Medida de (c).**
- Um território de Ustr é **virgem** se nenhuma Uint tinha nascido nele antes da apresentação em questão.
- **Previsão:** a fração de Uints novas que nascem em territórios virgens é **maior na Chaconne que na Gymnopédie de volta** (Kolodin e Coleman juntas).
- **Confirma** se for maior em cada braço.
- Nota: "par de chegadas sem Uint" não serve como medida, porque toda Uint nova nasce, por definição, de um par que ainda não tinha Uint.

## 6. O que é esperado e não conta como falha [R 27/11]

- Nada aqui é determinístico no resultado.
- Erros, ruídos representados e sons sem importância ganhando importância são esperados. São contados e mostrados.
- "Incerteza produz exuberância", que depois se fortalece ou enfraquece com o uso.

## 7. Limitações declaradas [R 28/11: "declare"]

1. **Resolução de nota:** cerca de 1 semitom por banda nos médios e agudos; 3 a 5 semitons nos graves (abaixo de ~150 Hz).
2. **Oitavas:** a oitava fica a 6–12 bandas. Os territórios reúnem bandas até 4 de distância na compacta e 1 na faixa. No primeiro nível, o motor não liga uma nota à sua oitava.
3. **Timbre:** piano e violino. O timbre deve cair mais no específico que no genérico.
4. **Frases e melodias:** se chegam a ser representadas é uma pergunta em aberto. As Uints são coincidências em janelas curtas.
5. **Ouvido único** (esquerdo).
6. **Rotas do nervo:** são desenho. No motor, só existe o comprimento de condução.
7. **Densidade de Ustr diferente** entre faixa e compacta.

## 8. Execução [M/E]

- Compacta e faixa 263 em paralelo; a faixa 790 entra quando a primeira terminar.
- Estado salvo a cada 5 min; retomada conferida.
- Limites: disparos 32 milhões (float32); passos 12 milhões; o resto como está (ver `plano-rodada-principal.md`).
- Tempo estimado [E]: braço de 263, ~1,9–2,3 h (Gymnopédie ×4 1,2–1,5 h; Chaconne 37–49 min); faixa 790, ~1,5–1,7 h. Total com o paralelo: **~3,5–4 h**.
- **Commit congelado:** `965cb88`.
- **Desvios:** qualquer mudança depois do início fica registrada aqui, com o motivo, antes de olhar os resultados.

## 9. Análise

- As medidas das previsões 1 e 2 só são calculadas **depois** do fim dos três braços.
- Os números vão para Paulo e Clara **sem leitura**. A leitura é deles.
