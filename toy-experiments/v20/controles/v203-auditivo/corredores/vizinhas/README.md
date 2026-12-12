# V20 — crescimento no eixo curvo com ocupação compartilhada

Bancada com as faixas vizinhas 22 e 23 em ambas as orelhas, usando os pontos e o primeiro instante positivo da transdução do áudio integral. Dentro de cada lado, as duas faixas compartilham o índice espacial e cada passo é testado contra segmentos já crescidos de ambas, não só pontas. O primeiro contato local invalida a proposta, não remove o trecho antigo. A auditoria retrospectiva também mede penetração interfaixas. Na região em que os envelopes ainda se sobrepõem, a exclusão entre faixas não é opcional.

O eixo de cada faixa é o do atlas de referência. O contorno é instrumental: do raio necessário para conter todos os pontos de origem até 35 µm no ponto 14 do eixo (primeira seção do tronco do feixe). O teste valida segmentos contra o contorno inclusive nas quebras do eixo poligonal. Distância maior que a de proteção não é uma afirmação biológica. O passo é um limite espacial por atualização; o deslocamento e o tempo medidos podem diferir de velocidade constante em linha reta. O diâmetro usado no teste é 2 µm, não parâmetro concluído. Quando esgota o orçamento de tentativas sem crescimento, a Upro para onde está; não é considerada poda nem chegada.

Com passo de até 10 µm, todos os 849 nascimentos E e 839 D passam pelo corte intermediário 3. No corte 14, passam 728 E e 711 D. Nenhum par se sobrepõe nos trajetos registrados, mas houve 7.311 propostas rejeitadas E e 8.137 D cujo primeiro impedimento era um segmento da outra faixa. São propostas, não contagens de Upros ou interações únicas. Aproximar-se da região de feixe introduz competição detectável; auditar uma faixa sozinha esconderia isso.

Esta bancada tem só duas faixas por lado, não comprova o feixe integral e não avalia Uints. Não atualizar replay nem o aspecto das Cpros com essas contagens. O horizonte deve ser explícito: cortes 3 e 14 **não são a boca da Cpro**. A opção `-1` percorre até o plano final da faixa.

```sh
DIR=toy-experiments/v20/controles/v203-auditivo/corredores/vizinhas
node "$DIR/atlas-origens.mjs" bancada-v20 /caminho/primeiras-incidencias.json.gz > /tmp/atlas-origens.json
node "$DIR/vizinhas.mjs" /tmp/atlas-origens.json /tmp/registro-E.json 0 14 22,23 10
node "$DIR/vizinhas.mjs" /tmp/atlas-origens.json /tmp/registro-D.json 1 14 22,23 10
node "$DIR/verificar-vizinhas.mjs" /tmp/atlas-origens.json /tmp/registro-E.json /tmp/registro-D.json
```

## Passagem de ponta a ponta, nas mesmas duas faixas por lado

Com horizonte `-1` e passo instrumental máximo de 20 µm, a auditoria confirmou
671 de 849 passagens E (335 faixa 22; 336 faixa 23) e 669 de 839 D
(328 faixa 22; 341 faixa 23). Nenhum segmento penetrou outro. O verificador
confirmou nascimentos, passo de crescimento e travessia na abertura real.
Os 178 E e 170 D que não chegaram ficaram nas suas últimas posições.
Os resultados de 10/20 µm não são diretamente comparáveis: variaram tanto
o horizonte quanto a discretização; a sensibilidade ao passo precisa de
uma comparação com horizonte fixo. Há ~3,7 milhões de pontos de trajetória
só nessas quatro faixas; um ensaio com todas precisa testar representação
compacta e consumo de memória, mantendo origem e relógio e sem interpolar
movimentos que não aconteceram.
