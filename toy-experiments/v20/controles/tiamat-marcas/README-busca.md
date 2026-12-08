# V20 · Busca local antes da primeira pista

**Controle sintético separado.** Pergunta: adiar o freio até a primeira pista (com uma distância máxima de busca inicial) reduz o bloqueio precoce sem deixar a ponta crescer indefinidamente? Começa com uma ponta livre já na região de exploração. Não simula o corredor de Cpro, a aproximação ao núcleo, Uints, contatos, aceite, recuo, poda ou a rodada musical. Nada vai à interface oficial.

## Regra comparada

Antes da primeira detecção, a ponta mantém 0,8 µm/min na direção inicial até consumir um orçamento de **comprimento efetivamente crescido**, não distância em linha reta nem cronômetro geral. Esgotado o orçamento, pausa no lugar e continua sensível às pistas locais. Se alguma pista chegar até ela, retoma e muda de fase: passa a aplicar o freio por ausência de suporte da [bancada anterior](./README-freio.md). Sem novos percorrimentos, não nascem marcas direcionais neste teste. O sensor de retomada não precisa de uma nova incidência. A distinção mantém a hipótese do movimento independente das incidências e testa apenas o limite da busca.

Foram avaliados **0,5, 1, 2 e 4 µm** durante **6 min**: valores instrumentais para obter resoluções de teste distintas, não taxas, distâncias ou tolerâncias do NB. Os limites do detector e relógios mantêm a configuração anterior. Uma ponta sem freio percorre 4,8 µm nesse horizonte. A pausa por orçamento é medida no primeiro passo sem avanço; um passo final fracionário não ultrapassa o orçamento.

## Resultados: tempo da primeira detecção (s)

| Pista sintética | Freio desde o início | Busca 0,5 µm | Busca 1 µm | Busca 2 µm | Busca 4 µm | Sem freio |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Nenhuma | — | — | — | — | — | — |
| Perto | — | 40¹ | 40 | 40 | 40 | 40 |
| Intermediária | — | — | — | 130 | 130 | 130 |
| Intermediária, mesma posição mas mais fraca | — | — | — | — | 260 | 260 |
| Mais longe | — | — | — | — | 270 | 270 |
| Além do maior orçamento testado | — | — | — | — | — | 330 |
| Pista tardia que alcança a ponta localmente | 220 | 220¹ | 220¹ | 220¹ | 220 | 220 |

¹ Pausou por falta de orçamento, mas retomou quando a pista ficou detectável no lugar onde estava. “—” significa **não detectou dentro deste horizonte**, não prova de inexistência. No cenário sem pista, cada busca limitada parou no comprimento configurado; sem freio, continuava ao terminar a observação. Os casos intermediários mudaram só a intensidade da fonte. Trajetórias e transições [nos resultados](./resultados-busca.json).

## Leitura e limite

O orçamento resolve o crescimento arbitrariamente longo **da fase sem primeira pista**, mas desloca a escolha: um limite curto pode impedir um encontro possível; um longo aumenta a exploração improdutiva. O alcance efetivo depende da intensidade e da geometria, não só da distância. Não adotar 4 µm porque funcionou em alguns cenários desta bancada. A comparação decisiva deve usar a **geometria 3D e os campos locais da V20** na entrada da exploração, variando o alcance inicial e medindo detecção, espera, retomada e custo. A aproximação acelerada e a busca local não usam um mesmo orçamento. Pistas sustentadas ainda podem manter avanço por tempo indeterminado; este teste não resolve parada por contato, ciclo de perseguição, estabilização, recuo ou poda. Os dois controles anteriores mantiveram saídas idênticas.

Reprodução: `node --input-type=module -e 'import {checkSearch} from "./ensaio.mjs"; console.log(JSON.stringify(checkSearch(),null,2))'` nesta pasta.
