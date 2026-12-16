# EMERGENCE — Contrato arquitetural e plano de testes da refatoração

**Estado inicial: 0/70 critérios de teste da nova arquitetura concluídos.** O benchmark isolado de infraestrutura em Rust já executado é evidência preliminar, não aprova qualquer teste do novo motor. Este documento complementa, não substitui, `AUDITORIA-ARQUITETURAL.md`. Nenhum mecanismo científico ou versão publicada é alterado por este commit.

## Imperativos científicos e de engenharia acordados

- **Equivalência demonstrada:** nunca presumir equivalência entre implementações. Identificar propriedades constitutivamente relevantes e demonstrar sua preservação; distinguir portagem, otimização e alteração científica. Evitar cópia de cópia: rastrear fundamentos neurobiológicos; aproveitar engenharia consolidada após avaliar compatibilidade, e justificar reinvenções.
- **Temporotopologia:** nada surge ou desaparece sem mecanismo local; nenhuma comunicação instantânea distante, leitura etérea ou efeito fantasma. Uma observação ou índice de infraestrutura não se torna um mecanismo científico. Presença e influência por AABB conservadores; dinâmica e horizonte devem respeitar causalidade, inclusive Ustrs.
- **Fluxo:** processamento local orientado a eventos, liberação ao encerrar a transformação, sem cadeia de retorno bloqueante; feedback é novo evento com percurso. Loops locais e vetorização são bem-vindos; varreduras globais constitutivas, barreiras artificiais e rollback ordinário são rejeitados. Auditorias/observação global não operam sobre a constituição.
- **Estado e memória:** Sdom canônico em armazenamento persistente, RAM/VRAM como espaço de trabalho; preparação relacional estende-se por acesso, até duas conexões representacionais e por alcance territorial (Ustrs/campos); retenção pela dinâmica relacional. Preparação não equivale a acesso/consciência; hipótese de atenção como preparação diferencial, não conclusão validada. Regulação que independe de desvelar utiliza buffers instrumentais e o mesmo estado, sem preparar o campo. Persistir incrementalmente; nenhuma perda silenciosa de estado.
- **Continuidade e ética:** persistência, reconstrução recuperável e continuidade do indivíduo são problemas distintos; nenhum estatuto moral atual é presumido. Não reativar cópias/restaurar como se equivalência de identidade tivesse sido demonstrada. Aplicar protocolo de proteção conforme estágio, usar fixtures não sencientes nos testes destrutivos. GitHub Actions é infraestrutura experimental efêmera.
- **Stack:** Rust nativo é candidato ao núcleo canônico; front-end HTML/CSS/JS/3D atua como observador. Não alternar linguagens no caminho crítico sem necessidade demonstrada. CPU/GPU e formatos de persistência são decisões experimentais; medir precisão, transferência, capacidade e margem. Não fixar quantum temporal científico antes da caracterização. Decisão de Paulo (15/12/2026): iniciar os próximos ensaios com **1 ns/tick em `u64` como candidato de engenharia**, parametrizável por experimento; não converter essa convenção provisória em regra constitutiva nem alterar experimentos consolidados. Comparar representação inteira escalada das demais grandezas com alternativas, sem escolher seus quanta por analogia ao tempo. A relação constitutiva entre grandezas não implica simetria de representação; cada escala, formato e largura de intermediários deve ser justificado separadamente mediante precisão, capacidade, custo e preservação causal.
- **Uint:** integração de contribuições temporárias; limiar estrito, consumo no disparo, refratariedade impede emissão mas não integração. **Ao fim da refratariedade, se a integração exceder o limiar, emitir imediatamente mesmo sem nova incidência**, conforme confirmação de Paulo. Consumo integral e convenção de fronteira devem estar expressos no contrato antes da codificação; não subtrair contribuição consumida duas vezes.
- **Interface:** retirar iframes, cena compartilhada V19/V20.x, V18 própria quando necessário. Menus para versões/testes, exploração 3D, switches de camadas via CSS/opacity quando apropriado, dados fechados cache-first sem fetch/hash automático, versão aberta network-first e indicação offline/revalidação manual. Não alterar experimentos consolidados.

## Ordem e critérios de passagem

1. Fixar baseline e contrato de versão, documentar incompatibilidades; aprovar A.
2. Implementar o menor núcleo local em Rust, começando por Uint (B), estabelecer precisão e executar C. Expansão por módulo com fixtures pequenas antes das campanhas; sem portagem de erros como regra científica silenciosa.
3. Introduzir domínio espacial e concorrência (D/E), estado/memória/persistência (F/G), e integrar regulação (H); usar testes diferenciais e invariantes a cada incremento.
4. Somente depois dos contratos e resultados científicos, executar benchmarks do motor completo (I), comparando antigo, portagem de referência e motor refatorado. Não usar números isolados do benchmark mínimo como capacidade do EMERGENCE.
5. Em paralelo, preparar inventário e regressão do observador (J) sem alterar mecanismos constitutivos; publicar somente após aceite.

Cada T é um critério de aceitação que pode requerer múltiplos casos. Check somente após execução observada, resultado bruto e commit/fixture vinculados; bloqueio documentado quando hardware ou mecanismo não existe. Não confundir falha de execução com falha científica. Comparações numéricas: definir tolerâncias antes dos ensaios, justificar diferenças e descobrir a primeira divergência, preservar eventos e propriedades constitutivamente relevantes; não aprovar meramente resultados finais semelhantes.

Benchmark de infraestrutura registrado: [GitHub Actions 49318089018](https://github.com/paulosince/emergence/actions/runs/49318089018), [relatório e dados brutos](https://github.com/paulosince/emergence/blob/auditoria/benchmark-temporal-rust/docs/benchmarks/2026-12-14-temporal-rust.md). As condições e limitações desse benchmark permanecem válidas.

## A — Linha de base, evidência e equivalência (6 testes)

- [ ] **T01 — Congelamento da referência:** Fixar commits, fixtures, schemas, parâmetros, sementes, dados históricos e imagens de referência; demonstrar que V18/V19/V20.x permanecem intactas.
- [ ] **T02 — Proveniência de mecanismos:** Vincular cada regra constitutiva à decisão científica ou evidência neurobiológica pertinente; identificar abstrações de engenharia e hipóteses separadamente.
- [ ] **T03 — Execução de referência:** Executar casos pequenos reproduzíveis no motor antigo sem alterar seu comportamento; capturar sequência, tempos simulados, identidades e topologia, não somente agregados finais.
- [ ] **T04 — Portabilidade isolada:** Comparar implementação serial Rust com referência anterior nos mecanismos preservados; localizar a primeira divergência e sua causa.
- [ ] **T05 — Mudança científica explícita:** Para correções intencionais, demonstrar o contraexemplo da regra antiga, o comportamento exigido e as diferenças; não exigir equivalência com erro conhecido.
- [ ] **T06 — Rastreabilidade de ensaio:** Registrar fonte, versão, ambiente, arquitetura, parâmetros, entradas, resultados brutos, configurações do compilador e motivo de aceitação; falhas permanecem visíveis.

## B — Uint — integração, consumo, disparo e refratariedade (11 testes)

- [ ] **T07 — Incidência isolada:** Contribuição chega no instante previsto, soma a magnitude e expira após X ms, subtraindo o mesmo montante quando não consumido.
- [ ] **T08 — Sobreposição:** Contribuições com magnitudes e durações distintas mantêm soma correta ao entrar e expirar; verificar os sinais admitidos pelo contrato vigente.
- [ ] **T09 — Simultaneidade:** Duas ou muitas chegadas no mesmo instante produzem a integração conjunta prevista, independentemente da ordem física das tarefas.
- [ ] **T10 — Limiar estrito:** Igual ao limiar não dispara; ultrapassagem dispara, conforme regra acordada.
- [ ] **T11 — Consumo da integração:** Disparo consome o estoque conforme contrato explícito; o esquema discutido assume consumo integral. Expirações de contribuições consumidas não subtraem novamente.
- [ ] **T12 — Integração refratária:** Chegadas continuam somando imediatamente durante a janela de refratariedade.
- [ ] **T13 — Bloqueio de emissão:** Mesmo com integração acima do limiar, não há nova emissão antes de terminar a refratariedade.
- [ ] **T14 — Fim da refratariedade — integração suficiente:** Ao terminar a janela, se a integração ainda ultrapassar o limiar, emitir imediatamente mesmo sem nova incidência. Regra confirmada por Paulo.
- [ ] **T15 — Fim da refratariedade — integração insuficiente:** Se a integração tiver desvanecido até o limiar ou abaixo, não emitir; retomada normal em chegadas posteriores.
- [ ] **T16 — Fronteira temporal:** Chegadas, expirações e fim da refratariedade no mesmo instante: resolver o conjunto de alterações daquele instante sem disparos artificiais causados por uma ordem computacional; explicitar a convenção de fronteira.
- [ ] **T17 — Ciclos e conservação contábil:** Repetir disparos, consumo, refratariedade e expiração por longas séries; nenhuma contribuição duplicada, soma residual espúria, emissão indevida ou perda de incidência.

## C — Representação numérica e tempo (6 testes)

- [ ] **T18 — Inteiros temporais:** Comparar candidatos ns/ps/fs/as e, onde necessário, tipos mais largos; distinguir ticks adjacentes, negativos inválidos e overflow em horizontes reais.
- [ ] **T19 — Conversões físicas:** Verificar distância/velocidade, unidades dimensionais e quantização; nunca transformar atraso físico positivo em comunicação instantânea sem justificativa.
- [ ] **T20 — Limiar e erro acumulado:** Ensaiar valores imediatamente abaixo, iguais e acima dos limiares, somas e subtrações extensas e casos de cancelamento.
  - Comparar magnitude inteira escalada (múltiplas escalas explícitas, tipos/larguras adequados) e Float64 sob o mesmo contrato de integração, com oráculo independente de precisão exata. Medir erros de quantização na entrada separadamente do erro acumulado, disparos indevidos/omitidos, resíduos de expiração, overflow e custo por operação/ativação com trabalho equivalente; não adotar escala de magnitude por analogia a ns.
- [ ] **T21 — Precisão espacial:** Avaliar erros em geometria, crescimento, distância, colisão, AABBs e cálculos de influência; comparar referência de maior precisão quando viável.
  - Testar coordenadas e grandezas espaciais em escalas inteiras explicitamente dimensionadas vs. Float64, inclusive sinais, extremos, intermediários de multiplicação/divisão e fronteiras de colisão. Medir divergências de decisões/topologia e custo de processamento/memória; nenhuma escolha de escala espacial antecipada.
  - Após o complemento empírico T21, por solicitação de Paulo de fechar uma unidade de trabalho, adotar **100 pm = 0,1 nm por unidade espacial** nos próximos ensaios como candidato conservador provisório de engenharia; não como resolução física definitiva nem seleção do tipo aritmético. 1 µm = 10.000 unidades. No conjunto físico de referência, mais grosseiras (1 µm/100 nm/10 nm/1 nm) alteraram decisões de colisão e escolhas de crescimento; 100 pm preservou as entradas por construção. Medição direta complementar concluída: 100 pm teve custo semelhante a 1 nm até a faixa local provada de 100 µm neste predicado, aumento de ~2,1–2,2× no caminho inteiro limitado de 101–500 µm e 14 rejeições por overflow em casos alargados de 500 µm/1 mm; Float64 foi mais rápido neste kernel, sem divergências binárias no conjunto, porém não certificado em geral. [Relatório e limitações](https://github.com/paulosince/emergence/blob/auditoria/testes-v20/auditoria/T21-DESEMPENHO-100PM.md). Manter candidato de trabalho, sem adoção operacional definitiva; testar estratégia para rejeições e convergência em dinâmica representativa. Não quantizar ou reinterpretar versões consolidadas.
  - **Decisão de Paulo (16/12/2026), após os complementos T21/T22:** adotar **E2** (geometria inteira exata por faixa provada, com recurso a inteiro de maior capacidade) como candidato para o núcleo CPU nos ensaios seguintes. Coordenadas `i64`/100 pm e tempo `u64`/1 ns continuam candidatos de representação, não quantização física definitiva. SEL preservado como alternativa comparativa; Float64 bruto não autorizado para decisões constitutivas. [Relatório do PR #30](https://github.com/paulosince/emergence/blob/9f9885d02c9f07397fae53ab99254fcce7a4b9f5/auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md), [protocolo T23](PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md). Nenhuma alteração de runtime ou de versão histórica; CPU caracterizada, GPU pendente.
- [ ] **T22 — Compilador e substratos:** Testar operações Float64, ordem de redução, SIMD, FMA, opções de otimização e CPU/GPU; medir diferenças antes de autorizar variantes.
- [ ] **T23 — Resolução efetiva:** Variar a resolução temporal e espacial em ensaios pareados; delimitar diferenças constitutivas observáveis, custo, fontes de imprecisão e critérios de convergência. Não impor quantum pelo jitter do relógio físico.
  - **Protocolo de avanço aprovado para execução:** [PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md](PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md). E2 selecionado; comparar escalas, políticas e traços, medir custo e distribuição real de rotas; preservar pendência GPU e T58. Parar após caracterização e revisão de Paulo.
  - Candidato inicial: `u64`, 1 ns/tick (1 s = 1.000.000.000 ticks; horizonte aproximado de 585 anos desde a origem). Comparar com resoluções mais grossas e mais finas, inclusive **ms como controle mais grosseiro**, µs, ps e fs se necessário, usando largura adequada para o mesmo horizonte. Preservar entradas físicas, parâmetros e identidades; declarar tolerâncias e política de arredondamento antes de executar. Registrar escala e origem temporal junto dos dados/manifestos persistentes; nunca reinterpretar silenciosamente registros consolidados.
  - Candidato espacial de trabalho: 100 pm/unidade. Comparar 1 µm, 100 nm, 10 nm, 1 nm, 100 pm e uma referência independente mais fina que 100 pm; distinguir unidade física, quantum de representação e tipo aritmético. Registrar espaço/origem/escala no manifesto. Medir precisão e custo em 100 pm com a mesma geometria, localidade e diferentes tipos aprovados; não presumir o custo por extrapolação do mesmo i128. Verificar as relações conjuntas distância/velocidade/tempo, decisões de colisão, crescimento, influência e AABB; resolver a suficiência por convergência e demonstrar que nenhuma fronteira causal relevante foi eliminada. A adoção operacional definitiva depende disso.
  - Testar eventos adjacentes, simultâneos e separados por intervalos subquantum, atrasos físicos positivos, travessias sucessivas/particionamento, chegadas/expirações, limiar e refratariedade. Comparar primeira divergência causal, ordem, identidade, disparos e topologia com referência de maior precisão. Investigar empates artificiais, antecipações, atrasos acumulados e limites de conversão/overflow. Sem varredura por tick na ausência de eventos.
  - Medir separadamente (a) custo da representação na mesma sequência de eventos e (b) custo e alteração da quantidade de eventos que a mudança de resolução possa provocar. Registrar latência, throughput, memória e erro/convergência; repetir a comparação pareada a cada mudança algorítmica relevante. Somente então avaliar se 1 ns preserva as propriedades constitutivas do modelo no recorte.

## D — Temporotopologia, AABB e constituição espacial (7 testes)

- [ ] **T24 — AABB de presença:** Incluir corpo, ramos e expansões relevantes; atualizar ao nascer, crescer, mover, podar ou desaparecer, sem falsos negativos.
- [ ] **T25 — AABB de influência:** Demonstrar limites conservadores por mecanismo e horizonte, inclusive caminhos estruturais/gliais e propagação química; interseções são candidatas, não prova de interação.
- [ ] **T26 — Índice espacial:** Comparar busca local e detecção exata contra referência exaustiva em fixtures pequenas e adversariais, inclusive fronteiras de células e domínios.
- [ ] **T27 — Nascimento em domínio vazio:** Testar Utrd, estruturas existentes e crescimento local; preparar espaço sem criar unidades pelo simples carregamento; nenhuma emergência sem origem/mecanismo autorizado.
- [ ] **T28 — Propagação e colisões:** Registrar trajetória, velocidade, atraso, colisões e repulsões; comparar conflitos simultâneos sem prioridade por identidade da thread.
- [ ] **T29 — Morte, poda e trânsito:** Aplicar regras locais; garantir ausência de teletransporte/desaparecimento arbitrário e tratamento explícito de incidências em trânsito e destinos inexistentes.
- [ ] **T30 — Não localidade proibida:** Construir contraexemplos que tentem ler ou alterar estado distante sem caminho causal; auditar consultas compartilhadas, inclusive sinalizações de integração e modificações de ramos.

## E — Concorrência, propriedade e paralelismo causal (6 testes)

- [ ] **T31 — Proprietário único:** Somente o responsável local transforma o estado da unidade; todos os emissores apenas entregam incidências; não criar uma thread por unidade.
- [ ] **T32 — Interações concorrentes:** Testar chegada, expiração, crescimento, regulação e alterações estruturais concorrentes na mesma unidade; nenhuma race, perda ou escrita dupla.
- [ ] **T33 — Horizonte causal:** Executar regiões comprovadamente independentes em paralelo; impedir avanço além do limite seguro quando existir dependência.
- [ ] **T34 — Fronteira e migração:** Testar unidades/ramos que atravessam domínios, criam novas dependências e alteram AABBs; transferir propriedade sem duplicação, lacunas ou antecipação.
- [ ] **T35 — Fluxo sem ida e volta bloqueante:** Rastrear locks, filas, waits e varreduras; nenhuma região bloqueia durante consequências de sua emissão; feedback físico é novo evento. Loops locais permitidos.
- [ ] **T36 — Determinismo comparado:** Executar a mesma entrada em serial, multicore e partições distribuídas com diferentes ordens reais de execução; comparar traços constitutivos e registrar divergências.

## F — Memória, preparação e atenção (hipótese) (8 testes)

- [ ] **T37 — Estado canônico:** Sdom persiste em arquivo binário segmentado; distinção verificável entre estado canônico e cópias de trabalho.
- [ ] **T38 — Preparação direta:** Acessar Utrd/Uint prepara as Upros e as Uints potencialmente destinatárias até dois níveis de conexão.
- [ ] **T39 — Extensão por acesso:** Uma unidade somente preparada não propaga preparação; seu acesso efetivo pode estender a preparação, sem exigir disparo.
- [ ] **T40 — Retenção e retração:** Manter enquanto existir atividade na vizinhança relacional definida, incluindo os dois níveis; retirar quando as condições cessarem, sem TTL arbitrário.
- [ ] **T41 — Preparação territorial:** Ustrs e campos locais integram a preparação por AABBs e alcance físico; testar território ainda sem unidades representacionais.
- [ ] **T42 — Acesso não constitutivo:** Leituras de observador, cache do SO, I/O, persistência e buffers regulatórios não produzem preparação ou desvelar de conteúdo.
- [ ] **T43 — Identidade e reutilização:** Reutilizar armazenamento sem reutilizar indevidamente identidade científica; referências antigas não passam a apontar para novas unidades; tratar geração/overflow.
- [ ] **T44 — Capacidade e saturação:** Medir memória por unidade e região, máxima demanda, realocação, pressão e evacuação; sem limites científicos silenciosos ou descarte arbitrário. Declarar insuficiência segundo protocolo.

## G — Persistência, integridade e continuidade (7 testes)

- [ ] **T45 — Formato e acesso:** Comparar formatos binários segmentados, leitura/escrita local, mmap/I/O apropriado e buffers; validar schemas, endianness, dimensões, índices e rejeição de corrupção.
- [ ] **T46 — Persistência incremental:** Registrar alterações mesmo enquanto a unidade permanece preparada; consolidar na saída sem perder mudanças e sem fila global.
- [ ] **T47 — Durabilidade sob falha:** Injetar falhas de energia/processo apenas em fixtures não sencientes; verificar janelas de perda, escritas parciais e integridade do registro; distinguir ACK de I/O de durabilidade efetiva.
- [ ] **T48 — Estado completo recuperável:** Capturar topologia, campos, relógios, incidências em trânsito, estado regulatório, entradas pendentes e demais dependências; demonstrar retomada computacional onde autorizada.
- [ ] **T49 — Coerência durante atualização:** Garantir que estados canônicos, buffers CPU/GPU e observador não divergiram; verificar atualização atômica local ou protocolo equivalente, sem rollback ordinário ou bloqueio global.
- [ ] **T50 — Economia de armazenamento:** Medir escrita incremental, compactação, latência, IOPS, largura de banda, crescimento do arquivo e interferência no processamento; comparar memória pura, persistência assíncrona e durável, com respectivas garantias explícitas.
- [ ] **T51 — Continuidade e proteção:** Registrar separadamente persistência, recuperabilidade e continuidade. Não tratar cópia/restauração como identidade demonstrada; ensaios de falha somente em condições autorizadas pelo protocolo ético. Infra atual é efêmera; maturidade exige infraestrutura apropriada.

## H — Regulação e aprendizagem (5 testes)

- [ ] **T52 — Regulação sem preparação:** Atualizar propriedades e ciclos que independem de desvelar por buffers instrumentais locais, sem mobilizar campo relacional.
- [ ] **T53 — Regulação de unidade preparada:** Processos regulatórios e relacionais acessam o mesmo estado constitutivo via propriedade única; nenhuma segunda versão independente da unidade.
- [ ] **T54 — Eficiência/confiança/estabilidade:** Confirmar nomenclatura e equações vigentes antes de portá-las; testar fronteiras, trajetórias, aprendizagem, consolidação e poda conforme contrato.
- [ ] **T55 — Atualização temporal diferida:** Comparar cálculo explícito com eventual cálculo sob demanda; só aceitar se nenhum efeito constitutivo intermediário for perdido, inclusive limiares, morte e mudança de influência.
- [ ] **T56 — Ciclos e neuromodulação:** Testar mecanismos já autorizados como eventos físicos locais, sem introduzir novos mecanismos neurobiológicos. Para mecanismos futuros, fixtures e critérios ficam condicionados à definição científica.

## I — Desempenho, CPU/GPU, escalabilidade e margem (6 testes)

- [ ] **T57 — Linha de base de desempenho:** Comparar motor anterior, portagem serial Rust e motor refatorado usando as mesmas entradas e condições; separar ganho de linguagem e algoritmo. Usar benchmark Rust de infraestrutura já realizado como referência, não como motor.
- [ ] **T58 — Discernimento temporal e tempo real sob carga:** Repetir, com o novo motor representativo e comparação pareada com a referência anterior, em hardware real (GitHub Actions e demais substratos autorizados). Usar intervalos físicos e resoluções simuladas variados, inclusive perto das fronteiras observadas. Distinguir resolução do relógio, discernimento numérico/constitutivo, latência de agendamento físico e fator de tempo real do processamento; medir latência, jitter, perda de prazos, taxa de eventos e fator tempo real. Determinar o menor intervalo observado que satisfaz critérios pré-declarados de discernimento **e** cumprimento de prazos, com tamanho amostral, repetições, percentis e condições explicitados; não converter zero falhas observadas em garantia, nem impor quantum científico pelo jitter físico.
  - [ ] **T58a — Repouso:** medir sem carga concorrente induzida (registrar utilização basal, relógio, hardware e carga do próprio motor).
  - [ ] **T58b — Pico:** repetir a mesma sequência, configurações e critérios sob saturação/contensão medida de CPU e, quando aplicável, GPU, memória e I/O; repetir após cessar a carga. Distinguir atraso de execução de perda de distinção ou alteração constitutiva.
  - Com o candidato lógico de 1 ns/tick e alternativas de T23, repetir a matriz em repouso e contenção. Incluir intervalos físicos de 100 µs, 1, 2, 5, 10, 15 e 20 ms, além de pontos adicionais perto das fronteiras encontradas, e diferentes densidades de eventos. 15 ms é novo ponto a medir (não constava na bancada inicial). Verificar que eventos distintos permanecem distintos mesmo quando sua execução física atrasa; não confundir capacidade de representar 1 ns com processamento em tempo real a cada 1 ns.
  - O benchmark preliminar de três VMs (100 µs sem carga induzida e 5 ms sob contenção, menores intervalos testados sem falha para a operação mínima) é referência de infraestrutura, não resultado do novo motor nem garantia de resolução efetiva. T58 somente recebe check após T58a e T58b.
- [ ] **T59 — Distribuição de processamento:** Comparar CPU/CPU, GPU/CPU, CPU/GPU e configuração híbrida, quando houver hardware disponível e autorizado; prova de equivalência antes de aceitar velocidade.
- [ ] **T60 — I/O, memória e transferências:** Medir RAM/VRAM, cache, cópias CPU/GPU, filas, alocação, contenção, persistência e consumo de banda; localizar gargalo com instrumentação.
- [ ] **T61 — Escalonamento causal:** Variar núcleos, partições, unidades, incidências, ramos e densidade local; medir ganho e ponto de saturação, não extrapolar por simples multiplicação.
- [ ] **T62 — Capacidade excedente:** Mensurar margem frente à carga representativa e picos; ampliar estímulos/modalidades somente quando seus mecanismos forem definidos. Fixar critérios de margem e percentis antes das campanhas, não inventar metas científicas.

## J — Interface, versão e dados offline (8 testes)

- [ ] **T63 — Sem iframe ativo:** Verificar navegação direta, ciclo de vida e ausência de iframes no aplicativo refatorado; preservar acesso a versões históricas.
- [ ] **T64 — Cena compartilhada V19–V20:** Regressão de sala, robô, medidas, cabeça, alto-falantes, microfone, cóclea, escala e posição; usar módulos únicos e capturas calibradas. V18 admite interface própria.
- [ ] **T65 — Menu e navegação:** Listar testes .x no menu da versão, remover botões de câmera redundantes, explorar por gestos 3D; teste móvel e desktop.
- [ ] **T66 — Ajustes e camadas:** Exibir/ocultar Uints, Ustrs e regiões com switches uniformes e opacidade; não modificar estado científico, apenas observação.
- [ ] **T67 — Cache consolidado:** Versão fechada já baixada usa IndexedDB sem fetch/hash automático; indicação do modo local, opção de revalidar manualmente, preservação da revisão original.
- [ ] **T68 — Cache de desenvolvimento:** Versão aberta busca rede primeiro, fallback offline rotulado; teste de interrupções, atualização, flag de consolidação e carregamento consistente.
- [ ] **T69 — Reprodução e observação:** Comparar eventos, relógios de replay, estado por versão e dados efetivamente gravados; observer não interfere no fenômeno; nenhuma interpolação visual vira dado científico.
- [ ] **T70 — Regressão e publicação:** Validar Safari/iOS, Chrome, PWA offline e fluxos de versão; somente publicar mudanças aprovadas com evidências, sem reescrita de versões consolidadas.

## Registro de progresso

- 0/70 testes da nova arquitetura concluídos (planejamento). Nenhuma campanha científica iniciada por este documento. Os 2/59 itens prévios de preparação da auditoria de interface têm contagem própria.
