# V20 — controle geométrico de exclusão transversal

Uma etapa intermediária da auditoria, não um ensaio acústico da PCRT. O objetivo é saber se o gargalo na saída de uma Cpro é separável por interações locais antes de implementar trajetórias ou desenhar os feixes.

A partir do mesmo atlas e das primeiras incidências da transdução integral, extraímos o plano perpendicular ao último trecho de cada Cpro. Como preparação do controle, projetamos os pontos de origem no plano, centralizamos e contraímos a projeção se ultrapassa o contorno. Não há correspondência predeterminada com destinos. Testamos as três faixas com mais origens em cada lado (417–425 origens), como se todas já ocupassem simultaneamente a seção de raio 35 µm. Em cada iteração, só pares a menos de um diâmetro mais 0,01 µm exercem separação; o contorno impede saídas laterais. Cada passo é simultâneo. O diâmetro é instrumental, não afirmação neurobiológica.

| Diâmetro instrumental | Resultado em até 1.000 iterações |
| --- | --- |
| 2,0 µm | Zero penetrações e zero saídas do contorno nos seis casos; menor separação entre centros de 2,0087 µm. |
| 2,6 µm | Restaram 27–134 pares em penetração por seção; não é prova de impossibilidade. |
| 3,6 µm | Restaram 1.146–1.176 pares em penetração; o limite superior por área (378) já é menor que as contagens testadas. |

A próxima validação é em 3D: nascer no tempo da primeira incidência, verificar o avanço e o afastamento local dos segmentos à medida que ocupam o corredor e registrar cada passagem real pela abertura. Uma seção viável não garante que existam trajetórias sem interpenetração da origem até ela. A projeção e a saída relaxada acima não são trajetórias, nem devem ser renderizadas como se tivessem sido percorridas. A análise nada diz sobre presença de Uints, convergência, ou durações de crescimento.

## Reproduzir

Com Node e Python (NumPy e SciPy), a partir da raiz do repositório:

```sh
DIR=toy-experiments/v20/controles/v203-auditivo/corredores
node "$DIR/secoes-origens.mjs" bancada-v20 /caminho/primeiras-incidencias.json.gz > /tmp/secoes-origens.json
python "$DIR/exclusao-local.py" /tmp/secoes-origens.json
```

O arquivo de entrada é produzido pela transdução integral com `--primeiras-incidencias` e o áudio original. Consulte auditoria anterior para as contagens. Nenhuma alteração no replay ou na versão publicada.
