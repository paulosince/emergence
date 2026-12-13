# EMERGENCE V20: desfasciculação visual do feixe

**Decisão aprovada em 13/12/2026 às 14h27 (São Paulo):** 4–4–4 até as Cpros; 7–8–8 dentro de cada Cpro. São no máximo seis níveis de divisão, com no máximo quatro saídas na primeira junção do feixe. Esses números limitam as saídas visíveis de um invólucro. Não limitam nascimentos, crescimento, conexões nem ramos de uma Upro.

## Nome

Em neurobiologia, **fasciculação** é o agrupamento de axônios num fascículo; **desfasciculação** é o afastamento de axônios que vinham juntos. Para o desenho do EMERGENCE, usaremos **desfasciculação visual** para o processo e **subfeixe** ou **invólucro** para cada agrupamento resultante. Usaremos **junção côncava** (corneta) para a transição geométrica e **ramo** para uma extensão da mesma unidade, como no Tiamat.

O critério é simples: se dois elementos já existiam e só deixam de compartilhar um invólucro, é **desfasciculação**. Se uma unidade emite uma nova extensão própria, é **ramificação**. Um feixe ou invólucro não dispara, não conduz, não é uma Upro e não é mielina.

## Dois andares, com a Cpro como fronteira

| Trecho | Máximo de filhos por nível | Capacidade acumulada |
| --- | --- | --- |
| Bulbo até as Cpros | 4 / 4 / 4 | 4 / 16 / 64 |
| Dentro de **cada** Cpro, até as Upros | 7 / 8 / 8 | 7 / 56 / 448 |

As **448** são vagas do desenho, não o total de Upros da faixa. A tabela de capacidade da V18 vale para cada faixa: de 199 a 445 posições possíveis. A faixa de 730,6 Hz tem 445; as 64 somam 21.731 por cóclea. O replay só desenha o que o traço registrou. Nem uma posição possível nem a primeira incidência positiva, sozinha, conta como nascimento ou saída.

## Como montar e mostrar

1. **Ler o traço, não o contador.** Entrada do planejador: lado, faixa, posição de origem, âncora fixa em milímetros, tempo de constituição e, se houve, tempo real de saída. Manter a chave de cada Upro para auditoria; uma Upro com ramos continua sendo uma única Upro.
2. **Separar primeiro por cóclea e faixa.** Formar um nó Cpro para cada faixa com Upros constituídas. Agrupar apenas Cpros para desenhar a saída do bulbo. Dentro de cada Cpro, agrupam-se apenas suas próprias Upros. Nunca misturar faixas por conveniência geométrica.
3. **Construir a árvore uma vez por registro.** Ordenar por proximidade espacial, dividindo pela maior extensão transversal das âncoras. Em cada nível, manter partições contíguas e equilibradas. Se há (N) folhas e os níveis seguintes comportam (R) folhas por filho, abrir pelo menos (lceil N/R
ceil) filhos; nunca passar do teto daquele nível. Havendo folga, preferir conservar pares ou grupos que ainda possam se separar: seis Cpros dão três duplas, com junções em lugares diferentes. Se só resta um elemento, parar de subdividir. Não preencher vagas sobrando nem redistribuir ao dar play, pausar ou recuar.
4. **Revelar pelo relógio registrado.** Sem saída física registrada, não aparece uma ponta externa. Quando houver só um caminho ativo numa junção, desenhar continuação, não uma forquilha vazia. Manter os endereços visuais estáveis quando outras folhas aparecerem; eles não entram no cálculo de formação, condução ou guiamento.
5. **Separar antes de alargar.** O leque começa oculto no volume pai. As bases afloram em zonas distintas, escalonadas no espaço, sem sobreposição nem desenho simétrico obrigatório. Cada corneta começa na própria superfície do pai, com vértices e normais compartilhados; o filho axial pode continuar a última seção do pai, sem deixar um toco além da junção. Não criar anéis, cortes bruscos de brilho ou ramos extras para completar a silhueta. Manter o ciano bioluminescente e a Upro distal fina. Nas Uints, repetir a transição côncava onde houver extensão registrada, conservando a forma do corpo.

## Critérios de aceite

- **Inventário:** toda folha está uma vez na árvore, na Cpro e cóclea corretas. Sem folhas a mais, sumidas ou deslocadas. Cobrir o caso de 64 Cpros e o de uma faixa cheia com 445 Upros.
- **Relógio:** nenhuma extensão antes do evento gravado; recuar recompõe o mesmo estado. Layout, níveis de detalhe e câmera não alteram os dados.
- **Geometria:** conferir no zoom e ao girar a câmera que as bases não se sobrepõem, as cornetas não têm aro aparente e nenhuma junção deixa ponta cega. A auditoria da árvore não substitui essa verificação da malha.
- **Legibilidade e desempenho:** à distância, mostrar os invólucros comuns; aumentar detalhe na aproximação sem sumir com registros. Renderizar menos geometria distante, não desfocar a tela inteira para tentar ganhar desempenho. Comparar o tempo de quadro antes de atribuir ganho.
- **Escopo:** a V20.3 histórica mantém seis trajetórias por lado, uma por Cpro naquele traço. O planejador aceita múltiplas Upros por faixa; o novo replay deve ligá-lo ao traço integral, sem fabricar saídas no histórico. A especificação e os testes de capacidade não são uma nova bancada ou evidência de mecanismo biológico.

## Referências neurobiológicas primárias

- [Wolman et al. (2007), interação axônio–axônio no peixe-zebra](https://pmc.ncbi.nlm.nih.gov/articles/PMC6672970/): observação in vivo de axônios agrupando-se e deixando o trajeto compartilhado. Sustenta a distinção entre fasciculação e desfasciculação, não os tetos 4–4–4 ou 7–8–8.
- [Lu et al. (2014), bifurcação auditiva em camundongo](https://pmc.ncbi.nlm.nih.gov/articles/PMC4256264/): acompanha a bifurcação de um mesmo axônio do gânglio espiral e a distingue da formação de colaterais. É o contraste com a separação de um feixe de unidades já existentes.

**Código de referência:** [planejador](visual/desfasciculacao.mjs) e [testes](visual/desfasciculacao.test.mjs).
