# V20.3 · Piloto auditivo integrado

Um ensaio instrumental, não a campanha oficial nem demonstração de reúso.
A V20.2 sintética permanece intacta. Em **Ajustes → Versão → V20.3**, a cena
compartilhada do atlas lê o registro; **Estímulos** permite comparar com o braço
que retira o guiamento por Ustr. Ambos mantêm o mesmo ITS, entradas, relógio,
geometria, sementes, aceites e duração. Não se cria uma Uint para cada Upro,
não se preinstala ligação cruzada e não se usa ID de parceiro para guiamento.

## Protocolo

- Uma apresentação de 60 s do Rondó já usado no piloto de sala, com fade de
  57–60 s, ouvinte mais perto da caixa esquerda e 0,1 s de cauda acústica.
  Os dois traços de microfone correspondem ao estéreo do replay (WAV
  regenerado com SHA-256 idêntico ao do piloto preservado). A transdução V18
  é contínua e amostra seis pontos pré-declarados por cóclea, **não** toda a
  população coclear. Em cada lado, nos primeiros 250 ms, verificou-se
  igualdade de tempo e magnitude com esses mesmos pontos na borda integral.
  Os eventos nativos mantêm lado, faixa, ponto, tempo e magnitude.
- Geometria do piloto: os eixos de Cpro do atlas servem de corredor **apenas
  nesta implementação**. São aproximações instrumentais, não previsão
  anatômica, alvo Uint ou mapa de frequência imposto aos somas. Crescimento
  dentro da Cpro acelerado, não instantâneo. Depois, 6,25 µm/min até o limite
  lateral do núcleo e 0,8 µm/min no trecho local. O estado de entrada no
  minuto 50 é avaliado na posição efetivamente alcançada; não exige 1 µm
  de penetração uniforme. O intervalo anterior é calculado analiticamente
  por trecho, não por uma transição instantânea no visualizador.
- Controle de maturação instrumental: depois do fim das incidências
  sonoras, as mesmas três rajadas sorteadas por origem do piloto
  anterior percorrem as Upros (108 incidências, a partir do minuto 50).
  Não há reapresentação musical. Essas rajadas **não** surgem de um
  gerador endógeno validado e são iguais nos dois braços.
- Campo local de suporte finito, com decaimento. A Ustr usa observações
  em suas pontas; na ausência de resposta, pode constituir Uint no mesmo
  episódio, respeitando o espaço. O guiamento experimental retransmite
  intensidade escalar via territórios em contato, por passos, com perda.
  Não é onda de Ca²⁺ medida nem modelo biológico de astrócito.
- Aceite: só depois do contato geométrico, lendo as marcas dos dois
  participantes (próprias liberações, ordem Uint → Upro, compatibilidade
  temporal dada por validade; sem uma tolerância de diferença adicional).
  As marcas antigas expiram. O registro distingue contato, recusa, aceite
  e chegada pela ligação; não mede disparo ou estabilidade da Uint.
- Sem poda, sem meta de disparos, sem filopódios constitutivos e sem
  expandir população de Ustrs neste piloto. A geometria local desta
  implementação não prova ausência de colisão entre hastes inteiras.

## Resultado

| Medida | Guiamento ligado | Sem guiamento de Ustr |
|---|---:|---:|
| Incidências V18: esquerda / direita | 65.662 / 65.595 | 65.662 / 65.595 |
| Upros constituídas: esquerda / direita | 6 / 6 | 6 / 6 |
| Uints constituídas: esquerda / direita | 2 / 1 | 2 / 1 |
| Pontas que detectaram ITS | 3 | 3 |
| Contatos / aceites / chegadas à Uint | 0 / 0 / 0 | 0 / 0 / 0 |

Os términos chegaram à entrada dos núcleos entre 44,59 e 49,70 minutos.
Na janela local de 2,2 s, o limite de deslocamento foi 0,029 µm. A menor
distância amostrada entre ponta e superfície madura foi 3,90 µm, nos dois
braços. Mesmo seguir em linha reta a partir dessa distância a 0,8 µm/min
levaria quase cinco minutos. A diferença entre as posições finais dos
braços foi menor que 0,00002 µm nesta execução. Isso não estima eficácia
do guiamento e não demonstra recusa ou falha de aceite. Para medir
alcance, o próximo protocolo precisa de um horizonte local compatível
com a distância e de uma regra pré-declarada para renovar pistas ou medir
seu decaimento ao longo desse percurso; não de acelerar a animação ou
forçar o contato.

Na cena, áudio em velocidade normal, espera comprimida e nascimentos
visualmente desacelerados; o mesmo relógio mapeia trajetórias e campos.
Não se acrescentam rotas nem conexões que não foram registradas.
Ustr e Uint são unidades funcionais de uma arquitetura agnóstica de
substrato, não astrócitos e neurônios biológicos.

## Reprodução

Python 3.12, NumPy, SciPy, Numba e ffmpeg; Node com ES modules. Use caminhos
absolutos e um diretório de saída limpo. O áudio de entrada é a renderização
integral de Mozart do ensaio anterior (SHA-256
`afdf19832320787593789dbe9f512f715be5be01b6bce95a4cf29c4a943c0e12`).

```sh
ROOT=/caminho/do/emergence
D="$ROOT/toy-experiments/v20/controles/v203-auditivo"
H="$ROOT/toy-experiments/v20/controles"
WEB="$ROOT/bancada-v20"
python "$H/sala-minuto/entrada.py" "$ROOT/toy-experiments/v18/borda" "$MOZART" "$H/crescimento-atlas/entrada.json"
node "$D/geometria.mjs" "$WEB" sala.json > geometria.json
python "$D/rodar.py" "$D" geometria.json sala.json "$WEB/mapa-sdom.json" com.json origem
python "$D/rodar.py" "$D" geometria.json sala.json "$WEB/mapa-sdom.json" sem.json origem --sem-guia
python "$D/empacotar.py" com.json sem.json "$DESTINO"
```
