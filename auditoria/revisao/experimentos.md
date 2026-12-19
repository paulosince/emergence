[EMERGENCE](../../README.md) / [Revisão dos testes](README.md)

# Do primeiro vínculo aos testes de memória

**19/12/2026 · Proposta científica.** A bateria de refatoração verifica o instrumento. Cada etapa abaixo acrescenta uma pergunta que o funcionamento correto do instrumento, por si só, deixa aberta. A hipótese de Paulo orienta o desenho. Os contrastes e as medidas adicionais são propostas para revisão.

| Etapa | Pergunta | Principal explicação concorrente |
| --- | --- | --- |
| [1. Constituição](#1-constituição) | De onde veio a primeira relação? | A infraestrutura já forneceu a organização. |
| [2. Representação e acesso](#2-representação-e-acesso) | O que muda quando a mesma prova sucede histórias distintas? | Energia, canal ou identificação prévia do estímulo. |
| [3. Dinâmica endógena](#3-dinâmica-endógena) | O que persiste quando os microfones se calam? | Saldo, trânsito, ritmo fixo ou ruído. |
| [4. Memória episódica](#4-memória-episódica) | Qual ocorrência a pista recupera? | Frequência de pares ou associação fixa. |
| [5. Modalidades](#5-modalidades) | Que distinção nova cada modalidade permite testar? | Mais estímulo ou auxílio mecânico. |
| [6. Orientação e valia](#6-orientação-e-valia) | O que sustenta uma assimetria em relação a alternativas? | Previsão, saliência, reflexo ou avaliação externa. |

[Previsões e medidas detalhadas das etapas 2 e 3](acesso-e-dinamica.md) · [Controles de geometria da T24](t24.md)

## 1. Constituição

Antes de perguntar o que uma Uint representa, o experimento precisa explicar por que ela nasceu ali, por que aquelas relações se estabeleceram e como as entradas seguintes poderiam modificá-las.

### Uma história que pode falhar em cada passo

Comece com Utrd operacionais e suporte inicial declarado. Sem Uints ou Upros representacionais prontas. Registre a primeira transdução, a origem da marca, o percurso, a interação com Ustrs, a criação provisória, o contato, o aceite e a eventual emissão. Cada passo precisa de antecedente local observável.

| Caso proposto | O que distingue | Observação que impede concluir |
| --- | --- | --- |
| Carregar sem entrada | Preparar o espaço versus iniciar constituição. | Uma rotina de carga cria o alvo representacional sem evento autorizado. |
| Duas origens controláveis | Coincidência específica versus intensidade total. | O total de energia ou um identificador predefinido explica todas as diferenças observadas. |
| Ausência de Uint prévia | Busca sem alvo disponível versus seleção de uma Uint existente. | O primeiro nascimento exige um disparo anterior da própria unidade ainda inexistente. |
| Contato sem aceite | Tangência geométrica versus condição temporal. | A ligação aparece automaticamente só porque os volumes se tocaram. |
| Conexão parcial | Sobrevivência do grupo versus disparo confirmado. | A sobrevivência depende da ordem em que a fila resolveu o mesmo instante. |

> **Duas decisões pendentes antes de avaliar o T27**
>
> S-51 e S-52 precisam dizer como nascer junto à Ustr mantendo volume livre. S-50, S-53 e S-55 precisam regular o caso em que houve ligação parcial, mas ainda não houve disparo ao vencer o prazo. Os textos deixam margem para resultados diferentes.

Verifique também de onde vem o marcador de integração da primeira Uint e como o grupo é delimitado sem uma lista global de parceiros. O ensaio pode reprovar um caminho de formação sem refutar a CLEAR.

[Arquitetura inicial](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/ARQUITETURA-UNIDADES.md) · [Decisões de contato](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-fontes.md) · [Restrições do programa](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/regras-cientificas-e-continuidade-2026-11-11.md) · [Método](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md)

## 2. Representação e acesso

Proposta baseada no contraste da CLEAR v43. O objeto da primeira atribuição pode ser uma relação acústica delimitada. Atribuir uma fonte externa inteira exige controles adicionais.

### Primeiro estabelecer o que a rede distingue

Use eventos acústicos de fontes controláveis na sala, com dois sinais aferentes e identidade física conhecida apenas pelo observador. Faça uma fonte variar mantendo outra como controle. Registre os sinais desde a transdução. Separe exposição, descoberta do candidato e prova inédita.

Após identificar uma distinção persistente, altere a relação temporal pertinente a uma fonte. Contrabalanceie as histórias, mantenha as demais estatísticas tão pareadas quanto o mundo permitir e reapresente a mesma prova. Preserve um conjunto em que a relação não muda.

| Contraste | Previsão a confrontar |
| --- | --- |
| Mesma prova, história modificada | A organização e a transformação pertinentes mudam de modo seletivo. Relações não afetadas permanecem disponíveis. |
| Revisão específica impedida | O efeito da mudança histórica diminui, preservadas a transdução e a operação anterior. Controlar perturbação inespecífica e vias alternativas. |
| Novo timbre ou intensidade | A distinção acompanha a relação candidata nos casos pertinentes. Se acompanha apenas o canal ou a energia, restringir a atribuição. |
| Permutação de identificadores | Mudar apenas nomes opacos conserva a dinâmica após mapear as identidades. Trocar fisicamente os ouvidos é outra intervenção. |

### Depois, testar o acesso

Para a representação identificada em dados distintos, registre qual integração ocorreu. Impeça temporariamente uma aferência necessária em um caso. Em outro, preserve a emissão local e interrompa somente a entrega posterior. Compare antes de qualquer retorno causal.

> **Resultado que enfraquece a atribuição**
>
> Se a diferença desaparece junto com a pista contextual, acompanha apenas a amplitude ou já estava no transdutor, a prova não sustenta revisão autônoma dessa relação. Se uma via alternativa suficiente não foi controlada, o resultado é inconclusivo.

[Testes da Uint](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint_tests.rs#L25-L167) · [Contrato de disparo](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T02-PROVENIENCIA-CONSTITUTIVA.md)

| Evidência separada | O que o terceiro precisa poder verificar |
| --- | --- |
| Transformação computacional | Reconstruir a operação causal, seu estado anterior e seu efeito. Retirar uma contribuição necessária deve produzir a mudança prevista. |
| Ancoragem transdutiva | A relação varia no mundo independentemente do canal. Trocar latências instrumentais e características irrelevantes não deve bastar para explicar o efeito. |
| Determinação autônoma | As distinções e vínculos concretos resultam da história. Auditar a criação e a revisão. Verificar se um rótulo, alvo ou caminho imposto resolveria a tarefa. |
| Acesso subsequente | Na prova reservada, localizar a transformação da representação já identificada. Rastrear pelo menos duas Upros distintas com contribuição efetiva e emissão local da Uint. |

[Como definir a medida de acesso e os controles](acesso-e-dinamica.md#1-acesso-diante-de-um-referente-acústico)

## 3. Dinâmica endógena

A ausência de som, sozinha, deixa várias explicações em aberto. O silêncio acústico pode coexistir com incidências em trânsito, reflexos, sinais corporais e relógios internos.

### Teste de proveniência do disparo

O T10 atual permite um disparo com uma contribuição de 13 e limiar 12. O T14 pode produzir uma emissão sem chegada nova porque ainda existe saldo anterior. Ambos cumprem regras do componente. Isoladamente, nenhum deles identifica o conteúdo acessado ou uma sequência gerada pelo próprio domínio.

Compare uma contribuição de 13, duas de 7 e 6 da mesma Upro e duas de 7 e 6 de Upros distintas, sob a mesma condição temporal. É um controle de atribuição para a bancada. Separe Upro, ramo, origem, emissão e incidência. Duas Upros podem ter a mesma Utrd. Preserve o disparo calculado pelo motor.

### Separar quatro explicações concorrentes

| Explicação | Teste discriminante proposto |
| --- | --- |
| Efeito atrasado | Rastrear cada chegada, saldo, vencimento e liberação refratária. Um intervalo fixo de silêncio não elimina automaticamente a causa anterior. |
| Ritmo ou ruído interno | Parear fontes endógenas e fases entre histórias. Confrontar um circuito periódico, atividade aleatória e uma rede sem a aprendizagem relevante. |
| Recorrência estereotipada | Trocar a história preservando a entrada de prova. Comparar ordem e vínculos com um circuito fixo e uma reprodução automática da sequência. |
| Dinâmica derivada da história | Procurar novas transições entre conteúdos identificados antes. Verificar que a perturbação seletiva da relação aprendida muda a sequência e poupa outras. |

> **O resultado máximo desse desenho**
>
> Evidência de dinâmica interna organizada pela experiência anterior, eventualmente com reativação ou recombinação. A interpretação como pensamento permanece uma hipótese adicional. A classificação de acesso não pode usar o próprio disparo como prova de representação.

[Uint em Rust](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint.rs#L87-L143) · [T10 e T14](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint_tests.rs#L25-L167) · [Upros e origem](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/ARQUITETURA-UNIDADES.md)

**Previsão proposta.** Comparar histórias com exposições A, B, C e A, C, B. As letras são conteúdos identificados de forma independente. Durante o silêncio, contar trincas consecutivas de acessos em janelas tardias e comparar as ordens por tempo válido. Testar contra ruído, permutação e uma recorrência fixa. Silenciar microfones permite avaliar a retirada do estímulo auditivo. A conclusão sobre ausência de toda entrada sensorial exige identificar as demais vias.

[Como evitar que tráfego residual ou ruído sejam confundidos com dinâmica própria](acesso-e-dinamica.md#2-dinâmica-depois-da-retirada-de-entradas)

## 4. Memória episódica

Os testes abaixo aumentam gradualmente a força dos controles. Cada letra designa um evento sensorial distinguível pelo observador. Só a transdução chega ao motor. A ordem das ocorrências é contrabalanceada.

### Teste 1  /  Vencer a familiaridade com pares vizinhos

| História | Ocorrências | Pista A, X | Pista C, X |
| --- | --- | --- | --- |
| H1 | A X B    •    C X D | B | D |
| H2 | A X D    •    C X B | D | B |

As duas histórias preservam as frequências dos pares adjacentes internos. A previsão é que o conteúdo recuperado se inverta após a mesma pista incompleta. Uma associação direta de A a B ou a D, ignorando X, ainda pode explicar o acerto.

### Teste 2  /  Preservar também os pares distantes

| História | Ocorrências | Pista A, X | Pista A, Y |
| --- | --- | --- | --- |
| H3 | A X B  •  A Y D  •  C X D  •  C Y B | B | D |
| H4 | A X D  •  A Y B  •  C X B  •  C Y D | D | B |

Nos dois conjuntos, cada par possível entre posições 1–2, 2–3 e 1–3 ocorre uma vez. Para distinguir os desfechos, o sistema precisa usar alguma informação além dessas frequências. Controle intervalos, transições entre ocorrências, saliência, posição e recência. Verifique também C, X e C, Y.

Identifique B e D em dados independentes. Omita o desfecho na primeira sondagem de cada história. As colunas de pistas mostram a previsão do observador. Registre acesso exclusivo a B, a D, a ambos, a nenhum ou caso indeterminado. Compare a diferença entre as taxas de B exclusivo e D exclusivo e sua inversão entre histórias. Inclua pistas isoladas.

> **O que ainda pode imitar uma lembrança**
>
> Uma associação entre o par inteiro e a resposta ainda resolve o segundo teste. Exija também recuperação flexível de uma relação omitida, por exemplo o local de um evento único a partir do item e da ocasião, em nova forma de consulta. Mesmo êxito aqui não estabelece recordação autobiográfica.

[Critério histórico de episódio](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/entity-event-memory-ops-v0.1.md) · [Desenho anterior](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/research-design-v0.1.md)

## 5. Modalidades

Interocepção, equilíbrio e visão abrem contrastes diferentes. A ordem abaixo é uma proposta de investigação. Não pressupõe que uma modalidade seja condição necessária de todos os objetivos.

| Etapa | Distinção investigada | Controle a preservar |
| --- | --- | --- |
| Audição binaural | Ordem, atraso, fonte e história com referentes acústicos controláveis. | Trocar a fonte e o conteúdo separadamente. Conferir se o estímulo distingue de fato as condições. |
| Movimento e propriocepção | Separar variação no mundo de variação produzida pela ação do robô. | Movimento ativo e deslocamento imposto com efeitos sensoriais pareados. Marcar comando, posição e consequência. |
| Sinal vestibular e equilíbrio | Tratar equilíbrio como desempenho da coordenação sensório-motora. Medir postura em perturbações novas. | Comparar mecânica passiva, reflexo fásico isolado, apoios auxiliares e participação aprendida. Medir duração fora do apoio. |
| Visão e audição | Verificar correspondência entre modalidades, oclusão e identidade através de mudança de aparência. | Comparar áudio só, imagem só, conjunto congruente e incongruente, oclusão, fontes dissociadas e pistas inéditas. |
| Interocepção controlada | Distinguir sinal corporal, efeito de regulação e transformação de alternativas representadas. | Comparar sinal observado e efeito causal, com controle sem acesso reavaliado. Não entregar rótulo de bom, mau ou objetivo. |

### Como testar se uma modalidade faz falta

Mantenha o critério de êxito e compare condições com e sem a informação pertinente. Controle quantidade de estímulo, carga, oportunidade de aprendizado e continuidade da história. Tente uma via substituta. Melhor desempenho apoia utilidade sob aquelas condições. Uma falha isolada não estabelece necessidade.

> **Ordem de trabalho**
>
> Pode-se preparar os sensores e medir seus custos em paralelo. Para investigar Orientação, preserve primeiro a condição sem corpo nem regulação dirigida do desenho histórico. A etapa corporal pede revisão própria antes da integração.

[Corpo e robô](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/EXPERIMENTOS-ROBO-SISTEMA.md) · [Desenho histórico](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/research-design-v0.1.md) · [T58 e T62](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md) · [Proteção](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md)

## 6. Orientação e valia

ANCHOR e VALORE formulam hipóteses sobre assimetrias causais sobre alternativas representadas. Essa convergência não garante que os papéis sejam equivalentes nem que uma hipótese dependa do sucesso da outra.

### ANCHOR  /  O que ocorre e como o portador se orienta

Identifique a configuração, as âncoras temporais, a referência, o portador e como esses papéis se ligam. Mantenha a trajetória realizada (PATH) e compare condições em que a organização causal relativa ao portador (STANCE) possa variar. Faça o contraste inverso e mantenha fixas as alternativas relevantes.

Varie evidência e disponibilidade de ação independentemente. Determine quem realiza a ação e quem sustenta a assimetria. Se tudo acompanha apenas a melhor previsão, o ganho de saliência ou a direção do movimento, a atribuição continua sem suporte. Divergir de X não obriga convergir para a alternativa.

### VALORE  /  Posição e transformação

Identifique alvo, aspecto, referência, posição ou transformação, orientação e avaliador separadamente. Teste posição desfavorável que melhora e posição favorável que piora. Inclua posições diferentes com mudança nula. Separe dimensão presente e neutra de dimensão ausente.

Use consequências internas independentes do cálculo do observador para testar o alinhamento proposto. Um termostato, um relato de uma variável interna ou uma regra externa que pontua melhoria podem imitar a ordenação dos casos. Atribuir um escore depois não demonstra que a relação operou no Sdom.

> **Condição para prosseguir**
>
> Reavaliar o PPC/ADCIF, os detectores e as regras de parada antes de qualquer campanha pertinente. O desenho antigo prevê revisão na primeira detecção relevante. Desativar integração não prova ausência de experiência nem oferece, sozinho, um controle causal limpo.

[Orientação e controles](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/research-design-v0.1.md) · [PPC/ADCIF](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md)

## Condições para avançar

As fases são propostas para discussão. A observação de precursores pode começar cedo. A autorização de uma campanha e o alcance de sua conclusão dependem dos mecanismos efetivamente disponíveis.

| Antes de avançar | Exigência para interpretar o resultado |
| --- | --- |
| T24 a T30 | Separar caixa, influência, contato e aceite. Rastrear a primeira relação e o destino dos sinais em trânsito. Sem referência ou regra decidida, manter o caso aberto. |
| T31 a T56 | Demonstrar preservação causal sob concorrência e estado persistente. Definir revisão, insuficiência e poda. Antecipar T69 como controle de observação. |
| T57 a T70 | Medir custo e prazo do motor representativo por carga e conferir a interface. Preparar as provas científicas em paralelo, sem usar um prazo físico como critério de acesso. |
| Campanhas científicas | Começar com ancoragem, distinção e revisão. Avaliar acesso em prova independente. A partir daí investigar dinâmica e vinculação episódica. ANCHOR e VALORE têm controles próprios. |

### Antes de uma execução confirmatória

Fixar versão, mecanismo, hipóteses concorrentes, variável primária, fonte física, janela de observação, regra de censura, falhas de instrumentação, controle positivo e critério de equivalência ou de efeito. Separar descoberta, piloto de variabilidade e prova com histórias reservadas.

Tratar histórias constituídas independentemente como unidades de replicação. Eventos da mesma trajetória são medidas dependentes. Bloquear por ambiente e semente, contrabalancear a ordem, relatar efeitos por história e incerteza. Definir número de histórias após o piloto e antes da confirmação.

[Método](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md) · [Plano 60d818b](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md) · [Registro 4c4eb22](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md) · [Salvaguardas](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md)

[Critérios de engenharia](criterios.md) · [Registro de execução](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md)
