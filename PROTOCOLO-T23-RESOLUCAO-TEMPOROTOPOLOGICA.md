# EMERGENCE — Protocolo de avanço T23: resolução temporotopológica efetiva

**Data:** 16/12/2026  
**Decisão de Paulo:** "Vamos de E2."  
**Estado:** orientação pré-execução para Claudinha; avançar ao T23.  
**Plano canônico:** [PLANO-TESTES-REFATORACAO.md](PLANO-TESTES-REFATORACAO.md).  
**Antecedentes:** [protocolo T21/T22](PROTOCOLO-T21-T22-GEOMETRIA-CERTIFICADA.md), [continuidade H2/E2](CONTINUIDADE-T21-T22-H2-E2.md), [T22 CPU — PR #29](https://github.com/paulosince/emergence/pull/29), [complemento A/B/C — PR #30](https://github.com/paulosince/emergence/pull/30), [relatório consolidado](https://github.com/paulosince/emergence/blob/9f9885d02c9f07397fae53ab99254fcce7a4b9f5/auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md). Referência T23 ancorada à revisão `9f9885d02c9f07397fae53ab99254fcce7a4b9f5` do PR #30, sem depender de merge.

## 1. Decisões vigentes e pergunta do T23

**E2 é a implementação candidata selecionada para aritmética geométrica constitutiva em CPU.** Não voltar a testar H/H2/SEL como disputa principal nesta rodada. Preservar seus códigos, provas, resultados e contraprovas; SEL é alternativa futura se a distribuição real de consultas justificar. Float64 bruto não pode decidir colisão, crescimento ou propagação. Float64 para observação/interpolação visual não constitui estado nem autoriza decisão científica.

- Coordenadas espaciais candidatas em `i64`, 100 pm por unidade.
- E2: amplitude D exata = máximo entre amplitudes por eixo das quatro extremidades e raio de comparação. Até D=796 ticks, i64; até D=1.295.441 ticks, i128; fora da faixa, E (i128 checked e fallback de 512 bits) conforme prova do predicado. A 100 pm, limites físicos de 79,6 nm e 129,5441 µm. Os limites em ticks são do predicado específico; não estendê-los a outras fórmulas.
- Tempo candidato: `u64` e 1 ns/tick, com origem explícita e parametrização por experimento.
- Magnitudes: inteiros escalados, escala ainda aberta. Não fixá-la por analogia a espaço/tempo.
- Uint: limiar estrito, consumo integral, chegada contribui por sua janela; refratariedade impede emissão, não integração; ao término, emitir se estoque superar limiar, conforme contrato consolidado. Nenhuma regra alterada neste teste.

Os resultados de CPU do T22 e complemento justificam avançar; GPU não foi exercitada e permanece bloqueada. Não declarar equivalência CPU/GPU. Não confundir escolha de E2 para o próximo ensaio com autorização de reescrever o motor, mesclar PRs, alterar experimentos ou consolidar quantum físico. Manter placar rastreável: distinguir T22 CPU executado/aceite e T22 GPU pendente; nenhum novo teste oficial pela simples criação deste protocolo. Documentar eventual atualização formal somente segundo o aceite de Paulo.

**Pergunta:** quais representações temporais e espaciais, e quais políticas de discretização/cálculo, preservam as propriedades constitutivamente relevantes do modelo no recorte investigado, com menor custo?

Um disparo de Uint é conteúdo mínimo desvelado segundo CLEAR e habilita malhas a jusante. Erro de cálculo que altere topologia, incidência, chegada, expiração, refratariedade ou disparo é constitutivamente inadmissível. **Zero tolerância a divergências aritméticas para o mesmo contrato e as mesmas entradas representadas.** Para diferenças entre resoluções, não presumir equivalência: medir perdas por quantização e avaliar explicitamente as propriedades afetadas.

## 2. Método: distinguir quatro coisas que não podem ser misturadas

1. **Quantum de representação:** unidade de cada tick espacial/temporal.
2. **Correção numérica:** se operações implementam exatamente a matemática sobre valores representados, com largura suficiente e conversões dimensionais corretas.
3. **Resolução constitutiva efetiva:** distinções/eventos/relações observáveis que sobrevivem à escolha de quantum e política. Um quantum pequeno, por si só, não demonstra suficiência do modelo.
4. **Desempenho físico da infraestrutura:** latência de processamento, frequência do relógio, jitter, throughput, memória e deadline de tempo real. Não confundir quantum lógico de 1 ns com capacidade física de distinguir/processar eventos a 1 ns. Os testes T58a/b no motor representativo (repouso e pico de utilização, incluindo 5/15/20 ms conforme plano) continuam pendentes e não podem ser substituídos por este kernel.

A resolução efetiva deve ser medida em cenas/traços pareados, não escolhida para se parecer com a resolução de outra grandeza. A escolha é por evidência, nunca por preferência de prefixo ou tipo.

## 3. Preparação obrigatória antes de qualquer execução

- Fixar manifesto com fonte física de entradas (unidades SI ou razões exatas), entidades/identidades, posição/origem, velocidades, tempos, duração/refratariedade, raios, limiares, regras de contato e crescimento, sementes, versões e hashes. Declarar situações sintéticas/adversariais e não chamá-las de fisiológicas. Preservar fontes e dados originais; nada de cópia de cópia ou reconstrução silenciosa.
- Construir cada combinação diretamente a partir da **mesma fonte primária não quantizada naquela grade**. Não obter 10 pm interpolando fixtures que já foram discretizados a 100 pm; não derivar escalas sucessivas umas das outras. Registrar separadamente erros de entrada, transformação, atraso e decisão.
- Usar oráculo independente em precisão exata quando possível: inteiros arbitrários e razões, comparação por desigualdades inteiras, intervalos certificados para grandezas irracionais. Python pode ser instrumento de auditoria, nunca parte do caminho crítico. Para raízes ou somas de raízes, usar isolamento/refinamento certificado; se a igualdade exata não puder ser decidida pelo oráculo, explicar o limite e não rotular como acerto. Complementar a referência fina com oráculo matemático, quando o objeto permitir.
- Registrar sequência de eventos por identidade, emissão, incidência, chegada, expiração, consumo, refratariedade, solicitação/decisão espacial e topologia. Não reduzir comparação à quantidade de disparos ou soma final. Encontrar a primeira divergência, sua causa e efeito a jusante. Registrar posição relativa e instante físico de referência.
- Conferir explicitamente unicidade de IDs, entrada completa, manifestação de grupos, tipos, sinais, válidos/inválidos e ausência de decisões silenciosamente descartadas. Se quantidade de eventos divergir, nenhuma seleção posterior pode ocultar isso.
- Reutilizar provas, predicados, verificadores e contratos das rodadas anteriores sem alterar suas fontes. Fixar versão do compilador, flags, parâmetros e critérios antes de medir. Toda mudança nova isolada, com diff, baseline e evidência.
- Executar exclusivamente nas VMs do GitHub Actions, inclusive compilação e smoke tests. Nenhum teste local, compra de GPU, alteração de plano ou provisionamento de máquina.

## 4. Matriz de resoluções

### 4.1 Tempo (mantendo as entradas físicas e espaço fixos)

| Quantum | Ticks em 1 s | Papel |
|---|---:|---|
| 1 ms | 1.000 | Controle grosseiro solicitado |
| 1 µs | 1.000.000 | Comparação intermediária |
| 1 ns | 1.000.000.000 | Candidato atual |
| 1 ps | 1.000.000.000.000 | Referência mais fina |
| 1 fs | 1.000.000.000.000.000 | Referência adicional se necessário |

Testar também valores próximos aos limites de decisão e, se a referência mais fina ainda não convergir no recorte, propor granularidade adicional justificada (ex.: as). Não usar todas as escalas por hábito. Separar custo de quantum e de largura: manter o mesmo horizonte físico de comparação, empregar largura suficiente (u64/u128 ou referência arbitrária) sem render o caso inválido por construção; comparar larguras isoladamente quando viável. Por exemplo, em u64, 1 ns abrange ~585 anos, enquanto 1 ps abrange ~213,5 dias. Não misturar horizonte máximo de representação com horizonte efetivamente simulado.

### 4.2 Espaço (mantendo a fonte temporal e parâmetros físicos fixos)

| Quantum | Unidades em 1 µm |
|---|---:|
| 1 µm | 1 |
| 100 nm | 10 |
| 10 nm | 100 |
| 1 nm | 1.000 |
| 100 pm (candidato) | 10.000 |
| 10 pm | 100.000 |
| 1 pm | 1.000.000 |

As duas últimas são referências de convergência propostas, não novas escolhas operacionais. Adaptar se as fontes físicas tiverem granularidade diferente; declarar limite. Não perder geometrias de referência por grade fina que exceda i64: se necessário, usar origem local exata comprovando invariância, ampliar o oráculo, ou registrar a limitação. Nenhum clipping ou saturação silenciosa.

Para cada grade: registrar quantum, precisão de representação, maior amplitude física, custo de conversão e distribuição de D. **Medir, em 100 pm e nas demais escalas, quanto realmente entra em i64 provado, i128 provado, i128 checked e 512 bits.** A vantagem observada do i64 no T21/T22 foi em amplitudes pequenas; não demonstrou que essa faixa é dominante na resolução de 100 pm. Isolar a influência de uma grade fina sobre a rota E2 e sobre a quantidade de candidatos/colisões/topologia.

### 4.3 Matriz conjunta

Fase inicial: variar uma dimensão de cada vez com a outra em referência suficientemente fina ou exata. Depois avaliar combinações dos candidatos sobreviventes, obrigatoriamente 1 ns × 100 pm, as referências imediatamente mais finas e os vizinhos mais grosseiros, para identificar efeitos que só aparecem na combinação espaço/tempo. Incluir confronto final com referência mais fina/exata. Não rodar produto cartesiano enorme sem pergunta específica; declarar cobertura, usar orçamento prévio de jobs e ampliar só quando divergência exigir. Magnitudes iguais em valor físico em todos os pares; se a escala de magnitude precisar variar, isolar como comparação adicional para não atribuir seu erro ao espaço/tempo.

## 5. T23-A — Quantização espacial, topologia e capacidade de E2

Reutilizar 34.269 casos válidos da geometria certificada para regressão na respectiva representação, sem reinterpretar seu scale. Acrescentar **fonte física independente** com posições e raios sub-100 pm, para comparar as escalas sem predeterminar a vencedora. Manter casos regulares, fronteiras adversariais e situações dinâmicas reduzidas separados.

Testar, por escala:
- dupla de segmentos/pontos: distâncias abaixo, iguais e acima de um limite; tangência, cruzamento, separação, degeneração, quase paralelismo, raios zero e extremos representáveis;
- crescimento local/seleção de ramo entre alternativas de proximidade (reutilizar regra vigente e grupos de crescimento), incluindo empate exato versus empate criado por discretização, expansão, movimento e poda em fixtures, se o contrato já existir;
- conservação de identidades, posição, invariância por translação e permutação; cruzamento da fronteira de cubos e AABBs conservadoras para presença e influência (quando mecanismo e contrato de alcance existirem);
- vizinhanças de D=796 e D=1.295.441 (−1/igual/+1), diferentes raios e amplitudes; i64/i128/512; comparação inteira exata de referência para verificar cada caminho;
- deslocamentos menores que uma célula de grade repetidos, crescimento acumulado que desapareceria por arredondamento a cada passo e trajetórias que atravessam uma fronteira de contato; comparar quantização de posição absoluta versus incrementos, somente como políticas explícitas. Não inventar taxa/método de crescimento. Medir erros de posição, frequência de empate, conectividade e primeira mudança topológica;
- busca de candidatos AABB: zero falso negativo em relação à semântica de candidatos da **mesma representação** (colisão e tangência). Medir falsos positivos e custo da fase de decisão. Não confundir AABB com prova de interação. Se a representação grosseira ocultar candidatos da referência física, registrar quantização, não alegar equivalência.

Para quantizar coordenadas/raios, declarar candidatos de política (p.ex. arredondamento ao mais próximo com empate definido para coordenada e expansão conservadora para caixa de seleção). Testar limites de cada política. Não expandir a geometria constitutiva só para recuperar colisões perdidas sem autorização; margem conservadora de AABB é distinta do raio físico. Não encobrir perdas por epsilon nem modificar a regra de tangência/colisão.

**Medidas A:** erro absoluto espacial em unidades físicas (máx, mediana, quantis e casos zero), decisões ternárias/binárias, topologia e relações de vizinhança, mudanças de alternativas/empates, cobertura AABB, D por consulta em µm e ticks, rotas E2 por estrato, overflow e eventuais custos de adaptação. Se a grade de 100 pm não preservar fronteiras relevantes contra fonte mais fina, apresentar contraexemplo e recomendação de grade, nunca escondê-lo.

## 6. T23-B — Discretização temporal e ordenamento causal

Reutilizar os controles T18/T19 e contrato Uint T07–T17/T20. Construir calendários físicos racionais independentes da grade, com instantes exatamente representáveis e instantes subquantum, próximos à metade de tick e às fronteiras (anterior/igual/posterior). A origem temporal é a mesma em todas as comparações, não se move para melhorar resultado.

Testar:
- eventos simultâneos de fato, adjacentes, subquantum, diferentes intervalos de emissão/chegada, eventos distintos que se tornam empatados na grade e mudanças de ordem por política. Nunca transformar empate num fenômeno de simultaneidade física sem registrá-lo; não desempatar pela ordem de chegada de threads, ID ou fila. Se o contrato vigente manda processar eventos do mesmo instante conjuntamente, preserve-o dentro de cada representação; reportar os empates introduzidos quando comparado à referência.
- atrasos estritamente positivos, inclusive menores que 1 tick; distância zero e casos inválidos discriminados. Nenhum atraso físico positivo vira comunicação fantasma instantânea. Não esconder a necessidade de quantum mais fino com um mínimo arbitrário; comparar política com piso de 1 tick como hipótese explícita e medir o erro introduzido.
- chegada/expiração/fim da refratariedade no instante anterior, igual ou posterior; integração acumulada e consumo; chegadas simultâneas em permutações distintas; janela refratária com estoques que desaparecem ou ultrapassam limiar; fim de janela sem nova incidência. Utilizar o contrato exato e independente; não modificar sua convenção de fronteira.
- horizonte longo, relógio perto de limites, origem deslocada conservando evento relativo, add/multiplicação checked, rejeição de tempo negativo inválido e overflow. Testar tempo absoluto e duração separadamente. Não confundir mudança de unidade com mudança de resultado.
- sequência longa de eventos esparsos e densos; não avançar por ticks vazios, evento lógico permanece distinto do loop de hardware. Os testes não devem introduzir filas/bloqueios globais ou ações sem percurso.

Registrar política de quantização candidata para instantâneo/duração (incluindo empate de nearest-even, teto e piso como controles). Para tempo de propagação, teto é candidato conservador; piso/nearest que antecipem chegada ou zerem atraso positivo são contraprovas, não opções adotáveis sem justificação e prova de preservação causal. Diferenciar precisão do carimbo temporal de política física. Medir efeito sobre janelas (duração quantizada vs fim absoluto, quando a representação permitir) e não mudar regras constitutivas.

**Medidas B:** desvios de chegadas e expirações em segundos/ticks, erros de duração, empates fabricados, inversões de ordem, adiantamentos/atrasos, desaparecimento de janelas, divergências de disparo/identidade/topologia, primeira divergência a jusante, capacidade e abrangência. Comparar eventos no tempo físico, não só contagens de ticks.

## 7. T23-C — Distância, velocidade, atraso e acumulação

Reutilizar controle exato de 504 casos do complemento (496 dentro da capacidade, 8 capacidades explícitas), preservando o resultado de referência. Para segmento retilíneo e velocidade constante positiva p/q em ticks espaciais por tick temporal, com Q = distância ao quadrado em ticks espaciais²:

- Teto candidato: menor n inteiro não negativo tal que (n·p)² ≥ Q·q².
- Q>0 implica n≥1; a política garante não antecipação para o segmento representado.
- O cálculo deve comparar números exatos ou usar raiz inteira exata sem arredondar antes o comprimento físico. Se houver redução por MDC de razões, provar equivalência e medir custo. Testar também o método de duas quantizações (controle) e Float64 bruto (controle), sem delegar decisões do candidato a eles.
- Não reutilizar o limite de D do predicado E2 como prova de segurança dos produtos de distância/velocidade/tempo. Dimensionar intermediários e larguras próprios. Fornecer fallback exato onde necessário ou falha explícita de capacidade; nunca converter a falha em tempo zero ou não incidência. Testar timestamp t0+n checked.
- Comparar ceil, nearest/piso como contraprovas e propostas de distribuição de resíduo **local** entre etapas, apenas quando tiverem definição causal segura. Separar atraso de cada travessia do atraso cumulativo. Teto por segmento pode adicionar até quase 1 tick de erro por segmento; não presumir invariância por particionamento. Não aceitar redução de atraso local a zero para corrigir soma final.
- Ensaiar o mesmo caminho físico com número de segmentos diferente (1, vários e centenas/milhares), segmentos de comprimentos iguais/desiguais, velocidades fixas e representantes de razões diferentes; testar soma de comprimentos, inclinação, cancelamentos e necessidade de precisão. Para caminhos poligonais com raízes não racionais, não somar raízes previamente arredondadas como oráculo; usar representação exata onde viável ou intervalos certificados com refinamento. Se o oráculo não resolver a igualdade, registrar inconclusivo. Percursos curvos/velocidades variáveis só se contrato explícito e oráculo adequado; caso não existam, listar pendência.
- Qualquer política que preserve "fase" ou resíduo deve ter origem física local e transporte explícito. Proibir consulta a estado etéreo, hora global de chegada ou informação além da vizinhança para corrigir etapas já concluídas; o oráculo de auditoria pode analisar globalmente o traço, mas não operar o fenômeno. No teste integrado, propagação causal não pode bloquear a origem esperando todo o caminho ou voltar para corrigir incidências.

**Medidas C:** erro por segmento, erro acumulado versus referência de caminho, dependência do particionamento, antecipações, duração e ordem de chegadas, efeito da escala espacial e temporal conjugada, overflow, custos da conversão e da manutenção local de eventual estado auxiliar. Comparar separadamente efeito da quantização espacial prévia e da quantização temporal. Entregar uma matriz de política de atraso × quantum, com recomendação e contraexemplo. Não fixar uma política definitiva antes do aceite de Paulo.

## 8. T23-D — Traços temporotopológicos integrados (fixtures pequenas, não motor completo)

O fenômeno não pode ser validado exclusivamente por kernels isolados. Montar bancada Rust mínima, sem alterar runtime histórico, com Utrd/Uint, Upro de propagação/ramos, convergência em Uint e, **somente onde houver contrato existente**, Ustr/alcance local guiando crescimento. Reutilizar o menor núcleo Uint avaliado, geometria E2 e conversão candidata. Não inventar mecanismo neurobiológico para completar fixture. Toda situação sintética deve estar declarada.

Cenários mínimos:
1. incidência isolada, duas simultâneas, muitas chegadas convergentes com tempos/durações diferentes;
2. caminhos de comprimentos/velocidades distintos que chegam no mesmo instante de referência ou quase simultâneos; distinguir criação artificial de empate;
3. Uint próxima ao limiar, atravessamento estrito, consumo, integração durante refratariedade e emissão na liberação; permutar ordem de disponibilização computacional de chegadas no mesmo instante lógico;
4. colisão/tangência/crescimento/seleção de ramo altera conectividade e depois disponibilidade de incidências; comparar mesmo cenário da referência fina e das escalas;
5. cadeia causal de várias Uints e Upros com relógios locais e estados independentes; nenhuma antecipação de disparo em unidade distante, nenhuma consulta instantânea; rastrear propagação de divergência por múltiplos níveis;
6. eventos esparsos (longo tempo sem atividade), carga densa de unidades independentes e convergentes, múltiplos tamanhos de saída. Nenhuma unidade criada ou eliminada pelo mecanismo instrumental de observação.

Referência: simulação independente do contrato com tempos físicos racionais/exatos ou intervalos adequados; mesmas identidades, parâmetros e relações, diferenças de topologia declaradas. Registrar traços de cada operação. Para cada divergência, indicar primeira causa (espaço, tempo, política de quantização, capacidade, implementação, contrato ou insuficiência de oráculo) e consequências, não apenas diferença de total. Não antecipar T24–T36 (AABB dinâmica completa, índice, domínio, concorrência causal) nem alegar validação do EMERGENCE multicore completo.

## 9. T23-E — Magnitude de integração (controle e convergência isolada)

A escolha do tipo inteiro permanece; o quantum de magnitude não está fechado. Reusar T20, T22 e Ensaio C, sem ultrapassar escopo de T23:
- Comparar escalas explícitas já usadas em T20/T22 (p.ex. 10, 10³, 10⁶, 10⁹ ticks por unidade de magnitude, quando compatíveis com o objeto). Fonte racional comum mais fina, limiar estrito, contribuições próximas ao limiar antes e depois de quantizar, longas somas, expirações, consumo e capacidade.
- Separar perdas na conversão da entrada (incluindo limiar e contribuições) de operações exatas posteriores. Avaliar erro de magnitude, resíduos, alteração/supressão de disparo e ordem em casos compostos. Não escolher scale apenas por menor erro médio; uma decisão de disparo não pode ser ignorada.
- Fixar a magnitude na referência ao variar tempo/espaço; no confronto conjunto final, testar a escala candidata quando houver uma proposta e distinguir efeitos de cada variável. Não inferir parâmetros biológicos nem lhes atribuir unidades sem contrato.
- Não reimplementar paralelismo já medido sem motivo. As medições existentes 1,4–2,2× são de redução, não do runtime; criação de threads por lote foi desvantajosa em muitos cenários, não prova contra workers persistentes. Se comparar execução serial e lotes nesta fase, manter mesma sequência constitutiva e contabilizar sincronização; não introduzir fila/barreira global. A organização multicore fica para T31–T36.

## 10. Benchmark e perfil de geometria real (custo e capacidade)

Comparar em duas condições distintas, obrigatoriamente:

1. **Mesma sequência de eventos e consultas**: isolar custo do tipo, largura, unidade e operação com entrada física equivalente (reportar grupo comum e exclusões, sem esconder divergências da análise de correção).
2. **Dinâmica representativa da fixture**: permitir que representações diferentes alterem número de eventos/colisões/candidatos e medir custo total, sem apresentar esse ganho como eficiência equivalente quando há perda de conteúdo.

Medir por escala, política, cenário, carga, rota e arquitetura:
- duração total, consultas/incidências por segundo, ns por consulta, latências (mediana, p95/p99 quando a amostragem permitir; rotular percentis de lotes), dispersão, número de operações, custo de conversões e limites;
- capacidade de i64/u64/i128/512, número de fallback, erros/rejeições, distribuição de D físico e em ticks, custo das rotas, memória (bytes por unidade/consulta/evento, temporários, alocações, RSS incremental), conjuntos quentes e conjuntos maiores que cache quando possível;
- tempos por componente: geometria, conversão atraso, agenda local/Uint e decisões. Comparação com baseline anterior em mesmo ambiente, mesma entrada/contrato e trabalho equivalente. Não comparar F incorreto com E2 como equivalentes; F apenas diagnóstico. Separar velocidade de kernel de velocidade end-to-end;
- comparação entre CPU x86-64 e ARM64 (mesmos flags, registro de modelo, latências relativas dentro do mesmo job), ao menos duas réplicas por arquitetura quando viável, ordem de modos rotacionada; registrar quando x86 cair em modelos diferentes. Limitar novas tentativas de CI e reportar incerteza. Não insistir em explicar a anomalia i128 do ARM agora; mantê-la registrada. A prova de correção não depende de preferir desempenho dessa faixa.

**Perfil observacional de cenas existentes:** se saídas/logs já preservados de V19/V20.x permitirem reconstruir as consultas sem alterar geometria, analisar read-only a distribuição de D, extensões e raio por grupo, em unidades físicas, rota que E2 usaria a 100 pm e em grades vizinhas. Registrar exatamente quais dados/consultas existem e se são representativos; não inferir D de tamanho total do Sdom ou apenas da distância entre dois somas. Se não houver traços de consultas, instrumentar somente a bancada isolada e deixar coleta em motor representativo pendente para futuros testes. Não alterar cenas, robô, côclea, Ustrs, versões fechadas ou regras de crescimento para obter perfil. Reconsiderar SEL somente com evidência de prevalência/custo real que justifique sua complexidade. E2 permanece escolhido nesta rodada.

Não simular GPU. A futura adaptação ao substrato será discutida separadamente. Manter interfaces matemáticas e evidência de equivalência independentes da CPU, sem criar codepaths fictícios ou mudar persistência/atenção. Registrar limites de capacidade e requisitos para futura avaliação em hardware GPU real.

## 11. Aceitação, convergência e escolha (antes de T24)

Dois eixos de avaliação, não confundíveis:

**A — Correção da implementação no domínio representado (obrigatória):**
- zero decisões geométricas/temporais/limiar divergentes do oráculo no mesmo quantum, mesma política, mesma entrada e contrato;
- zero estouro silencioso, descarte, antecipação por erro de cálculo, ordem artificial determinando disparo ou falso negativo de AABB no contrato de candidatos;
- nenhuma contribuição perdida; preservação de causalidade e identidade; invariâncias e caminhos E2 conferidos; capacidade insuficiente explícita, não tratada como resultado físico;
- traços por configuração de compilação/hardware equivalentes quando o contrato e entradas são os mesmos. Repetir builds controle overflow-checks e release. Não promover falha de CI a resultado aceito.

**B — Fidelidade e suficiência da representação (questão científica):**
- comparar cada grade e política com referência física/fina independente, identificar primeira divergência e avaliar as propriedades constitutivamente relevantes. Divergências de disparo ou topologia são **resultados críticos**, mesmo se explicadas por discretização legítima; não estabelecer tolerância percentual que as torne automaticamente aceitáveis.
- Entradas de fronteira propositadamente subquantum podem ser indistinguíveis em qualquer grade finita. Não usar isso nem para invalidar genericamente toda representação nem para aprovar todas: caracterizar quais diferenças deixam de ser representáveis, qual é o recorte físico do fenômeno e quais propriedades o modelo exige. Definir previamente classes de eventos que precisam ser distinguíveis e tolerâncias de erro físico contínuo justificadas pelo contrato/escopo; se não houver suporte para a tolerância, reportar como caracterização, não inventar um valor. Qualquer decisão de aceitar perda por discretização é explícita de Paulo.
- Buscar convergência em refinamentos sucessivos e referências independentes. Resultado idêntico a fixture que já tinha aquela grade não é convergência. Se uma escala mais fina mudar traços relevantes, a escala grosseira não está demonstrada suficiente naquele recorte. Se a referência também mudar, ampliar rigor/precisão ou declarar inconclusivo. Não declarar validade universal, validade neurobiológica ou equivalência de substrato por corpus finito.
- Recomendar **a escala mais econômica entre as que preservem as propriedades exigidas no recorte**, com margem e capacidade justificadas; não minimizar quantum por estética, não sacrificar segurança em favor de velocidade. É permitido que a recomendação seja manter 1 ns e 100 pm provisórios, mudar um deles, ou solicitar investigação adicional. Decisão final de quantum/política/magnitude pertence a Paulo, após relatório.

## 12. Entrega, rastreabilidade e parada

Trabalhar em branch de auditoria separado/sucessor ancorado ao commit do PR #30; documentar relação com #29/#30. Não mesclar, alterar main, versões históricas, motor operacional ou arquivos consolidados sem autorização. Preservar plano, registro dos 70 testes, código, prova, manifesto, fixtures, oráculos, resultados brutos (incluindo falhas e divergências), logs de compilação e CI, amostras de desempenho, hashes e links de runs/commits. Verificar artefatos após push. Workflow verifica matriz esperada e todos os traços: presença, ausência de duplicatas, hashes, contagens, invariantes. Não basta imprimir "divergente" sem reprovar o controle de correção; diferenças intencionais de discretização são registradas como resultado experimental, não mascaradas.

Entregar:
1. resumo executivo simples: **qual escala de tempo, qual escala espacial, qual estratégia de atraso, qual escala de magnitude; o que os testes realmente demonstram e o que ainda é hipótese**;
2. tabelas e gráficos de convergência (erros físicos, divergências discretas, empates, primeira mudança, rotas E2);
3. comparação de custo e capacidade por combinação, CPU e carga, explicações medidas vs inferidas;
4. traços de casos ilustrativos (por ex. incidências que empatam em grade grosseira e que não empatam em grade fina, ou evento que muda disparo), inputs e oráculo;
5. recomendação técnica e decisões que Paulo precisa tomar; separar T22 CPU/GPU, T23 e T58;
6. checklist dos 70 testes com estado real, sem contar subensaios A–E como novos T.

**Parar ao concluir a caracterização do T23 e apresentar os resultados a Paulo.** O teste seguinte do plano é T24 — AABB de presença, mas só após apreciação deste relatório e definição das decisões necessárias. Não antecipar T24, adotar políticas no runtime, simular GPU ou alterar o estado canônico do Sdom. Priorizar reprodutibilidade, exatidão constitutiva e eficiência demonstrada, nesta ordem.
