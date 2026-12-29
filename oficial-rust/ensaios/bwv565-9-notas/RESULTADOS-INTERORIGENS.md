# Cubo mágico — defasagem interorigens, ensaio V18

29/12/2026. Teste autorizado por Paulo da [hipótese de organização auditiva](HIPOTESE-ORGANIZACAO-AUDITIVA.md).
Nenhuma nova transdução nem alteração de PCRT, Sdom ou frontend oficial.
Este é um teste observacional, não um algoritmo de escolha de parceiros ou
de constituição.

[Execução](https://github.com/paulosince/emergence/actions/runs/52528743706) ·
[Código](interorigens_v4.py) ·
[Dados e métricas](analise-interorigens-v4/interorigens.json) ·
[Mapa 3D](analise-interorigens-v4/interorigens-3d.html) ·
[Gráfico comparativo](analise-interorigens-v4/comparacao-interorigens.png).

## Protocolo

Os eixos são região ERB da origem-âncora, intervalo entre duas emissões
sucessivas dessa origem, e defasagem (tempo do destino menos tempo da âncora)
entre emissões de origens distintas. Preservam-se intervalos e defasagens
dos eventos V18; binagem do observador: 1 faixa, 0,1 ms, 0,025 ms;
até 40 ms no intervalo e ±1 ms na defasagem.

Para viabilizar análise sem enumerar bilhões de pares, os candidatos são
uma amostra determinística, definida antes de utilizar rótulos de nota:
pontos adjacentes na ordem dos limiares na mesma faixa/orelha; faixas ±1,
±4, ±12, ±24, ambas as orelhas, com índice relativo de limiar semelhante;
e o par de índice/faixa equivalente da outra orelha do ensaio anterior.
Pareamento temporal mútuo mais próximo, dentro de ±1 ms. O índice relativo
não implica correspondência anatômica nem causal. O conjunto de candidatos
não esgota todas as relações possíveis. O sinal da defasagem mista é relativo
à origem-âncora, enquanto o controle original usa direita menos esquerda;
essa diferença de convenção também pode afetar a comparação. A identidade
de suporte por voxel é a família faixa/índice nas duas orelhas, preservando
a definição anterior, não sucessivos disparos do mesmo ponto.

As comparações envolvem janelas acústicas nominais observacionais, não
conteúdos identificados pelo Sdom. No modo misto, uma incidência-âncora
pode participar de várias relações, por isso a contagem de relações
dirigidas é maior que a contagem de incidências.

## Resultados

- 20.744.175 incidências V18; o controle reproduziu a matriz anterior.
- 7.216.490 âncoras no cubo original.
- 20.540.474 âncoras distintas no cubo misto (99,02% das incidências
  V18), 132.289.425 relações dirigidas testadas.
- 339 volumes no método de densidade e máximos locais, versus 166 no
  cubo original. Ambos são condicionais à resolução, critérios e amostra.
- 594.078 voxels ocupados nas nove janelas nominais; 371.182 em pelo
  menos duas janelas; 22.449 em todas as nove.

| Tipo de relação | Mesma altura | Diferentes | Diferença (p.p.) | Âncoras distintas |
|---|---:|---:|---:|---:|
| Binaural original | 25,29% | 17,25% | +8,04 | 7.216.490 |
| Intra-aural, mesma faixa | 39,02% | 38,62% | +0,40 | 19.388.892 |
| Intra-aural, faixas distintas | 42,52% | 34,64% | +7,89 | 18.851.138 |
| Interaural, faixas distintas | 42,69% | 33,51% | +9,17 | 18.310.572 |
| Misto | 45,09% | 38,07% | +7,02 | 20.540.474 |
| Misto limitado às âncoras do controle original | 38,60% | 30,19% | +8,41 | 7.216.490 |

## Interpretação e limites

As relações de diferentes regiões revelam padrões compartilhados e
distintivos que o pareamento binaural por mesma região/índice não abrange.
Na mesma amostra de âncoras houve aumento de compartilhamento e diferença
média semelhante. Os vizinhos de mesma faixa/orelha compartilharam muito,
mas quase não separaram as alturas.

Não se conclui que todas as relações estejam igualmente disponíveis
anatomicamente, que os volumes sejam Uints, ou que maior densidade
necessariamente indique significado, abstração ou generalização autônoma.
As relações múltiplas, a identidade dos destinos, a escolha de candidatos,
a orientação do atraso, a história de reserva e diferenças de duração
precisam ser controladas em futuros ensaios. O teste é uma indicação
de plausibilidade e não deve virar um mecanismo de pareamento instalado
a priori no Sdom.
