# V20 — primeiro conflito de crescimento no traçado legado

Teste diagnóstico do **primeiro trecho**, não uma rodada da PCRT nem uma nova regra. As origens e os tempos vêm da primeira incidência positiva de cada posição do mesmo áudio em cada orelha. Cada trecho nasce na posição 3D da origem, cresce até o primeiro ponto comum do eixo legado à velocidade instrumental original de 20 mm/s e fica no lugar. Nenhum trecho é desenhado na interface. Diâmetro de 2 µm para este controle, não parâmetro biológico.

A primeira interferência entre partes já percorridas é obtida pela distância mínima entre dois segmentos radiais truncados pelo comprimento crescido em cada instante. Essa medida é monótona enquanto os segmentos persistem; por isso a busca por bisseção pode certificar a primeira interferência sem depender da taxa de quadros. Os testes analíticos cobrem cones a 90° e 180°, nascimento já em contato, contato com um trecho que já chegou ao eixo e uma origem isolada.

**Resultado:** 114 das 125 faixas com múltiplas origens já interferem antes mesmo de a primeira Upro chegar ao ponto de junção da sua Cpro. Na faixa mais cheia (425 origens à esquerda), a primeira interferência está a ~32 µm do ponto comum, 1,61 ms antes de qualquer chegada ao eixo, aos 238,45 ms após o início da gravação. Em seguida, o próprio eixo torna a sobreposição inevitável no traçado testado. O resultado verifica colisão tridimensional; não procura qual Upro ganharia, não aplica um desvio e não contabiliza Upros fisicamente aptas para sair.

**Consequência:** a separação precisa começar antes de alcançar a linha comum. Não adianta criar espaço só na ponta na hora de desenhar. O próximo controle precisa substituir o ingresso centralizado por passo incremental com exclusão local de volume, sem atribuir destinos e sem congelar trajetórias até o final do som. Verificar os segmentos já aceitos, não só a distância entre pontas.

## Reproduzir

Com Node e Python/NumPy, a partir da raiz do repositório:

```sh
DIR=toy-experiments/v20/controles/v203-auditivo/corredores/primeiro-contato
node "$DIR/entradas.mjs" bancada-v20 /caminho/primeiras-incidencias.json.gz > /tmp/entradas.json
python "$DIR/teste-primeiro-contato.py"
python "$DIR/primeiro-contato.py" /tmp/entradas.json
```
