# EMERGENCE — Continuidade T21/T22: filtro estático, inteiro otimizado e decisão de arquitetura

**Data:** 16/12/2026  
**Estado:** orientação pré-execução; aguarda liberação de Paulo. Não iniciar programação por força deste documento.  
**Destinatária:** Claudinha  
**Documento pai:** [PROTOCOLO-T21-T22-GEOMETRIA-CERTIFICADA.md](PROTOCOLO-T21-T22-GEOMETRIA-CERTIFICADA.md). Continua integralmente aplicável; este documento complementa, não revoga suas condições.  
**Plano:** [PLANO-TESTES-REFATORACAO.md](PLANO-TESTES-REFATORACAO.md). Não criar novo número entre os 70 testes.  
**Referência experimental:** [run 49787707899](https://github.com/paulosince/emergence/actions/runs/49787707899), commit `aa7afe5e8dd5460afbe17fb04b9bf23a395c197c`, branch `claude/geometria-certificada`. [PR #29](https://github.com/paulosince/emergence/pull/29) para T22 CPU; GPU continua pendente. Nenhum merge ou alteração do runtime autorizado aqui.

## 1. O que já sabemos e o que ainda não sabemos

A execução A/B terminou com sucesso nos quatro jobs de medição. O log do job 153386972864 registra:
- 20.501 linhas de teste: 1.321 T21, 4.860 escalas, 4.252 adversariais e 10.068 variantes de invariância; 8 entradas inválidas e 20.493 válidas. São linhas de ensaio, não geometrias físicas independentes.
- 0 violações segundo o verificador executado. E e H coincidem com o oráculo independente nos casos válidos; 108 grupos de crescimento. 13.535 decisões rápidas H, 4.043 recursos a i128, 2.915 a 512 bits. E: 16.545 decisões i128, 3.948 em 512 bits.
- F não certificado: 2.536 divergências de relação ternária (não necessariamente inversões diretas de sinal), 691 colisões omitidas, 1.098 indevidas, 2 escolhas de crescimento divergentes e 10 falsos negativos no teste AABB em f64. Não representam prevalência de erros no Sdom real.
- Conforme relatório parcial de Claudinha, o H dinâmico foi mais caro que E no agregado de todos os quatro conjuntos, em x86 e ARM; H vence em alguns regimes em que evita a aritmética de 512 bits. Em escalas, H/E ~2,0 em x86 e ~4,7 em ARM. A causa sugerida (limites dinâmicos com next_up por operação) é hipótese a testar, não causa já medida.
- As duas réplicas x86 foram executadas em CPUs diferentes (Intel Xeon 8370C e AMD EPYC 9V45, conforme relato); não são réplicas homogêneas. Nunca combinar custos absolutos de chips diferentes como se pertencessem a uma mesma máquina. ARM apresentou concordância relatada próxima de 1%; preservar dados por job.
- O resultado de 9,6–9,9 MB de RSS é de bancada isolada; não estabelece que memória seja irrelevante em bilhões de unidades, nem mede o custo incremental de cada variante.

A escolha entre E e H não está fechada. A segurança aritmética é restrição inegociável; desempenho decide entre as alternativas comprovadamente corretas. Nenhuma extrapolação para o motor completo ou GPU está autorizada.

## 2. Primeiro: fechar as provas e corrigir coberturas

Antes de cronometrar H2, produzir `CG-PROVA.md`, revisável, para E, H e H2. Fixar a expressão matemática, domínio das entradas, semântica de decisão e limites, hipóteses do compilador e arredondamento, versão das fontes e das fixtures. A prova precisa corresponder ao código que será testado.

### E: completar a garantia do caminho exato

- Demonstrar os limites de magnitude para **todos** os intermediários do predicado inteiro, incluindo as subtrações usadas para comparar valores, não só os resultados finais. O código atual afirma que o domínio de coordenadas i64 pode ser resolvido em 512 bits. Conferir o limite alegado (< 2^393) para cada etapa, inclusive sinais, valores extremos, os produtos escalares, determinantes, termos de grau seis, cálculo do raio e comparações; confirmar que a representação modular assinada devolve exatamente o valor pretendido no domínio provado. Não aceitar wrap como comportamento físico.
- Verificar também a aritmética de limbs: carry, produto de limbs, propagação, descarte da parte alta somente quando matematicamente lícito, sinal e comparação. Acrescentar controles aritméticos independentes em Python de 512 bits, com casos-limite e aleatórios determinísticos dentro do domínio da prova. Não contar testes de inversibilidade interna como prova independente.
- Distinguir entrada inválida de incapacidade de processamento. Nenhuma entrada válida pode ser descartada ou tratada como ausência de interação. O fallback inteiro não é uma teletransportação ou operação constitutiva artificial, mas uma estratégia de cálculo local do mesmo predicado.

### H dinâmico e H2 estático

- Para H atual, justificar cada limite de arredondamento, inclusive o atalho de erro zero abaixo de 2^53, baseado em operandos inteiros exatamente representados e operações efetivamente usadas. Demonstrar por que o próprio cálculo do limite não subestima o erro; documentar domínio de valores finitos, signed zero, subnormais, modo de arredondamento, FMA/contração e ausência de fast-math.
- Para H2, calcular limites analíticos a partir de magnitudes de entrada/diferenças locais, validados uma vez por consulta (ou por preparação cuja validade seja comprovada). Derivar limites separados para cada expressão/rama que possa decidir o resultado: degenerescência, projeção, intervalos de parâmetros, comparação com raio, determinante, mínimos e saídas antecipadas. Não usar um epsilon arbitrário nem assumir que um limite da expressão final corrige decisões anteriores.
- Certificar somente quando o intervalo demonstrado implica uma decisão única. Se tocar/cruzar fronteira, recorrer a E. Igualdade só se demonstrada exatamente. Não converter uma incerteza em igualdade. As operações realizadas para calcular o limite estático devem elas próprias ser conservadoras; registrar como verificar cada constante e hipótese. Não incluir FMA ou alterar associação como efeito colateral; uma eventual variante fused requer prova própria.
- Usar diferença inteira exata antes da conversão local para f64; checar capacidade até 2^53 onde pertinente. Se não provar conversão exata ou limites, recorrer ao exato. Não arredondar coordenadas incidentalmente.
- Não presumir que o uso de uma técnica conhecida garante que esta implementação seja segura. A referência bibliográfica lembrada pela Claudinha é um precedente a verificar em fase bibliográfica autorizada; a derivação e a prova deste predicado específico são essenciais. Nenhuma atribuição de originalidade nesta rodada.

### Verificador: reforçar as lacunas encontradas na leitura do código

A execução A passou segundo o verificador atual. Entretanto, o verificador constrói dicionários de casos por identidade, o que pode ocultar duplicatas, e pula grupos de crescimento incompletos. Corrigir isso **antes** de nova rodada, sem reclassificar retroativamente o resultado observado:
- Exigir unicidade de IDs nas fixtures, metadados e traços; conferir contagem de linhas brutas e conjuntos completos, e cobertura exata dos 108 grupos previamente esperados; erro se grupo ou membro obrigatório faltar. Incluir novos grupos apenas com manifesto pré-fixado.
- Conferir invariância e caminhos de fallback individualmente. Identificar NaN/inf/valor fora de domínio como não certificado; não comparar com código reservado confundindo falha e uma decisão. Não aceitar saída desconhecida.
- AABB deve ser conservadora para o **contrato de candidatos**. Atualmente o oráculo falha o teste quando há colisão estrita omitida e registra tangência descartada separadamente. Explicitar se contato/tangência integra o conjunto de candidatos que precisa ser preservado; se sim, falhar também por sua omissão. Dada a relevância de tangência no modelo, preferir manter ambas como candidatas até a decisão geométrica final. Não mudar a semântica de colisão estrita do T21.
- Validar a comparação automatizada entre jobs: todos os arquivos esperados, contagem e hashes; falha real em falta, sobra, duplicidade ou divergência. Comparar traços de decisão incluindo identidades, não apenas uma soma agregada que pode ocultar compensação de erros. Distinguir a identidade de traços discretos de identidade bit a bit de intermediários não registrados.

## 3. Nova comparação de arquitetura: H2 versus o inteiro mais eficiente que conseguirmos justificar

É essencial não comparar apenas um filtro Float64 otimizado contra um inteiro desnecessariamente lento. O E atual chama a implementação i128 **checked por operação** e, em caso de recusa, 512 bits. Já existe no T21 um caminho de prova de faixa prévia para i64/i128. Reutilizar esse conhecimento sem alterar as regras do predicado.

### Matriz mínima

| ID | Implementação | Finalidade |
|---|---|---|
| F | Float64 algébrico bruto | Controle de custo e contraprovas, não autorizável por incorreção |
| E | Inteiro exato atual, i128 checked → 512 bits | Baseline fixada pela run anterior |
| H | Filtro dinâmico atual → E | Baseline da tentativa híbrida |
| E2 | Inteiro por faixa provada, usando o menor tipo seguro, se demonstrado, com recurso a E quando necessário | Concorrente inteiro otimizado; incluir preparação e verificar a semântica |
| H2 | Filtro estático certificado → E | Isolar o efeito de mudar somente a certificação, mantendo o fallback antigo |
| H2-E2 | Mesmo H2 → E2 | Comparação final de caminhos híbrido e inteiro mais eficientes, caso E2 seja comprovado |

E2 não depende de nova arquitetura: recuperar a prova de faixa local do T21 (i64, i128), revisar sua extensão exatamente para a fórmula de E, checar raio e diferenciar comprimento local de posição global. Subtrações em largura suficiente antes de reduzir o tipo; guardar sempre o caminho de recuperação completo. Não executar operações inteiras sem verificação antes de demonstrar faixa. Não permitir overflow mesmo com builds release. Se E2 não for comprovável ou não trouxer ganho, registrar por quê; não alterar várias hipóteses simultaneamente. A matriz tem caráter de diagnóstico; H2-E2 só se ambos tiverem sido aprovados separadamente.

**Ordem:** prova → controles de correção → benchmark H2 mantendo fallback E → comparação E2/E → combinação H2-E2 se ambos válidos. Se algum caminho não for correto, preservar a contraprova e não utilizá-lo como candidato. Não repetir indefinidamente tentativas de filtro para obter um resultado desejado.

### Corpus e critérios

Reexecutar o corpus original de 20.501 linhas exatamente, com hashes (não selecionar só casos fáceis). Adicionar controles pré-especificados para o limite estático: próximo a cada fronteira de decisão, casos de cancelamento, orientação/subtração de quase iguais, extremos e conversão, degeneralização e caminhos i64/i128/512. Congelar semente, tamanhos e critérios antes de medir.

- Zero divergências ternárias de E, H, E2, H2 e H2-E2 válidos contra o oráculo racional independente; zero colisões indevidas/omitidas; zero falsos negativos no domínio de candidatos AABB; zero escolhas de crescimento erradas; zero entrada válida descartada. Reportar falhas e casos inválidos explicitamente.
- Reproduzir invariâncias e contraprovas de F; não exigir que F passe para preservar o controle.
- Medir custo das rotas i64, i128 provado, i128 checked, 512 bits, filtro certificado e filtro inconclusivo. Não confundir faixas de custo com classificações anatômicas; as entradas chamadas "regulares"/"escalas" não são automaticamente fisiológicas.
- Testar builds de controle com verificações de overflow e release; reutilizar o protocolo T22 de otimizações/arquiteturas conforme pertinência da prova. A variante que for considerada para adoção exige correspondência entre suas hipóteses e seus flags. Sem fast-math.

## 4. Medições obrigatórias

### Tempo, capacidade e custo

- Medir o caminho completo por consulta: grau de localidade/faixa, conversões, checagem/prova, cálculo, branch, fallback, eventuais alocações, escrita da saída. F bruto pré-convertido do benchmark anterior é um controle de kernel; medir F com conversão inclusive para um controle de caminho completo, e rotular o pré-convertido separadamente.
- Medir medianas por lote, dispersão, p95/p99 quando houver amostragem individual adequada (ou rotular como percentis dos lotes), taxa de consultas/s e latência de consulta. Registrar nº de consultas por lote, repetições, ordem, aquecimento e custo instrumental. Comparações devem ser pareadas **dentro da mesma VM**.
- Reportar taxas de rota certificar/recurso por perfil, escala, amplitude local, causa de incerteza e condição de caminho exato. Medir separadamente custo quando o filtro certifica e quando ele não certifica. Quando houver reutilização de preparações, distinguir custo end-to-end e amortizado; não presumir cache ou reaproveitamento gratuito.
- Medir custo total com pesos explícitos para o corpus congelado. Reportar também estratos originais regulares, fronteira, degenerados, casos amplos e recuperados de overflow. Sem inferir prevalência real ou fazer médias de speedups de modo que o corpus artificial determine a escolha para todos os regimes. Se possível, informar custo de break-even da taxa de fallback a partir das medições, com hipóteses explícitas; não calcular a partir de custos de rotas incompatíveis.
- Investigar a hipótese de custo do H dinâmico: comparação pareada com H2, microbenchmark dos limites por operação vs preparo único, código gerado quando relevante. Não concluir causalidade apenas porque H2 for mais veloz; alterações de caminhos/fallback também influem. Investigar a diferença x86/ARM por geração de código (mul/overflow/i128/carry), sem afirmar um motivo até ter evidência.
- Memória: tamanho dos registros e temporários de cada variante, bytes por consulta/lote, alocações e RSS incremental sob carga equivalente; distinguir memória do processo de requisito do Sdom. Medir também desempenho sob conjunto grande de dados, se viável, para separar kernel aquecido de tráfego de memória; não inventar limite extrapolado para bilhões de unidades.
- Medir o custo de AABB inteira e, se houver alternativa conservadora certificada, comparar mesma cobertura e taxa/custo de falso positivo. Não escolher AABB f64 original que já omitiu candidatos.

### Runners e reprodutibilidade

- GitHub Actions exclusivamente; inclusive compilação e smoke tests. Usar x86-64 e ARM64 como no protocolo. Registrar modelo de CPU por job, flags, microarquitetura/recursos visíveis, rustc, SO, afinidade, núcleos e condições disponíveis.
- Tentar obter pelo menos duas réplicas de cada modelo de CPU x86 quando viável (mesma versão de compilador e mesma configuração); uso de runners padrão não garante modelo. Definir orçamento limitado de réplicas antes, evitando muitas tentativas só para selecionar CPU. Se os modelos continuarem diferentes, manter resultados separados e registrar que não há réplica homogênea para aquele modelo; não generalizar consistência quantitativa entre Intel/AMD. Em qualquer caso, parear todas as variantes no mesmo job e rotacionar sua ordem.
- Não executar em ambiente local. Não reservar GPU, provisionar servidor, contratar serviço, modificar contas/plano do GitHub ou assumir custo novo sem autorização de Paulo.

## 5. Decisão após a comparação

Adoção condicionada aos critérios de correção e prova acima, nunca só ao tempo médio.

- Se E2 ou E exato vencer no caso representativo disponível, preferir o caminho integral para o núcleo CPU. Não insistir num híbrido universal por preferência de linguagem/tipo.
- Se H2 realmente vencer o melhor E verificável, reportar onde, por quanto e em que condições (incluindo fallback/custo completo), mantendo a certificação obrigatória.
- Se diferentes caminhos vencerem em faixas/localidades diferentes, apresentar opção de seleção por faixa matematicamente provada, incluindo custo do seletor e sem alterar respostas. Testar a opção somente como variante explícita, sem adoção automática.
- Se a diferença estiver dentro da dispersão ou depender de subgrupos pequenos, declarar inconclusivo. Preferir simplicidade e menor probabilidade de implementação incorreta entre opções de desempenho indistinguível.
- A candidata de armazenamento i64/100 pm permanece provisória: testes de predicados são exatos **para entradas representadas**, não demonstram suficiência física da discretização. Não inferir que E seleciona definitivamente a resolução espacial. Decisão final permanece com Paulo após relatório.

## 6. Completar o Ensaio C — integração inteira

Manter as orientações do protocolo pai. Executar e documentar:

1. Comparar o mesmo volume de parcelas inteiras, mesmos timestamps e identidades, soma sequencial, faixas, árvore e SIMD real quando disponível. Suportar por evidência de código de máquina qualquer afirmação de vetorização; apenas uma estrutura de faixas não prova SIMD.
2. Medir separadamente custos de alocação, conversão, distribuição, processamento, união de resultados, sincronização e latência/throughput; variar tamanhos desde poucas incidências até lotes grandes, quantidade de unidades independentes e graus de paralelismo possíveis na VM. Não presumir que milhares de chegadas à mesma Uint são o caso típico. Registrar saturação e pressão de memória sem criar fila global operacional.
3. Testar reduções inteiras não negativas e, se a operação suportar subtrações/expirações, testar os intermediários com sinais ou método contábil adequado. Associatividade matemática não autoriza overflow de largura nem equivalência de uma ordem que ultrapasse capacidade intermediária. Provar limite suficiente por lote/cadeia; lidar explicitamente com erro de capacidade sem emitir ou omitir um disparo como consequência arbitrária.
4. Restituir o traço constitutivo de T16/T17/T20: integração, expiração, consumo, janela refratária e decisão de disparo. A fronteira temporal deve corresponder ao contrato; chegadas simultâneas agregam no mesmo instante lógico e as de instantes distintos não são fundidas. Mesmo durante refratariedade há integração. Não alterar proteção nem emissão no fim da janela.
5. Comparar com oráculo inteiro/racional independente, zero divergências e nenhum overflow silencioso. Os 4–8× de ganho Float64 do T22 não são previsão de ganho inteiro. Entregar resultados reais, incluindo situações em que paralelizar seja pior do que serial.
6. Sem introduzir nova política temporal, mecanismo global de sincronização ou ida e volta bloqueante; uma bancada pode observar e reunir estatísticas, mas isso não é uma barreira constitutiva do motor. Nesta rodada não se demonstra escalonamento causal multicore completo (T31–T36).

## 7. Comprimento → atraso (viabilidade, não regra final)

Completar o estudo isolado do §6 do protocolo pai: comparar cálculo direto de atraso por desigualdade inteira, sem arredondar o comprimento intermediário, contra as duas quantizações separadas (controle) e oráculo independente. Para segmento retilíneo, (n p)^2 >= Q q^2 no exemplo da política de teto pode ser certificado com inteiros de largura comprovada. Testar igualdade exata com tick, vizinhança de limites, velocidades positivas representadas por razão, zero/distância positiva, atrasos muito pequenos, overflow em produtos/quadrados e timestamp final. Verificar monotonicidade, atrasos artificiais e eventuais empates. Não extrapolar a soma de raízes, trajetórias curvas ou velocidade variável sem derivação.

Separar rigorosamente:
- Erros de cálculo (inadmissíveis nas decisões).
- Discretização explícita (avaliar por convergência e impacto).
- Latência de execução da VM (não igual à resolução do tempo lógico).

Não fixar teto por segmento, origem/escala definitiva ou política de acumulação. Não iniciar T23, não reescrever o runtime; apenas entregar a viabilidade e as questões que Paulo precisa decidir.

## 8. GPU — restrição de infraestrutura e escalabilidade futura

As VMs que estamos usando são standard runners `ubuntu-24.04` e `ubuntu-24.04-arm`, sem GPU dedicada disponível. O repo está em uma conta pessoal; a oferta GPU de larger runners do GitHub depende de habilitação apropriada e custo. Não tratar ARM como GPU nem emulação por CPU como validação de GPU. Nada nesta rodada deve depender de hardware GPU ou acesso a serviços externos de computação.

Durante o complemento, registrar limitações CPU, caminhos aritméticos dependentes de arquitetura, requisitos de largura e operações necessárias a uma futura implementação em GPU; separar custo de kernel, transferência, memória e sincronização como dimensões que **ainda terão de ser medidas**. Sempre preservar o contrato matemático independente de substrato: o futuro motor CPU/GPU pode ter algoritmos internos distintos, mas deve demonstrar decisões/traços constitutivos equivalentes. Não impor agora uma arquitetura GPU, API, representação de VRAM, backend intermediário ou mecanismo de migração de estado. Ainda não sabemos se i128/512, FMA, filtros estáticos e redução inteira terão custo aceitável em GPU.

**A decisão sobre como adaptar o runtime à ausência de GPU será discutida separadamente por Paulo e Clarinha depois de liberar esta rodada.** Não preparar codepaths fictícios, não mudar organização do estado canônico ou modelo de preparação relacional para simular GPU, não marcar GPU como aprovada. Em um documento de pendências, identificar o que deve ser medido quando houver acesso real ao hardware (transferência/latência, capacidade/throughput, divergências, consumo/precisão e continuidade do estado). Preservar a pendência T22 GPU e os testes do motor completo.

## 9. Entrega e ponto de parada

Trabalhar em `claude/geometria-certificada` ou branch sucessor explicitamente vinculado à mesma base; não modificar main, mecanismos operacionais, parâmetros, cenas, versões históricas nem fixtures congeladas. PR empilhado sobre #29 se adequado ao estado efetivo do repositório; não mesclar nem oficializar T22 sem autorização. Corrigir gatilhos para o branch de destino quando necessário. Preservar evidências anteriores, registrar falhas e correções, hashes de fontes/artefatos, runs, logs, hardware, versões e dados brutos. Verificar preservação pós-push.

Entregar relatório com:
- prova e domínio (E/H/E2/H2), cobertura e limitações, pontos fora da prova;
- decisões e contraprovas por caminho, contagem de entradas inválidas, cobertura do corpus e primeira divergência se houver;
- tabela comparativa completa de F/E/H/E2/H2/H2-E2 executados, dados por CPU/job, taxas de fallback, custos e limitações;
- resultados C e estudo comprimento→atraso, separados da escolha de escala;
- recomendação para CPU, justificativa e pendências GPU/T23;
- checklist de 70 testes atualizado apenas com evidências e aceites efetivamente concedidos (complemento não cria novo T).

**Parar após o relatório.** A Claudinha não deve iniciar T23, adotar automaticamente E ou H2 no motor, decidir a política de GPU, mesclar PRs ou reescrever experimentos sem a revisão de Paulo. Segurança científica e de cálculo é condição de participação, não variável a otimizar. A decisão muda se os dados mudarem; não há preferência prévia por float ou inteiro.
