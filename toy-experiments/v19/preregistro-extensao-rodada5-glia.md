---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 5: correção 07, organização glial"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "01/12/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 5

**Estado: CONGELADO** em 01/12/2026, por Paulo: "Congela e roda agora". Previsões G1–G4 e interpretação: "Aprovo". **Código congelado:** commit `07863c3`.

Marcas: [R] decisão do responsável; [C] Clara; [A] proposta da Claudia; [M] medido antes desta rodada.

## 0. Lugar no plano [R 01/12]

- **O que esta rodada testa:** a correção 07, organização glial.
  - [Diretriz da Clara](V19-correcao-06-glia.md) e [orientação complementar](orientacao-correcao-06-proliferacao-ustr.md). Os arquivos guardam o número antigo.
  - [Auditoria](auditoria-correcao-06-glia.md) e [proposta](proposta-correcao-06-glia.md), revisões 1 e 2.
- **Ordem:** vem depois da 06 (ocupação; [verificação](preregistro-extensao-rodada4-ocupacao.md)) e antes das variantes.
- **Acumulativa:** `V19_CORR=territorio,integracao,marca,ocupacao,glia`, `V19_PREFIXO=ext5`.
- **Referência estática:** a [rodada 3](resultado-extensao-rodada3-marca.md) ("Só os 3 dinâmicos"). Com a 06 ligada, ela sai idêntica (verificado).
- **Configurações:** Planar, Planar encurtada e Volumétrica encurtada.
- **Nomes:** os elementos novos vão descritos por extenso ("Descrever por extenso por ora").

## 1. A regra [R 01/12]

1. **Estouro.** Quando a comparação numa Ustr pede uma Uint nova e essa Uint não tem onde ser registrada, a criação estoura. Há três motivos:
   - nenhuma Ustr;
   - a Ustr mais próxima está a mais de **3 cubos** ("3 cubos"; "Manter 3 cubos");
   - o registro da Ustr está cheio (32).
   Nenhuma Uint fica sem Ustr.
2. **Ustr novas.** Nascem a partir da Ustr mais próxima (a que estourou), na direção da Uint. Com D = distância entre as duas, nascem **n = ⌈D/6⌉** Ustr, espaçadas por igual no segmento (n = 1: meio do caminho). Cada uma fica a no máximo 3 cubos da Uint ou da vizinha.
   - Se o ponto alvo estiver ocupado, a Ustr vai para a posição livre mais próxima (correção 06: malha de 0,25 cubo, até ±3).
   - A Uint fica registrada na última Ustr da cadeia.
3. **Território:** os membros que já existiam ficam onde estão ("Ficam onde estão"). Uint nova vai para a Ustr mais próxima, nova ou antiga.
4. **Sem marca, sem espera, sem freio de proliferação** ("Sem marca"; orientação: "não programar o fenômeno cuja emergência se pretende investigar").
5. **Teto de máquina:** 4× as Ustr iniciais ("4× as iniciais"): 22.208 na Planar; 26.956 na Volumétrica.
   - Ao acionar, conta e registra, e a Uint fica sem registro, como antes da correção.
   - Estabilização com o teto acionado **não** conta como espontânea.
6. **Ablações:** depois ("Depois").

**Código:** `motor/sdom_c.py` (bit 32 de `corr`; `_livre`, `_lugar_ustr`; bloco do estouro na criação da Uint) e `motor/teste_c.py` (correção `glia`, que exige `ocupacao`).

**Registros:**
- `log_g`, uma linha por Ustr nova: instante, posição, mãe, motivo, posição na cadeia, tamanho da cadeia;
- `eu`, a Ustr de cada Uint;
- população de Ustr por apresentação;
- contadores de estouro por motivo, Ustr novas, teto e Ustr sem lugar livre.

**Séries por janela de 10 s de som** ("10 s de som"), tiradas dos registros com instante: criação de Uints, estouros, criação de Ustr, populações.

## 2. O que já foi medido [M]

- **Identidade:** sem o bit `glia`, o código dá resultado idêntico ao verificado (`74a7265`) em 45 s, na Planar encurtada e na Volumétrica encurtada.
- **Fumaça de 45 s com a glia** (Alciatore):

| | Planar encurtada | Volumétrica encurtada |
|---|---|---|
| Ustr novas | **557** (todas por alcance; 12 cadeias de 2); primeira aos 19,5 s | 0 |
| Uints (referência → glia) | 7.845 → 7.654 | 8.004 → 8.004 |
| Pares | 8.798 → 8.556 | igual |
| Disparos | 8.455 → 8.456 | igual |
| Estouros sem Ustr · Ustr sem lugar · teto | 0 · 0 · 0 | 0 · 0 · 0 |

- **Da auditoria, rodada 3:**
  - na Planar e na Planar encurtada, ~15–16% das Uints estavam fora do registro e 35% a mais de 3 cubos da Ustr mais próxima;
  - na Volumétrica encurtada, nenhuma fora do registro; 0,1% a mais de 3 cubos.

## 3. Previsões [A; R 01/12: "Aprovo"]

Por configuração, ao fim da 5ª apresentação, salvo indicação.

- **G1 (nenhuma Uint sem Ustr):** Uints fora do registro = 0 e fracassos de Uint fora da lista = 0, nas três configurações. Condição: teto não acionado.
- **G2 (expansão na Volumétrica):** surgem Ustr novas na Volumétrica encurtada, e ao menos uma fica fora da caixa da grade inicial.
- **G3 (da reutilização à proliferação),** em cada configuração, comparando a 2ª e a 5ª apresentação, por janela:
  - **G3a:** a criação de Uints cai (propriedade que já existe; testa se ela é preservada);
  - **G3b:** os estouros caem;
  - **G3c:** a criação de Ustr cai;
  - **G3d:** o teto nunca é acionado (condição para ler G3c como espontânea).
- **G4 (sem casos-limite):** estouros sem Ustr = 0 e Ustr nova sem lugar livre = 0.

**Interpretação** (seção 5 da orientação; fixada antes de rodar):
- **G3a–G3d confirmam:** compatível com a hipótese nas condições ensaiadas. Não demonstra causalidade nem suficiência geral.
- **G3a confirma e G3c não:** investigar a origem dos estouros (motivos, cadeias, posições) e a realimentação. Não ajustar o mecanismo para convergir.
- **G3a refuta, ou a reutilização (Previsão 1) cai mais de 1 ponto percentual sobre a rodada 3:** a correção interferiu na organização representacional. Isso se investiga antes de ler a trajetória glial.
- **Teto acionado:** não conta como autorregulação.

**Relatado, sem previsão** (a direção do efeito nas representações fica em aberto, como pede a diretriz):
- Uints, pares, ramos, disparos;
- as medidas pré-registradas (Previsões 1 e 2);
- especificidade frente ao nulo;
- população e distribuição 3D das Ustr;
- distância de cada Uint à sua Ustr;
- tempo e memória.

## 4. Execução

- Script `dados/rodar-ext5.sh`, igual ao da rodada 3, com `ext5` e `V19_CORR=territorio,integracao,marca,ocupacao,glia`.
- **Tempo estimado [E]:** ~6 h (as fumaças tiveram o tempo da referência).
- **Memória:** cabe nos 7 GB com dois braços em paralelo (pico estimado ~5,5 GB).
- **Commit congelado:** `07863c3`.

## 5. Análise

- Script versionado `analise/ext5.py`: G1–G4, as séries por janela e a comparação com a rodada 3.
- Depois, as medidas pré-registradas e o controle.
- Números sem leitura.
- **Resultado:** [resultado-extensao-rodada5-glia.md](resultado-extensao-rodada5-glia.md). Tempo real: 5 h 23 min (12:07–17:30 UTC).
