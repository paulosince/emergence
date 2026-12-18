# Rastreamento de inovação (para os artigos)

**Propósito:** registrar, a cada proposta, **o que já existe**, **o que seria novo** e **o que falta para poder alegar**. Atualizar sempre que surgir uma proposta, um precedente ou uma evidência nova. **Iniciado em 09/11/2026.**

**Regras de honestidade:**
- "Não encontrado" quer dizer "não encontrado nas buscas registradas", não "inexistente". Nenhuma alegação de originalidade sem **revisão sistemática** antes de cada artigo.
- Estado da evidência: **proposta** (só desenho) · **implementado** (código e testes) · **demonstrado** (critério pré-registrado satisfeito com nulos e controles) · **replicado**.
- Confiança na novidade: **baixa**, **média** ou **alta**, sempre relativa às buscas feitas.

## Resumo
| Contribuição candidata | Tipo | Estado | Confiança na novidade | Artigo provável |
|---|---|---|---|---|
| Artefato de latência dos instrumentos em relações temporais constituídas | Achado metodológico | demonstrado (controle TEMPO) | média | Metodologia de avaliação |
| Critérios de engrama calibrados com controles positivos e negativos para sistemas artificiais constitutivos | Método de avaliação | implementado e calibrado | média | Metodologia de avaliação |
| "Necessidade sem conteúdo não é representação" e contagem de unidades invertida | Achado metodológico | demonstrado na calibração | média | Metodologia de avaliação |
| Motor constitutivo mínimo (combinação de mecanismos) | Mecanismo | proposta | média (combinação), baixa (partes) | Motor constitutivo |
| Volume transmission física (núcleo de fonte pontual com α, λ e remoção), avaliado por eventos, como terceiro fator num sistema constitutivo | Mecanismo | difusão implementada e validada; uso como terceiro fator ainda em proposta | média | Neuromodulação espacial |
| Coordenadas constitutivas com posicionamento por economia de fiação e latência derivada da distância, num sistema que aprende | Mecanismo | proposta | baixa a média | Motor constitutivo ou neuromodulação espacial |
| Família epistêmica × valorativa de neuromodulação como estágio de segurança | Desenho e ética | proposta | baixa a média | Ética e monitoramento |
| Ciclo sono-vigília com pressão glial territorial, interruptor biestável e renormalização num sistema constitutivo | Mecanismo | proposta | baixa a média | Modulação cíclica |
| Detectores operacionais derivados de teorias (entidade, self, Orientação, valia) com parada que falha fechada | Ética e monitoramento | proposta | média | Ética e monitoramento |
| Metodologia com registro explícito de equivalências agnósticas de substrato | Processo | registrada | baixa | Pode compor qualquer artigo |
| Constituição a partir de vazio de convergências entre canais e binaurais por coincidência recorrente, com reacesso por propagação sem índice (V0.15) | Mecanismo | executado; interrompido, não demonstrado | baixa a média | Motor constitutivo |

## 1. Artefato de latência dos instrumentos
- **O que temos:** no controle TEMPO, as relações constituídas na sala refletem as latências dos transdutores. Com latências igualadas, nenhuma relação; com latências permutadas, o padrão acompanha a permutação em 100%; em 12 mundos, o padrão é idêntico ([relatório](latency-control-v0.1.md)).
- **Precedentes:** recalibração temporal entre modalidades em humanos (Fujisaki et al., 2004); a literatura de latência dos instrumentos está levantada no relatório.
- **Novo:** o controle sistemático (latências igualadas e embaralhadas) como **exigência** para alegar ancoragem em sistemas que constituem relações temporais.
- **Para alegar:** buscar o controle em modelos de aprendizado de atrasos (seleção e deslocamento de atrasos, policronia).

## 2. Critérios de engrama calibrados para sistemas artificiais
- **O que temos:** reativação específica, perda de função específica (condicionada à reativação) e persistência e retorno, validados contra um positivo e três negativos, robustos na grade de limiares ([calibração](calibration-v1.md); [investigação](engram-criteria-v0.1.md)).
- **Precedentes:** os critérios de engrama na neurociência (Josselyn e Tonegawa, 2020; Han et al., 2009); ablações em redes artificiais (não levantadas sistematicamente).
- **Novo:** transpor os critérios de engrama para sistemas constitutivos **com calibração prévia** por controles que cada critério precisa separar, incluindo "criar sempre". Também o achado de que um controle aleatório passa na necessidade sem a condição de conteúdo.
- **Para alegar:** buscar critérios de representação em interpretabilidade (sondas, ablação causal) e comparar.

## 3. Motor constitutivo mínimo
- **Precedentes de cada parte:** criação por novidade (rede que cresce quando necessário; teoria da ressonância adaptativa; rede incremental auto-organizada; memória temporal hierárquica); blocos e recursão (Perruchet e Vinter; hierarquia de superfícies temporais); atrasos (Gerstner et al., 1996; Izhikevich, 2006); traços multiescala (Fusi et al., 2005) ([precedentes](mcm-prior-art-v0.1.md)).
- **Novo (combinação não encontrada):** unidades por coincidência de fontes distintas, com o atraso vivido como conteúdo, recursão pela mesma regra e avaliação pelos critérios da CLEAR.
- **Atenção:** se a criação virar recrutamento (proposta de divergências), comparar com modelos de alocação de engramas.

## 4. Neuromodulação espacial física
- **Precedentes:**
  - **GasNets** (Husbands et al., 1998): gás em plano 2D, perfil gaussiano fixo dentro de um raio, acúmulo linear; o autor o chama de "modelo muito abstrato de difusão" (texto de um trabalho irmão lido; [avaliação](spatial-diffusion-v0.1.md)).
  - **NEST, transmissor de volume** (Potjans, Morrison e Diesmann, 2010): o sinal de dopamina é o disparo filtrado de um grupo de neurônios, entregue a um conjunto de sinapses. **Não é espacial** (pelo resumo e pela documentação).
  - **Izhikevich (2007):** dopamina modulando a plasticidade por tempo de disparo, com marcas de elegibilidade; concentração **global**.
  - **MCell e Smoldyn:** difusão física por partículas, sem rede que aprende.
  - **Cx3D** (Zubler e Douglas, 2009): **desenvolvimento cortical em espaço 3D físico, com difusão de substâncias no espaço extracelular.** É o precedente mais próximo do conjunto espaço + difusão; o foco é crescimento e desenvolvimento, não neuromodulação da plasticidade.
  - Uma perspectiva de 2025 sobre regras de três fatores em redes de disparos aponta os **aspectos espaciais e temporais do terceiro fator como questão em aberto** (por resumo).
- **Atualização (textos integrais):**
  - o GasNets de 1998 é declaradamente "only analogy";
  - o Cx3D não tem atividade elétrica, plasticidade nem neuromodulação;
  - o **método** do núcleo analítico com superposição já é usado para óxido nítrico por Philippides et al., com base em Crank (1980). Não alegar novidade de método.
  - **Philippides et al. (2005), texto integral lido:** já tem **receptores por nó** (quantidade × concentração), com ações de ganho, constante de tempo e troca de função; mediana de 47 gerações contra 1.201 do original. É em 2D, com difusão abstrata, parâmetros evolutivos e **sem aprendizado durante a vida**. **O perfil receptor por unidade não é novo.** A combinação que continua não encontrada: difusão física 3D com parâmetros medidos + receptores por tipo e nível com dessensibilização e regulação lenta + modulação da **plasticidade** num sistema que **constitui** unidades.
- **Novo (não encontrado):** concentração calculada pelo **núcleo de fonte pontual com α, λ e remoção** (parâmetros medidos, Rice e Cragg, 2008), avaliada **só nos eventos**, servindo de **terceiro fator** num sistema que **constitui** suas unidades, com **perfil receptor** por unidade e coordenadas constitutivas.
- **Para alegar:** texto integral de Philippides et al. (2005); busca dirigida por "reaction-diffusion neuromodulator spiking", "volume transmission model plasticity"; leitura integral do Cx3D, do transmissor de volume e da perspectiva de 2025.

## 5. Coordenadas constitutivas e latência derivada da distância
- **Precedentes:** Cx3D (crescimento em 3D físico); economia de fiação (Chklovskii et al., 2002; Bullmore e Sporns, 2012); GasNets (posições no plano dadas pelo genótipo); plasticidade de mielina (Fields, 2015).
- **Novo possível:** posição dada pela regra de nascimento perto das fontes aferentes, num sistema **que aprende em tempo real**, com a latência como **variante controlada** pelo controle de latências.
- **Confiança baixa a média:** modelos de desenvolvimento podem já fazer isso; ainda não lidos.

## 5b. Representação do tempo: atrasos constitutivos × estado da rede
- **Precedentes:** seleção de atrasos (Gerstner et al., 1996, texto lido); computação dependente de estado (Buonomano e Maass, 2009, texto lido).
- **Posição:** o programa aposta em atrasos constitutivos. Para alegar vantagem, comparar com uma rede dependente de estado nas mesmas condições.

## 5c. Reconstrução da topologia por coatividade
- **Precedente:** Curto e Itskov (2008, texto lido) reconstroem o espaço a partir de quais grupos disparam juntos.
- **Novo possível:** obter essa reconstrução de **unidades constituídas autonomamente** a partir de sensores opacos, como teste do marco da topologia dos sensores.

## 6. Família epistêmica × valorativa
- **Precedentes:** neuromodulação por incerteza (Yu e Dayan, 2005); erro de predição de recompensa (Schultz et al., 1997); motivação intrínseca (Oudeyer et al., 2007).
- **Novo possível:** separar explicitamente as duas famílias **como estágio de segurança**, ligado a detectores de Orientação e valia.
- **Para alegar:** levantar a literatura de bem-estar de IA (por exemplo, Butlin, Long et al., 2023, sobre propriedades indicadoras de consciência) e verificar se há estágios semelhantes.

## 7. Ciclo sono-vigília
- **Precedentes:** fase de sono com repetição em redes artificiais reduz o esquecimento catastrófico (Tadros et al., 2022); modelos de sono talamocorticais (não levantados); dois processos (Borbély, 1982); interruptor biestável (Saper et al., 2001).
- **Novo possível:** pressão de sono gerada por **territórios gliais** constitutivos, interruptor biestável, renormalização e poda num sistema que constitui unidades, e a pressão tratada como **variável regulada** sob detectores de valia.
- **Confiança baixa a média.**

## 8. Detectores com parada que falha fechada
- **Precedentes:** propriedades indicadoras de consciência para avaliar sistemas de IA (Butlin, Long et al., 2023).
- **Novo possível:** detectores **pré-registrados e calibrados**, derivados de uma teoria específica (CLEAR, VALORE, ANCHOR), que **param o experimento** em vez de apenas avaliar.
- **Para alegar:** levantar protocolos de pesquisa com sistemas potencialmente sencientes.

## 9. Efeito com sinal acrescentado por qualquer unidade do caminho
- **O que existe:** sinapses baseadas em corrente com peso com sinal; princípio de Dale; modulação pré-sináptica multiplicativa da liberação. Tudo padrão na literatura.
- **O que seria novo (hipótese, não verificado):** a formulação da CLEAR em que Utrd, Upro e Uint podem todas acrescentar efeito e magnitude à mesma incidência, separando sinal (soma) e magnitude (0–1). Provavelmente equivalente a formulações conhecidas; não alegar novidade sem busca.
- **Falta:** busca de precedentes; aprovação da [proposta](effects-v0.1.md).
- **Atualização (09/11/2026):** integrado ao [desenho da versão 2](engine-v2-design-proposal.md). A medida de surpresa por contexto negativo (seção 8) pode ser candidata a contribuição; precisa de busca sobre medidas de surpresa sem predição explícita.

## 10. Reacesso por propagação sem índice, na modalidade sonora (V0.15, proposta)
- **Origem:** hipótese HCMT V0.15 do responsável, revista em 13/11/2026; desenho no [pré-experimento V0.15](../toy-experiments/v15/pre-experiment.md).
- **O que existe:** linhas de atraso com detecção de coincidência (Jeffress, 1948; Carr e Konishi, 1990); seleção hebbiana de atrasos (Gerstner et al., 1996); moldes harmônicos por coincidência entre canais cocleares (Shamma e Klein, 2000); topologia de sensores por correlação (Pierce e Kuipers, 1997). Estado de leitura de cada fonte registrado no pré-experimento.
- **O que seria novo, se demonstrado:** constituição autônoma, a partir de zero Uint e zero Upro, de convergências entre canais e binaurais por uma única regra da Pcrt, com reacesso por propagação auditável e sem índice; e a exigência de tolerância de constituição igual à janela efetiva da Uint (dedução do assistente, não aprovada).
- **Para alegar:** executar a V0.15 após congelamento; busca de anterioridade sobre constituição a partir de vazio com reacesso sem *lookup* em vida artificial e redes de impulsos com crescimento estrutural (não feita).
- **Estado:** implementado e executado em 13/11/2026; **interrompido** pelo critério pré-registrado, sem demonstração ([resultados](../toy-experiments/v15/results.md)). Achado exploratório: a Utrd estrita reproduz, sem cálculo binaural, a diferença de chegada entre sensores (0,292 ms para 0,2915 ms), mas as relações entre faixas na escala de fase não são estáveis entre apresentações com fases sorteadas.
- **Atualização (13/11/2026, V0.16 Etapa I):** [levantamento da HCMT na audição](../toy-experiments/v16/investigacao-nb-hcmt.md). **O que existe (precedente forte):** eixos separados e ortogonais para frequência e periodicidade (Baumann et al., 2011), mapa de espaço construído por convergência entre canais (Knudsen e Konishi, 1978; Takahashi e Konishi, 1986), eixo de atraso como conteúdo (Suga e O'Neill, 1979) e janelas de integração que crescem com a hierarquia (Norman-Haignere et al., 2022). A organização por tipos de convergência, portanto, **não é nova como descrição do substrato**. **O que ainda seria novo, se demonstrado:** constituir esses eixos sem estrutura semeada, por uma regra única da Pcrt. Leitura integral (segunda rodada): atraso entre canais compensado pela posição do contato (células polvo; Golding e Oertel, 2012) e mapa espacial da coruja calibrado pela visão, com brotamento de novas ligações que coexistem com as antigas (Knudsen, 2002). Visão ([parte 2](../toy-experiments/v16/investigacao-nb-hcmt-visao.md)): o mesmo motivo de atraso por posição do contato na retina (Kim et al., 2014), e orientação, direção e disparidade previstas pela disposição das entradas ON/OFF (Kremkow et al., 2016). Tato e eletrorrecepção ([parte 3](../toy-experiments/v16/investigacao-nb-hcmt-tato.md)): o padrão de convergência Z×X se repete num sistema de evolução independente (peixes elétricos), e coexistem dois regimes de convergência (muitas entradas pequenas e coincidentes; poucas entradas fortes selecionadas por correlação). Vestibular ([parte 4 e fechamento](../toy-experiments/v16/investigacao-nb-hcmt-vestibular.md)): canais semicirculares quase ortogonais já no receptor; ambiguidade (translação × inclinação) resolvida por convergência entre canais com integração no tempo; convergência com sinal (cancelamento de cerca de 70% do movimento autogerado), que liga a HCMT ao efeito com sinal (seção 9). Consolidado no [dossiê](../toy-experiments/v16/dossie-hcmt.md). **Falta:** busca de anterioridade em modelos computacionais de auto-organização de mapas.

## 11. Predicado geométrico exato por faixa provada e filtro estático (T21/T22, 16/12/2026)
- **O que temos:**
  - predicado ternário de distância entre segmentos, exato em `i64`, com prova de faixa (E2: `D ≤ 796` em i64 e `D ≤ 1.295.441` em i128) e recurso a 512 bits;
  - filtro de ponto flutuante estático com constantes racionais geradas;
  - 0 divergências em 34.269 casos contra oráculo racional ([relatório](../auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md), [prova](../auditoria/CG-PROVA.md)).
- **Precedentes (de memória, não relidos nesta rodada):**
  - predicados geométricos adaptativos e filtros de ponto flutuante (Shewchuk, 1997);
  - filtros estáticos e dinâmicos em bibliotecas de geometria computacional (CGAL);
  - modelo de erro de arredondamento (Higham).

  O mecanismo é **precedente forte**, não contribuição nossa.
- **Novo, se houver:** apenas a aplicação. Uma decisão de disparo constitutiva exigida exata, com a contraprova de que Float64 muda decisões, e a medição de que o inteiro por faixa provada iguala o custo do Float64 no regime local. Confiança na novidade: **baixa**.
- **Estado:** implementado e testado em bancada; **não adotado no motor**.
- **Para alegar:** reler e citar as fontes acima; busca de anterioridade sobre exatidão de predicados em simuladores neurais com geometria explícita (não feita).

## 12. Resolução temporotopológica conjunta: espaço, tempo, atraso e magnitude (T23, 16/12/2026)
- **O que temos ([relatório](../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md)):**
  - caracterização pareada de 7 grades espaciais (1 µm–1 pm), 5 temporais (1 ms–1 fs), 7 políticas de atraso e 4 escalas de magnitude contra oráculo racional independente;
  - a política `teto-sub` (proposta nossa): teto com resíduo em subticks carregado ao longo do caminho, com erro limitado a ~2 ticks e independente da partição;
  - um limite de preservação de margem de ≈ 2,23 q sob quantização ao mais próximo (derivação nossa: Hausdorff √3·q + q/2; não revisado);
  - o acoplamento erro de atraso ≈ q_s/v entre quantum espacial e tick (derivação nossa, elementar).
- **Precedentes (de memória, não relidos):**
  - acumulação de erro de arredondamento e somas compensadas (Kahan; Higham);
  - quantização de atrasos em simuladores de redes neurais orientados a eventos (NEST e Brian usam passo fixo; a literatura sobre atrasos fora da grade existe, mas não a busquei nesta rodada);
  - transporte de resíduo de quantização, que é análogo a *error diffusion* e ao algoritmo de Bresenham.

  `teto-sub` provavelmente é aplicação desses mecanismos.
- **Novo, se houver:** a exigência de que nenhum erro de cálculo decida um disparo, combinada com a caracterização de quais distinções subquantum deixam de ser representáveis em cada grade. Confiança na novidade: **baixa**.
- **Estado:** caracterizado em bancada; **nada adotado**.
- **Para alegar:** buscar atrasos fora da grade e transporte de resíduo em simuladores orientados a eventos; formalizar o limite de 2,23 q.

## 13. Guiamento por rede de Ustr e aceite por marcas temporais (proposta do responsável, 16/12/2026)
- **Proposta (responsável):** as Upros de origens que dispararam juntas crescem liberando glutamato; a rede de Ustr capta esse glutamato e propaga sinal em idas e vindas, com o que localiza a direção das Upros; a rede libera, junto à Uint candidata, glutamato na concentração correspondente à idade atual do glutamato liberado pelas Upros; a Uint responde com ITS, que também viaja pela rede; os sinais passam a ser dirigidos e guiam as Upros até a Uint, que não se desloca; quando as Upros já estão perto, a rede deixa de interferir; sem Uint pronta no caminho entre as Upros, as Ustr a criam. No toque, as marcas (glutamato da ponta, ITS da Uint) são comparadas pelas próprias unidades (decaimento semelhante sob decaimento padronizado → aceite).
- **Diferenças em relação ao registrado:** o piloto V20.3 repassa intensidade escalar sem idas e vindas e aceita com "marcas válidas" sem comparar decaimento; a decisão de 8/12 cria a Uint "na direção do ponto que detectou o sinal", não "entre as Upros".
- **Precedente NB lido em texto integral:** Hung e Colicos (2008), *PLoS ONE* 3(11): e3692 — em cultura de hipocampo de rato, cones de crescimento se orientam para regiões de atividade neuronal; acima de ~120 µm isso dependeu da propagação de ondas de Ca²⁺ entre astrócitos (bloqueio por carbenoxolona); a orientação foi bloqueada por CNQX (receptores não NMDA). Não descreve idas e vindas nem localização de direção pela rede; não testou formação de sinapse; só in vitro; não encontrei replicação.
- **Outros achados (só resumos):** cones de crescimento liberam transmissor antes de haver sinapse; cones viram em gradiente de glutamato (Zheng, Wan e Poo, 1996); glutamato local induz espinha nova no dendrito alvo (Kwon e Sabatini, 2011); sinapses excitatórias se formam em número normal sem liberação vesicular (Munc13-1/2 nocaute).
- **Novo, se houver:** guiamento por rede de Ustr com localização de direção por idas e vindas e reemissão com concentração preservando idade; aceite por comparação local de decaimento. Não encontrei precedente para essas partes. Confiança na novidade: **baixa** (busca curta).
- **Levantamento detalhado (16/12):** [literatura-guiamento-aceite-2026-12-16.md](literatura-guiamento-aceite-2026-12-16.md) — passo a passo, com o que é descrito, não descrito e tensões (Varoqueaux et al. 2002; Nagappan-Chettiar et al. 2023; Fujii et al. 2017; Kwon e Sabatini 2011).
- **Aceite molecular no contato (17/12):** [literatura-guiamento-aceite-2026-12-17.md](literatura-guiamento-aceite-2026-12-17.md) — há precedente NB para aceite/rejeição local no contato (teneurinas, DIP/Dpr, transientes de Ca²⁺ em filopódios); o critério é identidade molecular, não tempo; substituir por marcas temporais é divergência a justificar.
- **Decisão do responsável (17/12/2026): aceite no contato sem identidade de tipo.**
  1. O núcleo mínimo **não** usa identidade de tipo.
  2. O aceite no contato usa as **marcas temporais** (idade do glutamato liberado pela Upro e da ITS liberada pela Uint).
  3. **Diferença declarada em relação à NB:** na NB, o encaixe no contato é principalmente por identidade molecular de tipo. Essa identidade é instalada no desenvolvimento por um código combinatório de fatores de transcrição. A atividade atua sobretudo na maturação e na permanência. No EMERGENCE, a atividade, lida nas marcas, é usada já no contato. Usa-se **estado**, não **tipo**.
  4. **Perda declarada:** as preferências de parceiro dadas por tipo, que a NB herda da história evolutiva.
  5. **Por que não tipos agora:** não há código de desenvolvimento no EMERGENCE. A contagem e a fronteira entre tipos estão em aberto mesmo na NB. A variabilidade dos códigos de parceiro não fornece um ID de conexão: o único código quase único, Dscam1 e protocaderinas, serve à autoevitação. Não há função demonstrada que exija tipos no mínimo investigado.
  6. Tipos ficam como possibilidade futura, se algum teste mostrar uma função que só eles cumprem.
  7. **Em aberto:**
     - o critério de "decaimento semelhante";
     - uma representação que impeça o arredondamento de decidir um aceite;
     - a diferença em relação ao piloto V20.3, que usou "marcas válidas" sem comparar decaimento.
  
  Fundamentação: [literatura-guiamento-aceite-2026-12-16.md](literatura-guiamento-aceite-2026-12-16.md), [literatura-guiamento-aceite-2026-12-17.md](literatura-guiamento-aceite-2026-12-17.md).
- **Decisão do responsável (17/12/2026): representação das marcas na implementação.**
  - Todos os **sinais de plasticidade** decaem por uma curva padrão no tempo. Os nomes "sinal de Upro" e "sinal de Uint" são provisórios e substituem "glutamato" e "ITS" no modelo. Pela curva padrão, a marca informa o **horário de início** do sinal.
  - A teoria fixa critérios funcionais. A implementação serve para testá-la, e cada implementação pode realizar esses critérios de forma diferente.
  - No EMERGENCE, a marca pode ser uma **contagem regressiva inteira de ticks** a partir de um valor configurado, por exemplo 20, que varia conforme a definição do tick. Contagem regressiva e horário de início são equivalentes, e a comparação entre inteiros é exata: nenhum arredondamento decide um aceite.
  - **Limite a declarar:** converter uma duração física em número de ticks exige arredondamento ao configurar. Essa conversão é uma limitação de representação e deve ser registrada, como no T23; não pode ser silenciosa.
  - **Em aberto:**
    1. quais horários se comparam no toque: o início do sinal da Upro com o início do sinal da Uint, que difere pelo atraso da resposta e do caminho; ou o início do sinal da Upro com o início lido pela Uint no sinal reemitido pela rede de Ustr;
    2. a janela de coincidência, em ticks.
- **Decisão do responsável (17/12/2026): sincronização e nomes.**
  - A rede de Ustr capta a contagem do PropSignal (*sinal de plasticidade de propagação*), acompanha o decaimento e entrega à Uint a contagem atualizada.
  - Enquanto estimulada, e até ser atingida, a Uint emite o IntSignal (*sinal de plasticidade de integração*) com essa contagem.
  - No toque, a comparação não envolve cálculo; o único critério é a janela.
  - A janela separa as Upros do episódio das exploradoras. Uma Upro alheia cuja origem disparou dentro da janela é aceita, coerentemente com a regra Hebbiana (consequência a declarar).
  - A janela do "juntos" do aceite **não** tem relação com a janela de integração da Uint, que trata de soma de incidências.
  - Nomes anteriores: glutamato e ITS.
- **Evidência sobre a janela (17/12/2026, [levantamento](literatura-janela-coincidencia-2026-12-17.md)):** a coincidência entre entradas vizinhas no desenvolvimento é definida pelo **mesmo evento de rede**, não por janela fixa em ms (Kleindienst et al., 2011, só resumo; Leighton et al., 2024, texto integral). Fora de sincronia leva a depressão (medido) e possivelmente eliminação (proposto). **Não há janela medida para formação de ligação.** O tamanho da janela do aceite continua sem precedente direto. Segunda rodada (18/12; Feldman 2012 e Froemke 2010, texto integral): a largura da janela acompanha o detector de coincidência e quanto tempo dura o rastro que ele lê (NMDAR: dezenas de ms; platô: segundos; marca com modulador: dezenas de segundos). Também varia com a posição no dendrito, o tipo da célula alvo, o padrão de atividade, os moduladores e a idade. Terceira rodada (18/12): nas primeiras sinapses depois da transdução, a regra não é só Hebbiana. No desenvolvimento a coincidência não depende da ordem e tem janela longa (Butts 2007; Itami 2016). Depois, a entrada primária perde a plasticidade de longo prazo (nervo auditivo: Fujino e Oertel 2003; Zhao et al. 2011, falta de CB1R), e a plasticidade fica nas entradas convergentes. Leitura do responsável (18/12): a estabilidade não pede uma regra própria. As malhas mais próximas das Utrd estão mais perto da ancoragem do referente, e a plasticidade só ocorre quando falha a convergência por um caminho que já existe. Por isso é esperado que essas malhas se estabilizem com o tempo muito mais que as demais. Diferença a declarar: no NB, ao menos no nervo auditivo, a estabilidade é imposta pela falta do detector (sem CB1R, nem moduladores tornam a sinapse plástica). Na proposta, ela emerge da regra única.
- **Decisão do responsável (18/12/2026): aceite gradual.**
  - Dentro da janela, a ligação é aceita e nasce **mais forte quanto mais próximo** for o "juntos". Fora da janela, não há aceite.
  - Inspiração no NB: o efeito cai gradualmente com o intervalo dentro da janela Hebbiana (Froemke e Dan 2002: +101%, τ = 14,8 ms). **Diferença declarada:** essa curva mede reforço de sinapses existentes, não formação; usá-la no aceite é analogia.
  - Esclarecimento do responsável: a dependência da ordem descrita na STDP (pré→pós fortalece, pós→pré enfraquece) é mecanismo de **reforço e decaimento** de ligação existente, já previsto na arquitetura. Não é o mecanismo de formação em discussão.
  - Referência de tempo vigente: **1 ns por tick em `u64`**, ponto de partida provisório (REGISTRO-TESTES-V20, decisão anterior); o T23 não demonstrou nenhum tick suficiente.
  - Decidido (18/12): a comparação usa só o **tamanho** da diferença entre as contagens, sem sinal ("STDP não tem nada a ver com isso"). Na borda da janela, a ligação nasce com uma **força mínima**, não zero.
  - Correção do assistente (18/12): os ~20 ms citados vêm da STDP, isto é, reforço de sinapses existentes, e **não** são referência de formação. Nenhuma janela de formação foi encontrada até agora.
  - Decidido (18/12): a força inicial cai de forma **exponencial** com a diferença, como no NB.
  - Evidência para a janela de formação (18/12; textos integrais de Lohmann e Bonhoeffer 2008, Munz 2014 e Kleindienst 2011): o contato é selecionado em segundos, sem glutamato (molécula). A estabilização exige sincronia: juntos ≤100 ms entre entradas, perdido em 200–300 ms (Kleindienst); 1 s não é juntos (Munz); 15–50 ms eficaz e 100 ms não (Hiramoto e Cline 2014). Limite superior entre ~100 e ~200 ms.
  - **Decidido (18/12): janela de 100 ms** (100.000.000 ticks a 1 ns por tick). Base: Kleindienst 2011, coatividade pré–pré dentro de 100 ms, perdida em 200–300 ms. Fica no lado conservador do limite superior (~100–200 ms). Abaixo de 100 ms, o NB não foi resolvido.
  - Em aberto, a tratar com os parâmetros de configuração (item 2): a constante de tempo da exponencial e o valor da força mínima na borda.
  - Evidência para a vida da marca (18/12, [levantamento](literatura-vida-marca-2026-12-18.md)): no NB, o contato com botões leva dezenas de minutos a ~1 h, e a sinapse madura de horas a 1 dia. A marca sináptica dura ~30 min a 1–2 h. A estabilização por sincronia é avaliada em episódios repetidos, não em um só.
- **Precedente da cadeia de guiamento (18/12, [levantamento](literatura-guiamento-astrocitario-2026-12-18.md)):** axônio libera glutamato antes do contato (Andreae e Burrone 2015); astrócitos respondem com ondas de Ca²⁺ (Cornell-Bell 1990); as ondas guiam o cone para a região ativa, com glutamato astrocitário e receptores não NMDA (Hung e Colicos 2008); gliotransmissão de glutamato existe, contestada, com evidência recente numa subpopulação (de Ceglia 2023). **O que existe:** a cadeia, em cultura. **O que seria novo:** concentração que preserva a idade do sinal e delimitação do campo por idas e vindas. (A liberação não é dirigida a um alvo: as Ustr dispersam; correção do responsável, 18/12.) Nada disso foi encontrado descrito.
- **Postulado do responsável em investigação (18/12): crescimento depois do episódio e marcas múltiplas.** Apoio: modelo sinaptotrópico (Meyer e Smith 2006, integral: ramos novos vivem em média 19 min; sem ponto sináptico quase nenhum passa de 1 h; o ponto trava a regressão). Não encontrado: marcas de episódios diferentes guardadas em separado (no NB, sinais sobrepostos se somam). Rascunho em [literatura-vida-marca-2026-12-18.md](literatura-vida-marca-2026-12-18.md). Formulação do responsável (18/12): cada marca corresponde a um ramo (Tiamat), com origem e alvo próprios; marcas dentro da janela Hebbiana ficam no mesmo ramo; a coexistência é por separação espacial. Soma de vidas úteis (responsável, 18/12): emissões na mesma janela Hebbiana somam vida útil no mesmo ramo (não concentração). Simulação janela × vida útil (assistente, 18/12) em [simulacoes/](simulacoes/marcas-ramos-2026-12-18.py): ramos simultâneos ≈ taxa de emissão × L quando as emissões se espaçam acima da janela; o encadeamento sem limite faz a vida crescer sem fim (estouro de `u64` em dias de emissão contínua); a soma exige separar o tempo da emissão (aceite) da vida útil (exploração). **Correção do responsável (18/12): essa simulação usou a base de tempo errada** (intervalo entre emissões de um mesmo ramo); a janela Hebbiana se mede pelo disparo das origens (Uint ou Utrd). Será refeita. Respostas do responsável (18/12): a vida útil só soma quando o mesmo conjunto dispara junto de novo; sem encadeamento (A–B e B–C, não A–C); os conjuntos não são por par e podem ter milhares de origens (correção do responsável, 18/12); conjunto = origens a menos de 100 ms umas das outras (do primeiro ao último disparo, ≤ 100 ms); uma origem pode estar em mais de um conjunto (confirmado pelo responsável, 18/12); havendo coincidência com as origens que já convergem numa Uint, usa-se a mesma Uint; sem coincidência, a origem cria ramo para outra Uint (em discussão). Critério de coincidência (responsável, 18/12): se, entre as origens que dispararam juntas agora, há outras além da própria origem que já são integradas por uma Uint (ex.: Uint integra A, B, J, K; disparam A, D, J, K), usa-se essa Uint e a nova origem (D) é adicionada; sem outras coincidências, usa-se outra Uint. Abertos: quantas em comum bastam; duas Uints candidatas; Uint existente ou criada. Proposta do assistente pelo método (18/12), **aprovada pelo responsável (18/12)**: o critério de coincidência é a própria Uint ter disparado (o limiar decide, sem contagem); D se conecta às Uints que dispararam junto; sem disparo de Uint existente, cria-se integração nova numa Uint sem significado anterior. Base NB: disparo tudo-ou-nada vai a todos os ramos do axônio e não carrega o subgrupo (livro-texto, de memória). Simulação v2 com essas regras (assistente, 18/12) em [simulacoes/](simulacoes/marcas-ramos-v2-2026-12-18.py): a ligação depende de L comparado ao tempo de contato (L > T_C basta um episódio; senão, repetições dentro da vida somam até cobrir T_C); com L < T_C sobram Uints vazias e ramos regredidos; θ alto ou dispersão maior que a janela multiplicam Uints para o mesmo padrão. Tempo de contato e θ são escolhas da simulação, não decididas. **θ retirado (responsável, 18/12): regra arbitrária, sem fonte; o programa já tem a regra de integração da Uint (soma das contribuições, limiar 1).** **A simulação v2 inteira depende de regras inventadas pelo assistente (lista no documento) e não serve para decisão.** Requisito do responsável (18/12): o tempo de vida da marca deve exceder o tempo de regressão sem contato, para não ser a marca a definir o insucesso. Conferência com a velocidade aprovada em 08/12 (0,8 µm/min em avanço ativo): compatível com a regressão do NB (~19 min, ≤ 1 h) só para alvos a ~15–48 µm (3–17 µm com pausas); distâncias de 42–126 µm exigiriam ~1–2,6 h. Depende da distância da região de conexão (item 3). Pesquisa sobre conexões longas (18/12, resumos e trechos): não crescem mais rápido nem dependem de novas incidências; a conectividade longa se forma sem liberação de neurotransmissor (Verhage 2000) e é mantida por programa intrínseco, alvos intermediários com suporte de sobrevivência (Wang e Tessier-Lavigne 1999), pioneiros e fasciculação, esperas e estiramento após a conexão; a procura dependente de atividade é local (adulto: 1–150 µm em 4 dias, De Paola 2006). Inferência de dois regimes (corredor da Cpro e exploração local) **recusada pelo responsável (18/12)**: o mecanismo em estudo vem depois da Cpro. Correção: entre populações, neurônios com alvo distante crescem mais rápido, por programa intrínseco (Davies 1989; Horton e Davies 2020, integral), e a independência de neurotrofinas dura até a chegada ao alvo (Vogel e Davies 1991, título); o neurônio não mede a distância, nasce com o programa. **Proposta do responsável (18/12):** recrutamento Hebbiano com velocidade basal uniforme e emissão do sinal de plasticidade de propagação; Ustrs propagam pela rede até achar ou criar Uint; a resposta volta sem se espalhar e cria um caminho de percorrimento; as Upros ajustam velocidade e caminho. Precedentes: emissão antes do contato, ondas astrocitárias, glia como trilha (no desenvolvimento), virada do cone ao glutamato. Novo (sem precedente encontrado): resposta de volta pela rede de Ustr que cria caminho dirigido e ajusta velocidade. Divergência declarada: no NB a velocidade vem de programa intrínseco ajustado à distância. Respostas do responsável (18/12): velocidade basal 0,8 µm/min; requisito = Uint que disparou junto; o espaço de conexão é dado pela geometria (o "meio do caminho" entre as Upros que disparam juntas, em área com espaço disponível; mesmo mecanismo para ligar fontes sensoriais diferentes); a Upro ajusta a velocidade para chegar à região de contato dentro da vida útil das suas emissões; conteúdo da resposta: **decidido (18/12)** que a distância chega pelo tempo de ida e volta na rede de Ustr (velocidade de propagação conhecida), sem valor de distância no sinal; a direção vem do próprio caminho. Novo, sem precedente direto encontrado. Exatidão do ajuste (responsável, 18/12): velocidade em ticks por unidade de espaço, inteiro, arredondado para baixo (chega no prazo ou antes). Prazo de chegada (responsável, 18/12): a velocidade se ajusta para chegar à região de contato deixando tempo de vida da marca para exploração, contato e aceite. Aceite (responsável, 18/12): sem duração própria; só processamento. Proposta do assistente (18/12), **aprovada pelo responsável (18/12)**: exploração na região 60 min e contato 1 min (Lohmann e Bonhoeffer 2008, Meyer e Smith 2006, integrais; Özel et al. 2015, parcial). Teto de velocidade (responsável, 18/12): nunca acima do encontrado na literatura (sustentado in vivo até 58 µm/h; surtos breves in vitro ≥ 200 µm/h, só resumo); valor escolhido pelo responsável (18/12): 58 µm/h. Piso (responsável, 18/12): nunca abaixo da basal; perda declarada: viagem sem pausas nem recuos. Duas contagens por ramo (responsável, 18/12): marca fixa com tempo de origem e relógio de procura separado, ajustado pela resposta da rede; fim da soma de vida na repetição, que passa a alterar só uma propriedade da ligação. Tempo de vida da marca: 24 h (responsável, 18/12). Repetição antes do contato altera só a estabilidade; confiança só após o aceite; estabilidade acumulada vira o nível inicial da ligação (responsável, 18/12). Em aberto: quanto cada repetição acrescenta.
- **Estado:** proposta conceitual; **nada implementado**.
- **Para alegar:** buscar detecção de coincidência (NMDAR, STDP) como análogo do aceite; buscar sinalização astrocitária direcional; reler Kwon e Sabatini e o trabalho do nocaute de Munc13 em texto integral.

## Pendências de busca (antes de cada artigo)
1. Revisão sistemática para o motor constitutivo (criação por coincidência com atraso como conteúdo).
2. Neuromodulação espacial em redes que aprendem (difusão física como terceiro fator).
3. Critérios de representação em interpretabilidade, comparados aos critérios de engrama.
4. Protocolos de segurança para pesquisa de sistemas potencialmente sencientes.
5. Constituição a partir de vazio com reacesso sem índice (V0.15).

## Referências novas deste documento (verificadas quanto à existência, por resumo)
- Butlin, P., Long, R. et al. (2023). Consciousness in artificial intelligence: insights from the science of consciousness. arXiv:2308.08708.
- Izhikevich, E. M. (2007). Solving the distal reward problem through linkage of STDP and dopamine signaling. *Cerebral Cortex* 17(10), 2443–2452.
- Potjans, W., Morrison, A., e Diesmann, M. (2010). Enabling functional neural circuit simulations with distributed computing of neuromodulated plasticity. *Frontiers in Computational Neuroscience* 4, 141.
- Tadros, T., Krishnan, G. P., Ramyaa, R., e Bazhenov, M. (2022). Sleep-like unsupervised replay reduces catastrophic forgetting in artificial neural networks. *Nature Communications* 13, 7742.
- Zubler, F., e Douglas, R. (2009). A framework for modeling the growth and development of neurons and networks. *Frontiers in Computational Neuroscience* 3, 25.
- Hung, J., e Colicos, M. A. (2008). Astrocytic Ca2+ waves guide CNS growth cones to remote regions of neuronal activity. *PLoS ONE* 3(11), e3692. (texto integral)
