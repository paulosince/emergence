# Universo Rust · tamanhos, réguas e relógios

**Mapa de trabalho · 27/12/2026.** Este arquivo reúne referências para configurar, calcular e apresentar o ambiente, o corpo e o Sdom. Ele não é um arquivo de parâmetros executáveis nem prova que o motor ou os experimentos estejam implementados.

## Como ler

- **Tamanho / tempo de referência:** decisão já documentada, valor histórico identificado ou “a definir”. A fonte é indicada. Uma referência histórica não é automaticamente uma nova decisão para o universo Rust.
- **Régua / relógio de trabalho:** escala proposta para configurar ou comunicar a grandeza. É uma escolha de conveniência, não o quantum do modelo e não necessariamente a precisão necessária em todas as operações.
- **Refinamento:** a precisão de cálculo depende da pergunta e da proximidade de fronteiras relevantes. Um resultado arredondado não prova que a interação seja igual à obtida com os valores originais.
- **Relógios** aqui incluem escalas de apresentação e tempos de processos; não representam relógios físicos independentes. O instante comum do universo é em femtossegundos.

O universo oficial tem **voxel cúbico de 1 pm de lado** e **tick de 1 fs** ([decisão](DECISAO-UNIVERSO.md)). Uma descrição em metros, micrômetros, segundos ou milissegundos continua referida ao mesmo universo. Posições e duração são grandezas diferentes; frequência, amostragem, prazo e resolução do relógio não são intercambiáveis.

## Critérios das réguas e dos relógios

1. Escolher a unidade conforme a entidade, a pergunta e a precisão necessária, não apenas conforme o tamanho do objeto.
2. Configurar a sala em metros e centímetros pode ser adequado; um encaixe exige outra precisão se uma diferença menor mudar a decisão.
3. Mostrar distância robô–caixa em metros ou centímetros; usar micrômetros ou unidades menores apenas quando relevantes ao fenômeno ou ao diagnóstico.
4. Na interface, arredondar a **exibição** é diferente de alterar a posição do modelo. Se a própria entrada for arredondada, registrar o valor efetivamente usado e a política pertinente ao experimento.
5. Para cálculos que determinam ocorrências e relações do modelo, não presumir que o arredondamento seja irrelevante. Se a informação grosseira não resolver a decisão, refinar quando o estado original permitir.
6. Guardar os dados necessários à reprodução conforme o protocolo; relatório legível e registro reproduzível podem ter precisões diferentes.
7. O relógio do universo não precisa ser percorrido tick por tick. Um escalonador que salte entre eventos ainda precisa ser definido e demonstrar preservação da causalidade.

## 1. Ambiente

As dimensões da sala e da janela abaixo vêm da [sala anterior do robô](../docs/environment-design-v0.md). Foram decisões e implementação nessa referência; reaproveitamento na versão Rust deve ser confirmado no protocolo da cena.

| Elemento / grandeza | Tamanho ou duração de referência | Régua de configuração e relatório — proposta | Relógio / apresentação — proposta | Estado |
|---|---|---|---|---|
| Sala | 3,0 × 2,5 × 2,5 m; paredes 10 cm | m para dimensões gerais; cm ou mm para posições e espessuras, conforme tarefa | s, min ou h para acontecimentos da cena | Referência anterior |
| Janela | 1,2 × 1,5 m; peitoril 0,20 m | m ou cm; mm para detalhes quando necessário | s/min para alterações; h para ciclo diário | Referência anterior |
| Porta / fresta | 0,8 × 2,0 m; fresta de 1 cm | m/cm; mm se a pergunta envolver passagem pela fresta | s/min para movimento; h para eventos programados | Referência anterior |
| Caixa acústica esquerda | Tamanho, posição, orientação e forma de emissão a definir | m/cm para cena; mm se a hipótese o exigir | início/duração em s ou ms; frequência em Hz; atraso entre orelhas em µs/ms quando apropriado | Pendente |
| Caixa acústica direita | Tamanho, posição, orientação e forma de emissão a definir | m/cm para cena; mm se a hipótese o exigir | mesmas unidades, sem forçar sincronização inexistente | Pendente |
| Robô na sala | Referência anterior: posição inicial no centro, de frente ao norte; coordenadas e orientação dependem do referencial da cena | posição em m/cm; orientação em graus ou radianos, conforme a ferramenta | s/ms para movimento; relógio simulado comum | Referência anterior; referencial e precisão operacionais pendentes |
| Distância caixa → orelha esquerda / direita | Depende da cena e da posição atual de cada orelha | relatório em m/cm; maior precisão quando necessária | chegada em ms/µs ou unidade adequada à hipótese | Calcular a partir das posições em cada instante; sem valores presumidos |
| Luz / ciclo diário | Referência: lâmpada ao pôr do sol até 22h | — | hora:min para agenda; s/min para transições quando relevantes | Referência anterior; sem regra implementada neste core |
| Objetos (bolinhas, peças) | Exemplos anteriores: pingue-pongue 40 mm; borracha 30 mm | cm/mm | s/ms para movimento ou contato, conforme ensaio | Exemplos de cenário, não obrigatórios |

As duas caixas são entidades de cenário: **uma não deve ser automaticamente tratada como “a caixa da orelha esquerda”**, nem se deve presumir qual orelha recebe um som primeiro.

## 2. Robô e corpo

As dimensões vêm de [robot-spec-v1](../docs/robot-spec-v1.md); a versão oficial em Rust ainda precisa definir seu modelo corporal e dependências.

| Elemento / grandeza | Tamanho ou referência | Régua — proposta | Relógio / apresentação — proposta | Estado |
|---|---|---|---|---|
| Robô inteiro | 40 cm de altura | cm; mm para posicionamento fino | s/ms para movimento | Referência anterior |
| Tronco | cubo de 25 cm | cm/mm | s/ms | Referência anterior |
| Cabeça | dimensões exatas não recuperadas neste levantamento | cm/mm | s/ms para movimento; amostragem de sensores separada | Pendente de conferência |
| Pescoço | 3 eixos decididos na referência; dimensões e limites a recuperar | cm/mm; ângulos em graus/rad | s/ms para movimento; sem taxa presumida | Referência anterior / parâmetros pendentes |
| Olhos | 2 câmeras móveis; dimensões e posição exatas a recuperar | cm/mm para posição; orientação angular | referência: 80 × 60 por olho a 30 Hz | Dimensão histórica e amostragem não equivalem a quantum espacial/temporal |
| Orelhas / microfones | 2; posição e separação exatas a recuperar | cm/mm; maior precisão se o ensaio exigir | referência: 48 kHz sincronizados; comparação de chegadas em ms/µs quando apropriado | Configuração anterior; amostragem ≠ passo do universo |
| Cóclea / Utrd auditivas | 64 faixas por ouvido na referência | posição e dimensões: µm/mm conforme geometria a confirmar | incidências em tempo comum; 48 kHz refere-se à amostragem de áudio, não à resolução de todos os eventos | Geometria e transdução pendentes |
| Braço / antebraço / mão | 12 cm / 12 cm / 5 cm | cm/mm | s/ms para movimento | Referência anterior |
| Rodas | 15 cm de diâmetro × 5 cm de largura na referência | cm/mm | s/ms para rotação e contato | Referência anterior |
| Pele / sensores táteis | espaçamento de referência varia por região: ~2–3 mm nas pontas; ~20–30 mm no tronco/cabeça | mm | ms/s conforme sensor e ensaio; taxa ainda não definida aqui | Valores históricos aproximados |
| Propriocepção / vestibular | tamanho e frequência de atualização específicos não definidos neste arquivo | posição em mm/cm; orientação em graus/rad; grandezas próprias para velocidade | ms/s conforme mecanismo; taxa pendente | Pendente |

Uma frequência como 48 kHz não significa um intervalo inteiro de femtossegundos: seu período é **62.500.000.000/3 fs**. De modo semelhante, 30 Hz corresponde a **100.000.000.000.000/3 fs**. A política de agendamento, conversão e resíduos precisa ser definida; arredondar cada intervalo da mesma maneira pode acumular erro. Não pressupor sincronização perfeita ou compensação artificial.

## 3. Sdom e processos constitutivos

Os valores S-xx vêm de [settings-fontes](../docs/settings-fontes.md), que os vincula às decisões e suas limitações. Valores em unidades e ticks da referência anterior usam **100 pm e 1 ns**; neste arquivo mantemos as grandezas físicas, sem copiar contagens antigas para o novo core. A adoção operacional e as conversões devem ser conferidas por mecanismo.

| Entidade / grandeza | Tamanho ou duração de referência | Régua — proposta | Relógio / apresentação — proposta | Estado e cuidado |
|---|---|---|---|---|
| Sdom | Dimensões e posição global não fixadas neste levantamento | µm/mm para regiões e trajetórias; unidades menores para diagnóstico de fronteira | ms/µs para eventos rápidos; s/min/h para processos lentos | Não presumir um volume fixo ou uma malha já formada |
| Uint · corpo | diâmetro **15 µm**, esfera, S-68 | µm; nm para detalhar diferenças geométricas quando pertinente | chegadas, janelas e disparos em ms/µs ou precisão necessária | Decisão anterior; implementação e regra discreta a verificar |
| Uint · integração / disparo | janelas, limiar e refratariedade não são o quantum; não foi recuperado aqui um único valor geral vigente para todas as unidades | — | ms/µs; fs apenas quando a distinção interessar | Não confundir com janela de aceite S-03/S-43 |
| Upro · diâmetro | 0,8 µm na origem; mínimo 0,2 µm após divisões, S-69/S-70 | µm ou nm | — | Afinamento em degraus; efeitos da discretização de raio/área ainda exigem definição |
| Upro · percurso e crescimento | comprimento variável, não há um comprimento único; velocidade basal de referência 0,8 µm/min, S-04 | µm para percurso; nm ou menor para detalhes quando necessários | min/h para crescimento; não confundir velocidade de crescimento com condução de incidência | Parâmetro anterior; depende do mecanismo e protocolo |
| Upro · condução | 0,37 m/s, atraso proporcional ao percurso, S-74 | µm/mm para comprimento | µs/ms para atrasos apresentados; cálculo na resolução necessária | Regra anterior usa teto e ticks antigos; recalcular para 1 pm/1 fs; sem presumir equivalência |
| Upro · busca / exploração | 60 min de exploração e 1 min de contato na referência S-06/S-07 | µm para percurso e região | min/h | Referência de processo, não relógio de integração |
| Upro · marca | vida de referência 24 h, S-16 | — | h/min, com valor exato disponível para cálculo | Regra de marca e relógio de procura são distintos, S-14 |
| Filopódio | comprimento 3 µm; diâmetro 0,2 µm, S-39/S-71 | µm/nm | tentativa entre 5 e 10 min, S-41 | Referência anterior; regra de sorteio depende de mecanismo e semente |
| Ustr · corpo | esfera de 8 µm, S-72 | µm | eventos de sinalização conforme processo | Reconciliar criação no mesmo local de Uint e exclusão espacial, S-51/S-52 |
| Ustr · território | 50 µm de diâmetro, S-62 | µm | — | Território não é sinônimo do corpo |
| Ustr · sinal | velocidade de referência 60 µm/s, S-36 | µm/mm para percurso | ms/s para apresentação conforme escala | Recalcular atrasos com os novos quanta; antiga fórmula S-37 não pode ser copiada |
| Contato / aceite Upro–Uint | tangência permite avaliar aceite, S-66; não cria ligação automaticamente | usar escala adequada à busca; decisão geométrica segundo regra discreta | janela de referência 100 ms, S-03/S-43 | Geometria, tempo e aceite são etapas distintas |
| Interação entre territórios Ustr | sobreposição estrita, não tangência, S-61/S-65 | µm para descrição; refinar cálculo conforme fronteira | registro e propagação conforme mecanismo | Não transferir automaticamente a regra de Upro–Uint |
| Cpro / feixes | dimensões e limites dependem da versão e geometria | µm/mm | crescimento em min/h; incidências em µs/ms, conforme processo | Pendente especificação do core; não tomar visualização como dados |
| Utrd / transdução | dimensões, localização e resposta dependem do sensor | escala do sensor; µm/mm para geometria coclear quando definida | taxa da entrada distinta de instante de incidência e latência de transdução | Pendente contrato por modalidade |

## 4. Conversões de referência

| Grandeza | Equivalência exata |
|---|---:|
| 1 m | 1.000.000.000.000 pm |
| 1 cm | 10.000.000.000 pm |
| 1 mm | 1.000.000.000 pm |
| 1 µm | 1.000.000 pm |
| 1 nm | 1.000 pm |
| 1 s | 1.000.000.000.000.000 fs |
| 1 ms | 1.000.000.000.000 fs |
| 1 µs | 1.000.000.000 fs |
| 1 ns | 1.000.000 fs |

Exemplos: 15 µm = 15.000.000 pm; 100 ms = 100.000.000.000.000 fs. Essas conversões são aritméticas, não comprovação de equivalência entre implementações.

## 5. Pendências antes de tornar operacional

- Definir capacidade e endereçamento global do universo; `i64` é apenas a escolha inicial do código, não o limite aprovado por Paulo.
- Validar os tamanhos e posições que a cena Rust herdará, inclusive caixas, cabeça, olhos e orelhas.
- Definir precisão de entrada, cálculo, exibição, política de arredondamento e registro por fenômeno; não usar a resolução do relatório para alterar silenciosamente o estado.
- Definir coordenadas referenciais, transformações do corpo e posições das orelhas no tempo.
- Definir a conversão para ticks com resíduo de frequências e velocidades, sem impor uma política única a mecanismos diferentes.
- Formalizar ocupação, crescimento, contato e integração discretos; provar que qualquer índice ou geometria compacta preserva o contrato pertinente.
- Medir custo em cenas e cargas representativas; não extrapolar tempos de microbenchmarks para a aplicação completa.
