# Decisões da madrugada · 26/12/2026

Paulo foi dormir às 02:30 UTC (23:30 em São Paulo) e pediu: "toda decisão que precisar me perguntar, decida usando o método e anote em um arquivo decisões da madrugada. Amanhã cedo você me mostra ele."

Este é o arquivo. Cada decisão diz a pergunta em palavras simples, o que escolhi, por quê, quanta confiança tenho e como desfazer. Todas estão no motor como linhas de configuração com a fonte ao lado (pasta `motor-sdom/config`), menos as três marcadas "no código", que explico no fim.

Nenhuma decisão daqui muda uma escolha que o Paulo já fez. Onde chegou perto, está escrito.

Confiança: **alta** = vem do sistema nervoso com fonte lida, ou é consequência direta de uma regra dele; **média** = vem do sistema nervoso, mas com escolha minha no meio; **baixa** = escolha de engenharia para o motor rodar, sem apoio no sistema nervoso.

---

## Parte 1 · Decisões que ficaram prontas antes da primeira rodada

**D-01 · Espessura do tubo entre duas Ustrs.** Escolhi 0,12 µm. Os contatos entre astrócitos vizinhos são feitos por folhas finas na borda dos domínios, com espessura média perto de 124 nm (bioRxiv 10.1101/2020.10.28.358200, PMC9050955). A outra opção era 0,2 µm, a espessura do filopódio. Confiança média. Desfazer: `LIGACAO_USTR_DIAMETRO_UM` em `ustr.conf`.

**D-02 · Instante de cada incidência.** A borda da V18 dá o instante em segundos com casas decimais. O motor só conhece ns inteiros (regra dos quanta, S-73). Arredondo para o ns mais próximo. Segue o princípio do Paulo de que a transdução pode perder definição, e as colisões não. Confiança alta. Desfazer: `ARREDONDAR_INSTANTE` em `entrada.conf`.

**D-03 · Força de cada incidência.** Multiplico por um milhão e arredondo, a mesma escala inteira da estabilidade (S-29). Confiança alta.

**D-04 · Quantas Upros por ponto transdutivo.** Uma. A V18 chama os pontos de "pontos transdutivos que seriam Upros". Confiança média.

**D-05 · Onde as Upros entram e para onde começam a crescer.** As 21.731 Upros de cada orelha entram por uma placa quadrada de 148 por 148 pontos, perto da face de baixo do núcleo, em ordem de faixa ao longo do eixo longo (a ordem tonotópica fica num eixo só). Começam a crescer para dentro do núcleo, na direção de entrada do nervo. Confiança baixa: o sistema nervoso não diz isso nesse nível. O espaçamento foi revisto na D-27.

**D-06 · Tamanho e forma do núcleo coclear.** Camundongo, 0,611 mm³ (Muniak e colegas 2013, média de 19 animais), elipsoide com semieixo longo de 947,5 µm (37,9 cortes de 50 µm). Os outros dois semieixos saem do volume: 392,4 µm. Confiança média: o volume tem fonte, a forma de elipsoide é minha. Desfazer: `espaco.conf`.

**D-07 · Extravasar o núcleo.** Permitido e registrado, como o Paulo pediu na telemetria ("e se extravasar o núcleo se tornar necessário"). Nenhuma ponta é parada na borda.

**D-08 · Rede inicial de Ustrs.** Rede cúbica de corpo centrado com lado de 44,7 µm, a rede mais espaçada em que todo ponto do espaço fica dentro do território de alguma Ustr (território de 50 µm, S-62). Duas Ustrs se registram quando os territórios se sobrepõem de verdade (S-64, S-65), e cada registro vira um tubo reto entre os corpos (palavras dele: "Tubo entre os corpos"). Saem cerca de 11,9 mil Ustrs e 77 mil tubos por núcleo. Confiança média.

**D-09 · Ustr cria Ustr.** Não nesta rodada. A regra de quando uma Ustr nova é "necessária" (S-59) ainda não tem critério. Possível conflito com o que ele já disse: em S-59 ele escreveu "alguns pontos e não todos", e li isso como Ustrs em pontos discretos, que é o que a rede faz. Confiança baixa.

**D-10 · Relógio da procura de um ramo novo.** 60 minutos. Um ramo sem ponto sináptico quase nunca dura mais de uma hora (Meyer e Smith 2006). Confiança média.

**D-11 · Quando a Upro se divide.** Cada resposta de uma Uint diferente que chega a um ramo do grupo abre um ramo novo (Tiamat), que afina pela regra de área (S-69, S-70). Confiança média.

**D-12 · Como a ponta é guiada.** A ponta segue o caminho por onde a resposta veio na rede de Ustrs, de território em território. Dentro do território da Ustr que criou a Uint, ela passa a seguir o sinal de plasticidade de integração da própria Uint e solta os filopódios. Confiança média (S-11).

**D-13 · Passo de ângulo no desvio.** O ângulo de fuga abre de 15 em 15 graus, até 180. O resto do desvio é a regra do Paulo: sorteia a direção, abre o ângulo até se livrar, avança um quantum e volta à direção original pelo inverso do ângulo. Confiança baixa no número 15.

**D-14 · O que acontece quando o relógio da procura acaba.** O ramo é removido e deixa de ser obstáculo. Se tinha uma Uint como alvo, fica registrado como "inalcançável" (o item da telemetria que o Paulo pediu). Confiança média.

**D-15 · Quem capta o sinal de plasticidade de propagação.** As Ustrs cujo território contém a ponta no instante da emissão. Confiança média.

**D-16 · Que Ustrs podem criar a Uint de um grupo.** As que captaram o grupo. A escolha entre elas é por sorteio com semente (S-54). Confiança média.

**D-17 · Onde a Uint nasce.** No lugar livre mais próximo da Ustr que a cria, numa direção sorteada com semente, sem encostar em nada. Confiança baixa. Esta decisão tem efeito grande: veja a Parte 3.

**D-18 · Quanto tempo uma incidência conta dentro da Uint.** 1 ms, como na célula polvo do núcleo coclear (Golding, Robertson e Oertel 1995). Confiança média.

**D-19 · Limiar de disparo da Uint.** Soma maior que 1,0 na escala da estabilidade. Confiança baixa.

**D-20 · Refratário da Uint.** 1 ms. Confiança baixa.

**D-21 · Upro de saída da Uint.** Não nesta rodada.

**D-22 · Comprimento usado no atraso.** A soma dos trechos retos da Upro, da entrada até a Uint. O trecho fora do núcleo não é modelado. Confiança alta para a soma, baixa para deixar de fora o que fica antes da entrada.

**D-23 · Confirmação e contradição da estabilidade.** Fora desta rodada.

**D-24 · Protocolo.** Duas audições do mesmo estímulo. A segunda começa 24 h e 1 s depois da primeira, quando as marcas da primeira já venceram (S-16). A primeira constitui; a segunda testa o acesso. Confiança média.

**D-25 · Amostra da trajetória.** Um ponto a cada 1 µm de crescimento, para a página 3D.

---

## Parte 2 · Decisões que o teste das 9 notas obrigou

Quando rodei as 9 notas, o motor travou várias vezes. Cada trava mostrou uma coisa, e cada correção está aqui.

**Correção de erro (não é decisão).** O passo de um quantum arredondava para baixo. Assim, uma ponta só conseguia dar passos para o lado negativo de cada eixo, e muitas ficavam presas. Mudei para o quantum mais próximo. É uma correção de erro meu, não uma regra nova.

**D-26 · Placa de entrada mais funda e rede alinhada com ela.** Com a placa a 10 µm da borda, só 227 das 14.173 pontas que emitiram estavam dentro do território de alguma Ustr. Perto da borda do elipsoide quase não havia Ustrs, porque a rede só põe Ustr dentro do núcleo. Desci a placa para 70 µm da borda e alinhei as camadas da rede para ficarem a 11 µm acima e abaixo da placa, sem tirar nenhuma Ustr. Depois disso, todas as pontas caíram dentro de algum território. Confiança média. Desfazer: `ENTRADA_DISTANCIA_DA_BORDA_UM`.

**D-27 · Upros a cada 2 µm na placa, e não a cada 1 µm (revê a D-05).** A cada 1 µm, com Upros de 0,8 µm, sobravam 0,2 µm entre elas. As pontas que viravam para o lado ficavam presas numa paliçada de Upros vizinhas. Com 2 µm sobram 1,2 µm. Confiança baixa: não achei a densidade de fibras na raiz do nervo coclear do camundongo, e o número fica para conferir. Desfazer: `PASSO_ENTRADA_UM`.

**D-28 · Entrada que nasceria encostada numa ligação de Ustr (no código).** Os tubos entre Ustrs atravessam o plano da placa. 74 pontos de entrada nasciam encostados num tubo, e uma ponta que nasce encostada não tem para onde fugir. Esses pontos são levados, no plano da placa, ao lugar livre mais próximo, em anéis de 0,1 µm até 1 µm. Cada ajuste fica registrado em `entradas_ajustadas.csv`. Confiança média.

**D-29 · A direção de fuga fica a mesma enquanto a ponta encosta no mesmo obstáculo (no código).** Esta é a mais importante da noite. Na primeira versão, cada encosto sorteava uma direção nova. A ponta fazia um passeio aleatório em volta do ponto de contato: um ramo deu 10.422 desvios e saiu do lugar só 443 quanta (0,04 µm). Não margeava. A regra do Paulo diz "sorteia uma direção, por exemplo, nordeste. E aí vai mudando o ângulo..." e o efeito esperado é "ir margeando o obstáculo". Li assim: a direção é sorteada ao encostar e mantida enquanto a ponta segue encostando no mesmo obstáculo. Um passo livre pela rota, ou um obstáculo diferente, sorteia de novo. Com isso, a ponta passou a andar ao longo do obstáculo: os ramos com mais desvios saíram 1 a 1,7 µm do lugar. Confiança média. Fica para o Paulo confirmar se é isso que ele quis dizer.

**D-30 · Telemetria do desvio por episódio (no código).** O Paulo pediu "contatos e desvios (cada tentativa)". Gravar uma linha por tentativa daria dezenas de GB por rodada (100 mil desvios por segundo de modelo). Cada linha de `desvios.csv` agora é um episódio: os encostos seguidos de uma ponta no mesmo obstáculo, do primeiro até o passo livre. Cada tentativa continua contada: número de encostos, vezes sem saída, tentativas de ângulo e quantas vezes cada ângulo livrou. Confiança alta de que nada se perde na contagem; perde-se o lugar exato de cada tentativa no meio do episódio (fica o começo e o fim).

**D-31 · Congelar o crescimento e tocar a segunda audição antes do fim da primeira (no código).** A primeira audição só termina quando o relógio da procura acaba, 60 min de modelo depois, e isso não coube na noite (Parte 3). Para o Paulo ver o Bach tocar pelas ligações, o motor ganhou um pedido de congelamento: as pontas param onde estão, continuam como obstáculos, os contatos em andamento terminam, e a segunda audição começa 24 h + 1 s depois do instante do congelamento (as marcas da primeira já venceram, como na D-24). Isso muda o protocolo da D-24: a segunda audição toca sobre a estrutura de 2,5 min, e não sobre a estrutura acabada. Confiança alta de que está registrado e é honesto; é um atalho de tempo, não uma regra.

**D-32 · Distância exata e trechos emendados (versão 0.3, engenharia).** Na versão 0.3, a distância usada para o trecho seguro passou a ser o piso exato, e um trecho novo em linha reta com o anterior é emendado nele. A emenda não muda nada (conferido bit a bit). A distância exata muda as trajetórias depois de uns 74 s de modelo, porque o tamanho do trecho seguro decide de quanto em quanto a ponta olha a rota. Isso hoje é engenharia e precisa virar regra (está na análise).

**Controle da placa embaralhada (versão 0.4, só para comparar).** Para saber se a semelhança entre notas vizinhas vem do Sdom ou da ordem das faixas na placa de entrada (D-05), rodei as 9 notas com os pontos sorteados na placa (`ORDEM_NA_PLACA = EMBARALHADA_COM_SEMENTE`, semente 565003), junto com uma rodada igual sem embaralhar. As duas congeladas aos 90 s de modelo.

As decisões 28, 29, 30 e 31 estão no código e não em arquivo de configuração. Isso fere o pedido dele ("cada regra deve estar em um arquivo de config"). Estão escritas assim porque apareceram com as rodadas já marcadas. Na próxima versão elas viram linhas de configuração, com o motor exigindo a chave.

---

## Parte 3 · O que o motor fez com o custo, e por que a rodada não terminou

Nada disso muda regra; está aqui porque decide o que dá para mostrar de manhã.

1. O desvio anda um quantum (100 pm) por vez, como na regra. Para contornar uma Upro vizinha de 0,8 µm, uma ponta precisa de milhares de encostos seguidos. Nas 9 notas, as pontas chegam juntas às Uints (umas 130 por Uint) e margeiam umas às outras. Dá cerca de 100 mil desvios por segundo de modelo.
2. Cada desvio custa cerca de 50 µs de máquina, porque cada passo de um quantum vira um trecho novo da Upro e o motor confere o contato com cada trecho vizinho, um a um, com conta inteira exata. Tentei várias acelerações exatas. Todas deram o mesmo resultado bit a bit, e nenhuma baixou muito o custo, porque o volume está nos trechos que realmente estão perto.
3. A primeira audição precisa de 60 minutos de modelo (o relógio da procura) para terminar. Isso não coube na madrugada. Além do tempo, a memória: cada desvio guardava um trecho novo, e as rodadas da versão 0.2 iam passar da memória da máquina por volta de 2,5 min de modelo.
4. As quatro rodadas (9 notas e Tocata, nas duas orelhas) rodaram em paralelo, foram congeladas entre 141 s e 167 s de modelo (D-31) e tocaram a segunda audição pelas ligações formadas até ali.
5. A exatidão não foi trocada por velocidade, como o Paulo pediu.

## Para o Paulo decidir de manhã

1. Se a leitura do desvio (D-29) é a que ele quis.
2. Se aceita o passo de desvio de um quantum com esse custo, ou se "um cubo" no desvio quer dizer outra medida.
3. Onde a Uint nasce (D-17). Perto do centro da Ustr criadora passam os tubos que saem dela, e boa parte dos encostos acontece ali.
