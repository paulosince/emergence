# V20: ocupação do feixe e janela causal
Auditoria das 36.983 origens com incidência positiva no minuto de Mozart, derivadas da transdução integral. Não há simulação de constituição nem alteração da interface.

## Ocupação: o problema aparece no corredor, não na escala das origens
- Menor distância entre origens ativas: 17,416 µm à esquerda e 17,370 µm à direita no atlas atual. Nenhuma vizinha dentro de 3,6 µm.
- A geometria legada funde a trajetória de todos os pontos ao mesmo eixo por faixa. O máximo seria 425 (esq.) e 420 (dir.) no mesmo lugar, embora estejam separados ao nascer. Isso não é a fasciculação de unidades distintas.
- Controle geométrico: em um círculo de raio nominal de 35 µm cabem 1.039 discos de diâmetro 2 µm, numa construção explícita sem sobreposição; 475 cabem no raio de 24 µm. Já com diâmetro 3,6 µm e raio 35 µm, nem a área, independentemente do arranjo, comporta 425 discos (limite pela área: 378; construção: 313). São cenários de sensibilidade, não medidas anatômicas ou parâmetros eleitos da PCRT. O diâmetro de referência da legenda não é automaticamente uma colisão física; não se deve reaproveitar a espessura realçada no replay.
- Em 2.049 seções transversais uniformes por lado, no trecho em que todos os 64 eixos já existem, a menor distância no plano entre eixos de Cpro foi 96,49 µm; nenhuma ficou abaixo dos 70 µm (dois raios nominais). Isso não certifica ausência de colisões individuais em 3D na saída da cóclea.

## Relógio: desacelerar ou acelerar o replay não muda a causalidade
- Conservando distâncias e velocidades instrumentais da V20.3, mesmo no caso sem colisão, as saídas do corredor ocorreriam entre 2,01 e 58,87 s. A primeira chegada ao limite do núcleo ocorreria só após 40,20 minutos simulados. O menor atraso em relação ao pulso acústico mais tardio no limite é 39,19 minutos.
- Cota separada, permissiva, para qualquer sensoriamento: qualquer ponta precisa chegar ao plano lateral do núcleo menos 0,06 mm de alcance da Ustr e 0,04 mm de dispersão. Mesmo ignorando a separação transversal e supondo um pulso no fim do áudio, a primeira ponta só poderia estar ao alcance de qualquer sensor **mais de 23 minutos após** o último pulso acústico possível, nas regras da V20.3. O pulso não fica reservando energia na ponta para ser liberado depois. Essa cota não substitui a medição das Uints, mas mostra por que só corrigir a quantidade não é suficiente para obter nascimento acústico no mesmo minuto.
- Livre para reproduzir um controle negativo sem atividade nova. Não atribuir ao áudio Uints que dependeriam de um segundo mecanismo; não criar pulsos no minuto 50, nem deslocar condições depois de ver o resultado.

## Inspiração NB, não regras importadas
- [Scheffel et al. (2020), Fig. 6](https://doi.org/10.1016/j.neuroscience.2020.08.029): marcação genética em camundongo mostra feixes centrais no núcleo coclear em E17,5 e desfasciculação/terminais em P0. É evidência de feixes de axônios distintos, não de tubos previamente vazios, alvos atribuídos, ou da regra local que fez cada axônio crescer.
- [Druckenbrod et al. (2020)](https://www.nature.com/articles/s41467-020-19521-2): imagens de processos **periféricos** na cóclea embrionária de camundongo mostram contato com precursores gliais e outros neuritos; pioneiros em contato com precursores cresciam de modo mais dirigido. Inspira testar uma pista de vizinhança sem endereço, em controle separado. Não prova que o mesmo mecanismo atua no trecho central ou que a Ustr seleciona parceiros.
- [Tritsch et al. (2007)](https://www.nature.com/articles/nature06233): no rato pré-auditivo, células de suporte cocleares iniciam rajadas sincronizadas em células ciliadas vizinhas e em neurônios auditivos; a atividade diminui após o início da audição. Se o protocolo ganhar um braço constitutivo, uma atividade local na Utrd, separada do estímulo acústico e não disparada pela chegada da Upro ao núcleo, é hipótese testável. Não equivale às rajadas sorteadas da V20.3 e alteraria a interpretação científica.
- Próximo controle geométrico: testar pistas locais e exclusão mútua, em múltiplos, com as origens e relógio já auditados. Medir separadamente quantas começam a crescer e quantas atravessam. Sem preencher saídas para dar a aparência desejada.

```sh
python ocupacao.py "$DESTINO/primeiras-incidencias.json.gz" "$WEB/v19-origens.bin" ocupacao.json
node secoes.mjs "$WEB"
node janela.mjs "$WEB" "$DESTINO/primeiras-incidencias.json.gz"
```
