---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 4: correção 06, ocupação do espaço"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "01/12/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 4

**Estado: CANCELADA e registrada como verificação** (01/12/2026, Paulo: "Cancelar e registrar"). Antes disso: congelada em `74a7265`, sem ter rodado. Motivo na seção 6.

Marcas: [R] decisão do responsável; [A] proposta da Claudia; [M] medido antes desta rodada.

## 0. Lugar no plano [R 01/12]

- **O que esta rodada testa:** a correção 06, ocupação do espaço ([investigação e decisões](investigacao-tamanhos-e-ocupacao.md)).
- **Ordem:** ela vem antes da 07 (glia) e antes das variantes.
- **Acumulativa:** `V19_CORR=territorio,integracao,marca,ocupacao`, `V19_PREFIXO=ext4`.
- **Por que rodar:** a pedido do responsável ("Rodar a completa"), para confirmar nas três configurações inteiras o que as fumaças mostraram.
- **Referência:** a [rodada 3](resultado-extensao-rodada3-marca.md).

## 1. A regra [R 01/12]

- **Tamanhos:** cada unidade é uma esfera do seu tamanho. Uint com 1,0 cubo de diâmetro; Ustr (corpo) com 0,45; ponto de entrada com 0,075 [A; R 01/12: "Aprovo"].
- **Frações só quando fazem falta:**
  - a Uint segue a escolha de hoje (centro do cubo), com a ocupação testada por esferas;
  - nenhum corpo pode se sobrepor a outro;
  - reutilização: a posição candidata cai dentro do volume de uma Uint existente.
- **Quando nenhum centro de cubo serve:** busca numa malha de 0,25 cubo, a até ±3 cubos do ponto médio, com a mesma pontuação de hoje.
- **Comprimentos do ramo:** as duas medidas de hoje ficam (maior diferença por eixo para o crescimento; linha reta para o atraso), agora aceitando frações.
- **Código:** `motor/sdom_c.py` (bit 16 de `corr`; funções `_classifica`, `_por_corpo`, `_corpo_pos`) e `motor/teste_c.py` (correção `ocupacao`; índice de corpos por cubo).
- **Contadores novos:**
  - buscas sem centro de cubo livre;
  - Uints em posição com fração.

## 2. O que já foi medido [M]

Fumaças de 45 s, gravação de Alciatore, Planar encurtada e Volumétrica encurtada:

| Comparação | Resultado |
|---|---|
| Código novo sem o bit × commit anterior | idêntico (todos os dados e contadores) |
| Código novo com o bit × rodada 3 | idêntico; os dois contadores novos em 0 |

Uma primeira versão, com frações em toda Uint nova, mudava a malha desde o início: 7.241 → 2.985 Uints na Planar encurtada, disparos ×4,2. Foi descartada pela decisão "Só quando fazem falta".

## 3. Previsões [A; R 01/12: aprovadas]

- **O1:** nas três configurações, ao fim de cada apresentação, os dados gravados e os contadores comuns são **idênticos** aos da rodada 3. Os dados comparados são posições, pares, ramos, forças, disparos e registros.
- **O2:** os contadores "buscas sem centro de cubo livre" e "Uints em posição com fração" ficam em **0** nas três configurações.
- **Se O1 falhar:** o primeiro instante de divergência é localizado e relatado, sem leitura, antes de qualquer interpretação.

**Relatado, sem previsão:**
- tempo de execução e memória;
- as medidas pré-registradas (Previsões 1 e 2);
- o controle da especificidade.

Se O1 confirmar, tudo isso repete a rodada 3.

## 4. Execução

- Script `dados/rodar-ext4.sh`, igual ao da rodada 3, com `ext4` e `V19_CORR=territorio,integracao,marca,ocupacao`.
- **Tempo estimado [E]:** ~5 h 40 min (a rodada 3 levou 5 h 39 min; as fumaças tiveram o mesmo tempo).
- **Commit congelado:** `74a7265`.

## 5. Análise

Comparação, conjunto a conjunto, entre `ext4-*.npz` e `ext3-*.npz` (script versionado em `analise/`), mais os contadores novos. Números sem leitura.

## 6. Cancelamento: verificação no lugar da rodada [R 01/12, M]

Pergunta de Paulo: "Então não precisamos todas as 4 Gymnopédies mais Chaconne, em 3 disposições espaciais, né?"

**Argumento:**
1. Com posições inteiras, a ocupação por esferas dá a mesma resposta da regra de hoje:
   - corpos em cubos diferentes ficam a pelo menos 1 cubo, e a soma dos raios é no máximo 1,0, com teste estrito;
   - no mesmo cubo, vale a regra de hoje (reutiliza a Uint, ou pula ponto e Ustr).
2. A fração só entra quando nenhum centro de cubo serve, que é o que mede o contador "busca sem cubo admissível (sem Uint)".

**Medido:**
- Esse contador ficou em **0** em todas as apresentações da principal e das rodadas 1, 2 e 3, nas três configurações.
- Fumaças de 45 s (seção 2): resultado idêntico, nas duas buscas de território.

**Conclusão:** com a 06 ligada, a rodada reproduziria a rodada 3 apresentação por apresentação. O1 e O2 ficam atendidos por verificação, não por rodada.

**Seguimento:** a correção 06 entra ligada na 07 (glia). Os dois contadores novos mostram quando as frações passam a fazer falta.
