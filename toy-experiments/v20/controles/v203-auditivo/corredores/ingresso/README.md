# V20 — ingresso 3D com exclusão local, bancada isolada

Controle geométrico em uma faixa densa por lado (23), com primeiro evento positivo determinístico do mesmo áudio utilizado no piloto. Não é uma nova geometria da interface nem uma rodada da PCRT. Mantém a posição 3D da origem de cada Upro e o instante do primeiro evento. O eixo X da bancada usa o sentido de avanço de cada lado e o primeiro ponto comum antigo como referência.

O corredor instrumental é reto, com a seção de 35 µm de raio depois de 350 µm de estreitamento progressivo, medidos desde a origem mais avançada. A abertura inicial foi escolhida para conter as origens, sem pretensão de reproduzir o atlas no restante do feixe. Crescem trechos de até 3 µm por passo, a cada 0,15 ms (limite de 20 mm/s, não velocidade real constante de cada ponta). Os diâmetros de 2 µm e o orçamento finito de tentativas são parâmetros de bancada, não leis do modelo.

Cada ponta tenta avançar de acordo com a orientação e o contorno da sua vizinhança. Se a próxima extensão violar a separação física de um segmento já crescido, tenta pequenos desvios tridimensionais. Se não houver passo aceito após 20 tentativas consecutivas, fica parada no último ponto, não é podada e não é empurrada para a saída. A ordem dos eventos usa o relógio, com desempate por posição, não um ID. Não há filopódios, destinos escolhidos, pulsos sintéticos, teleporte nem Uints.

Na configuração de 350 µm: nascimentos 425 E / 419 D; travessias 345 E / 345 D; 80 E / 74 D ficaram bloqueadas. A auditoria posterior contra segmentos de outras Upros achou zero penetrações. As primeiras travessias ocorreram aos 0,252 s; as últimas aos 37,305 s E e 7,505 s D, por origens ativadas mais tarde no áudio. O teste do registro compara todos os nascimentos ao evento real, comprova segmentos incrementais e contabiliza passagens sem reescrever o caminho.

**Ainda não validado:** crescimento ao longo do corredor curvo inteiro no atlas, conflitos entre faixas (o funil instrumental de uma faixa pode invadir espaço vizinho), recrutamento integral e acesso a Ustrs. Não interpretar 345 como contagem de saídas da Cpro real, nem desenhar estes segmentos como se fossem a rodada oficial.

```sh
DIR=toy-experiments/v20/controles/v203-auditivo/corredores/ingresso
node "$DIR/teste-ingresso.mjs"
node "$DIR/ingresso.mjs" /tmp/entradas.json /tmp/registros.json 350 23
node "$DIR/verificar-registro.mjs" /tmp/entradas.json /tmp/registros.json
```

O arquivo `entradas.json` é obtido pelo extrator ao lado, em `primeiro-contato`. Os registros completos ficam fora do Git.
