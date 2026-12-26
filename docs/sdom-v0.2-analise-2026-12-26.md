# Primeira rodada do motor do Sdom · análise de engenharia e científica (26/12/2026)

Rodadas: motor 0.2 (branch `claude/motor-sdom`), as duas orelhas, dois estímulos: as 9 notas da abertura da BWV 565 (síntese de 25/12) e o primeiro minuto da gravação da Tocata e Fuga da V18. Identidade dos arquivos de entrada, do binário e dos configs em `runs/identidade.txt` (SHA-256), fora do repositório. Decisões tomadas sem o Paulo em `docs/decisoes-da-madrugada-2026-12-26.md`.

Cada afirmação diz de que tipo é: **implementado** (está no código), **executado** (rodou), **observado** (está na telemetria) ou **inferido** (leitura minha, a conferir).

## 1. O que rodou

- **Executado.** Primeira audição de cada estímulo, com o crescimento congelado (D-31) quando a memória da máquina ia acabar: 160 s e 167 s de tempo do modelo nas 9 notas (esquerda e direita), 150 s e 141 s na Tocata. O relógio da procura (60 min) não chegou ao fim, e nenhum ramo regrediu.
- **Executado.** Segunda audição da mesma entrada, 24 h + 1 s depois do congelamento, só pelas ligações formadas.
- **Não executado.** A primeira audição completa (60 min de modelo) e qualquer rodada com Upro de saída da Uint (D-21).

## 2. Análise de engenharia

1. **Custo dominado pelo desvio.** (observado) Em cerca de 2,5 minutos de modelo houve de 25 a 27 milhões de encostos por orelha. Entre 79% e 89% do tempo de máquina foi para a conferência de vizinhança e para o desvio. O desvio anda um quantum (100 pm) por vez, e cada passo confere o contato, com conta inteira exata, contra os trechos vizinhos.
2. **Em que a ponta encosta.** (observado) De 79% a 93% dos encostos são em outra Upro, de 4% a 6% em tubos entre Ustrs e de 1% a 16% em Uint que recusou (a parte maior é da Tocata). As pontas chegam juntas às Uints (uma Uint chega a ter 120 ligações) e se encostam umas nas outras na chegada.
3. **O desvio margeia, devagar.** (observado) Pelo menos metade dos episódios tem um encosto só. O maior teve cerca de 20 mil encostos seguidos no mesmo obstáculo. Entre os desvios que livraram, 75% a 77% livraram com ângulo de 15° a 75°. Encosto sem saída em nenhum ângulo: 2% a 4% nas 9 notas e cerca de 15% na Tocata.
4. **Memória.** (observado) Na versão 0.2, cada desvio guardava um trecho novo de um quantum, e a memória de cada rodada crescia perto de 0,1 GB por minuto. Por isso o crescimento foi congelado em 2,5 min. A versão 0.3 emenda o trecho novo no anterior quando os dois estão na mesma reta (a união das duas cápsulas é a cápsula maior). Conferi bit a bit, numa rodada de 75 s de modelo: todos os arquivos iguais menos o de tempos de máquina, com 55% menos trechos e 30% menos tempo.
5. **Exatidão e determinismo.** (implementado) Conferi bit a bit duas acelerações contra a versão sem elas: guardar a vizinhança de cada ponta (deu igual, não acelerou e saiu) e emendar trechos em reta (deu igual, entrou na 0.3). As outras (índice com margem, células de 2 µm, filtros por caixa antes da conta exata) são exatas pela conta, mas não fiz a conferência bit a bit contra a versão sem elas.
6. **Um achado de engenharia que mexe no resultado.** (observado) A ponta recalcula a direção da rota no começo de cada trecho seguro, e o tamanho do trecho sai de uma conta por baixo da distância. Na versão 0.3 troquei essa conta por uma exata, e as trajetórias passam a diferir da 0.2 a partir de uns 74 s de modelo. Nas duas versões nada atravessa e tudo é determinístico, mas isso mostra que "de quanto em quanto a ponta olha a rota" hoje é engenharia, e não regra. Fica para o Paulo decidir se vira regra.
7. **Erros que o teste das 9 notas mostrou e que corrigi.** (implementado) Passo de um quantum que só andava para o lado negativo; entradas que nasciam encostadas em tubos; desvio que fazia passeio aleatório em vez de margear (D-29). Estão no arquivo de decisões.
8. **O que ainda não está em config.** (implementado) As decisões D-28, D-29, D-30 e D-31 estão no código. Precisam virar chaves de configuração na próxima versão.

## 3. Análise científica

### 3.1 A estrutura que cresceu (primeira audição)

- **Observado.** Nas 9 notas, 14.173 pontos (esquerda) e 13.388 (direita) emitiram. As Ustrs criaram 167 e 179 Uints, quase todas no primeiro décimo de segundo, porque quase todos os pontos emitem pela primeira vez no Lá 1 (achado de 25/12). Na Tocata foram 540 e 572 Uints.
- **Observado.** Ligações: 2.310 e 1.696 nas 9 notas, 1.558 e 2.347 na Tocata. Só 36 a 58 Uints por orelha receberam ligação. De 81% a 90% das ligações se formaram perto dos 60 s: são filopódios que tocaram uma Uint logo no começo, e o contato dura um minuto (S-07).
- **Observado.** Cerca de metade das ligações (49% a 55%) tem comprimento zero: a ponta não saiu da placa, porque o filopódio de 3 µm alcançou a Uint. O atraso das ligações vai de 0 a 6 µs.
- **Inferido.** Com atrasos tão menores que a janela de integração da Uint (1 ms, D-18), o caminho que a Upro fez não entra no que a Uint integra nesta rodada. A temporotopologia, se vier, depende de ligações mais longas, ou seja, do crescimento que a rodada não alcançou.
- **Observado.** Nenhuma ponta extravasou o núcleo. Nenhuma foi registrada como inalcançável, porque o relógio da procura não acabou. Foram ajustadas 74 entradas por orelha (D-28).
- **Observado.** Nas 9 notas, 8.147 e 7.643 ramos se dividiram (Tiamat), cada um uma vez.

### 3.2 As 9 notas na segunda audição: o critério da mesma nota

O critério do Paulo: "mesma nota na mesma oitava, com outra duração ou intensidade, tem de chegar à mesma representação; oitavas diferentes podem formar outras". Usei como representação, de duas formas, o conjunto de Uints que disparam em cada nota e a taxa de disparo de cada Uint (disparos por segundo da nota).

1. **Observado.** Quase as mesmas Uints disparam em todas as notas: 31 a 38 (esquerda) e 26 a 33 (direita). Por conjunto, Lá 1 e Lá 3 são iguais nas duas orelhas (Jaccard 1,0); Sol 2 e Sol 5 dão 0,95 e 1,0; Ré 8 e Ré 10, 0,94 e 0,96. Pares de notas diferentes ficam, em média, em 0,91 (esquerda) e 0,83 (direita).
2. **Observado.** Pela taxa de disparo por Uint (cosseno), os três pares da mesma nota ficam em 0,99 nas duas orelhas, e os pares de notas diferentes em 0,93 e 0,90, em média.
3. **Observado, o achado mais interessante.** A semelhança pela taxa cai de forma regular com a distância entre as notas em semitons: correlação de −0,96 (esquerda) e −0,91 (direita). Na esquerda: 0,99 para a mesma nota, 0,97 a dois semitons, 0,94 a quatro, 0,86 a sete.
4. **Inferido.** O critério passa no que pede (mesma nota com outra duração, mesma representação), mas não porque cada nota tenha Uints próprias. O que separa as notas é um gradiente de taxa numa população pequena. A fonte provável é a ordem tonotópica da placa de entrada, com as faixas em ordem ao longo do eixo longo (D-05): cada Uint recebe ligações de pontos vizinhos, de faixas próximas. Se for isso, é herança da borda e de uma decisão minha, e não algo que o Sdom organizou sozinho.
5. **Executado e observado: o controle da placa embaralhada.** Rodei as 9 notas de novo (motor 0.4, congelado aos 90 s de modelo), uma vez com a placa em ordem e outra com os pontos sorteados na placa. Com a placa em ordem, o resultado repete o da rodada principal: correlação de −0,96 (esquerda) e −0,91 (direita), e semelhança de 0,87 e 0,82 entre notas a sete ou oito semitons. Com a placa embaralhada, a correlação cai para −0,67 e −0,66, e a semelhança entre notas distantes sobe para 0,96 e 0,95. Notas diferentes ficam quase tão parecidas quanto a mesma nota (0,98 e 0,97 de média).
6. **Inferido.** A maior parte da separação entre notas vem da ordem tonotópica da entrada, que é decisão minha (D-05), e não de algo que o Sdom organizou. Sobra um gradiente fraco com a placa embaralhada, que ainda não sei explicar.
7. **Observado.** Na pausa (1,32 a 1,67 s) quase nada dispara: 32 e 24 disparos, contra milhares nas notas.

### 3.3 A Tocata na segunda audição

1. **Observado.** 808 mil disparos (esquerda) e 1,1 milhão (direita) em 60 s, em 46 e 52 Uints. Em cada janela de 10 s disparam de 41 a 51 Uints, e 39 (esquerda) e 42 (direita) disparam em todas as seis janelas.
2. **Observado.** O número de disparos por segundo segue o número de incidências por segundo: correlação de 0,93 (esquerda) e 0,91 (direita). As duas orelhas andam juntas (0,94). Os quatro segundos com menos incidências (4, 10, 15 e 42) estão entre os de menos disparos nas duas orelhas.
3. **Inferido.** Nesta rodada, a estrutura acompanha quanto som entra, e pouco mais. Os atrasos são quase zero e cada Uint junta dezenas de origens, então quase nenhuma ligação espera por um padrão de tempo específico.

### 3.4 Uma rodada um pouco mais longa (9 notas, motor 0.3)

- **Executado.** Com os trechos emendados (motor 0.3, mesmo resultado bit a bit da emenda), as 9 notas cresceram até 243 s (esquerda) e 259 s (direita) de modelo antes do congelamento. A Tocata nessa versão não terminou: a rodada da esquerda foi encerrada pelo sistema por falta de memória, porque eu rodei os controles ao mesmo tempo, e parei a da direita.
- **Observado.** As ligações subiram 12% e 17% (2.595 e 1.977), e as que se formaram depois do primeiro minuto passaram de cerca de 230 para cerca de 510 por orelha. O atraso máximo chegou a 9 µs, e o ramo mais longo a 3,8 µm.
- **Observado.** O resultado do critério quase não mudou: mesma nota 0,99; notas diferentes 0,94 e 0,90; correlação com a distância em semitons −0,96 e −0,92.
- **Inferido.** Nesse trecho do crescimento, mais ligações não mudam o que a estrutura separa. Falta ver se muda quando as ligações ficarem longas.

### 3.5 Comparação com o que já fizemos

- **V18 (20/11).** A borda produzia incidências e "criado: nada". Agora, com o mesmo som e a mesma borda, o Sdom cria Uints, forma ligações e dispara. É a primeira vez que as incidências viram estrutura pelas regras do Sdom, e não por agrupamento feito por mim.
- **V20.3 (11/12).** O piloto tinha 6 Upros por lado e nenhum contato. Agora são de 21 a 30 mil ramos por orelha e dezenas de milhões de encostos.
- **Malha das 9 notas (25/12).** Foi montada por agrupamento (10 agrupamentos e Uints de combinação), não crescida. Ali, Sol e Ré repetidos dividiam Uints de combinação, e Lá 1 e Lá 3 não, porque a força da incidência segue o desgaste da borda. No motor, Lá 1 e Lá 3 dão o mesmo conjunto de Uints. (inferido) O desgaste muda a força, mas a Uint dispara por coincidência de origens dentro de 1 ms, e o desgaste não tira essa coincidência.
- **Critério de 25/12.** Passa, com as ressalvas dos itens 3.2.4 a 3.2.6.

## 4. O que fica para o Paulo

1. A leitura do desvio (D-29): direção de fuga mantida enquanto a ponta encosta no mesmo obstáculo.
2. O custo do desvio de um quantum: sem mudar a regra, a primeira audição completa pede bem mais que uma noite de máquina por orelha.
3. Onde a Uint nasce (D-17) e o espaçamento da placa (D-27): as duas decidem quanto as pontas se encostam.
4. Se "de quanto em quanto a ponta olha a rota" deve virar regra (item 2.6).
5. Como a entrada deve ser posta na placa (D-05), já que a ordem dela decide a maior parte da separação entre notas.
