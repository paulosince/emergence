# V21 · Pesquisa das decisões por trás de cada variável

> **Estado:** proposta da V21, aguardando a revisão do Paulo Rogério da Silva (26/12/2026). Sem código. Os valores estão em [config/](config/); os requisitos em [REQUISITOS-V21.md](REQUISITOS-V21.md).

## Como ler

Há 134 chaves: 88 aprovadas por Paulo, 18 lidas do ambiente das V19 e V20, 1 vinda do método do programa e 27 pendentes. Nenhuma pendente tem valor: as escolhas da madrugada de 26/12 foram descartadas e não entram aqui.

- **Aprovado:** decisão do Paulo, nas palavras dele ou num registro de *settings* (`docs/settings-fontes.md`, número entre parênteses).
- **Ambiente:** valor lido de um arquivo das V18 a V20, sem mudança; o arquivo e a impressão digital estão na linha.
- **Método:** exigência de `docs/program-methodology.md`.
- **Pendente:** decisão que só o Paulo pode tomar. Fica sem valor.

Para as chaves aprovadas por registro, a decisão, as fontes da literatura e a confiança abaixo são **copiadas do registro do repositório**, sem nova leitura da literatura hoje. A mesma ressalva do registro vale: a revisão aritmética de 19/12 não reavaliou a literatura.

## A regra do desvio, com as palavras do Paulo

> "A ponta sorteia uma direção, por exemplo, nordeste. E aí vai mudando o ângulo e tentando se livrar. Ainda tocou? Aumenta o ângulo e tenta de novo. Se livrou? Avança um cubo e volta para a direção original através do inverso do ângulo de fuga." (25/12/2026)

> Efeito esperado: "ir margeando o obstáculo". Gatilho: "Ao encostar". "Encostar não é um problema. É o trigger de desvio." (25/12/2026)

A leitura usada na madrugada (manter a direção de fuga enquanto encosta no mesmo obstáculo) não era a dele ("Não era isso", 26/12/2026). Fica **pendente**, sem leitura escolhida.

## Quanta: mundo feito de quanta (`config/quanta.conf`)

### TICK_NS

- **Valor:** 1 (ns por tick) · **Estado:** APROVADO
- **Origem:** S-01, S-73
- **Registro (S-01):** 1 tick = 1 ns, `u64`
  - Decisão: Engenharia, provisório ([REGISTRO-TESTES-V20.md](../REGISTRO-TESTES-V20.md)); o plano manda não fixar quantum antes da caracterização
  - Fontes e nível de leitura: T23: nenhum tick demonstrado suficiente
  - Confiança, perdas e situação: Provisório
- **Registro (S-73):** **Mundo feito de quanta.** O espaço e o tempo do Sdom são discretos, em quanta de 100 pm e 1 ns. É uma decisão de engenharia, tomada para que colisões e conexões entre unidades sejam decididas de forma determinística e exata dentro do modelo. Não é uma afirmação de que o espaço ou o tempo sejam discretos, e o quantum pode ser refinado em versões futuras. Posições e instantes só existem em múltiplos do quantum; todo contato é decidido pela geometria inteira exata (E2, zero erros contra o oráculo no T21)
  - Decisão: Responsável, 25/12/2026 ("Feito de quanta"; "declaramos, cientificamente, que isso pode vir a ser melhorado. É uma decisão de engenharia para não ferir a ciência"; texto da declaração aprovado: "Assim está bom")
  - Fontes e nível de leitura: Princípio do responsável: transdução e representação podem perder definição abaixo do quantum; colisões e conexões entre unidades precisam ser determinísticas. As 274 distâncias que o T24 marcou como indeterminadas deixam de ser erro: não há mundo contínuo de referência
  - Confiança, perdas e situação: Decisão de engenharia declarada, não resultado. Resolve a pendência de incerteza do quantum antes do T27. S-01 e S-02 seguem com seus valores provisórios

### SPACE_UNIT_PM

- **Valor:** 100 (pm por unidade de espaço) · **Estado:** APROVADO
- **Origem:** S-02, S-73
- **Registro (S-02):** 1 unidade = 100 pm
  - Decisão: Engenharia, provisório
  - Fontes e nível de leitura: Testes de geometria: escalas de 1 µm a 1 nm mudaram decisões de colisão e crescimento
  - Confiança, perdas e situação: Provisório
- **Registro (S-73):** **Mundo feito de quanta.** O espaço e o tempo do Sdom são discretos, em quanta de 100 pm e 1 ns. É uma decisão de engenharia, tomada para que colisões e conexões entre unidades sejam decididas de forma determinística e exata dentro do modelo. Não é uma afirmação de que o espaço ou o tempo sejam discretos, e o quantum pode ser refinado em versões futuras. Posições e instantes só existem em múltiplos do quantum; todo contato é decidido pela geometria inteira exata (E2, zero erros contra o oráculo no T21)
  - Decisão: Responsável, 25/12/2026 ("Feito de quanta"; "declaramos, cientificamente, que isso pode vir a ser melhorado. É uma decisão de engenharia para não ferir a ciência"; texto da declaração aprovado: "Assim está bom")
  - Fontes e nível de leitura: Princípio do responsável: transdução e representação podem perder definição abaixo do quantum; colisões e conexões entre unidades precisam ser determinísticas. As 274 distâncias que o T24 marcou como indeterminadas deixam de ser erro: não há mundo contínuo de referência
  - Confiança, perdas e situação: Decisão de engenharia declarada, não resultado. Resolve a pendência de incerteza do quantum antes do T27. S-01 e S-02 seguem com seus valores provisórios

### CONTATO

- **Valor:** GEOMETRIA_INTEIRA_EXATA (regra) · **Estado:** APROVADO
- **Origem:** S-73
- **Registro (S-73):** **Mundo feito de quanta.** O espaço e o tempo do Sdom são discretos, em quanta de 100 pm e 1 ns. É uma decisão de engenharia, tomada para que colisões e conexões entre unidades sejam decididas de forma determinística e exata dentro do modelo. Não é uma afirmação de que o espaço ou o tempo sejam discretos, e o quantum pode ser refinado em versões futuras. Posições e instantes só existem em múltiplos do quantum; todo contato é decidido pela geometria inteira exata (E2, zero erros contra o oráculo no T21)
  - Decisão: Responsável, 25/12/2026 ("Feito de quanta"; "declaramos, cientificamente, que isso pode vir a ser melhorado. É uma decisão de engenharia para não ferir a ciência"; texto da declaração aprovado: "Assim está bom")
  - Fontes e nível de leitura: Princípio do responsável: transdução e representação podem perder definição abaixo do quantum; colisões e conexões entre unidades precisam ser determinísticas. As 274 distâncias que o T24 marcou como indeterminadas deixam de ser erro: não há mundo contínuo de referência
  - Confiança, perdas e situação: Decisão de engenharia declarada, não resultado. Resolve a pendência de incerteza do quantum antes do T27. S-01 e S-02 seguem com seus valores provisórios

## Ambiente das V19 e V20 (lido, não redesenhado) (`config/ambiente.conf`)

### MAPA_SDOM

- **Valor:** bancada-v20/mapa-sdom.json (arquivo) · **Estado:** AMBIENTE
- **Origem:** ambiente da V20
- **Nota:** sha256 ef1f123c28bc45263e0538ab96b9e9823efd3ca0639bb2f55ae4c8f06830b5e7

### MAPA_SDOM_SHA256

- **Valor:** ef1f123c28bc45263e0538ab96b9e9823efd3ca0639bb2f55ae4c8f06830b5e7 (sha256) · **Estado:** AMBIENTE
- **Origem:** arquivo do ambiente, conferido em 26/12/2026

### SALA_DIMENSOES_M

- **Valor:** 2 x 2 x 3 (m) · **Estado:** AMBIENTE
- **Origem:** toy-experiments/v18/especificacao-transducao.md, linha 19 (commit d33b5c6)
- **Nota:** Sala da V0.17, usada na V18.

### SALA_REFLEXAO

- **Valor:** NAO (regra) · **Estado:** AMBIENTE
- **Origem:** toy-experiments/v18/decisoes-em-construcao.md, linha 54 ("Sala: sem reflexão por ora")

### SALA_POSICOES

- **Valor:** bancada-v20/v204-resultado/sala-v20.4.json (arquivo) · **Estado:** AMBIENTE
- **Origem:** ambiente da V20.4: robô em (0,6; 1,0; 0,355) m, fontes em x = 0 e x = 2 m
- **Nota:** sha256 9d34a99347ff9cf7bd19c9cf06148e0fa38875bebd172b660ae82e4b4b79648d

### CABECA_ACUSTICA

- **Valor:** ESFERA_10_CM (regra) · **Estado:** AMBIENTE
- **Origem:** toy-experiments/v18/encerramento-transducao.md, linha 16 (Brown e Duda; commit 9413d7f)
- **Nota:** Usada pela borda da V18 para o som; a anatomia vem do atlas.

### NUCLEO_COCLEAR_E_CENTRO_MM

- **Valor:** -5.45, -5.72, 0.46 (mm) · **Estado:** AMBIENTE
- **Origem:** mapa-sdom.json, nuclei_mm[0]

### NUCLEO_COCLEAR_D_CENTRO_MM

- **Valor:** 6.85, -5.72, 0.46 (mm) · **Estado:** AMBIENTE
- **Origem:** mapa-sdom.json, nuclei_mm[1]

### NUCLEO_COCLEAR_VOLUME_MM3

- **Valor:** 15.485732949315597 (mm³) · **Estado:** AMBIENTE
- **Origem:** mapa-sdom.json, cn_reference_mm3
- **Nota:** Projeção de 24 ± 2 mm³ (grupo de 0 a 10 anos) pela razão 64,52% (toy-experiments/v20/ESCALA-E-REGIOES-SDOM.md, só no ramo clara/v20-base-auditavel).

### NUCLEO_COCLEAR_FORMA

- **Valor:** ELIPSOIDE (regra) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js, eixosNucleo

### NUCLEO_COCLEAR_EIXO_LATERAL_MM

- **Valor:** 1.12 (mm) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js

### NUCLEO_COCLEAR_EIXO_ANTERIOR_MM

- **Valor:** 1.64 (mm) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js

### NUCLEO_COCLEAR_EIXO_VERTICAL

- **Valor:** DO_VOLUME (regra) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js: 3·V/(4π·1,12·1,64)

### COCLEA_GEOMETRIA

- **Valor:** bancada-v20/geometria-coclear.js (arquivo) · **Estado:** AMBIENTE
- **Origem:** ambiente da V20; 64 faixas, mesma geometria da borda da V18
- **Nota:** sha256 dad1018d32997b5e584d3ed142799bcaf5644c507453ed5e74d80ad0b0db2b53

### MM_PARA_UNIDADES

- **Valor:** 10000000 (unidades de 100 pm por mm) · **Estado:** APROVADO
- **Origem:** consequência de S-02
- **Registro (S-02):** 1 unidade = 100 pm
  - Decisão: Engenharia, provisório
  - Fontes e nível de leitura: Testes de geometria: escalas de 1 µm a 1 nm mudaram decisões de colisão e crescimento
  - Confiança, perdas e situação: Provisório

### ARREDONDAMENTO_MM_PARA_UNIDADES

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** engenharia, a decidir
- **Nota:** Posições do ambiente estão em milímetros com casas decimais (float32 no código da interface). Falta escolher como levar cada posição ao quantum.

### SAIDA_DO_NUCLEO_COCLEAR

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** Paulo, 25/12/2026: "se extravasar o núcleo se tornar necessário"
- **Nota:** Ele pediu que a telemetria registre a saída. Para onde a ponta pode ir, e se pode ir, não foi decidido.

## Entrada (`config/entrada.conf`)

### BORDA

- **Valor:** V18_SEM_MUDANCAS (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026 (borda da V18, fechada em 20/11/2026)

### UTRD_LIGA_SO_UPRO

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-60
- **Registro (S-60):** **Utrd se liga só a Upro.** Nenhuma relação Utrd↔Utrd nem Utrd↔Ustr
  - Decisão: Responsável, 19/12/2026 ("Nenhuma. Utrd se conecta a Upro. Apenas")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### ORIGEM_DA_UPRO

- **Valor:** PONTO_DA_COCLEA_DO_AMBIENTE (regra) · **Estado:** AMBIENTE
- **Origem:** ambiente da V20

### CAMINHO_COCLEA_ATE_NUCLEO

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** choque com o ambiente da V20.4
- **Nota:** Na V20.4 as Upros foram pela cóclea e pelo feixe até a entrada do núcleo. As regras novas não falam desse trecho.

### UPROS_POR_PONTO

- **Valor:** PENDENTE (contagem) · **Estado:** PENDENTE
- **Origem:** madrugada usou 1 (descartado)

### ARREDONDAMENTO_DO_INSTANTE

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** madrugada usou o ns mais próximo (descartado)

### ESCALA_DA_MAGNITUDE

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** madrugada escolheu sozinha (descartado)

## Ustr e rede (`config/ustr.conf`)

### USTR_POR_NUCLEO

- **Valor:** 106500 (Ustrs) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js (USTR_POR_NUCLEO)
- **Nota:** Estrutura já sorteada e disposta (Paulo, 26/12/2026). O arquivo a marca como inicialização provisória.

### USTR_SEMENTES

- **Valor:** 0x53444f45, 0x53444f44 (semente por lado (E, D)) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js (USTR_SEMENTES)
- **Nota:** sha256 do arquivo 490eafbd7dad48ace7e8689ff3fe4148d9e8cd4358fe38b5d8e250d9b6a30478

### USTR_DENSIDADE

- **Valor:** 1.5 + 0.5*u (relativa, u de -1 (medial) a +1 (lateral)) · **Estado:** AMBIENTE
- **Origem:** bancada-v20/ustr-iniciais.js

### USTR_SOMA_DIAMETER

- **Valor:** 80000 (unidades (8 µm)) · **Estado:** APROVADO
- **Origem:** S-72
- **Nota:** A interface desenha 8,4 µm de raio, marcado como só visual: choque a confirmar.
- **Registro (S-72):** **Corpo da Ustr: esfera de 8 µm**
  - Decisão: Responsável, 22/12/2026 ("8 µm")
  - Fontes e nível de leitura: Bushong 2002 (integral): critério de escolha 7–9 µm; Munger 2022 (integral): primatas, 5,6–10,5 µm conforme o marcador
  - Confiança, perdas e situação: Média a baixa. Pendência: com S-51 e S-52, Uint e Ustr no mesmo centro se sobrepõem

### USTR_TERRITORY_DIAMETER

- **Valor:** PENDENTE (unidades) · **Estado:** PENDENTE
- **Origem:** choque: S-62 (50 µm de diâmetro) x interface (60 µm de raio)
- **Registro (S-62):** **Diâmetro do território da Ustr: 50 µm**
  - Decisão: Responsável, 19/12/2026 ("2. 50")
  - Fontes e nível de leitura: Bushong 2002 (integral): 65.900 ± 3.200 µm³ por astrócito, CA1 de rato; diâmetro de esfera equivalente ≈ 50,1 µm (conta nossa)
  - Confiança, perdas e situação: Uma região, uma espécie; domínios reais variam e muitos são alongados (esfera é simplificação)

### USTR_LIGACAO

- **Valor:** SOBREPOSICAO_ESTRITA (regra) · **Estado:** APROVADO
- **Origem:** S-61, S-64, S-65
- **Registro (S-61):** **Territórios de Ustr**. Sobreposição estrita cria o registro de ligação. Tangência isolada não basta. O sinal se propaga pelo registro explícito de S-64. Não há Upro intermediária.
  - Decisão: Responsável, 19/12/2026 ("1. Sim"; "3. Não, precisamos formalizar a ligação")
  - Fontes e nível de leitura: Bushong 2002 (integral): domínios próprios, interação só na borda; junções comunicantes entre vizinhos (Cooper 2026, ~85% integral)
  - Confiança, perdas e situação: Complementada por S-64 e S-65. O critério de contato de Upro com Uint é diferente (S-66).
- **Registro (S-64):** **Ligação entre Ustrs formalizada por registro explícito, criado pela sobreposição dos territórios.** O registro "Ustr A ↔ Ustr B" tem estado próprio (onde a plasticidade, S-63, agirá); o sinal passa pelo registro, não pela geometria
  - Decisão: Responsável, 19/12/2026 ("Registro explícito pela sobreposição")
  - Fontes e nível de leitura: NB: canais (junções comunicantes) na zona de entrelaçamento, que abrem e fecham (Bushong 2002, integral; Imafidon 2026, parcial)
  - Confiança, perdas e situação: Sobreposição: S-65
- **Registro (S-65):** **Qualquer sobreposição cria o registro:** distância entre centros estritamente menor que 50 µm (500.000 unidades); igual a 50 µm (tangência) não cria. Comparação exata em inteiros pelos quadrados das distâncias, sem raiz
  - Decisão: Responsável, 19/12/2026 ("Qualquer sobreposição")
  - Fontes e nível de leitura: NB sem número (Bushong 2002: zona de interação "extremely limited")
  - Confiança, perdas e situação: Comparação pelos quadrados: nota de implementação nossa

### USTR_TUBO_FORMA

- **Valor:** RETO_ENTRE_CORPOS (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Tubo entre os corpos"

### USTR_TUBO_DIAMETRO

- **Valor:** PENDENTE (unidades) · **Estado:** PENDENTE
- **Origem:** 0,12 ou 0,2 µm, a decidir

### USTR_SIGNAL_TICKS_PER_UNIT

- **Valor:** 1667 (ticks por unidade (~59,988 µm/s)) · **Estado:** APROVADO
- **Origem:** S-36, S-37
- **Registro (S-36):** **Velocidade do sinal na rede de Ustr: constante, 60 µm/s** (revezamento regenerativo de célula em célula)
  - Decisão: Responsável, 19/12/2026 ("Sim")
  - Fontes e nível de leitura: Kuga et al. 2011, *J. Neurosci.* 31:2607 (integral): 61 ± 22 µm/s in vivo, regenerativa. Análogo onda de cálcio ↔ sinal da rede de Ustr: proposta nossa, sem demonstração de guia axonal por ondas de cálcio. `docs/literatura-rede-ustr-2026-12-19.md`
  - Confiança, perdas e situação: Arredondamento: S-37
- **Registro (S-37):** Arredondar **para cima o tempo por unidade** de 100 pm, preservando o teto escolhido de 60 µm/s. A velocidade efetiva é cerca de 59,9880 µm/s.
  - Decisão: Responsável, 19/12/2026 ("Aprovo, arredonde para cima"), mesmo princípio de S-10
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: Aumento de 0,02% no tempo. Excesso de 10/3 ms por milímetro percorrido ou 20/3 ms com 1 mm em cada sentido. O impacto nas decisões precisa ser testado. [Derivação](settings-calculos.md#propagação).

### USTR_NAO_E_ORIGEM_NEM_DESTINO

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-58
- **Registro (S-58):** **A Ustr não é origem nem destino de Upro.** A ligação entre a rede astrocitária e a representacional é feita por **dispersão de partículas** (a Ustr capta o sinal de plasticidade de propagação e dispersa sinal às Uints da região de conexão)
  - Decisão: Responsável, 19/12/2026 ("Referia-se à conexão entre a rede astrocitária e representacional, mas já o temos feito por meio de dispersão de partículas")
  - Fontes e nível de leitura: Decisões de 17/12 e 18/12 (dispersão; literatura-vida-marca-2026-12-18.md)
  - Confiança, perdas e situação: —

### USTR_EXPANSAO

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** S-59, S-63 (critério ainda aberto)
- **Registro (S-59):** **Ustr pode criar Ustr para expandir a cobertura da rede astrocitária onde for necessário.** A rede de Ustr é a única que vem pré-feita, em alguns pontos e não em todos, porque sua formação autônoma não é investigada
  - Decisão: Responsável, 19/12/2026 ("A 2 se refere à expansão da rede astrocitária onde se fizer necessário. Essa é a única rede que vem 'pré-feita' em alguns pontos - não todos - porque não investigamos sua formação autonômica")
  - Fontes e nível de leitura: Antes: só no código do ensaio Mozart [B]
  - Confiança, perdas e situação: **Perda declarada:** a formação da rede astrocitária não é constitutiva no modelo (a plasticidade da rede está prevista em S-63). Em aberto: critério de "necessário"
- **Registro (S-63):** **A plasticidade da rede astrocitária será objeto de modelagem na arquitetura.** Emenda S-59: o que vem pré-feito é a rede inicial (formação não investigada); a reorganização da rede é modelada
  - Decisão: Responsável, 19/12/2026 ("a plasticidade da rede astrocitária será sim, objeto de modelagem na arquitetura")
  - Fontes e nível de leitura: Cooper 2026 (~85% integral): redes plásticas, reorganização após ~1 mês de privação sensorial; Cx43 com meia-vida de 1,5 a 5 h; Imafidon 2026 (parcial): canais abrem e fecham
  - Confiança, perdas e situação: Mecanismo em aberto

### USTR_FORA_DOS_NUCLEOS

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** só há Ustrs nos dois núcleos cocleares

## Sinais (`config/sinais.conf`)

### MARCA_NA_PRIMEIRA_EMISSAO

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-14, S-15, S-49
- **Registro (S-14):** **Duas contagens por ramo.** (1) **Marca** (sinal de plasticidade de propagação): fixada na emissão, decai no ritmo padrão, **nunca é aumentada**; guarda o tempo de origem e serve ao aceite pela janela; deve durar mais que a procura (restrição S-12 a verificar). (2) **Relógio de procura**: contagem separada, no ramo; começa na emissão; é ajustado quando a resposta chega pela rede de Ustr (percurso + S-06 + S-07); ao acabar sem contato, o ramo regride; precisa terminar estritamente antes do fim da marca para cumprir S-12. Igualar os dois prazos não garante essa condição. Base NB: o rastro de coincidência (NMDAR, dezenas de ms; Feldman 2012, integral) e a vida de procura do ramo (Meyer e Smith 2006, integral) são processos distintos. **Diferença declarada:** no NB um episódio orienta por ~5 min (Hung e Colicos 2008, integral); aqui a marca dura mais, como marcador de tempo de origem, não como concentração
  - Decisão: Responsável, 18/12/2026, aprovando proposta do assistente
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —
- **Registro (S-15):** **Sem soma de vida na repetição.** O disparo repetido do mesmo conjunto não estende marca nem relógio de procura; antes do aceite, não altera nada (emendado em 19/12/2026, S-46; texto anterior: "passa a alterar só uma propriedade da ligação (qual: em decisão)"). Substitui a decisão anterior de 18/12/2026 de somar vidas úteis
  - Decisão: Responsável, 18/12/2026
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —
- **Registro (S-49):** **Com várias emissões do mesmo grupo, conta o momento da primeira emissão.** A marca fixada na primeira emissão (S-14) é a que o aceite compara; repetições não criam marca nova nem mudam a existente (S-15, S-46)
  - Decisão: Responsável, 19/12/2026 ("Isso")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### MARK_LIFETIME

- **Valor:** 86400000000000 (ticks (24 h)) · **Estado:** APROVADO
- **Origem:** S-16
- **Registro (S-16):** 24 h = 86.400.000.000.000 ticks
  - Decisão: Responsável, 18/12/2026: fixar agora um valor generoso; aprovou 24 h proposto pelo assistente
  - Fontes e nível de leitura: Critério: sobrar em relação à procura mais longa (S-14). Com 24 h, o percurso pode chegar a ~1,3 mm a 58 µm/h, cerca de 10× as maiores distâncias de procura local encontradas no NB: 1–150 µm (De Paola et al. 2006, resumo) e 126 µm (Hung e Colicos 2008, integral)
  - Confiança, perdas e situação: Folga de projeto. Cabe em `u64`. A viabilidade depende do instante de resposta e do percurso. No análogo neurobiológico, a orientação por um episódio dura cerca de 5 min.

### DISTANCIA_PELO_TEMPO_DE_IDA_E_VOLTA

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-11
- **Registro (S-11):** Distância chega à Upro pelo tempo de ida e volta na rede de Ustr, sem valor de distância no sinal
  - Decisão: Responsável, 18/12/2026 (commit 6c2c5e6)
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### CAPTACAO_PELA_USTR

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** S-58 diz "por dispersão"; o alcance da dispersão não foi decidido
- **Registro (S-58):** **A Ustr não é origem nem destino de Upro.** A ligação entre a rede astrocitária e a representacional é feita por **dispersão de partículas** (a Ustr capta o sinal de plasticidade de propagação e dispersa sinal às Uints da região de conexão)
  - Decisão: Responsável, 19/12/2026 ("Referia-se à conexão entre a rede astrocitária e representacional, mas já o temos feito por meio de dispersão de partículas")
  - Fontes e nível de leitura: Decisões de 17/12 e 18/12 (dispersão; literatura-vida-marca-2026-12-18.md)
  - Confiança, perdas e situação: —

## Condução (`config/conducao.conf`)

### UPRO_CONDUCTION_UNITS

- **Valor:** 37 (unidades) · **Estado:** APROVADO
- **Origem:** S-74
- **Registro (S-74):** **Condução da incidência na Upro: velocidade única de 0,37 m/s, sem mielina; atraso proporcional ao comprimento.** Atraso em ticks = comprimento em unidades × 10 ÷ 37, **arredondado para cima** (a incidência nunca chega mais rápido que a literatura, mesmo princípio de S-10 e S-37). Ex.: 150 µm ≈ 0,41 ms
  - Decisão: Responsável, 25/12/2026 ("Por hora, vamos de linear"; "Aprovo" a 0,37 m/s com arredondamento para cima). Princípio do responsável: "tudo que a gente faz aqui é simplificação", feita onde a perda não importa para a representação
  - Fontes e nível de leitura: [Levantamento](literatura-conducao-upro-2026-12-25.md): Meeks, Jiang e Mennerick 2005 (quase integral): CA3 sem mielina, ~0,37 m/s a 25 °C; Liewald et al. 2014 (quase integral): sem mielina < 1 m/s, corticocorticais 0,21–0,4 m/s; faixa medida em fibras finas do SNC 0,1–0,7 m/s
  - Confiança, perdas e situação: Média: medida a 25 °C, fora do sistema auditivo. **Simplificação declarada:** no NB a velocidade sem mielina cai com a raiz do diâmetro (Hodgkin 1954), e a Upro afina a cada divisão (S-70); a mielina acelera e é ajustada pelo uso em dias a semanas. Rever por teste: linear × velocidade pela espessura, conferindo se representações distintas (ex.: Lá e Sol) se constituem e são acessadas nos dois casos

### UPRO_CONDUCTION_TICKS

- **Valor:** 10 (ticks) · **Estado:** APROVADO
- **Origem:** S-74
- **Registro (S-74):** **Condução da incidência na Upro: velocidade única de 0,37 m/s, sem mielina; atraso proporcional ao comprimento.** Atraso em ticks = comprimento em unidades × 10 ÷ 37, **arredondado para cima** (a incidência nunca chega mais rápido que a literatura, mesmo princípio de S-10 e S-37). Ex.: 150 µm ≈ 0,41 ms
  - Decisão: Responsável, 25/12/2026 ("Por hora, vamos de linear"; "Aprovo" a 0,37 m/s com arredondamento para cima). Princípio do responsável: "tudo que a gente faz aqui é simplificação", feita onde a perda não importa para a representação
  - Fontes e nível de leitura: [Levantamento](literatura-conducao-upro-2026-12-25.md): Meeks, Jiang e Mennerick 2005 (quase integral): CA3 sem mielina, ~0,37 m/s a 25 °C; Liewald et al. 2014 (quase integral): sem mielina < 1 m/s, corticocorticais 0,21–0,4 m/s; faixa medida em fibras finas do SNC 0,1–0,7 m/s
  - Confiança, perdas e situação: Média: medida a 25 °C, fora do sistema auditivo. **Simplificação declarada:** no NB a velocidade sem mielina cai com a raiz do diâmetro (Hodgkin 1954), e a Upro afina a cada divisão (S-70); a mielina acelera e é ajustada pelo uso em dias a semanas. Rever por teste: linear × velocidade pela espessura, conferindo se representações distintas (ex.: Lá e Sol) se constituem e são acessadas nos dois casos

### ARREDONDAMENTO

- **Valor:** PARA_CIMA (regra) · **Estado:** APROVADO
- **Origem:** S-74
- **Registro (S-74):** **Condução da incidência na Upro: velocidade única de 0,37 m/s, sem mielina; atraso proporcional ao comprimento.** Atraso em ticks = comprimento em unidades × 10 ÷ 37, **arredondado para cima** (a incidência nunca chega mais rápido que a literatura, mesmo princípio de S-10 e S-37). Ex.: 150 µm ≈ 0,41 ms
  - Decisão: Responsável, 25/12/2026 ("Por hora, vamos de linear"; "Aprovo" a 0,37 m/s com arredondamento para cima). Princípio do responsável: "tudo que a gente faz aqui é simplificação", feita onde a perda não importa para a representação
  - Fontes e nível de leitura: [Levantamento](literatura-conducao-upro-2026-12-25.md): Meeks, Jiang e Mennerick 2005 (quase integral): CA3 sem mielina, ~0,37 m/s a 25 °C; Liewald et al. 2014 (quase integral): sem mielina < 1 m/s, corticocorticais 0,21–0,4 m/s; faixa medida em fibras finas do SNC 0,1–0,7 m/s
  - Confiança, perdas e situação: Média: medida a 25 °C, fora do sistema auditivo. **Simplificação declarada:** no NB a velocidade sem mielina cai com a raiz do diâmetro (Hodgkin 1954), e a Upro afina a cada divisão (S-70); a mielina acelera e é ajustada pelo uso em dias a semanas. Rever por teste: linear × velocidade pela espessura, conferindo se representações distintas (ex.: Lá e Sol) se constituem e são acessadas nos dois casos

## Upro (`config/upro.conf`)

### BASAL_TICKS_PER_UNIT

- **Valor:** 7500000 (ticks por unidade (0,8 µm/min)) · **Estado:** APROVADO
- **Origem:** S-04
- **Registro (S-04):** 0,8 µm/min = 7.500.000 ticks por unidade
  - Decisão: Responsável, 08/12/2026 (commit 987b591, `toy-experiments/v20/TEMPOS-CONSTITUTIVOS-NB.md`, no histórico); confirmado como velocidade basal em 18/12/2026
  - Fontes e nível de leitura: Mason e Wang 1997 (tabela): 50–58 µm/h em avanço; Skaliora et al. 2000 (tabela): 42–55 µm/h em avanço, 8–17 µm/h líquidos
  - Confiança, perdas e situação: Média; proxy de camundongo, não velocidade auditiva medida

### MIN_TICKS_PER_UNIT

- **Valor:** 6206897 (ticks por unidade (teto de 58 µm/h)) · **Estado:** APROVADO
- **Origem:** S-10
- **Registro (S-10):** Teto de 58 µm/h = 6.206.897 ticks por unidade (exato 6.206.896,55…, arredondado para cima para nunca passar da literatura)
  - Decisão: Responsável, 18/12/2026: "nunca acima do encontrado na literatura" e escolha de 58 µm/h
  - Fontes e nível de leitura: Mason e Wang 1997 (tabela): maior média regional em avanço, 58 µm/h; Skaliora et al. 2000 (tabela): 42–55 µm/h. Descartado como teto: 200 µm/h, surto breve in vitro (Argiro, Bunge e Johnson 1984, só resumo)
  - Confiança, perdas e situação: Média regional usada como teto de engenharia. Não há garantia de que o percurso caiba no prazo.

### AJUSTE_DE_VELOCIDADE

- **Valor:** PARA_BAIXO (regra) · **Estado:** APROVADO
- **Origem:** S-05, S-13
- **Registro (S-05):** Ajuste de velocidade: ticks por unidade de espaço, inteiro, **arredondado para baixo**; a Upro chega no prazo ou antes, nunca depois
  - Decisão: Responsável, 18/12/2026 (commit 41512ed)
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: O piso na divisão do prazo só é válido quando há velocidade admissível no intervalo S-04/S-10. [Caso inviável](settings-calculos.md#prazos).
- **Registro (S-13):** Piso de velocidade: nunca abaixo da basal (S-04). Se a região está perto, a Upro chega antes do prazo; a exploração (S-06) começa na chegada. Base pelo método: no NB a velocidade ativa é parecida ao longo da via e a média cai por pausas, concentradas nas regiões de decisão, onde o cone explora (Mason e Wang 1997, tabela e resumo); a função da pausa já corresponde à fase de exploração. **Perda declarada:** a Upro viaja na velocidade ativa (48–58 µm/h) sem pausas nem recuos; o avanço líquido no NB é 8–17 µm/h (Skaliora et al. 2000)
  - Decisão: Responsável, 18/12/2026, aprovando proposta do assistente
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### PRAZO_DE_CHEGADA

- **Valor:** EXPLORACAO_MAIS_CONTATO_MAIS_ACEITE (regra) · **Estado:** APROVADO
- **Origem:** S-08
- **Registro (S-08):** Prazo de chegada: a Upro chega à região de contato deixando tempo de vida da marca para exploração (S-06), contato (S-07) e processamento do aceite
  - Decisão: Responsável, 18/12/2026 (commit 10a59d4)
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### EXPLORATION_TIME

- **Valor:** 3600000000000 (ticks (60 min)) · **Estado:** APROVADO
- **Origem:** S-06
- **Registro (S-06):** 60 min
  - Decisão: Responsável, 18/12/2026 (aprovou proposta do assistente, commit 0b7b6a2)
  - Fontes e nível de leitura: Meyer e Smith 2006 (integral): ponto sináptico em ≤ 30–40 min; quase nenhum ramo sem ponto passa de 1 h; Özel et al. 2015 (cerca de metade integral); Lohmann e Bonhoeffer 2008 (integral)
  - Confiança, perdas e situação: Média; preparações diferentes; nenhuma mede busca numa região delimitada

### CONTACT_TIME

- **Valor:** 60000000000 (ticks (1 min)) · **Estado:** APROVADO
- **Origem:** S-07
- **Registro (S-07):** 1 min
  - Decisão: Responsável, 18/12/2026 (commit 0b7b6a2)
  - Fontes e nível de leitura: Lohmann e Bonhoeffer 2008 (integral): distinção do parceiro em segundos; sinalização em 10–40 s; contatos recusados duram em mediana 73 s
  - Confiança, perdas e situação: Média

### MARCA_MAIOR_QUE_REGRESSAO

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-12
- **Registro (S-12):** Tempo de vida da marca maior que o tempo de regressão sem contato
  - Decisão: Responsável, 18/12/2026 (commit f5c1a15)
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### UPRO_INITIAL_DIAMETER

- **Valor:** 8000 (unidades (0,8 µm)) · **Estado:** APROVADO
- **Origem:** S-69
- **Registro (S-69):** **Upro com um tamanho só** (sem separar axônio e dendrito) e **0,8 µm na origem**
  - Decisão: Responsável, 20/12/2026 ("Um tamanho só"; "0,8 µm")
  - Fontes e nível de leitura: Kelly 2026 (~30% integral): 0,80 µm a até 100 µm do corpo; Liewald 2014 (~35%); Liu 2021 (parte central)
  - Confiança, perdas e situação: Média; um só tipo celular para o dendrito. Diferença declarada: axônio e dendrito não se distinguem

### UPRO_MIN_DIAMETER

- **Valor:** 2000 (unidades (0,2 µm)) · **Estado:** APROVADO
- **Origem:** S-70
- **Registro (S-70):** **A espessura muda a cada divisão; área de seção conservada; filhos iguais; mínimo de 0,2 µm.** Cada filho recebe raio² do pai ÷ 2; ao atingir o mínimo, deixa de afinar e a área deixa de se conservar dali em diante. Espessura constante dentro de cada segmento (sem cone)
  - Decisão: Responsável, 20/12/2026 ("Afinar em degraus"; "A cada divisão"; "Área conservada"; "Sempre iguais"; "Piso de 0,2 µm")
  - Fontes e nível de leitura: Kubota 2011 (integral): índice de área 0,93–1,08; Liao 2021 (*Drosophila*); Fiala e Harris 1999
  - Confiança, perdas e situação: Média. Diferenças declaradas: filhos sempre iguais; sem afinamento contínuo; área não conservada abaixo do mínimo

### DIVISAO_AREA

- **Valor:** CONSERVADA_FILHOS_IGUAIS (regra) · **Estado:** APROVADO
- **Origem:** S-70
- **Registro (S-70):** **A espessura muda a cada divisão; área de seção conservada; filhos iguais; mínimo de 0,2 µm.** Cada filho recebe raio² do pai ÷ 2; ao atingir o mínimo, deixa de afinar e a área deixa de se conservar dali em diante. Espessura constante dentro de cada segmento (sem cone)
  - Decisão: Responsável, 20/12/2026 ("Afinar em degraus"; "A cada divisão"; "Área conservada"; "Sempre iguais"; "Piso de 0,2 µm")
  - Fontes e nível de leitura: Kubota 2011 (integral): índice de área 0,93–1,08; Liao 2021 (*Drosophila*); Fiala e Harris 1999
  - Confiança, perdas e situação: Média. Diferenças declaradas: filhos sempre iguais; sem afinamento contínuo; área não conservada abaixo do mínimo

### QUANDO_DIVIDE

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** madrugada dividiu uma vez por resposta de Uint nova (descartado)

### DESVIO_GATILHO

- **Valor:** ENCOSTAR (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Encostar não é um problema. É o trigger de desvio"

### ATRAVESSAR

- **Valor:** PROIBIDO (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Tocar não é problema. Problema é atravessar"

### DESVIO_EM_UPRO_USTR_OU_LIGACAO

- **Valor:** SO_DESVIA (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### DESVIO_EM_UINT

- **Valor:** AVALIA_ACEITE_E_DESVIA_SE_NEGADO (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### DESVIO_REGRA

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** Paulo, 25/12/2026 (palavras dele na pesquisa); a leitura da madrugada não era a dele (26/12)

### REVEZAMENTO_UPRO_UPRO

- **Valor:** NAO (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "saímos da ideia de interneurônio"

### DESEMPATE_1

- **Valor:** MAIS_LONGA_DA_ORIGEM_ATE_A_PONTA (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### DESEMPATE_2

- **Valor:** SINAL_DE_PLASTICIDADE_MAIS_ANTIGO (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Sinal mais antigo"

### DESEMPATE_3

- **Valor:** SORTEIO_COM_SEMENTE (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### SEMENTE_DESEMPATE

- **Valor:** PENDENTE (semente) · **Estado:** PENDENTE
- **Origem:** engenharia: valor a registrar

### RECONFERENCIA_DA_ROTA

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** na madrugada mudou trajetórias após ~74 s de modelo

## Filopódios (`config/filopodio.conf`)

### FILOPODIUM_LENGTH

- **Valor:** 30000 (unidades (3 µm)) · **Estado:** APROVADO
- **Origem:** S-38, S-39
- **Registro (S-38):** **Comprimento do filopódio nunca maior que no NB.** Corrige a proposta inicial de 5 cubos (100 µm com cubos de 20 µm)
  - Decisão: Responsável, 19/12/2026 ("Nunca maior que no NB. Essa é a regra. Eu chutei e errei. A gente corrige")
  - Fontes e nível de leitura: Pertz 2011 (integral): 2–3 µm; Özel 2015 (resumo, não conferido): 1,5 µm transitórios, 3,7 µm estáveis; PMC3154400 (trecho): 2,9 µm in vivo. `docs/literatura-filopodios-2026-12-19.md`
  - Confiança, perdas e situação: O valor escolhido para o modelo está em S-39. O limite não é uma generalização a todas as preparações.
- **Registro (S-39):** **Comprimento do filopódio: 3 µm**, topo da faixa de Pertz escolhida para o modelo
  - Decisão: Responsável, 19/12/2026 ("Sim")
  - Fontes e nível de leitura: Pertz 2011, texto integral: 2–3 µm. Özel 2015 (3,7 µm) não usado: só resumo, não conferido
  - Confiança, perdas e situação: Confiança alta no valor de Pertz

### FILOPODIUM_DIAMETER

- **Valor:** 2000 (unidades (0,2 µm)) · **Estado:** APROVADO
- **Origem:** S-71
- **Registro (S-71):** **Espessura do filopódio: 0,2 µm**
  - Decisão: Responsável, 21/12/2026 ("0,2 µm")
  - Fontes e nível de leitura: Atherton 2022 (~54% e versão bioRxiv): menores < ~400 nm; feixe ~140 × 77 nm (conta nossa)
  - Confiança, perdas e situação: Baixa a média: escolha dentro de limites, sem média medida

### DIRECAO

- **Valor:** SORTEADA_UNIFORME (regra) · **Estado:** APROVADO
- **Origem:** S-40
- **Registro (S-40):** **Exploração aleatória: a direção de cada tentativa do filopódio é sorteada, com a mesma chance para qualquer direção.** Substitui as cinco direções fixas da proposta inicial. Requisito derivado dos imperativos (exatidão e reprodutibilidade): sorteio com números inteiros e semente registrada
  - Decisão: Responsável, 19/12/2026 ("Podemos usar exploração aleatória"; "1. a")
  - Fontes e nível de leitura: NB: estende, recolhe e reaparece em outro ângulo sem ordem (Pertz 2011). Distribuição de ângulos do NB não pesquisada
  - Confiança, perdas e situação: **Simplificação declarada**: chance igual em todas as direções não verificada no NB

### FILOPODIUM_LIFETIME_MIN

- **Valor:** 300000000000 (ticks (5 min)) · **Estado:** APROVADO
- **Origem:** S-41
- **Registro (S-41):** **Duração de cada tentativa sorteada entre 5 e 10 min, chance igual**, em ticks inteiros
  - Decisão: Responsável, 19/12/2026 ("3. b")
  - Fontes e nível de leitura: Pertz 2011, texto integral: vida de 5–10 min
  - Confiança, perdas e situação: Confiança alta na faixa; forma da distribuição (uniforme) é simplificação nossa

### FILOPODIUM_LIFETIME_MAX

- **Valor:** 600000000000 (ticks (10 min)) · **Estado:** APROVADO
- **Origem:** S-41
- **Registro (S-41):** **Duração de cada tentativa sorteada entre 5 e 10 min, chance igual**, em ticks inteiros
  - Decisão: Responsável, 19/12/2026 ("3. b")
  - Fontes e nível de leitura: Pertz 2011, texto integral: vida de 5–10 min
  - Confiança, perdas e situação: Confiança alta na faixa; forma da distribuição (uniforme) é simplificação nossa

### FILOPODIA_COUNT_MIN

- **Valor:** 1 (filopódios) · **Estado:** APROVADO
- **Origem:** S-42
- **Registro (S-42):** **Quantidade de filopódios sorteada a cada exploração, chance igual de 1 a 6 (média 3,5).** Média de referência: com alvo presente, porque o ramo já está na região de conexão (inferência nossa)
  - Decisão: Responsável, 19/12/2026 ("Podemos sortear a quantidade, também, a cada exploração"; "1. a"; "2. a")
  - Fontes e nível de leitura: Berman, Moss e Bursztajn 1993 (resumo): 3,6 ± 0,2 com alvo, 6,8 ± 0,4 sem alvo, neurônios ciliares de galinha em cultura. Distribuição do NB não encontrada
  - Confiança, perdas e situação: **Calibração**: forma uniforme e faixa 1–6 são nossas; confiança média no 3,6, baixa na generalização

### FILOPODIA_COUNT_MAX

- **Valor:** 6 (filopódios) · **Estado:** APROVADO
- **Origem:** S-42
- **Registro (S-42):** **Quantidade de filopódios sorteada a cada exploração, chance igual de 1 a 6 (média 3,5).** Média de referência: com alvo presente, porque o ramo já está na região de conexão (inferência nossa)
  - Decisão: Responsável, 19/12/2026 ("Podemos sortear a quantidade, também, a cada exploração"; "1. a"; "2. a")
  - Fontes e nível de leitura: Berman, Moss e Bursztajn 1993 (resumo): 3,6 ± 0,2 com alvo, 6,8 ± 0,4 sem alvo, neurônios ciliares de galinha em cultura. Distribuição do NB não encontrada
  - Confiança, perdas e situação: **Calibração**: forma uniforme e faixa 1–6 são nossas; confiança média no 3,6, baixa na generalização

### SEMENTE_FILOPODIOS

- **Valor:** PENDENTE (semente) · **Estado:** PENDENTE
- **Origem:** engenharia: valor a registrar

## Criação de Uint (`config/criacao.conf`)

### CRIACAO_SOB_DEMANDA

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-50
- **Registro (S-50):** **A rede de Ustr cria Uint sob demanda**: quando a busca não encontra Uint que atenda ao requisito (coincidência pelo disparo da própria Uint). A Uint nova **só sobrevive se a coincidência se confirmar** (aceite e disparo) dentro de uma janela; senão é removida. **Não há Uints criadas de antemão**
  - Decisão: Responsável, 19/12/2026 (resposta 1 aprovada; "não serve deixar criado, porque confundiria 'pré-engenharia' em uma investigação da autonomia constitutiva")
  - Fontes e nível de leitura: NB: astrócitos geram neurônios no adulto (Seri 2001, integral; Magnusson 2020, integral); sobrevivência selecionada pela própria atividade em 2–3 semanas (Mu 2015, parcial). **Divergência justificada:** no NB a geração contínua seguida de seleção apoia-se em maquinaria herdada, pronta ao nascer (seleção entre gerações); copiá-la seria pré-engenharia. O programa parte da constituição inicial e analisa depois os candidatos a herança entre gerações
  - Confiança, perdas e situação: Prazo do grupo definido em S-53 e conexões parciais em S-55. Falta esclarecer a precedência se houver ligação parcial sem disparo confirmado ao final do prazo.

### NASCE_NA_USTR_DA_REGIAO_CENTRAL

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-51
- **Registro (S-51):** **A Uint nova nasce na posição da Ustr que a cria**; a Ustr é uma que esteja na **região central de conexão (integração)** entre as Upros do grupo ("meio do caminho"); **sem localização precisa**, e a região **não tem, a princípio, tamanho determinado** (emendado em 19/12/2026: "Não usamos localização 'precisa' para isso, mas o que já vimos falando: região de conexão, ou integração"; texto anterior: "tempos de ida e volta mais equilibrados")
  - Decisão: Responsável, 19/12/2026 ("As respostas 2 e 3 estão perfeitas")
  - Fontes e nível de leitura: NB: neurônio novo nasce junto da célula geradora (Seri 2001, integral). Região central: decisão do responsável
  - Confiança, perdas e situação: Escolha da Ustr: S-54

### REGIAO_CENTRAL

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** S-51 diz "sem localização precisa"; delimitação aberta em docs/settings-fontes.md
- **Registro (S-51):** **A Uint nova nasce na posição da Ustr que a cria**; a Ustr é uma que esteja na **região central de conexão (integração)** entre as Upros do grupo ("meio do caminho"); **sem localização precisa**, e a região **não tem, a princípio, tamanho determinado** (emendado em 19/12/2026: "Não usamos localização 'precisa' para isso, mas o que já vimos falando: região de conexão, ou integração"; texto anterior: "tempos de ida e volta mais equilibrados")
  - Decisão: Responsável, 19/12/2026 ("As respostas 2 e 3 estão perfeitas")
  - Fontes e nível de leitura: NB: neurônio novo nasce junto da célula geradora (Seri 2001, integral). Região central: decisão do responsável
  - Confiança, perdas e situação: Escolha da Ustr: S-54

### ESPACO_DISPONIVEL

- **Valor:** VOLUME_LIVRE (regra) · **Estado:** APROVADO
- **Origem:** S-52
- **Registro (S-52):** **Espaço disponível = volume não ocupado por outra unidade** (exclusão geométrica); sem regra de espaçamento adicional
  - Decisão: Responsável, 19/12/2026 ("As respostas 2 e 3 estão perfeitas")
  - Fontes e nível de leitura: Não encontrado no NB (Seri 2001 e Magnusson 2020 sem regra de espaçamento)
  - Confiança, perdas e situação: Inferência nossa, sem bibliografia

### LUGAR_SE_A_USTR_OCUPA

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** conciliação aberta entre S-51 e S-52
- **Registro (S-52):** **Espaço disponível = volume não ocupado por outra unidade** (exclusão geométrica); sem regra de espaçamento adicional
  - Decisão: Responsável, 19/12/2026 ("As respostas 2 e 3 estão perfeitas")
  - Fontes e nível de leitura: Não encontrado no NB (Seri 2001 e Magnusson 2020 sem regra de espaçamento)
  - Confiança, perdas e situação: Inferência nossa, sem bibliografia

### VIDA_DA_UINT_NOVA

- **Valor:** PRAZO_DAS_UPROS_DO_GRUPO (regra) · **Estado:** APROVADO
- **Origem:** S-53
- **Registro (S-53):** **A Uint criada vive enquanto o prazo de conexão das Upros do grupo para o qual foi criada estiver vigente.** Se as Upros morrem sem encontrá-la, a Uint é removida. Define a janela de sobrevivência de S-50
  - Decisão: Responsável, 19/12/2026 ("faz sentido que ela 'viva' enquanto o prazo de conexão destas está vigente. Se elas morrerem por não encontrarem a Uint... não faz sentido a Uint permanecer")
  - Fontes e nível de leitura: Alternativa descartada: 2–3 semanas do NB (Mu 2015), por depender de maquinaria herdada
  - Confiança, perdas e situação: Conexão parcial: S-55

### ESCOLHA_DA_USTR

- **Valor:** SORTEIO_UNIFORME (regra) · **Estado:** APROVADO
- **Origem:** S-54
- **Registro (S-54):** **Com várias Ustrs na região central, uma só cria a Uint, sorteada**, com chance igual, sorteio inteiro e semente registrada
  - Decisão: Responsável, 19/12/2026 ("Uma sorteada")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: Simplificação declarada

### SEMENTE_CRIACAO

- **Valor:** PENDENTE (semente) · **Estado:** PENDENTE
- **Origem:** engenharia: valor a registrar

### CONEXAO_PARCIAL

- **Valor:** MANTEM_AS_LIGACOES (regra) · **Estado:** APROVADO
- **Origem:** S-55
- **Registro (S-55):** **Conexão parcial: se só parte do grupo conecta, a Uint continua com as ligações que já tem**, sob as regras normais de reforço e decaimento (S-19 a S-35); as Upros que morrem não deixam ligação
  - Decisão: Responsável, 19/12/2026 ("a Uint continua com as ligações que já tem")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### UINT_SOMA_DIAMETER

- **Valor:** 150000 (unidades (15 µm)) · **Estado:** APROVADO
- **Origem:** S-68
- **Registro (S-68):** **Corpo da Uint: esfera de 15 µm**
  - Decisão: Responsável, 20/12/2026 ("15 µm")
  - Fontes e nível de leitura: Spirou 2023, Ngodup 2020, Wallace 2021 (trechos de 11 a 25%); Fiala e Harris 1999 (integral, tabela desalinhada na extração)
  - Confiança, perdas e situação: Média: esferas equivalentes são conta nossa; faixa auditiva 8–21 µm

## Aceite e ligação (`config/aceite.conf`)

### HEBBIAN_WINDOW

- **Valor:** 100000000 (ticks (100 ms)) · **Estado:** APROVADO
- **Origem:** S-03, S-43
- **Registro (S-03):** 100 ms = 100.000.000 ticks
  - Decisão: Responsável, 18/12/2026 (commit 08eee48), medida no disparo das origens
  - Fontes e nível de leitura: Kleindienst et al. 2011 (integral): coatividade em 100 ms, perdida a 200–300 ms; Hiramoto e Cline 2014 (resumo): 15–50 ms eficaz, 100 ms não; Munz et al. 2014 (integral). [Levantamento](literatura-janela-coincidencia-2026-12-17.md)
  - Confiança, perdas e situação: Média; não há janela medida diretamente para formação de ligação
- **Registro (S-43):** **Aceite é sim ou não (janela de 100 ms); a estabilidade inicial da ligação aceita depende de quão juntos foram os momentos** (tamanho da diferença, sem sinal): quanto menor a diferença, maior a estabilidade inicial; na borda da janela, 0,1. Emenda S-27 (0,1 deixa de ser o valor de toda ligação e vira o piso = força mínima). É comparação única no toque, não decaimento no tempo
  - Decisão: Responsável, 19/12/2026 ("B"), mantendo a decisão de 18/12 (aceite gradual, exponencial)
  - Fontes e nível de leitura: Analogia com Froemke e Dan 2002 (curva de reforço, não de formação)
  - Confiança, perdas e situação: Máximo em S-47 e parâmetro em S-48. A [exponencial normalizada](settings-calculos.md#aceite) satisfaz os dois extremos da janela. O cálculo inteiro do motor permanece pendente.

### ACEITE_SEM_DURACAO

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-09
- **Registro (S-09):** Aceite: sem duração própria; só tempo de processamento, se houver
  - Decisão: Responsável, 18/12/2026 (commit 899a9a2)
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### TANGENCIA_CONTA

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-66
- **Registro (S-66):** **Upro→Uint: encostar exatamente na borda (tangência) conta como contato e já permite a avaliação do aceite** (diferente da ligação entre Ustrs, S-61)
  - Decisão: Responsável, 19/12/2026 ("Conta e já permite avaliação de aceite")
  - Fontes e nível de leitura: Decisão do modelo. O T23-D usou uma convenção sintética diferente, preservada no [relatório, seção 3.4](../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md).
  - Confiança, perdas e situação: Contato permite avaliar o aceite. A geometria sozinha não estabelece a ligação.

### REPETICOES_ANTES_DO_ACEITE

- **Valor:** NAO_MEXEM (regra) · **Estado:** APROVADO
- **Origem:** S-46
- **Registro (S-46):** **Repetições do mesmo grupo antes do aceite não mexem em nada** (nem estabilidade nem confiança). Depois que a ligação nasce, disparos com a ligação percorrida são reforço (S-19 a S-35)
  - Decisão: Responsável, 19/12/2026 ("Repetições mexem só na estabilidade"; depois, com S-18 substituída: "Não mexem em nada antes do aceite")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: —

### STABILITY_ACCEPT_MIN

- **Valor:** 100000 (escala de 1.000.000 (0,1)) · **Estado:** APROVADO
- **Origem:** S-27, S-43
- **Registro (S-27):** **Piso da estabilidade inicial de uma ligação aceita, 0,1.** A antiga regra de valor inicial fixo foi substituída por S-43, S-46, S-47 e S-48. A primeira emissão preserva a marca conforme S-49.
  - Decisão: Responsável, 18/12/2026 ("De 0 a 1? Nesse caso, 0,1")
  - Fontes e nível de leitura: Herdado do V0.19 (decisões de 02/12, "s nasce 0,1", [A] aprovado, sem número na literatura)
  - Confiança, perdas e situação: Escala definida em S-29. O piso é atingido na borda.
- **Registro (S-43):** **Aceite é sim ou não (janela de 100 ms); a estabilidade inicial da ligação aceita depende de quão juntos foram os momentos** (tamanho da diferença, sem sinal): quanto menor a diferença, maior a estabilidade inicial; na borda da janela, 0,1. Emenda S-27 (0,1 deixa de ser o valor de toda ligação e vira o piso = força mínima). É comparação única no toque, não decaimento no tempo
  - Decisão: Responsável, 19/12/2026 ("B"), mantendo a decisão de 18/12 (aceite gradual, exponencial)
  - Fontes e nível de leitura: Analogia com Froemke e Dan 2002 (curva de reforço, não de formação)
  - Confiança, perdas e situação: Máximo em S-47 e parâmetro em S-48. A [exponencial normalizada](settings-calculos.md#aceite) satisfaz os dois extremos da janela. O cálculo inteiro do motor permanece pendente.

### STABILITY_ACCEPT_MAX

- **Valor:** 500000 (escala de 1.000.000 (0,5)) · **Estado:** APROVADO
- **Origem:** S-47
- **Registro (S-47):** **Estabilidade inicial máxima pelo aceite (diferença zero): 0,5**
  - Decisão: Responsável, 19/12/2026 ("máximo 0,5")
  - Fontes e nível de leitura: Sem número na literatura
  - Confiança, perdas e situação: Com confiança 0,1 (S-44), consolidação ao nascer ≤ 0,05: efêmera

### ACCEPT_TAU

- **Valor:** 33000000 (ticks (33 ms)) · **Estado:** APROVADO
- **Origem:** S-48
- **Registro (S-48):** **Parâmetro exponencial τ = 33 ms**. O resíduo de aproximadamente 4,83% na borda pertence à exponencial bruta. A normalização o remove para cumprir S-43 e S-47.
  - Decisão: Responsável, 19/12/2026 ("tau 33 ms")
  - Fontes e nível de leitura: Calibração nossa; alternativa descartada: 14,8 ms (Froemke e Dan 2002, analogia de reforço)
  - Confiança, perdas e situação: **Calibração**. A [formalização de 19/12](settings-calculos.md#aceite) altera valores intermediários em relação à expressão antiga. Sem alteração de execução do motor.

### CONFIDENCE_INITIAL

- **Valor:** 100000 (escala de 1.000.000 (0,1)) · **Estado:** APROVADO
- **Origem:** S-44, S-45
- **Registro (S-44):** **Confiança inicial de toda ligação: 0,1**, baixa para que nenhuma ligação nasça fora de efêmera; simplifica o modelo. Substitui o 0,5 do V0.19 (02/12). Consequência: consolidação ao nascer = 0,1 × estabilidade < 0,1 (efêmera) para qualquer estabilidade inicial abaixo de 1
  - Decisão: Responsável, 19/12/2026 ("Podemos manter a confiança baixa, para não correr o risco de sair de efêmera. Simplifica o modelo. Começa em 0,1")
  - Fontes e nível de leitura: Sem número na literatura
  - Confiança, perdas e situação: Depois do aceite, a confiança muda por confirmação e contradição (S-17), sem alteração
- **Registro (S-45):** **Confiança na mesma escala inteira da estabilidade**
  - Decisão: Responsável, 19/12/2026 ("A escala da confiança é a mesma da estabilidade, ambas em inteiros")
  - Fontes e nível de leitura: —
  - Confiança, perdas e situação: Nota de implementação (nossa): a classe deve comparar o produto confiança × estabilidade exato em u64 com fronteira × 1.000.000, sem dividir, para não haver arredondamento na classificação

### AUTAPSE

- **Valor:** PERMITIDA (regra) · **Estado:** APROVADO
- **Origem:** S-56
- **Nota:** Choque a confirmar: S-56 e S-57 falam do revezamento, que saiu em 25/12.
- **Registro (S-56):** **Autapses permitidas:** um ramo pode fazer contato com a própria Uint de origem (Upro na Uint de origem). O autorreconhecimento (item 7) vale só entre ramos, isto é, Upro com Upro no revezamento (item 10)
  - Decisão: Responsável, 19/12/2026 ("Autapses são muito importantes. Mas são Upro na Uint de origem, não Upro Upro")
  - Fontes e nível de leitura: Não pesquisado nesta rodada
  - Confiança, perdas e situação: —

## Uint (`config/uint.conf`)

### MESMA_ORIGEM

- **Valor:** NAO_INTEGRA (regra) · **Estado:** APROVADO
- **Origem:** Paulo, nov/2026: chegadas da mesma origem não integram (sem registro achado no repositório)

### ORIGENS_MINIMAS

- **Valor:** 2 (origens) · **Estado:** APROVADO
- **Origem:** Paulo, nov/2026: "pode ter mais de duas origens aferentes, não menos" (sem registro achado no repositório)

### SIMULTANEAS

- **Valor:** MESMA_JANELA (regra) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Varias incidências de uma só vez integram"

### JANELA_DE_INTEGRACAO

- **Valor:** PENDENTE (ticks) · **Estado:** PENDENTE
- **Origem:** madrugada usou 1 ms (descartado)

### LIMIAR

- **Valor:** PENDENTE (escala de 1.000.000) · **Estado:** PENDENTE
- **Origem:** madrugada escolheu sozinha (descartado)

### REFRATARIO

- **Valor:** PENDENTE (ticks) · **Estado:** PENDENTE
- **Origem:** levantamento aberto em docs/settings-fontes.md

## Estabilidade (`config/estabilidade.conf`)

### STABILITY_ONE

- **Valor:** 1000000 (escala) · **Estado:** APROVADO
- **Origem:** S-29
- **Registro (S-29):** **Escala decimal inteira:** 1 = 1.000.000, para que os valores decididos (0,1; 0,64; antes 0,25 e 0,6) fiquem exatos
  - Decisão: Responsável, 18/12/2026 ("Vamos de escala decimal"); avaliação do responsável: no reforço, sem decisão de acesso, o arredondamento não é problemático
  - Fontes e nível de leitura: Engenharia (núcleo inteiro, `PLANO-TESTES-REFATORACAO.md`)
  - Confiança, perdas e situação: Divisões por 2 podem deixar resto; direção de arredondamento das curvas ainda não fixada

### CLASSES

- **Valor:** EFEMERA_ESTAVEL_CONSOLIDADA (regra) · **Estado:** APROVADO
- **Origem:** S-19, S-30
- **Registro (S-19):** **Três classes de estabilidade, reforço e decaimento próprios em cada uma.** Efêmera: reforço e decaimento rápidos; estável: comportamento intermediário; consolidada: quase não muda, nem por reforço nem por decaimento. Classes herdadas de 02/12, sobre a consolidação; fronteiras revistas em S-31; reforço = disparo com a ligação percorrida; decaimento = tempo sem disparo (não relógio). Regulação, ancoragem e contradição ficam fora desta regra
  - Decisão: Responsável, 11/11, 02/12 e 18/12/2026
  - Fontes e nível de leitura: `docs/literatura-estabilidade-2026-12-18.md` §C, §E, §E.1
  - Confiança, perdas e situação: Números das classes vêm do V0.19, sem número na literatura
- **Registro (S-30):** **Classe pela consolidação = confiança × estabilidade (produto mantido).** Uma das duas muito alta pode compensar a outra; não pode haver estável com as duas baixas. Efêmera: as duas baixas; consolidada: as duas altas
  - Decisão: Responsável, 18/12/2026 ("Muito alta não tem problema compensar. O que não dá é pra ser estável com ambas baixas")
  - Fontes e nível de leitura: Definição de 11/11 [R]; ilustração `docs/simulacoes/classes-confianca-estabilidade-2026-12-18.png`
  - Confiança, perdas e situação: As classes dependem do produto. Um fator baixo também pode tornar efêmera uma ligação com o outro fator alto. Fronteiras exatas em S-31.

### CLASS_STABLE_MIN

- **Valor:** 100000 (escala (0,1)) · **Estado:** APROVADO
- **Origem:** S-31
- **Registro (S-31):** **Classes por consolidação**. Com c = confiança × estabilidade, efêmera se c < 0,1, estável se 0,1 ≤ c < 0,64 e consolidada se c ≥ 0,64. Para fatores iguais, a classe estável começa em 316.228 milionésimos e a consolidada em 800.000. Áreas geométricas aproximadas de 33%, 60% e 7% no quadrado unitário. Substitui 0,25 e 0,6 de 02/12.
  - Decisão: Responsável, 18/12/2026 ("Efêmera 0,1 e consolidada 0,64")
  - Fontes e nível de leitura: Sem número na literatura; critério do responsável: estável nunca com as duas baixas, consolidada com as duas altas (S-30)
  - Confiança, perdas e situação: A maior consolidação ao nascer é 0,1 × 0,5 = 0,05, sempre efêmera. Exatamente 0,1 já é estável. Ver [comparações](settings-calculos.md#classes).

### CLASS_CONSOLIDATED_MIN

- **Valor:** 640000 (escala (0,64)) · **Estado:** APROVADO
- **Origem:** S-31
- **Registro (S-31):** **Classes por consolidação**. Com c = confiança × estabilidade, efêmera se c < 0,1, estável se 0,1 ≤ c < 0,64 e consolidada se c ≥ 0,64. Para fatores iguais, a classe estável começa em 316.228 milionésimos e a consolidada em 800.000. Áreas geométricas aproximadas de 33%, 60% e 7% no quadrado unitário. Substitui 0,25 e 0,6 de 02/12.
  - Decisão: Responsável, 18/12/2026 ("Efêmera 0,1 e consolidada 0,64")
  - Fontes e nível de leitura: Sem número na literatura; critério do responsável: estável nunca com as duas baixas, consolidada com as duas altas (S-30)
  - Confiança, perdas e situação: A maior consolidação ao nascer é 0,1 × 0,5 = 0,05, sempre efêmera. Exatamente 0,1 já é estável. Ver [comparações](settings-calculos.md#classes).

### REFRACTORY_EPHEMERAL

- **Valor:** 3600000000000 (ticks (60 min)) · **Estado:** APROVADO
- **Origem:** S-22, S-23
- **Registro (S-22):** **Período refratário do reforço, crescente.** Um disparo com a ligação percorrida só soma estabilidade se vier depois de um período refratário desde o último reforço que somou; dentro dele, o disparo é normal, só não soma. O período cresce com a estabilidade
  - Decisão: Responsável, 18/12/2026 ("Crescente")
  - Fontes e nível de leitura: Cao e Harris 2014, *J. Neurophysiol.* 112:1916 (texto integral): após estímulo fraco 60 min bastam; após forte, 0% a 30–60 min, 92% a 240 min. Kramár 2012, *PNAS* 109:5121 (integral): 10–30 min não somam, 60–90 min dobram. Smolen, Zhang e Byrne 2016 (seções lidas): período refratário
  - Confiança, perdas e situação: Ver S-23 e S-26 para intervalos e interpolação.
- **Registro (S-23):** **Período refratário por classe:** efêmera 60 min; consolidada 240 min; estável cresce de 60 a 240 min ao longo da faixa (correspondência proposta pelo assistente e aprovada)
  - Decisão: Responsável, 18/12/2026 ("Sim" à ordem de grandeza; "Aprovo" à correspondência)
  - Fontes e nível de leitura: Cao e Harris 2014 (integral): 60 min após estímulo fraco; 92% de sucesso a 240 min após forte. Kramár 2012. Correspondência força ↔ classe: inferência nossa, confiança média
  - Confiança, perdas e situação: A interpolação na faixa estável é linear por S-26.

### REFRACTORY_CONSOLIDATED

- **Valor:** 14400000000000 (ticks (240 min)) · **Estado:** APROVADO
- **Origem:** S-23
- **Registro (S-23):** **Período refratário por classe:** efêmera 60 min; consolidada 240 min; estável cresce de 60 a 240 min ao longo da faixa (correspondência proposta pelo assistente e aprovada)
  - Decisão: Responsável, 18/12/2026 ("Sim" à ordem de grandeza; "Aprovo" à correspondência)
  - Fontes e nível de leitura: Cao e Harris 2014 (integral): 60 min após estímulo fraco; 92% de sucesso a 240 min após forte. Kramár 2012. Correspondência força ↔ classe: inferência nossa, confiança média
  - Confiança, perdas e situação: A interpolação na faixa estável é linear por S-26.

### REFRATARIO_NA_ESTAVEL

- **Valor:** RETA_60_A_240_MIN (regra) · **Estado:** APROVADO
- **Origem:** S-26
- **Registro (S-26):** **Período refratário na estável cresce em reta** de 60 min (fronteira com a efêmera) a 240 min (fronteira com a consolidada), proporcional à posição na faixa. **Valor de calibração**
  - Decisão: Responsável, 18/12/2026 ("Reta, como calibração")
  - Fontes e nível de leitura: **Sem bibliografia para o meio da faixa**: a literatura lida mede só os extremos (reforço fraco e forte; Cao e Harris 2014). Reta escolhida por ser a forma mais simples, sem suposição adicional
  - Confiança, perdas e situação: Ajustar por teste de impacto. Escala definida em S-29 e S-45. Tratamento de restos da interpolação pendente

### SATURATION_REINFORCEMENTS

- **Valor:** 3 (reforços) · **Estado:** APROVADO
- **Origem:** S-24
- **Registro (S-24):** **Teto de reforços espaçados:** 3 reforços que somam, dentro de uma janela
  - Decisão: Responsável, 18/12/2026 ("Sim" ao teto; "Sim" a três)
  - Fontes e nível de leitura: Kramár 2012 (integral): terceiro trem a +60 min soma, quarto e quinto não ("Three trains each separated by 1 h, thus, fully saturate LTP")
  - Confiança, perdas e situação: Janela de 4 h definida como calibração em S-25.

### SATURATION_WINDOW

- **Valor:** 14400000000000 (ticks (4 h)) · **Estado:** APROVADO
- **Origem:** S-25
- **Registro (S-25):** **Janela do teto de reforços: 4 h, valor de calibração.** Não encontramos bibliografia que meça a duração do teto; o valor vem de inferência e será ajustado por testes do impacto
  - Decisão: Responsável, 18/12/2026 ("Calibramos. Começamos com 4h e vemos o impacto disso")
  - Fontes e nível de leitura: **Sem bibliografia direta.** Inferência: Kramár 2012 (integral) — quarto e quinto reforços não somaram (teto ≥ ~2 h, supondo espaçamento de 1 h); Frey 1995 (não lido, citado) — potenciação extra ~4 h depois, com intensidade reduzida. `literatura-estabilidade-2026-12-18.md` §G
  - Confiança, perdas e situação: Confiança baixa. Precisa de teste de impacto (registrar resultado aqui)

### REINFORCEMENT_GAIN

- **Valor:** 3/10 (fração) · **Estado:** APROVADO
- **Origem:** S-35
- **Registro (S-35):** **Reforço espaçado que soma:** estabilidade += (1 − estabilidade) × 0,3, divisão inteira arredondando para baixo. **Calibração**
  - Decisão: Responsável, 19/12/2026 (idem)
  - Fontes e nível de leitura: Herdado do V0.19 (decisões de 02/12, [A] aprovado, "sem número na literatura")
  - Confiança, perdas e situação: Arredondamento no reforço aceito como não problemático (S-29)

### ESPACADO_VALE_MAIS

- **Valor:** SIM (regra) · **Estado:** APROVADO
- **Origem:** S-21
- **Registro (S-21):** **Reforço espaçado vale mais que reforço logo em seguida ao anterior**
  - Decisão: Responsável, 18/12/2026 ("Sim")
  - Fontes e nível de leitura: Abraham 2002: com 20 trens no total, espaçado (4 × 5, 10 min entre conjuntos) estável em 3 de 6 animais, concentrado em 1 de 6 (amostras pequenas). Fusi, Drew e Abbott 2005: espaçado supera concentrado se a nova transição espera a anterior
  - Confiança, perdas e situação: Ver S-22 a S-26 e S-35 para intervalos, limite de reforços e ganho.

### DECAY_TAU_EPHEMERAL_DIAS

- **Valor:** 0.7 (dias) · **Estado:** APROVADO
- **Origem:** S-32
- **Registro (S-32):** **Decaimento por tempo sem disparo, exponencial, com constantes de tempo de Abraham 2002** (tempo para perder aproximadamente 63,2% do valor)
  - Decisão: Responsável, 18/12/2026 ("Sigamos Abraham")
  - Fontes e nível de leitura: Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, texto integral: 5 trens 0,7 d; 20 trens 1,0 d; 50 trens 32 d (decrementais); um animal 127 d. Correspondência potenciação ↔ estabilidade: inferência nossa (média). Efêmera: ajuste começa no dia 1; fase inicial (horas, Hardt 2014) não captada. Consolidada: um animal (baixa)
  - Confiança, perdas e situação: Meio da faixa: S-33; meia-vida: S-34

### DECAY_TAU_STABLE_LOW_DIAS

- **Valor:** 1 (dias) · **Estado:** APROVADO
- **Origem:** S-32
- **Registro (S-32):** **Decaimento por tempo sem disparo, exponencial, com constantes de tempo de Abraham 2002** (tempo para perder aproximadamente 63,2% do valor)
  - Decisão: Responsável, 18/12/2026 ("Sigamos Abraham")
  - Fontes e nível de leitura: Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, texto integral: 5 trens 0,7 d; 20 trens 1,0 d; 50 trens 32 d (decrementais); um animal 127 d. Correspondência potenciação ↔ estabilidade: inferência nossa (média). Efêmera: ajuste começa no dia 1; fase inicial (horas, Hardt 2014) não captada. Consolidada: um animal (baixa)
  - Confiança, perdas e situação: Meio da faixa: S-33; meia-vida: S-34

### DECAY_TAU_STABLE_HIGH_DIAS

- **Valor:** 32 (dias) · **Estado:** APROVADO
- **Origem:** S-32, S-33
- **Registro (S-32):** **Decaimento por tempo sem disparo, exponencial, com constantes de tempo de Abraham 2002** (tempo para perder aproximadamente 63,2% do valor)
  - Decisão: Responsável, 18/12/2026 ("Sigamos Abraham")
  - Fontes e nível de leitura: Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, texto integral: 5 trens 0,7 d; 20 trens 1,0 d; 50 trens 32 d (decrementais); um animal 127 d. Correspondência potenciação ↔ estabilidade: inferência nossa (média). Efêmera: ajuste começa no dia 1; fase inicial (horas, Hardt 2014) não captada. Consolidada: um animal (baixa)
  - Confiança, perdas e situação: Meio da faixa: S-33; meia-vida: S-34
- **Registro (S-33):** **Constante de tempo na estável cresce em reta** de 1 dia (consolidação 0,1) a 32 dias (0,64). **Calibração**
  - Decisão: Responsável, 19/12/2026 ("Aprovo as três como calibração")
  - Fontes e nível de leitura: Sem bibliografia para o meio da faixa. Simulação ilustrativa (`docs/simulacoes/decaimento-classes-2026-12-18.py`): consolidada máxima parada é podada em ~87 dias
  - Confiança, perdas e situação: Observar na calibração se a sobrevivência da consolidada parada é curta demais

### DECAY_TAU_CONSOLIDATED_DIAS

- **Valor:** 127 (dias) · **Estado:** APROVADO
- **Origem:** S-32
- **Registro (S-32):** **Decaimento por tempo sem disparo, exponencial, com constantes de tempo de Abraham 2002** (tempo para perder aproximadamente 63,2% do valor)
  - Decisão: Responsável, 18/12/2026 ("Sigamos Abraham")
  - Fontes e nível de leitura: Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, texto integral: 5 trens 0,7 d; 20 trens 1,0 d; 50 trens 32 d (decrementais); um animal 127 d. Correspondência potenciação ↔ estabilidade: inferência nossa (média). Efêmera: ajuste começa no dia 1; fase inicial (horas, Hardt 2014) não captada. Consolidada: um animal (baixa)
  - Confiança, perdas e situação: Meio da faixa: S-33; meia-vida: S-34

### DECAIMENTO_NA_ESTAVEL

- **Valor:** CURVA (regra) · **Estado:** APROVADO
- **Origem:** S-20
- **Registro (S-20):** **Na estável, o decaimento por tempo sem disparo fica mais lento conforme a estabilidade sobe dentro da faixa** (curva, não reta)
  - Decisão: Responsável, 18/12/2026 ("Sim")
  - Fontes e nível de leitura: Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, texto integral: constante de decaimento 0,7 → 1,0 → 32 dias com 5, 20 e 50 trens. Correspondência estável ≈ potenciação tardia que decai: inferência nossa, confiança média
  - Confiança, perdas e situação: S-32 e S-33 fixaram as constantes e a interpolação de τ. A dependência exponencial no tempo e a interpolação de τ na faixa são funções distintas.

### HALF_LIFE_EPHEMERAL

- **Valor:** 41921541480265 (ticks (~11,6 h)) · **Estado:** APROVADO
- **Origem:** S-34
- **Registro (S-34):** **Decaimento escrito em meia-vida (base 2):** sem disparo, cai à metade a cada meia-vida. Meia-vida = constante de tempo × ln 2, arredondada ao tick mais próximo: efêmera ~11,6 h; estável 16,6 h → 22,2 dias; consolidada ~88 dias. Fecha o item "exponencial em base 2"
  - Decisão: Responsável, 19/12/2026 (idem); preferência anterior por "exponencial, como no NB"
  - Fontes e nível de leitura: Mesma curva de Abraham 2002, reescrita
  - Confiança, perdas e situação: O erro da constante arredondada é menor que 0,5 ns nos quatro casos verificados. Isso não limita o erro acumulado da dinâmica. A potência fracionária inteira continua em aberto.

### HALF_LIFE_STABLE_LOW

- **Valor:** 59887916400379 (ticks (~16,6 h)) · **Estado:** APROVADO
- **Origem:** S-34
- **Registro (S-34):** **Decaimento escrito em meia-vida (base 2):** sem disparo, cai à metade a cada meia-vida. Meia-vida = constante de tempo × ln 2, arredondada ao tick mais próximo: efêmera ~11,6 h; estável 16,6 h → 22,2 dias; consolidada ~88 dias. Fecha o item "exponencial em base 2"
  - Decisão: Responsável, 19/12/2026 (idem); preferência anterior por "exponencial, como no NB"
  - Fontes e nível de leitura: Mesma curva de Abraham 2002, reescrita
  - Confiança, perdas e situação: O erro da constante arredondada é menor que 0,5 ns nos quatro casos verificados. Isso não limita o erro acumulado da dinâmica. A potência fracionária inteira continua em aberto.

### HALF_LIFE_STABLE_HIGH

- **Valor:** 1916413324812137 (ticks (~22,2 dias)) · **Estado:** APROVADO
- **Origem:** S-34
- **Registro (S-34):** **Decaimento escrito em meia-vida (base 2):** sem disparo, cai à metade a cada meia-vida. Meia-vida = constante de tempo × ln 2, arredondada ao tick mais próximo: efêmera ~11,6 h; estável 16,6 h → 22,2 dias; consolidada ~88 dias. Fecha o item "exponencial em base 2"
  - Decisão: Responsável, 19/12/2026 (idem); preferência anterior por "exponencial, como no NB"
  - Fontes e nível de leitura: Mesma curva de Abraham 2002, reescrita
  - Confiança, perdas e situação: O erro da constante arredondada é menor que 0,5 ns nos quatro casos verificados. Isso não limita o erro acumulado da dinâmica. A potência fracionária inteira continua em aberto.

### HALF_LIFE_CONSOLIDATED

- **Valor:** 7605765382848168 (ticks (~88,0 dias)) · **Estado:** APROVADO
- **Origem:** S-34
- **Registro (S-34):** **Decaimento escrito em meia-vida (base 2):** sem disparo, cai à metade a cada meia-vida. Meia-vida = constante de tempo × ln 2, arredondada ao tick mais próximo: efêmera ~11,6 h; estável 16,6 h → 22,2 dias; consolidada ~88 dias. Fecha o item "exponencial em base 2"
  - Decisão: Responsável, 19/12/2026 (idem); preferência anterior por "exponencial, como no NB"
  - Fontes e nível de leitura: Mesma curva de Abraham 2002, reescrita
  - Confiança, perdas e situação: O erro da constante arredondada é menor que 0,5 ns nos quatro casos verificados. Isso não limita o erro acumulado da dinâmica. A potência fracionária inteira continua em aberto.

## Protocolo da rodada (`config/protocolo.conf`)

### ESTIMULO

- **Valor:** PENDENTE (arquivo) · **Estado:** PENDENTE
- **Origem:** fora do escopo até a aprovação dos requisitos

### AUDICOES

- **Valor:** PENDENTE (contagem) · **Estado:** PENDENTE
- **Origem:** madrugada usou 2 (descartado)

### ESPERA_ENTRE_AUDICOES

- **Valor:** PENDENTE (ticks) · **Estado:** PENDENTE
- **Origem:** madrugada usou 24 h + 1 s (descartado)

### CONGELAMENTO

- **Valor:** PENDENTE (regra) · **Estado:** PENDENTE
- **Origem:** madrugada congelou o crescimento antes da 2ª audição (descartado)

## Registro e telemetria (`config/registro.conf`)

### CONTATOS

- **Valor:** SIM (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### DESVIOS

- **Valor:** SIM (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### ACEITES_E_RECUSAS

- **Valor:** SIM (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### SAIDAS_DO_NUCLEO

- **Valor:** SIM (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026

### PONTAS_SEM_UINT

- **Valor:** SIM (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Fica para a telemetria se surgir caso em que é impossível alcançar uma Uint"

### TEMPOS

- **Valor:** ALGORITMO_DECISAO_CALCULO_INEFICIENCIA (registro) · **Estado:** APROVADO
- **Origem:** Paulo, 25/12/2026: "Opaaa, tempos"; "As duas"
- **Nota:** Tempos de máquina ficam fora do resultado.

### TRILHA_CAUSAL

- **Valor:** SIM (registro) · **Estado:** MÉTODO
- **Origem:** docs/program-methodology.md (trilha causal obrigatória)

## Saída à interface (`config/interface.conf`)

### INTERFACE

- **Valor:** bancada-v20 (pasta) · **Estado:** APROVADO
- **Origem:** Paulo, 26/12/2026: "Já temos uma. Não era para criar uma nova página"

### FORMATO

- **Valor:** PENDENTE (formato) · **Estado:** PENDENTE
- **Origem:** engenharia: ler o que bancada-v20/replay.js já carrega
