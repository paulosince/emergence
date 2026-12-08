# V20 · Avanço pós-Cpro e constituição local de Uint

**Bancada instrumental, não rodada binaural oficial nem replay da interface.** A aproximação usa a geometria compartilhada do atlas e as duas populações iniciais, 213.000 Ustrs em um estado. A entrada são 907 incidências V18 por orelha (0,800 s de *Rondó alla turca*, seis pontos por lado, canais sincronizados). A Cpro já está formada no início desta bancada: não se reivindica ter simulado o trecho acelerado na própria apresentação. A condução parte da origem e usa o comprimento real até cada ponta, sem comprimir seu atraso.

| Condição | Observado |
| --- | --- |
| Pontas na saída real de suas Cpros, pulso em sino de 20 ms, teto de 6,25 µm/min | 12 Upros avançaram 0,0848–0,0853 µm, houve 1.814 liberações; zero detecções de Ustr e zero Uints. A superfície do núcleo estava a 272,4–280,4 µm ao longo do eixo de avanço. O menor afastamento inicial até o suporte do campo de um detector, mesmo na direção mais favorável, era 173,1 µm. |
| Controle local com as pontas pré-posicionadas na superfície lateral onde seu eixo de entrada cruza o núcleo, mesma entrada, teto de 0,8 µm/min | 4.879 episódios de sensores Ustr: 4.705 com resposta local, 163 sem posição livre, **11 Uints nasceram** (5 E / 6 D). Não mede aceite, relação formada, transmissão nem disparo. |
| Idêntico controle local sem incidências | Zero liberações, zero episódios e zero Uints. |

Duas execuções repetiram todo o rastro (desconsiderando tempo de parede; ~9 s no computador desta bancada, não medição de VM oficial). [Nascimentos e coordenadas](./nascimentos-controle.json). O índice espacial só enumera sensores potencialmente dentro do alcance; não indica direção de busca, parceiro ou local de criação. A candidata nasce no lado do sensor que percebeu o pico, se não houve resposta no episódio e a posição cabe no núcleo e está desocupada. Fechamentos simultâneos disputando a mesma posição são avaliados pela ordem das coordenadas do corpo/sensor, não pelo ID. Não há expansão de Ustr, captação, poda, Tiamat ou aceite neste controle.

## O que o resultado delimita

O pulso de 20 ms é um parâmetro **instrumental**, não a janela hebbiana nem uma constante do modelo. Usou-se o mesmo orçamento em sino da bancada anterior, com teto explícito de deslocamento por passo; o teto não mantém a ponta em movimento sem pulsos. Os primeiros 40 min no desenho são uma ordem de grandeza para **avanço contínuo**; não são o tempo durante o qual o movimento dura. A menor distância medida até o suporte de um detector, 173,1 µm, exige no mínimo 27,7 min de avanço ativo no teto de 6,25 µm/min. Até a superfície, 43,6–44,9 min por essas 12 rotas se avançassem sem pausa. Mesmo a obra mais longa (3min28s) cobre cerca de 22 µm a essa velocidade, se a atividade não persistir além do som.

Um próximo teste com cauda constitutiva precisa distinguir **o tempo de avanço que uma incidência deixa atrás dela** de **quando volta a haver liberação na ponta**. Depois do último percorrimento e da expiração do campo, avanço residual sozinho não produz novos depósitos. Comparar pulso curto × persistência local explícita, e guardar uma reapresentação breve como condição separada após a aproximação; não renovar glutamato nem as marcas para fabricar chegada. Esses próximos braços não foram executados e não fazem parte deste resultado. A partição entre aproximação e exploração local, decaimento e ritmo da persistência não foram calibrados por estes dados.

## Reprodução

Com este checkout da bancada e uma cópia do [estado da interface](https://github.com/paulosince/emergence/tree/ac278d283b47621b8c96725ba8437dd2881caa0b), Node com ESM, Python, NumPy, SciPy:

```sh
# Na raiz deste checkout (sempre usar caminho absoluto para a pasta JS).
v=toy-experiments/v20
r=$v/controles/formacao-pos-cpro
o=/caminho/checkout-oficial
e=$o/$v/controles/crescimento-atlas/entrada.json
node "$r/nativo.mjs" "$o/bancada-v20" "$e" > /tmp/geometria-pos-cpro.json
OPENBLAS_NUM_THREADS=1 python "$r/ensaio.py" "$v/simulacao" /tmp/geometria-pos-cpro.json \
  "$e" "$o/bancada-v20/mapa-sdom.json" /tmp/rastro-pos-cpro.json
```

Se o checkout não tratar o JS como ESM, passar `--experimental-default-type=module` ao Node. SHA-256 da entrada: `ed5f19739f1b284ed951125c3ba0ccf28b24cdf504c026ab07645a38984bd965`; do atlas: `ef1f123c28bc45263e0538ab96b9e9823efd3ca0639bb2f55ae4c8f06830b5e7`; referência coclear: `d50b1c119996e91dbdf56af8cdd4ae40bf35e0ec7602503c69ccb183a576e7c9`. A curva e os valores de campo são os da [bancada de formação](../formacao-mozart/README.md); as velocidades vêm da [decisão de tempos constitutivos](../../TEMPOS-CONSTITUTIVOS-NB.md), não são estimativas deste controle.
