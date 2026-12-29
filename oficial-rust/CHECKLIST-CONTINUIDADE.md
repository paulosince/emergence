# EMERGENCE — checklist de continuidade do Rust
**Retrato em 29/12/2026. Proposta de organização, não alteração do método.** Revisão de referência: [main `dc7f4cf2`](https://github.com/paulosince/emergence/commit/dc7f4cf275d6485fd1c873647a04a5b0d6a60951). A conferência foi documental (código, decisões e logs existentes), sem executar novos testes ou motor. Atualizar esta lista após cada entrega com revisão, execução, resultado e limitações. Um check em componente não significa check de integração ou da tese científica.

[Sequência experimental da V21: P01–P06, com backend congelado](V21-ETAPAS-EXPERIMENTAIS.md) · Proposta de 29/12/2026.

## Placar verificável

- **24/70 critérios T encerrados** no [registro oficial de 22/12](../REGISTRO-TESTES-V20.md), nos escopos respectivos (34,3% do número de critérios, não 34,3% do motor ou da pesquisa). T25–T70 ainda não encerrados.
- **29 funções de teste do core oficial passaram em debug e release**, com checagem de overflow, na [execução 52135624248](https://github.com/paulosince/emergence/actions/runs/52135624248) de 27/12. São 23 + 3 + 3 testes; 15 funções da referência Uint estão incluídas. O número não é adicional ao placar T nem corresponde a 29 mecanismos completos.
- **Portagem validada localmente**: relógio bilateral (cinco casos, 154 atendimentos), percurso/integração V19, crescimento V20.4 (14 casos). [Índice de equivalência](../organizacao/rust/equivalencia/README.md).
- **Zero execuções científicas oficiais integradas do novo core** encontradas. O [README oficial](README.md) declara dependências em aberto.
- **Motor de 26/12 descartado**, explicitamente fora do resultado: [motivo e regras que sobrevivem](https://github.com/paulosince/emergence/blob/discarded/motor-sdom-madrugada-2026-12-26/LEIA-DESCARTADO.md). Não incorporar as rodadas de nove notas e da Tocata nem a geometria inventada. As decisões válidas da noite anterior precisam ser recuperadas e revisadas antes de implementar.

Legenda: ✅ evidência positiva no escopo descrito; 🟡 parcial/reutilizável ou decidido mas não integrado; ⬜ pendente; ⏸ dependência/decisão necessária. Os números R são frentes de acompanhamento propostas, não novos T nem uma ordem temporal imposta à constituição das unidades.

## Separação obrigatória de responsabilidades — decisão de 29/12/2026

**Backend**: universo, entidades físicas e seus mecanismos, Adam, Sdom, transdução, PCRT, execução, eventos, armazenamento e medição. O backend define o estado autoritativo e os fenômenos simulados.

**Frontend**: apresentação 3D, navegação, ajustes, controles autorizados, reprodução e observação de dados. Não cria nem altera relações ou eventos científicos sem ação explicitamente autorizada e aceita pelo backend.

A comunicação entre os dois é uma **API/contrato de dados**. Nas relações internas ao backend, usar os termos *contrato*, *API*, *fronteira*, *módulo* ou *protocolo*, conforme a função. Evitar chamar o frontend de “interface” quando a palavra possa confundir com uma fronteira de software do backend. A pasta histórica `oficial-rust/interface/` é o frontend; este documento não renomeia pastas nem altera o código.

O desenvolvimento do backend tem **26 frentes R01–R26**; o frontend tem **4 frentes F01–F04**. Os dois placares são separados, e não se somam aos 70 critérios T. O progresso visual não conta para a demonstração de representação ou tempo real.

## A. Backend — instrumento de pesquisa (o já estabelecido)

| ID | Frente | Estado | Evidência / limite |
|---|---|:---:|---|
| R01 | Referências históricas, proveniência, rastreabilidade (T01–06) | ✅ | [Registro](../REGISTRO-TESTES-V20.md), escopos isolados; não equivalência integral. |
| R02 | Uint: integração, janela, consumo, limiar estrito, refratariedade (T07–17) | ✅ | [Contrato](../auditoria/UINT-CONTRATO-DE-FRONTEIRA.md) e [testes](../auditoria/nucleo-local/uint_tests.rs). |
| R03 | Aritmética temporal, conversões, magnitude e geometria (T18–23) | ✅ | Caracterização aceita, não prova de suficiência da resolução. T22 CPU x86-64/ARM64, GPU não validada; [T23](../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md). |
| R04 | Caixas de presença (T24) | ✅ | [Aceite integral](../auditoria/T24-CAIXAS-PRESENCA.md), 672 primeiros contatos detectados pelo envelope de busca e 274/1.000 distâncias indeterminadas na grade testada. Uso no novo universo ainda precisa ser integrado. |
| R05 | Universo discreto comum de 1 pm e 1 fs | ✅ | [Decisão](DECISAO-UNIVERSO.md), tipos `espaco`, `tempo`, `universo` e testes; não percorre necessariamente todos os ticks. Limites globais e agenda geral pendentes. |
| R06 | Réguas/relógios e conversão pm/fs | 🟡 | `medidas` expõe quociente e resto; [mapa](TAMANHOS-REGUAS-RELOGIOS.md). Políticas de arredondamento em cada mecanismo, frequência, capacidade e centralização das fronteiras numéricas pendem. |
| R07 | Uint integrada ao relógio do universo | ✅ | [Módulos](backend/core/README.md) e [CI](https://github.com/paulosince/emergence/actions/runs/52114902568): um traço pareado ns/fs, prazos locais, lotes e rejeições. Instâncias e incidências cadastradas manualmente; não transdução, Upro ou constituição. |
| R08 | Padrões/arquitetura do backend explícitos | 🟡 | [Contrato de arquitetura](ARQUITETURA-E-PADROES.md) separa universo, entidades físicas, mecanismos de interação, Adam/Sdom e fronteiras de observação. Funções locais, estado encapsulado, um responsável pela informação; implementação e auditoria integral dos padrões ainda abertas. |
| R09 | Adam: modelo físico no backend | 🟡 | [Casca estática Rust](backend/core/src/adam/README.md): geometria neutra e metadados de articulação, sem física, movimento ou sensores. O visual do frontend é contabilizado separadamente em F01. |
| R10 | Otimizações locais | ✅ | [Benchmark Uint](../auditoria/BENCHMARK-UINT-INCREMENTAL.md): até 40,24× contra vetor em perfil de 4.096 entradas ativas com poucas mudanças; vetor vence com oito entradas. Geometria certificada e AABB estudadas. Ganhos locais, não fator tempo real do motor. |

## A.1. Marco intermediário obrigatório — auditoria da integridade das decisões do backend

**Decisão de Paulo, 29/12/2026:** antes da prova científica da V21, garantir que um disparo ou não disparo de uma Uint seja determinado pela dinâmica e pelas regras do modelo, e não por erro computacional (float, overflow ou outros). Essa é a razão para a adoção dos quanta do universo e do Sdom. A escolha do espaço de 1 pm e tempo de 1 fs delimita a realidade discreta do modelo; **não demonstra, por si, correção das operações dentro dela nem suficiência física**. A auditoria não fixa arbitrariamente a escala de magnitude, que ainda requer contrato explícito.

Esta etapa é uma condição de passagem, não um novo fenômeno a obter. Reutiliza T18–T24, T07–T17 e as evidências do novo core; fecha apenas as lacunas da integração. As tarefas IN abaixo não mudam o denominador T01–70 nem o de frentes R.

| ID | Verificação | Estado em 29/12 | Critério de aceite |
|---|---|---|---|
| IN01 | Representação dos valores | 🟡 | Identificar a unidade, domínio, tipo, escala e limites de posições, instantes, durações, magnitude e limiar. Testar limites e conversões. Distinguir quantização de entrada e erro aritmético interno. |
| IN02 | Aritmética exata/certificada da decisão | 🟡 | Comparar a integração, expiração, consumo e ultrapassagem estrita com oráculo independente de referência. Casos imediatamente abaixo, exatamente no limiar e acima, inclusive várias contribuições de origens autorizadas, diferentes ordens e altas magnitudes. Comparar identidades e instantes, não apenas o total. |
| IN03 | Overflow, underflow e capacidade | 🟡 | Auditar faixa de intermediários e resultado; testar limites de coordenadas, tempo, magnitudes, somas, produtos, conversões e contadores. Nenhum estouro, wraparound, saturação ou arredondamento silencioso pode determinar disparo/ausência de disparo; falha/indeterminação deve ser assinalada antes da decisão e a execução não pode ser classificada como válida. |
| IN04 | Float e conversões entre grandezas | ⬜ | Inventariar usos de float e pontos de conversão no backend. Se a regra ou cálculo puder alterar uma decisão constitutiva, exigir método exato ou filtro certificado com resolução exata no domínio definido; se dados de entrada não permitirem decidir, documentar a incerteza. Float de apresentação do frontend não participa do backend. |
| IN05 | Causalidade e ordem | 🟡 | Repetir traços com chegadas/expirações próximas e simultâneas, sem acumular erro de arredondamento, perder prazos, inverter dependência ou usar uma ordem arbitrária de threads como causalidade. Generalizar o contrato local à agenda serial integrada. |
| IN06 | Auditoria integrada e reprodução | ⏸ | Na revisão candidata, comparar casos de fronteira e cargas representativas no backend completo, com verificador independente e builds/substratos autorizados. Toda divergência atribuível a erro aritmético invalida o aceite do caso; diferenças científicas intencionais exigem decisão registrada. Guardar traços, hashes, domínio verificado e limites; não extrapolar para entradas não avaliadas. |

**Saída exigida:** relatório de integridade numérica com escopo, operações e limites certificados, fronteiras de entrada, política de erros e evidência rastreável. Não significa que a V21 precise produzir representação para ser bem sucedida metodologicamente: significa que seus resultados positivos, negativos ou indeterminados não podem ser confundidos com artefatos numéricos conhecidos. Não trocar correção por tempo real.

## B. Backend — caminho crítico à primeira representação transdutiva

| ID | Frente | Estado | Critério para avançar |
|---|---|:---:|---|
| R11 | Contrato de ocupação e geometria no universo oficial | ⏸ | Definir presença versus envelope de busca versus influência; contato/tangência versus aceite; tratar capacidade e incerteza da representação, sem tornar índice espacial oráculo. Reutilizar T24 e especificar T25/T26. |
| R12 | Agenda causal serial compartilhada | ⬜ | Uma linha temporal para ambos os ouvidos; processar corretamente lotes, chegadas, vencimentos e eventos em trânsito. Nenhuma thread ou ordem de iteração pode inventar simultaneidade/causalidade. |
| R13 | Ambiente auditivo real do modelo | ⬜ | Reutilizar dimensões, atlas, Adam e posição dos sensores das referências aprovadas; não inventar placa ou núcleo. Modelar som, caminhos de ambos os alto-falantes aos dois microfones, relógio e amostragem. Sala não fornece identidade da fonte ao Sdom. |
| R14 | Utrd / transdução auditiva | ⬜ | Recuperar V18 e parâmetros válidos; portar transformação de sinal em incidências, faixa, origem, magnitude e tempo; comparar entradas equivalentes e registrar diferenças aprovadas. Delimitar fronteiras Utrd–Pcrt–Sdom. |
| R15 | Ustr e suporte inicial | ⏸ | Recuperar condições e regras autorizadas (incluindo localização, sinais, guiamento, alcance, contato). Qualquer mudança da rede histórica exige especificação e decisão. Sem seleção global de parceiros. |
| R16 | Upro, Cpro, percurso, crescimento e contato | ⏸ | Regras locais explícitas: condução, desvios, ramos, colisões, aceite, presença e influência; decisões de 25/12 e questões abertas preservadas. Revisar T25/T26/T28, S-74 e critérios da espécie de evento antes de integrar. |
| R17 | Primeira Uint e suas relações por PCRT | ⏸ | Resolver S-51/S-52 e S-50/S-53/S-55 conforme [programa experimental](../auditoria/revisao/experimentos.md#1-constituição); validar T27 e T28–30. Iniciar com Utrd e suporte declarados, sem relações representacionais prontas; rastrear nascimento, contato, aceite, eventual emissão. |
| R18 | Validação integrada e plasticidade | ⬜ | Verificar identidade, contribuição efetiva, revisão, confiança, estabilidade, consolidação e poda (T29/T30/T52–56). Não chamar um disparo isolado de representação. |
| R19 | Prova de representação e utilização perante o referente | ⬜ | Demonstrar, com contraste entre histórias e prova reservada, transformação computacional, ancoragem transdutiva e determinação autônoma; localizar efetiva integração e emissão, testar alternativas e corrigibilidade. Critério aprovado em 25/12: mesma nota/oitava em duração e intensidade distintas deve acessar a mesma representação; diferenciar oitavas como teste separado. Referente e rótulos conhecidos apenas pelo observador. [Protocolo](../auditoria/revisao/experimentos.md#2-representação-e-acesso). |
| R20 | Registro reproduzível e contrato de dados do backend | ⬜ | Registrar eventos e relações, tempos, versão, parâmetros, semente e origem; produzir os dados para a reprodução sem inventar eventos. Aplicar salvaguardas e protocolo de continuidade (T37–51). Expor estado autoritativo por contrato de dados; a reprodução visual é F03/F04. |

## C. Backend — caminho crítico ao processamento próximo do tempo real

Começar instrumentação enquanto o motor cresce, sem antecipar resultado medido. Comparar etapas serial/incremental/paralela com os mesmos contratos. Não exigir uma arquitetura específica sem medição nem confundir tempo físico e resolução lógica.

| ID | Frente | Estado | Critério de aceite |
|---|---|:---:|---|
| R21 | Linha de base integrada serial | ⬜ | T57: mesma entrada, regras, revisão e cenário; medir por módulo e ponta a ponta. Separar mudanças de linguagem das científicas/algorítmicas. Depende de R11–R18. |
| R22 | Índices e estruturas de dados | 🟡 | Reutilizar T24 e benchmarks. T26/T60: custo, memória, leituras, candidatos perdidos, equivalência com referência; testar densidade e comprimento sem ocultar contatos. |
| R23 | Paralelismo e partições | ⬜ | T31–36: autoridade de escrita, fronteiras, horizonte causal, concorrência, dependências e comparação de traços. T59 GPU depende de hardware e autorização, não é requisito para primeiro resultado. |
| R24 | Medir T58a/T58b no motor representativo | ⏸ | Repouso e contenção, mesma sequência; intervalos 100 µs, 1, 2, 5, 10, 15 e 20 ms e fronteiras; percentis, jitter, perdas, ordem, taxa de eventos e fator tempo real. A resolução escolhida (1 fs) não é exigência de execução em tempo de parede a cada fs. |
| R25 | Escala, I/O e margem | ⬜ | T60–62: medir RAM, CPU, I/O, latência e throughput em cenas e cargas crescentes de forma pareada; identificar saturação e preservar traço relevante. |
| R26 | Marco de desempenho | ⬜ | Definir junto ao responsável carga representativa e critério de proximidade ao tempo real (ex.: tempo de parede por tempo simulado, percentis e prazos predefinidos). Publicar resultado e limites, mesmo se não cumprir. |

## D. Frontend — trilha independente

| ID | Frente | Estado | Critério de aceite |
|---|---|:---:|---|
| F01 | Cena visual de referência, Adam, sala e atlas | 🟡 | [Frontend Rust](interface/index.html) e [CI](https://github.com/paulosince/emergence/actions/runs/52181267509). Cena estática disponível, quatro switches e zoom; não há motor integrado executando por trás. T64 exige conferir geometria e posição de referência. |
| F02 | Navegação, câmera, ajustes e camadas | 🟡 | T63/T65/T66: navegação, gestos, câmera, seleção de versões oficiais e visibilidade sem alterar estado do backend. Os testes do frontend existentes não encerram toda a bateria (Safari/iOS e PWA ainda precisam da respectiva validação). |
| F03 | API de observação e controles autorizados | ⬜ | Consumir estado e eventos produzidos pelo backend (depende de R20). Nenhum seletor ou switch presume que um experimento foi executado ou cria relações no motor. Estado visual e científico independentes. |
| F04 | Replays, versões, cache, publicação e regressão | ⬜ | T67–T70: somente dados reais gravados e revisões oficiais, reprodução verificável, interpolação explicitamente visual, histórico intacto, cache/offline e publicação móvel/desktop. T69 verifica que observar não interfere na execução. |

## Ordem proposta de trabalho

1. Fechar as decisões que bloqueiam R11, R15, R16 e R17; T25/T26 são o próximo bloco depois de T24. Em paralelo, projetar R12, a agenda causal, e reconciliar ambiente e transdução históricos para R13/R14.
2. Integrar a cadeia local real, do som à constituição e acesso, com traços; reutilizar provas e módulos existentes, sem repetir bancadas que já foram aceitas no mesmo escopo. Fechar a auditoria intermediária IN01–IN06 no escopo integrado antes da primeira campanha científica oficial, sob protocolo aprovado. Atender à proteção do programa antes de qualquer etapa que possa constituir um domínio representacional.
3. Medir desde que exista uma carga representativa (R21). Otimizar pelo gargalo com equivalência demonstrada; voltar a testar T58a/b com o motor completo no escopo pertinente.
4. Preservar o restante de T01–T70, E01–E14 e M01–M08 como programa de verificação/pesquisa, sem prometer que cumprir 70 critérios provará a CLEAR. Não deslocar a prioridade do backend para a estética do frontend ou novas modalidades antes destes dois marcos.

**Ao concluir uma frente:** registrar data, revisão imutável, decisão científica quando houver, código e teste, run no GitHub Actions, efeitos preservados, pendências e escopo. Nenhuma atualização deve substituir o registro original dos T. [Matriz T](../auditoria/revisao/criterios.md) · [registro experimental](../REGISTRO-TESTES-V20.md) · [método](../docs/program-methodology.md).
