# V0.19 — Correção 06 (organização glial): auditoria anterior à implementação

> **Renumeração [R 01/12]:** a correção da glia passou a ser a **07**; a 06 é a ocupação do espaço ([investigação](investigacao-tamanhos-e-ocupacao.md)). O nome do arquivo fica como está, para preservar o rastro.

**01/12/2026 · Claudia.** Responde à seção 3 da [diretriz da correção 06](V19-correcao-06-glia.md).

**Natureza:** só leitura. Não altera o motor, não roda o motor, não muda dados.
- **Código auditado:** `motor/sdom_c.py` e `motor/teste_c.py` como estão em `dc9843c` (o motor é o mesmo do código congelado da rodada 3, `35baab0`).
- **Script:** [`analise/auditoria06.py`](analise/auditoria06.py). **Dados:** `analise/dados/auditoria06.json`.

Marcas: [M] medido; [C] lido no código; [R] decisão do responsável; [A] leitura ou proposta da Claudia.

## 0. Nomes das configurações [R 01/12]

Os textos novos usam os nomes novos. Código, arquivos e dados mantêm os prefixos antigos.

| Nome | Prefixo nos dados | Disposição e percurso |
|---|---|---|
| **Planar** | `faixa790` | faixa, 790 cubos |
| **Planar encurtada** | `faixa263` | faixa, 263 cubos |
| **Volumétrica encurtada** | `compacta263` | meia-esfera, 263 cubos |
| **Volumétrica não encurtada** | (ainda não rodada) | meia-esfera, 790 cubos |

**Ordem [R 01/12]:** a correção 06 vem antes da rodada das variantes.

## 1. Método

- O motor não grava, nos `.npz` finais, o território de cada Uint (`eu`) nem o registro de cada Ustr (`mem`, `nmem`).
- Mas a regra é determinística e depende só da posição da Uint e da ordem de criação. Então o script refaz a regra do motor, com a mesma ordem de laços e os mesmos desempates, a partir das posições finais.
- **Validação [M]:** comparei com os estados salvos (`.pkl`), que guardam `eu`, `mem` e `nmem` do fim de cada braço.
  - Território e presença no registro: **iguais em 100% das Uints** nas 12 combinações (4 rodadas × 3 configurações).
  - A reconstrução é exata.
- Rodadas auditadas: principal, rodada 1, rodada 2 e rodada 3.

## 2. Como uma Uint nova é associada a uma Ustr [C]

| Item | O que o código faz | Onde |
|---|---|---|
| Quando | Só na criação da Uint (primeira coincidência de um par que exige Uint nova). Uint reutilizada mantém o território que já tinha | `sdom_c.py` 357–363 |
| Busca na Volumétrica | A Ustr de centro mais próximo, entre as células da grade 3 × 3 × 3 a até ±2 células (±6 cubos) da posição da Uint. Empate: menor índice | 364–379 |
| Busca na Planar | A Ustr de centro mais próximo, entre os blocos 2 × 2 a até ±4 blocos em y e z (o eixo x não entra na busca; as Ustr da Planar ficam todas no mesmo plano x) | 380–391; `teste_c.py` 93, 102–104 |
| Registro | Se há Ustr e o registro dela tem menos de 32 membros (pontos de entrada + Uints), a Uint entra. Senão, a Uint fica com o território (`eu`), mas **fora do registro** | 392–396; `MAXM = 32` na linha 104 |
| Sem Ustr elegível | `eu = −1` (índice sentinela) e conta em "sem lugar (território cheio ou capacidade esgotada)", o mesmo contador do registro cheio e da capacidade esgotada | 392–396 |
| Comparação de um fracasso | A Ustr procura a Uint no registro. Fora do registro: na rodada principal, comparava como se fosse o membro 0 (associação indevida); com a correção 1 (território), não compara | 289–302 |
| Novas Ustr | **Não existe** código que crie Ustr durante a execução. O número fica fixo: 5.552 na Planar e na Planar encurtada; 6.739 na Volumétrica encurtada | (busca no código) |

## 3. O que aconteceu nas rodadas [M]

Fim da 5ª apresentação. Ordem nas células: Planar / Planar encurtada / Volumétrica encurtada.

| | Principal | Rodada 1 | Rodada 2 | Rodada 3 |
|---|---|---|---|---|
| Uints | 55.030 / 62.032 / 41.588 | 54.858 / 61.856 / 41.588 | 54.693 / 61.658 / 41.341 | 55.947 / 63.928 / 46.219 |
| **Sem Ustr elegível** (`eu = −1`) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| **Fora do registro** (Ustr cheia) | 9.285 / 10.553 / 0 | 9.122 / 10.386 / 0 | 8.987 / 10.192 / 0 | 8.536 / 10.039 / 0 |
| — fração das Uints | 16,9% / 17,0% / 0 | 16,6% / 16,8% / 0 | 16,4% / 16,5% / 0 | 15,3% / 15,7% / 0 |
| **Territórios saturados** (32 membros) | 501 / 576 / 0 | 501 / 576 / 0 | 501 / 574 / 0 | 524 / 588 / 0 |
| Demanda máxima num território (pontos + Uints que pertencem a ele) | 67 / 73 / 26 | 66 / 71 / 26 | 66 / 70 / 26 | 67 / 71 / 26 |
| Fracassos de Uint fora do registro (contador do motor) | sem contador | 77.621 / 49.785 / 0 | 56.270 / 29.457 / 0 | 36.062 / 18.116 / 0 |

- Na rodada principal, esses fracassos existiram, mas o contador só entrou com a correção 1. Ali eles foram **comparados como membro 0**.
- Nas rodadas 1–3, foram **descartados sem comparação** (correção 1).
- A diferença entre as rodadas vem das correções 2 e 3, que mudam quantas Uints nascem e onde.

## 4. Índice sentinela negativo [M, C]

- **Nunca ocorreu:** zero Uints com `eu = −1` em todas as rodadas e configurações. Nos estados salvos, também zero.
- **O risco existe no código [C].** Se uma Uint ficasse sem Ustr, `eu = −1` seria usado como índice em `nmem`, `mem` e `pslot`. O Numba aceita índice negativo e conta do fim (conferi: `a[−1]` devolve o último elemento). A Uint seria procurada no registro da **última Ustr**.
  - Sem a correção 1: comparada como membro 0 da última Ustr, uma associação indevida.
  - Com a correção 1: não comparada.
- Não aconteceu porque as buscas (±6 cubos na Volumétrica; ±4 blocos em y e z, sem limite em x, na Planar) sempre acharam uma Ustr. Uma correção que permita Uints mais longe pode fazer isso acontecer.

## 5. Onde e quando [M, rodada 3]

**Planar e Planar encurtada (saturação):**
- **Quando:**
  - a primeira Uint fora do registro aparece aos **90,6 s** (Planar) e aos **50,1 s** (Planar encurtada), na 1ª apresentação;
  - a fração cresce depois: por quintil da ordem de criação, Planar 0,8% · 11% · 35% · 14% · 15%; Planar encurtada 0,1% · 7% · 24% · 24% · 23%.
- **Onde, no eixo tonotópico** (terços pelas chegadas): 12,9% · 19,8% · 8,6% (Planar); 13,3% · 19,0% · 12,4% (Planar encurtada). Mais no **terço do meio**.
- **Onde, em profundidade:** as Uints ficam a até 6 cubos atrás da folha (mediana 2). As que ficam fora do registro estão um pouco mais fundo (mediana 3).
- **Distância ao centro da Ustr:** mediana 2,4 cubos, máximo 8,6.
- **Território saturado:** todos os territórios saturados contêm pontos de entrada.

**Volumétrica encurtada (sem saturação):**
- Demanda máxima de 26 membros, abaixo de 32; nenhuma Uint fora do registro.
- **Expansão:** 1.554 Uints (3,4%) nasceram **fora da caixa da grade das Ustr** (rodada 3; 1.421 na principal).
  - Todas acharam uma Ustr a até 4,2 cubos (mediana 1,4).
  - As Uints chegam a 41 cubos da face plana (mediana 13): já ocupam quase todo o raio da meia-esfera (44).

## 6. O que os dados permitem reconstruir

| Ocorrência | Reconstrutível? | Como |
|---|---|---|
| Território e registro de cada Uint | **Sim**, exato | Validado contra os estados salvos |
| Instante de criação de cada Uint fora do registro | **Sim** | `log_u` |
| Quantos fracassos foram descartados por estarem fora do registro | **Sim, no total** por apresentação | Contador do motor (rodadas 1–3) |
| Quais Uints geraram esses fracassos, e quando | **Não** | O motor só soma; não registra por Uint nem por instante |
| Coincidências que teriam acontecido se a Uint estivesse no registro | **Não** | Exigiria rodar de novo com registro sem limite |
| Comparações duplicadas | Não observado; não há registro para testar | Pela leitura do código, cada fracasso gera no máximo uma comparação por membro [C] |

**Lacuna de observabilidade, a instrumentar antes de inferir efeitos [A]:**
1. Fracassos não comparados por Uint e por instante.
2. Ocupação de cada território ao longo do tempo.
3. Distância de cada Uint nova à Ustr escolhida.
4. Um contador separado para "sem Ustr elegível", hoje somado a "registro cheio" e "capacidade esgotada".

## 7. Leitura para a proposta [A]

1. **A demanda é diferente em cada disposição.**
   - Na Planar e na Planar encurtada, o problema é de **densificação**: ~10% dos territórios saturam (524 e 588 de 5.552 na rodada 3), ~16% das Uints ficam fora do registro, e seus fracassos não entram na comparação.
   - Na Volumétrica encurtada, não há saturação. O que aparece é **expansão**: Uints nascendo além da grade inicial, ainda cobertas por Ustr próximas.
2. **O índice sentinela é um risco latente.** Qualquer mecanismo que deixe Uints irem mais longe precisa tratar "sem Ustr elegível" explicitamente.
3. **Precedente nas decisões:** em 22/11, Paulo decidiu "glias iniciais perto das Utrd, multiplicando-se localmente por carga" ([investigação da densidade glial](investigacao-densidade-glial.md)). Isso não entrou no motor da V0.19, que foi escopada sem crescimento lento, em 24/11.
4. **Pendência de leitura:** a busca já registrada na [investigação das glias](investigacao-glias-e-segundo-sdom.md) cobriu criação e poda de sinapses por astrócitos e micróglias, mas não a **proliferação** glial por atividade nem a regra de território entre astrócitos vizinhos. É o próximo passo, para a proposta de mecanismo.
