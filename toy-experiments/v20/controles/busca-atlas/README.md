# V20 · Busca antes da primeira pista no atlas 3D

**Ensaio instrumental pós-Cpro, não a campanha oficial.** Mesmo atlas da interface, as duas populações reais do sorteio do SDOM (213.000 Ustrs), seis pontos V18 por orelha, 907 incidências por lado do trecho de **0,800 s do Rondó alla turca**. Não instalar Uints, fontes de ITS, destinos, conexões ou geradores de pistas. Os mesmos horários nativos são usados nas duas orelhas. O ensaio **não testa integração binaural**.

## Protocolo

1. Partir com o trecho interno da Cpro já constituído. Em cada Upro, a primeira incidência precisa cruzar o comprimento real do corredor antes de a ponta avançar. A aproximação avança a **6,25 µm/min**, sem depender da recorrência de incidências. O eixo de entrada de cada lado é fixo e só vale para esta bancada. Troca para **0,8 µm/min** na interseção desse eixo com a superfície do núcleo. Tempos simulados de chegada à superfície: **43,58–44,87 min**.
2. Durante a apresentação inicial, inclusive considerando a breve extensão da ponta, a menor distância até um possível campo nos sensores era de pelo menos **172,2 µm**. A nenhuma Ustr chegaria glutamato nesse intervalo, portanto não há constituição nem ITS. Depois de expirar o último campo, não há novas incidências na travessia silenciosa. O intervalo inativo para o campo é avançado analiticamente, sem inventar depósitos. A extensão física durante esse intervalo usa distância, velocidade e limite; não é aceleração da condução.
3. Comparar o silêncio com uma **reapresentação aos 50 min simulados**, mesma entrada. Comparar limites de 0, 0,5, 1, 2 e 4 µm ou sem limite, todos a partir da superfície do núcleo. Zero é controle: a ponta pode começar a perceber campo, mas não avança antes da primeira pista. As distâncias são da enumeração do controle anterior, não calibração neurobiológica.
4. Durante a reapresentação, cada incidência chega à ponta depois do atraso dado pelo **comprimento já formado**, e pode liberar glutamato ali. Ustr detecta, fecha episódio; sem resposta local e com espaço pode criar Uint. A nova Uint responde apenas se seu sensor detectar glutamato, e então pode liberar ITS. Para retomar depois de esgotar a busca, a Upro deve detectar **ITS** acima do limiar local no próprio corpo da ponta ou em seus pontos de amostragem no raio do controle. Glutamato próprio não vale como pista de uma Uint. Mesmo depois da primeira pista, o ensaio observa por menos de 1 s e por isso **não testa a segunda pausa por perda de pista**. Não executa Tiamat, expansão de Ustr ou aceite por marcas.

## Resultados

| Distância máxima de busca local | Reapresentação | Upros que detectaram ITS e voltaram a avançar | Uints nascidas |
| --- | --- | ---: | ---: |
| 0,5 µm | Não | 0/12 | 0 |
| 0 µm | Sim | 11/12 | 11 |
| 0,5 µm | Sim | 11/12 | 11 |
| 1 µm | Sim | 12/12 | 12 |
| 2 µm | Sim | 12/12 | 13 |
| 4 µm | Sim | 12/12 | 13 |
| Sem limite | Sim | 12/12 detectaram ITS, mas já estavam avançando | 14 |

Cada cenário com reapresentação liberou **1.814** novos depósitos de glutamato; no cenário sem reapresentação, nenhum depósito novo no intervalo observado depois da aproximação. A ponta D/faixa 28/ponto 60 ficou sem detectar ITS nos limites de 0 e 0,5 µm. Nos demais limites, os 12 voltaram a avançar. **Detectar ITS não é aceite, nem conexão funcional.** A contagem de Uints, mesmo igual, não implica que nasceram nas mesmas posições. [Coordenadas, horários, contagens e pontas](./resultados.json).

**Leitura:** o avanço contínuo permitiu a aproximação sem novas incidências, mas o silêncio não produziu um campo novo. Uma reapresentação curta depois da aproximação produziu glutamato perto das Ustrs e abriu episódios que constituíram Uints. Neste recorte, 1 µm recuperou a última ponta, mas não se deve fixar esse limite pelo número de nascimentos ou por uma amostra de um trecho, uma geometria de entrada e uma semente. O controle de 0 µm já funcionou em 11 de 12, mostrando que não se pode confundir tamanho do orçamento com necessidade universal de busca espacial. Antes de adotar um valor, uma próxima comparação é mudar a semente e deslocar o momento da reapresentação sem otimizar a taxa de nascimentos.

## Reprodução

Com Python, NumPy, SciPy e Node (usar ESM para os módulos do atlas), checkout desta branch de bancada e checkout oficial no commit `ac278d283b47621b8c96725ba8437dd2881caa0b`:

```sh
v=toy-experiments/v20
o=/caminho/absoluto/checkout-oficial
e="$o/$v/controles/crescimento-atlas/entrada.json"
node --experimental-default-type=module "$v/controles/formacao-pos-cpro/nativo.mjs"   "$o/bancada-v20" "$e" > /tmp/geometria-busca-atlas.json
OPENBLAS_NUM_THREADS=1 python "$v/controles/busca-atlas/rodar.py" "$v/simulacao"   /tmp/geometria-busca-atlas.json "$e" "$o/bancada-v20/mapa-sdom.json" /tmp/resultados-busca-atlas.json
```

O JSON versionado é o resultado reformatado de forma compacta. Os SHA-256 do estímulo e do atlas são conferidos pelo programa. As velocidades vêm da [decisão de tempos constitutivos](../../TEMPOS-CONSTITUTIVOS-NB.md); detector e relógios de glutamato/ITS são os do [controle pós-Cpro](../formacao-pos-cpro/README.md). As aproximações de implementação não fundamentam velocidades, limiares ou janelas biológicas.
