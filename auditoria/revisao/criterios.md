[EMERGENCE](../../README.md) / [Revisão dos testes](README.md)

# Revisão dos 70 critérios da refatoração

**19/12/2026 · Avaliação do desenho.** Cada número abre o enunciado na revisão de referência do [plano de testes](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md). Para consultar o estado das execuções e decisões, veja o [registro de ensaios](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md). Um critério concluído em um recorte pode ter cobertura parcial quando aplicado ao motor completo.

| Parecer | Itens | Interpretação |
| --- | --- | --- |
| Adequado | 27 | O enunciado permite verificar o objetivo local. |
| Parcial | 25 | Há um resultado interpretável dentro de um recorte. A conclusão mais ampla exige controles adicionais. |
| Especificar | 10 | Falta decidir uma regra, um limite ou como medir a resposta antes de julgar o resultado. |
| Revisar | 8 | Há risco de aceitar uma conclusão indevida. O texto indica como torná-la testável. |

## Blocos

| Intervalo | Pergunta principal |
| --- | --- |
| [T01 a T06](#t01-a-t06) | O que deve sobreviver à mudança de motor? |
| [T07 a T17](#t07-a-t17) | O que um disparo demonstra? |
| [T18 a T23](#t18-a-t23) | A grade preserva o fenômeno? |
| [T24 a T30](#t24-a-t30) | Onde algo pode estar ou agir? |
| [T31 a T36](#t31-a-t36) | O paralelismo preserva a causalidade? |
| [T37 a T44](#t37-a-t44) | Preparar uma unidade é acessá-la? |
| [T45 a T51](#t45-a-t51) | O que persiste quando se salva um estado? |
| [T52 a T56](#t52-a-t56) | Uma regra de plasticidade produz aprendizagem? |
| [T57 a T62](#t57-a-t62) | Quais prazos o motor realmente cumpre? |
| [T63 a T70](#t63-a-t70) | Quanto do que vemos pertence ao fenômeno? |

## T01 a T06

**O que deve sobreviver à mudança de motor?** T01 a T06 delimitam as referências. O registro encerrou esse bloco para a entrada na Uint local. Uma fonte incompleta precisa ficar visível quando a comparação depende dela.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T01](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L30)** · Congelamento da referência | Parcial | Congelar a versão, os estímulos e as condições iniciais. | Confirme que um segundo leitor recupera os insumos. Para capturas ou sementes ausentes, indique exatamente qual comparação fica impossível. |
| **[T02](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L31)** · Proveniência de mecanismos | Parcial | Atribuir a origem de cada mecanismo. | Separe decisão de Paulo, leitura neurobiológica, inferência e convenção. Reabra ao incluir Ustr, contato, revisão e sobrevivência. |
| **[T03](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L32)** · Execução de referência | Adequado | Registrar uma referência executável. | Compare instantes, relações, identidades e ordem, inclusive quando o total de eventos coincide. Mantenha os dois recortes históricos separados. |
| **[T04](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L33)** · Portabilidade isolada | Parcial | Verificar a portagem das operações preservadas. | Localize o primeiro evento divergente. Repita após integrar relógio, transporte e crescimento, que foram avaliados em recortes próprios. |
| **[T05](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L34)** · Mudança científica explícita | Adequado | Distinguir correção intencional de regressão. | Guarde o contraexemplo e a resposta das duas regras. A remoção de uma trava de identidade de emissão não define acesso a conteúdo. |
| **[T06](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L35)** · Rastreabilidade de ensaio | Adequado | Permitir que outra pessoa confira a execução. | Recupere a evidência por versão e hash. Faça o verificador falhar se receber zero arquivos, um conjunto incompleto ou uma revisão errada. |

Repetir a proveniência a cada mecanismo novo. Comparações históricas da V19 e da V20.4 conservam escopos diferentes. Não existe soma de equivalências locais que, por si, ateste o motor inteiro.

[Proveniência](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T02-PROVENIENCIA-CONSTITUTIVA.md) · [Voltar ao índice](#blocos)

## T07 a T17

**O que um disparo demonstra?** Os casos medem o contrato aritmético e temporal da Uint. Os 15 testes do componente não correspondem um a um aos 11 critérios deste bloco. Uma função pode cobrir vários casos.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T07](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L39)** · Incidência isolada | Adequado | Somar e retirar uma incidência. | Compare o instante de expiração com a agenda e identifique qual contribuição saiu. Não basta voltar a zero. |
| **[T08](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L40)** · Sobreposição | Parcial | Somar janelas de durações distintas. | O núcleo usa magnitudes não negativas. Inibição por sinal negativo exigiria outro contrato e outra bateria. |
| **[T09](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L41)** · Simultaneidade | Parcial | Resolver chegadas simultâneas. | Há 24 permutações de quatro entradas. Repita com remessas parciais sob concorrência, preservando a noção de lote completo. |
| **[T10](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L42)** · Limiar estrito | Adequado | Separar igualdade de ultrapassagem. | O caso 13 > 12 dispara com uma entrada. Isso testa o comparador. A atribuição de acesso exige outras provas. |
| **[T11](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L43)** · Consumo da integração | Adequado | Consumir sem descontar em dobro. | Depois de consumir A e B, introduza C e atravesse os antigos vencimentos. C deve permanecer. |
| **[T12](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L44)** · Integração refratária | Adequado | Integrar durante a refratariedade. | Acompanhe a soma durante o bloqueio, antes de qualquer emissão seguinte. |
| **[T13](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L45)** · Bloqueio de emissão | Adequado | Bloquear apenas a emissão. | Force várias somas acima do limiar antes da liberação e verifique os registros de chegada. |
| **[T14](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L46)** · Fim da refratariedade — integração suficiente | Adequado | Reavaliar na liberação. | O lote vazio no instante devido deve permitir emissão se o saldo ainda ultrapassa o limiar. |
| **[T15](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L47)** · Fim da refratariedade — integração insuficiente | Adequado | Não emitir com saldo insuficiente. | Teste abaixo e na igualdade, depois verifique se a unidade volta a receber normalmente. |
| **[T16](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L48)** · Fronteira temporal | Adequado | Julgar um instante como conjunto. | Expire, receba e libere no mesmo instante. Compare a identidade das contribuições, não só o disparo. |
| **[T17](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L49)** · Ciclos e conservação contábil | Parcial | Conservar entradas em ciclos longos. | A trajetória de 20 mil instantes testa a unidade. Repetição de entrega após consumo ou migração requer controle no transporte. |

A janela `[chegada, expiração)` e o consumo integral são convenções da bancada. Permutar um lote já completo não testa o protocolo que decide quando o lote está completo.

[Testes da Uint](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint_tests.rs#L25-L167) · [Código da Uint](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint.rs#L87-L143) · [Voltar ao índice](#blocos)

## T18 a T23

**A grade preserva o fenômeno?** O bloco caracteriza resoluções e operações. Valores iguais na grade podem ter representado histórias distintas. A suficiência global das escalas permanece aberta.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T18](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L53)** · Inteiros temporais | Adequado | Distinguir instantes adjacentes e horizontes. | Compare representabilidade, origem, época e capacidade no mesmo horizonte. Resolução nominal não mede latência real. |
| **[T19](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L54)** · Conversões físicas | Parcial | Converter percurso e velocidade em atraso. | Três trechos de 1/3 ns somam 1 ns. O teto por trecho produz 3 ns. Acumular e arredondar pode criar saltos de duração zero. Compare cada passagem. |
| **[T20](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L55)** · Limiar e erro acumulado | Parcial | Separar erro de entrada de erro acumulado. | Acompanhe entradas, saldo, expirações e decisão. Distinguir quantização inicial, ordem de soma e limites de magnitude. |
| **[T21](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L57)** · Precisão espacial | Parcial | Verificar classificação geométrica. | O predicado inteiro decide sobre os valores que recebe. A atualização dinâmica de caixas e os campos de influência ficam para T24 a T26. |
| **[T22](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L61)** · Compilador e substratos | Parcial | Comparar ordens de soma, builds e processadores. | O aceite cobre CPU x86-64 e ARM64. Não cobre GPU. Os 334 de 744 casos adversariais de soma não estimam uma frequência de produção. |
| **[T23](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L62)** · Resolução efetiva | Parcial | Medir o que muda ao alterar a resolução. | Em 1 ns (ne-fim), 17 cenários divergiram. A contagem soma uma unidade por cenário afetado. Desvios só de horário ficam separados. [Ver unidade de contagem](conferencias.md#t23). |

Registre três saídas diferentes para boa parte dos ensaios. Aritmética correta na grade, fidelidade à referência física e impossibilidade de decidir com a informação retida.

[Relatório T23](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) · [Verificador B](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/benchmarks/t23-oraculo.py#L690-L728) · [Voltar ao índice](#blocos)

## T24 a T30

**Onde algo pode estar ou agir?** As caixas restringem buscas. O motor deve distinguir candidato geométrico, contato físico, aceitação temporal e ligação funcional. Confundir duas dessas etapas pode fabricar uma organização.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T24](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L71)** · AABB de presença | Revisar | Conter a geometria ativa e atualizá-la. | Prove inclusão antes de arredondar. Teste máximos que encolhem, eventos simultâneos, contatos no percurso e atualização local com contadores. |
| **[T25](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L72)** · AABB de influência | Especificar | Limitar o alcance de cada efeito no tempo. | Defina horizonte e atraso mínimo por relação. Um elo entre Ustrs não torna instantânea sua influência. Sem suporte finito demonstrado, não cortar o campo. |
| **[T26](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L73)** · Índice espacial | Adequado | Procurar vizinhos sem omitir contatos. | Compare com todos os pares em cenas pequenas, inclusive faces, vértices, divisões, domínios vizinhos e objetos extensos. Aceite candidatos excedentes. |
| **[T27](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L74)** · Nascimento em domínio vazio | Revisar | Testar o primeiro nascimento autorizado. | Separe carregar um espaço, produzir uma unidade provisória e confirmar uma relação. Teste a primeira Uint sem pressupor seu disparo anterior. |
| **[T28](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L75)** · Propagação e colisões | Especificar | Propagar, crescer e resolver colisões. | Faça dois ramos disputarem o mesmo volume. Permute identificadores e ordem física. Preserve o primeiro conflito e a hipótese de resolução local. |
| **[T29](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L76)** · Morte, poda e trânsito | Especificar | Podar sem perder incidências em trânsito. | Compare emissão anterior e posterior à poda. Fixe se o efeito chega, se perde ou é absorvido e por qual processo. Não invente a resposta no teste. |
| **[T30](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L77)** · Não localidade proibida | Parcial | Excluir efeitos sem caminho causal. | Mude apenas uma região remota. Até a primeira chegada possível, o traço local deve permanecer invariável. Audite também leituras, caches e sinais de retorno. |

O primeiro teste de constituição depende de uma sequência causal explícita. Um domínio sem Uints pode ter Utrd e suporte inicial. A palavra vazio precisa designar exatamente o que falta.

[Proposta T24](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/auditoria/PROPOSTA-PROTOCOLO-T24-AABB-PRESENCA.md) · [Decisões S](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-fontes.md) · [Voltar ao índice](#blocos)

## T31 a T36

**O paralelismo preserva a causalidade?** Uma diferença de ordem física entre operações independentes pode ser lícita. Uma inversão de causa e efeito ou uma simultaneidade inventada exige investigação.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T31](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L81)** · Proprietário único | Adequado | Garantir uma única autoridade de escrita. | Registre escritor, versão e intervalo de posse. Envie duas solicitações concorrentes e force a troca de proprietário. |
| **[T32](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L82)** · Interações concorrentes | Parcial | Encontrar corridas entre operações locais. | Intercale entrega, expiração, poda e regulação. Procure duplicação, perda e emissão antecipada. Sucesso em uma amostra não exclui toda corrida. |
| **[T33](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L83)** · Horizonte causal | Especificar | Saber até quando avançar sem dependência externa. | Introduza uma dependência que surja no meio do avanço. O limite precisa incluir crescimento, difusão e sinal de retorno, além do grafo atual. |
| **[T34](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L84)** · Fronteira e migração | Adequado | Transferir posse entre partições sem lacunas. | Cruze uma fronteira enquanto há incidência em trânsito e vencimento pendente. Compare destinatário, instante, geração e consumo com a execução serial. |
| **[T35](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L85)** · Fluxo sem ida e volta bloqueante | Parcial | Evitar espera pela consequência remota. | Atrase deliberadamente o receptor e trace dependências. O emissor deve prosseguir apenas até o horizonte seguro. Meça esperas de infraestrutura em separado. |
| **[T36](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L86)** · Determinismo comparado | Revisar | Comparar serial, multicore e partições. | Não imponha ordem total a eventos independentes. Exija as mesmas dependências, identidade efetiva e instantes. Em sorteios, fixe como o acaso é pareado. |

Defina antes uma relação de precedência entre eventos. Compare tanto os vínculos causais quanto os efeitos de cada lote. Identidade do resultado final ou igualdade de hashes isoladas não resolvem as duas questões.

[Método](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md) · [Voltar ao índice](#blocos)

## T37 a T44

**Preparar uma unidade é acessá-la?** O bloco testa residência e preparação de estado. Se a hipótese de atenção for investigada, é preciso separar o efeito causal da preparação do mero benefício de latência do computador.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T37](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L90)** · Estado canônico | Adequado | Identificar o estado de referência. | Mude um campo persistido e uma cópia de trabalho em momentos diferentes. Confirme qual versão é válida durante cada transferência. |
| **[T38](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L91)** · Preparação direta | Parcial | Preparar até dois níveis relacionados. | Compare o conjunto efetivamente preparado com o conjunto esperado em grafos ramificados. Dois níveis são uma regra de engenharia em teste. |
| **[T39](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L92)** · Extensão por acesso | Revisar | Estender a preparação pelo evento correto. | Distinga receber uma incidência, estar preparado e acessar conteúdo. Uma leitura de arquivo, uma chegada sublimiar e uma emissão exigem traços distintos. |
| **[T40](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L93)** · Retenção e retração | Especificar | Reter ou retirar conforme a dinâmica local. | Defina o que mantém atividade e teste ciclos de preparação sem disparos. Não admita que o próprio cache se mantenha eternamente ativo. |
| **[T41](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L94)** · Preparação territorial | Especificar | Preparar regiões sem Uints. | Separe existência de estrutura de suporte, sinal físico propagado e alcance futuro. Compare regiões sem conexão, com sinal lento e com sinal em trânsito. |
| **[T42](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L95)** · Acesso não constitutivo | Adequado | Excluir interferência de leituras externas. | Compare o observador desligado, ligado e saturado. A leitura não pode criar um evento do modelo. Meça o custo físico separadamente. |
| **[T43](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L96)** · Identidade e reutilização | Adequado | Reciclar espaço sem reciclar identidade. | Retire uma unidade com mensagens antigas em voo, reutilize a posição e confirme que nenhuma referência passa a atingir a nova ocupante. |
| **[T44](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L97)** · Capacidade e saturação | Parcial | Detectar insuficiência de capacidade. | Suba a carga até a fronteira. Exija um registro de insuficiência em vez de poda silenciosa, mudança do limiar ou perda seletiva de entradas. |

Há duas acepções de acesso em circulação. T39 admite estender preparação sem disparo. Na CLEAR v43, o acesso à representação em estudo requer uma integração que culmina em emissão. Use dois registros observacionais.

[Arquitetura das unidades](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/ARQUITETURA-UNIDADES.md) · [Voltar ao índice](#blocos)

## T45 a T51

**O que persiste quando se salva um estado?** Persistência, retomada computacional, continuidade do indivíduo e lembrança de um acontecimento são perguntas diferentes. A bateria de armazenamento responde principalmente às duas primeiras.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T45](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L101)** · Formato e acesso | Adequado | Ler e escrever sem reinterpretar os dados. | Altere versão, unidades, origem temporal e ordem de bytes. Um leitor deve detectar escalas incompatíveis e rejeitar corrupções. |
| **[T46](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L102)** · Persistência incremental | Adequado | Gravar mudanças durante a atividade. | Altere o mesmo estado enquanto há uma gravação em curso. Verifique qual versão chega ao armazenamento ao sair da memória de trabalho. |
| **[T47](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L103)** · Durabilidade sob falha | Parcial | Medir o que sobrevive a uma falha. | Declare o limite da falha simulada. Encerrar um processo não equivale a cortar energia. Distinguir confirmação do sistema e persistência efetiva. |
| **[T48](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L104)** · Estado completo recuperável | Parcial | Recuperar o estado computacional completo. | Compare continuação autorizada com referência ininterrupta em caso instrumental. Inclua relógios, sorteios, sinais em trânsito e entradas ainda não entregues. |
| **[T49](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L105)** · Coerência durante atualização | Especificar | Manter coerência entre componentes. | Defina uma versão válida de leitura. O observador pode atrasar, desde que não misture estados incompatíveis nem devolva efeitos ao motor. |
| **[T50](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L106)** · Economia de armazenamento | Adequado | Comparar custo de armazenamento. | Use a mesma carga e a mesma garantia de durabilidade. Separe gravação, sincronização, compactação e recuperação. |
| **[T51](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L107)** · Continuidade e proteção | Revisar | Separar proteção, continuidade e restauração. | Transforme o item em avaliação documentada de limites e de autorização. Uma comparação de bytes não estabelece identidade de indivíduo. |

Restringir corrupção e interrupções a casos instrumentais aprovados. O sucesso de um carregamento não autoriza bifurcar trajetórias de um indivíduo nem demonstra memória de episódios.

[PPC/ADCIF](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md) · [Voltar ao índice](#blocos)

## T52 a T56

**Uma regra de plasticidade produz aprendizagem?** O bloco testa regulação e atualização. Hoje o T54 concentra decisões suficientes para exigir subensaios. Confirmar que uma fórmula é obedecida não mostra o que o sistema aprendeu.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T52](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L111)** · Regulação sem preparação | Adequado | Atualizar sem induzir acesso ou preparação. | Compare regulação isolada e ausência de regulação. Só os estados previstos podem mudar. Procure convocações indevidas do campo relacional. |
| **[T53](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L112)** · Regulação de unidade preparada | Adequado | Conciliar regulação e atividade no mesmo estado. | Faça um reforço coincidir com expiração, acesso e retirada da RAM. Rastreie quem escreveu a versão efetivamente usada na próxima integração. |
| **[T54](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L113)** · Eficiência/confiança/estabilidade | Revisar | Verificar confiança, estabilidade e consolidação. | Separe confirmação, contradição, silêncio, reforço, classe, decaimento e poda. Contraste relações informativas e permutadas sob a mesma quantidade de atividade. |
| **[T55](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L114)** · Atualização temporal diferida | Revisar | Avaliar atualização adiada no tempo. | Cruze duas fronteiras de classe durante uma longa pausa. Compare com referência por eventos. Exponencial positiva não alcança zero em tempo finito. |
| **[T56](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L115)** · Ciclos e neuromodulação | Especificar | Verificar ciclo e neuromodulação autorizados. | Para cada mecanismo decidido, especifique origem, transporte, alvo, efeito e remoção. Controle com ação basal preservada e sinal modulado ausente. |

Proposta para T54 e T55. Fixar a condição de extinção e dizer se a poda depende da estabilidade ou do produto. Uma regra de arredondamento pode alongar ou cortar a vida de um ramo. Demonstrar aprendizagem exige o [contraste de histórias](acesso-e-dinamica.md).

[Regras de plasticidade](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-fontes.md) · [Simulação ilustrativa](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/simulacoes/decaimento-classes-2026-12-18.py) · [Voltar ao índice](#blocos)

## T57 a T62

**Quais prazos o motor realmente cumpre?** O desempenho só é interpretável quando se mede o mesmo trabalho e se verifica a preservação causal. Software mais rápido pode ter eliminado o efeito que deveria simular.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T57](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L119)** · Linha de base de desempenho | Parcial | Distinguir efeito da linguagem e do algoritmo. | Fixe entradas, contrato e trabalho. Se uma mudança altera o número de eventos, separe custo por operação do custo da trajetória alterada. |
| **[T58](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L120)** · Discernimento temporal e tempo real sob carga | Especificar | Testar 5 ms, 15 ms e a faixa vizinha. | Declare prazos físicos por caso, carga, repetições e percentis antes de medir. T58a e T58b precisam das mesmas entradas, mais uma fase de recuperação. |
| **[T59](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L125)** · Distribuição de processamento | Parcial | Comparar divisão de trabalho CPU e GPU. | Exija fidelidade dos traços antes de comparar custo. Inclua transferências e sincronização. Marque como pendentes as combinações sem hardware. |
| **[T60](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L126)** · I/O, memória e transferências | Adequado | Explicar o gargalo físico. | Cronometre computação, filas, cópia e gravação separadamente. Repita com e sem instrumentação para medir interferência. |
| **[T61](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L127)** · Escalonamento causal | Parcial | Medir ganho de escala sem trocar o fenômeno. | Varie recursos com um problema fixo e depois cresça o problema por recurso. Inclua regiões densas, expansão e desequilíbrio de carga. |
| **[T62](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L128)** · Capacidade excedente | Especificar | Estimar margem para novas modalidades. | Declare o perfil real de transdução, a coincidência dos picos e o orçamento do motor. Não extrapole da média de eventos de um único ouvido. |

Em T58, use uma grade de intervalos e compare repouso, pico e recuperação. Relate separadamente eventos distinguíveis e prazos atendidos. Dois eventos podem chegar atrasados e continuar corretamente ordenados.

[Escopo de T58](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md) · [Voltar ao índice](#blocos)

## T63 a T70

**Quanto do que vemos pertence ao fenômeno?** Os testes de interface ajudam o visitante e preservam a observação. T69 é transversal. Um observador capaz de induzir a mudança que descreve compromete todos os ensaios, mesmo que a interface funcione.

| Critério | Parecer | Pergunta ou finalidade | Verificação e limite da conclusão |
| --- | --- | --- | --- |
| **[T63](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L132)** · Sem iframe ativo | Adequado | Verificar navegação e ciclo de vida. | Abra, alterne e feche versões. Procure processos remanescentes na aplicação refatorada e assegure acesso às versões históricas. |
| **[T64](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L133)** · Cena compartilhada V19–V20 | Parcial | Comparar a cena compartilhada. | Verifique unidades, coordenadas, relógios, canais e correspondências entre ouvido e cóclea. Capturas parecidas não bastam. |
| **[T65](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L134)** · Menu e navegação | Adequado | Identificar a versão e navegar por gestos. | Peça a um visitante para localizar o ensaio, a entrada e o resultado sem instrução oral. Registre trocas involuntárias de versão. |
| **[T66](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L135)** · Ajustes e camadas | Parcial | Separar visibilidade de existência. | Compare rastros com camadas ocultas e visíveis. Ligar o desenho de uma Ustr não pode criá-la, consultá-la como estímulo ou alterar sua agenda. |
| **[T67](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L136)** · Cache consolidado | Parcial | Usar o cache de uma versão encerrada. | Teste reabertura sem rede, dados truncados e combinações de versões. Preserve a identidade do conjunto mesmo se a revalidação for opcional. |
| **[T68](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L137)** · Cache de desenvolvimento | Parcial | Evitar confundir execução atual com cópia antiga. | Interrompa atualização no meio de um lote. O observador precisa identificar a origem dos dados e impedir mistura de revisões. |
| **[T69](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L138)** · Reprodução e observação | Revisar | Mostrar o ocorrido sem fabricá-lo. | Compare motor sem interface, gravação isolada e replay. Marque quadros interpolados. Exija traços constitutivos iguais e registre custo e perdas de telemetria. |
| **[T70](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md?plain=1#L139)** · Regressão e publicação | Adequado | Publicar uma versão reproduzível. | Confira a revisão publicada em dispositivos previstos, links, versões e isolamento de resultados. Uma publicação correta não autentica a teoria. |

Antecipar os controles de observação. T63 a T68 podem seguir em paralelo com a construção do instrumento. O aceite da interface e o aceite de uma hipótese científica devem permanecer separados.

[Regras de observação](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md) · [Voltar ao índice](#blocos)

[Oito critérios prioritários](README.md#prioridades) · [Próximos experimentos](experimentos.md)
