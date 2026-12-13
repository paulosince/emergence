# Origem coclear no diagnóstico de alcance

A matriz de entrada usada na bancada tem seis colunas por ouvido. Na ordem gravada no pré-voo do Rondó: faixas 24, 32, 28, 23, 21 e 22 (índices de 0 a 63). Pontos amostrados nessas faixas: 1, 41, 60, 0, 0 e 1. O lado direito sincronizado recebe a mesma seleção.

O pré-voo já empacotava os eventos em passos de 2 ms, com um passo de trânsito de bancada. O diagnóstico inicia a simulação na saída, com posições e chegadas de entrada predefinidas; não simula a geometria nem mede a condução individual ao longo do primeiro trecho.

O traçado ilustrativo que unia as faixas às pontas iniciais foi retirado. O manifesto preserva a ordem das faixas como proveniência da entrada, não como prova de um trajeto simulado. Um ensaio que passe a simular o feixe e possa alterar as condições de chegada precisa rodar novamente.

## Expansão das Ustrs neste ensaio de carga

No ensaio de Mozart, a PCRT foi inicializada com 213.000 Ustrs; o replay mostra uma amostra fixa de 400. As dez novas Ustrs surgiram no primeiro episódio (8 a 28 ms no relógio da bancada). Após detecção local sem resposta de Uint, o código tentava constituir uma Uint mais perto; sem uma posição livre para ela, podia inserir outra Ustr num ponto livre mais à frente, na direção da ponta. A nova unidade entrava imediatamente na população, sem estado intermediário de expansão. O log de nascimento guardou momento, posição final e direção da ponta, mas não o corpo de origem nem quadros de expansão.

O replay mostra apenas o estado e o instante registrados. Para demonstrar expansão causal, o próximo ensaio deve registrar a Ustr e a ponta de origem, o início da expansão e o momento em que a nova Ustr passa a atuar. Não usar o ID de auditoria como canal causal. Implementar um intervalo de expansão mudará quando a nova Ustr pode detectar; requer uma rodada nova, não interpolação visual.

## Acabamento visual do V20.3
O bulbo oculta as camadas individuais. Só as saídas ocupadas pelo traço ganham uma gola cônica visível fora da superfície comum. O pequeno leque até a boca é um acabamento da visualização: não recalcula o trajeto distal registrado, relógios ou incidências e não demonstra afastamento no experimento antigo. O leque, o bulbo e as Upros usam a mesma paleta, com uma única regra de luz para as incidências registradas, sem multiplicador na saída.

A junção agora substitui uma zona própria da superfície do bulbo por cada corneta. As bases usam setores disjuntos e a malha da corneta parte dos mesmos vértices e normais da pele, sem placa ou aro sobreposto. O replay oculta cada abertura até a ponta alcançar aquela seção do desenho e restaura a pele ao voltar no tempo. A distribuição é só visual e não muda o nascimento, as chegadas ou o traço distal medido.

A abertura escalonada usa até quatro regiões distintas da pele do bulbo, agrupando por vizinhança no plano da boca as Cpros ocupadas. Cada subfeixe torna visível apenas o comprimento que suas trilhas já atingiram no relógio registrado e divide-se em seções diferentes; não é uma Cpro que gera outras, nem um mecanismo biológico acrescentado ao piloto. As três Uints do caso auditivo mantêm forma e instante de nascimento, usando a mesma paleta ciano; esse registro não traz prolongamentos da Uint. A corneta em bases de prolongamentos é aplicada exclusivamente nos replays que os registram.
Em cada forquilha um filho assume a própria abertura terminal da membrana; sua tampa provisória sai quando a continuação emerge, sem deixar um toco cego. O máximo visual é quatro saídas por protrusão, chegando a 64 em três níveis quando a ocupação exige. Não há saídas vazias para preencher uma contagem.
