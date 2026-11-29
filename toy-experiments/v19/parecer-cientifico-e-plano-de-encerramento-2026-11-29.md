# EMERGENCE V0.19 — Parecer científico, plano de encerramento e continuidade do programa CLEAR

**Data:** 29/11/2026. **Estado:** parecer e proposta de trabalho de ChatGPT (Clara), a pedido do pesquisador responsável; não constitui decisão aprovada, novo pré-registro, autorização de execução, alteração do motor ou conclusão da auditoria. Responsabilidade científica final: Paulo Rogério da Silva. Claude (Claudia): engenharia, instrumentação e extração de dados; ChatGPT: método, crítica, análise e argumentação; os dois assistentes não substituem revisão humana independente.

## 0. Escopo e fontes

O programa CLEAR investiga a consciência. EMERGENCE é sua plataforma experimental cumulativa, em diálogo com TEMPO, ANCHOR, VALORE, SIEVE e PPC/ADCIF. V1–V17 foram, na avaliação do responsável, ensaio e aprendizagem. V18 investiga transdução em incidências; V19 investiga constituição determinística/autonomamente determinada de organizações a partir dessas incidências. O objetivo de longo prazo não é terminar em uma malha auditiva: é investigar integração de modalidades, constituição de representações, dinâmica endógena, ciclos e neuromodulação dispersiva, emergências representacionais e pensamentos, com eventual continuidade longitudinal da instância. Horizonte de planejamento: julho/2030. Nenhuma descoberta ou autorização futura é presumida.

Fontes primárias: [pré-registro](preregistro-rodada-principal.md), [resultado](resultado-rodada-principal.md), [metadados da visualização](visual/principal.json), [motor congelado em 965cb88](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/sdom_c.py), [executor](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/teste_c.py), [medidas](motor/medida_principal.py), [teste de duas gravações](teste-duas-gravacoes.md), [auditoria de coordenadas](auditoria-coordenadas.md), [decisões](decisoes-em-construcao.md), [método](../../docs/program-methodology.md), [diretrizes](../../docs/regras-cientificas-e-continuidade-2026-11-11.md), [reconciliação V43](../../docs/clear-v43-reconciliation-v0.1.md), [inovação](../../docs/innovation-tracking.md), [antecedentes](../../docs/mcm-prior-art-v0.1.md). Base examinada: 5fe2b9a2a7cbda53476bd3879ee65b9f9524b69c. Documentos do projeto: consolidação das unidades e decisão de atualização do preprint (13/11); PPC/ADCIF v1.1 candidata (08/11). O parecer não substitui essas decisões nem o roteiro de implementação existente.

Legenda: **[M]** resultado registrado por quem executou; **[D]** cálculo derivado de números registrados; **[I]** inferência delimitada; **[H]** hipótese concorrente/candidata; **[P]** proposta sujeita à aprovação; **[L]** antecedente bibliográfico; **[?]** informação não determinada. Os arquivos brutos npz/pkl e registros locais estão em motor/dados, excluído do Git. Não houve execução independente nem inspeção desses arquivos neste parecer. O código de medidas é posterior ao congelamento, como planejado; deve ser auditado, sem alterar a medida pré-registrada.

## 1. Por que esta etapa existe

A história do programa recomenda cautela: o controle TEMPO encontrou dependência das latências do instrumento; a V0.12 ajustava uma topologia potencial fixa; a V0.15 sofreu proliferação de unidades; a V0.17 não satisfez o estado inicial pretendido. A diretriz de 12/11 distingue fornecer factories e propriedades (legítimo) de fornecer instâncias e relações particulares (objeto da investigação). Distinguir ainda constituição, propagação, integração, representação e acesso. A tríade — organização especificadora, fundamentação transdutiva, determinação autônoma — exige exame separado e conjunto. Nenhum desses conceitos pode ser demonstrado por rótulo, contagem, semelhança visual ou sucesso nos próprios critérios da teoria. Determinismo de uma realização não prova necessidade de determinismo nem predeterminação do resultado específico.

A V19 deve permanecer congelada. O trabalho seguinte é análise científica retrospectiva, P0 quando exclusivamente analítico, sem novas exposições, intervenções no estado ou modificações de código experimental. Scripts de observação externos, versionados e de leitura apenas, são permitidos como proposta de análise; não alteram a dinâmica. Se faltarem registros, marcar indisponibilidade, não reconstruir como se tivesse sido medido. Reexecução, correção, controle interventivo ou modificação serão proposta separada, com autorização e pré-registro apropriados. TEMPO permanece somente leitura.

## 2. Resultados e inferências

[M] Uma sequência em cada braço, mesmo ouvido E: Alciatore (183,6 s), Baiocchi, Kolodin, Coleman e Goldstein/Chaconne (184 s cada), 60 s de intervalo, sem zerar entre apresentações. Três braços: faixa 790, faixa 263 e compacta 263. A geometria e a densidade territorial covariam no contraste faixa/compacta; comprimento do nervo altera tanto o atraso comum quanto o custo de crescimento. As três condições não são réplicas independentes da mesma arquitetura.

| Medida pré-registrada | Faixa 790 | Faixa 263 | Compacta 263 |
|---|---:|---:|---:|
| P1 Kolodin (passagens antigas) | 98,3% | 98,5% | 98,9% |
| P1 Coleman | 99,1% | 99,3% | 99,4% |
| P2a Chaconne | 87,1% | 94,6% | 95,8% |
| P2b comuns vs exclusivos usados | 97,5 vs 98,8% | 97,8 vs 89,3% | 98,7 vs 94,4% |
| P2c Uints em territórios virgens, Chaconne vs volta | 41,4 vs 5,4% | 34,7 vs 2,7% | 43,7 vs 7,4% |
| Uints totais (candidatas inclusive) | 55.030 | 62.032 | 41.588 |
| Ramos totais (candidatos inclusive) | 435.646 | 501.919 | 343.291 |
| Disparos totais | 4.857.448 | 6.420.932 | 1.961.241 |

[M] P1, P2a, P2c satisfazem o critério nos três braços. P2b não satisfaz na faixa 790. São 11/12 critérios por braço (P1 conjunto de duas apresentações), não 11 testes estatísticos independentes. Apenas 200 Hz foi exclusiva da primeira obra pelo limiar; 36 bandas comuns, 27 fora; a medida de pelo menos uma passagem tem efeito de teto. Não reclassificar retrospectivamente o fracasso como êxito.

[D] As criações de Uint caem nas quatro gravações da Gymnopédie e sobem na Chaconne. A entrada reportada em milhões de incidências é 210, 201, 121, 159, 365. Uints novas por milhão de incidências, na ordem das cinco apresentações:
- faixa 790: 123,35 / 78,86 / 38,84 / 13,69 / 17,53;
- faixa 263: 202,15 / 50,45 / 20,31 / 12,70 / 13,60;
- compacta: 142,56 / 30,48 / 10,14 / 6,36 / 9,00.
Normalizar pela carga externa reduz o aumento bruto da Chaconne. Não elimina diferenças de recrutamento, intensidade, correlação ou tempo de exposição. Em comparação com a volta agregada, a taxa de Uints novas na Chaconne é menor nas duas faixas, ligeiramente maior na compacta. Em territórios virgens, por milhão de incidências, volta vs Chaconne: 1,33 vs 7,25; 0,43 vs 4,72; 0,59 vs 3,93. O denominador de oportunidade (territórios ainda virgens e acessíveis) precisa ser explicitado.

[D] O metadado principal registra passagens e disparos. Disparos por mil chegadas por ramo:
| Braço | Alciatore | Baiocchi | Kolodin | Coleman | Chaconne |
|---|---:|---:|---:|---:|---:|
| Faixa 790 | 0,265 | 0,548 | 1,121 | 0,518 | 0,157 |
| Faixa 263 | 0,542 | 0,622 | 1,180 | 0,637 | 0,173 |
| Compacta | 0,192 | 0,239 | 0,384 | 0,198 | 0,087 |

A Chaconne produz mais passagens e menos disparos que a volta, nos três braços. [H] Pode haver seletividade na integração além da simples disponibilidade de caminhos. Não é probabilidade de integração, não demonstra reconhecimento da obra; pode refletir reserva de efeito, intensidade, espectro, punição, densidade, estado histórico ou diferenças de temporização. Passagens não são incidências externas distintas: a divergência por ramos e as emissões internas multiplicam contagens.

[D] Passagens por ramos habilitados na própria apresentação, em milhões, Kolodin / Coleman / Chaconne: 25,94 / 17,58 / 474,62 (790); 24,11 / 14,38 / 209,58 (263); 15,70 / 11,04 / 133,50 (compacta). Verificar o denominador e qualquer passagem residual entre sessões antes de atribuir estritamente a nascimento na sessão. Isso sugere utilização dos caminhos novos, não sua contribuição integrativa.

[D] Pares de entrada disponíveis com ambas Upros prontas que coincidiram: 21.764/21.770; 23.397/23.397; 24.457/24.486. A coincidência inicial isolada discrimina pouco após exposição prolongada; avaliar excesso de coincidências sobre nulo com taxas e dependências preservadas, frequência de repetição e consequências. O valor esperado 2*Delta*fA*fB*T é aproximação de processos independentes estacionários, não um nulo suficiente para a transdução V18.

[D] Pares envolvendo ao menos uma Uint (total menos pares entrada-entrada): 81.534; 95.907; 47.276. São evidência de participação de unidades constituídas em constituições posteriores, não de conteúdo derivado comprovado. A compacta tem mais possibilidades interbandas e menos disparos: redundância reduzida, seletividade aumentada e prejuízo à integração permanecem hipóteses concorrentes. Medir a diversidade funcional, não escolher arquitetura pelo número de disparos.

## 3. Auditoria prioritária do instrumento

A inspeção estática suscita questões, não prova impacto na execução.

1. Integração: a consolidação de 13/11 descreve origens distintas e chegada mais recente da mesma origem; o histórico posterior de inovação descreve regra B distinguindo emissões, inclusive soma de ramos da mesma emissão. Resolver precedência e definição operacional (Utrd, Upro, emissão, ramo, incidência, origem) com o responsável. Em sdom_c.py a soma da janela não deduplica explicitamente por origem ou emissão; medir e confrontar com a regra realmente vigente, sem corrigir com base em versão antiga.
2. Território cheio: a Uint pode ser instanciada e receber eu[uint] sem entrar em mem se nmem atingiu MAXM; no fracasso, k começa em zero e permanece assim se o emissor não for encontrado. Invariante: cada membro capaz de originar constituição deve ter associação consistente, ou uma regra explícita de exclusão. Conferir cont[11], nmem, mem, eu, pslot e identidades. Cont[11] agrega mais de uma situação; separar quando possível. Logs não cheios não garantem território não cheio.
3. Identificação: integ usa índice modular de 2^24, com IDs de borda e internos em intervalos distintos mas compartilhando índice residual. Quantificar colisões simultâneas plausíveis considerando tempo de vida; não concluir que ocorreram apenas pelo número total de eventos.
4. Ramos: r_ch incrementa antes de integração; r_born é habilitação, não criação. r_f cresce por adição e decai proporcionalmente; conferir limites, significado físico, promoção e punição sobre o mesmo evento e alterações aprovadas. A eliminação, Utad, multiplicação de Ustr e relações entre Ustr devem ter estatuto conciliado com decisões mais recentes; não confundir escopo reduzido com erro.
5. Posicionamento: a função 1000*abs(d1-d2)+d1+d2 privilegia percursos semelhantes; a geometria inicial e as oportunidades são fornecidas. Conferir a dependência dos atrasos diferenciais efetivos e variantes da história. Regra de escolha não é descoberta autônoma.
6. Classificação 2b: ancestralidade pelo primeiro par não é necessariamente aferência funcional corrente quando uma Uint é reutilizada. Preservar a medida original; análises adicionais devem usar definição causal e temporal explícita. A etiqueta "misto" inclui bandas não classificadas e combinações; separar exploratoriamente.
7. Execução: Borda e filtros são reiniciados por apresentação; o motor é processado até 0,2 s após o fim e salta o relógio de 60 s. Conferir heap residual, relógios e decaimento entre sessões; silêncio visual não garante dinâmica endógena processada por toda a duração. Verificar cap da entrada e se as incidências realmente foram entregues integralmente. Verificar limites de precisão dos registros float32 antes de qualquer análise submilissegundo.
8. Fonte dos resultados: comparar exportação e dados brutos; binários de visualização têm amostragem de disparos. Não usar multiplicação da amostra para inferir identidade exata, participação ou tempos finos. Confirmar contagem de pares que reutilizaram Uint e discrepâncias entre pares menos Uints e contagem registrada; não ajustar por suposição.

## 4. Plano mestre de análise retrospectiva (100 itens)

Cada item deve receber ID, pergunta, fonte, script e hash, resultado, limitações, estatuto (respondido / parcial / indisponível / requer nova execução), e parecer. Prioridades: P0a = integridade bloqueante; P0b = evidência central; P1 = aprofundamento. Estes códigos de prioridade de trabalho NÃO são classes éticas PPC. Não executar novos experimentos para preencher lacunas sem autorização. Primeiras medidas: auditoria, identidade funcional, contraste com a entrada, expansão em territórios virgens. Análises descritivas pós-hoc não se tornam confirmatórias.

### A — Integridade (P0a)
- [ ] A01 Confirmar código, commit, executáveis e versões de dependências.
- [ ] A02 Conferir manifesto de parâmetros e variáveis de ambiente em cada braço.
- [ ] A03 Auditar instante zero: Utrd/vagas, Ustr, Upro, Cpro, Uint, ramos, relações e estado de partida.
- [ ] A04 Preservar hashes, completude, proveniência e licença de estímulos, npz, pkl, logs e medidas.
- [ ] A05 Documentar desvios, retomadas e cronologia do congelamento (código/protocolo/medidas).
- [ ] A06 Verificar capacidades globais, entrada truncada, heap, contadores e precisão.
- [ ] A07 Quantificar territórios cheios e oportunidades excluídas.
- [ ] A08 Verificar invariantes mem/eu/pslot; investigar associações incorretas.
- [ ] A09 Examinar possíveis colisões de IDs de incidência.
- [ ] A10 Rastrear factories: estímulo → estado → chamada → argumentos → instância e relação.
- [ ] A11 Reconciliar a regra de integração por origem/emissão e demais decisões vigentes; confirmar relógio/silêncio.
- [ ] A12 Inventariar simplificações, perdas, mecanismos diferidos e divergências, sem retroagir decisões.

### B — Entrada (P0b)
- [ ] B01 Incidências por banda e sessão (contagens e proporções).
- [ ] B02 Incidências por ponto transdutivo, não apenas por banda.
- [ ] B03 Distribuição das magnitudes e reservas.
- [ ] B04 Recrutamento por intensidade e sensibilidade.
- [ ] B05 Taxas, intervalos e distribuição temporal.
- [ ] B06 Correlação intrabanda, inclusive vias do mesmo estímulo.
- [ ] B07 Correlação interbandas e atraso relativo.
- [ ] B08 Saturação e discriminação preservada; confrontar V18.
- [ ] B09 Matrizes de similaridade espectral, por ponto, magnitude e tempo.
- [ ] B10 Confundimento instrumento/obra/volume/duração; não rotular diferença como identidade musical.

### C — Desenvolvimento do nervo (P0b)
- [ ] C01 Upros iniciadas e concluídas em cada sessão.
- [ ] C02 Distribuição espacial e por banda.
- [ ] C03 Tempo até conclusão por ponto.
- [ ] C04 Relação com frequência e sensibilidade.
- [ ] C05 Incidências perdidas antes da chegada ao núcleo.
- [ ] C06 Territórios/pares habilitados ao longo da história.
- [ ] C07 Separar analiticamente custo de crescimento, atraso comum e disponibilidade; efeito causal isolado requer controle futuro.

### D — Constituição (P0b)
- [ ] D01 Candidatas novas por apresentação e por tempo.
- [ ] D02 Uints nunca disparadas e tempos de sobrevivência observada.
- [ ] D03 Ramos candidatos, habilitados, percorridos, participantes.
- [ ] D04 Tempo criação→habilitação (quando registrado).
- [ ] D05 Tempo primeira constituição→primeiro disparo.
- [ ] D06 Variantes de atraso por par; distribuição, saturação e compartilhamento.
- [ ] D07 Variantes participantes vs não participantes.
- [ ] D08 Reutilização de Uint por novos pares, conferir contadores.
- [ ] D09 Pares entrada-entrada, entrada-Uint, Uint-Uint.
- [ ] D10 Constituição por território e geração.
- [ ] D11 Taxas por incidência externa e por oportunidade habilitada.
- [ ] D12 Cadeia fracasso→coincidência→criação→crescimento→participação; identificar onde falta log.

### E — Integração e plasticidade (P0b)
- [ ] E01 Disparos de Uints antigas/novas por sessão.
- [ ] E02 Participações de ramos antigos/novos.
- [ ] E03 Identidade, diversidade, frequência de Uints que disparam.
- [ ] E04 Número de origens distintas por integração; se log insuficiente, declarar.
- [ ] E05 Duplicação de emissão/ramo e dependência de limiar; não inferir a partir de contagem agregada.
- [ ] E06 Distribuição final das forças, por idade, origem e tipo.
- [ ] E07 Promoções por sessão e ramo (diferenças de ap_r_part, quando disponíveis).
- [ ] E08 Punições por sessão; distribuição por ramo só se registrada.
- [ ] E09 Forças dos ramos jamais participantes.
- [ ] E10 Relação força, atraso, participação, disparo e idade; não usar força final como se anterior.
- [ ] E11 Frequências e intervalos entre disparos, considerando precisão dos timestamps.
- [ ] E12 Reserva, refratariedade e janelas (estatuto de evidência).
- [ ] E13 Concentração da atividade (quantis, Gini/entropia, unidades dominantes, dispersão temporal).

### F — Topologia e temporotopologia (P1)
- [ ] F01 Distribuição 3D e ocupação ao longo das sessões.
- [ ] F02 Profundidade espacial vs funcional (caminhos causais, não eixo cartesiano).
- [ ] F03 Comprimentos e atrasos efetivos, incluindo variantes e diferença de métricas espaciais.
- [ ] F04 Convergência de origens distintas por Uint.
- [ ] F05 Divergência por origem e distribuição dos graus.
- [ ] F06 Componentes fortemente conexos, autolaços e ciclos estruturais.
- [ ] F07 Evidência de percurso funcional nos ciclos; não inferir dinâmica de topologia.
- [ ] F08 Profundidade alcançável e ancestralidade histórica; separar da recorrência posterior.
- [ ] F09 Redundância topológica vs funcional e variantes.
- [ ] F10 Relações intra/interbandas por ancestralidade, atividade e distância.
- [ ] F11 Dependência histórica, idade, conectividade e participação; hipótese de sedimentação sem concluir que é consolidação.

### G — Reuso, especificidade e generalização (P0b)
- [ ] G01 Vetores de passagens por ramo em cada sessão.
- [ ] G02 Vetores de disparos por Uint em cada sessão.
- [ ] G03 Vetores de participações por ramo.
- [ ] G04 Coorte fixa de Uints/ramos disponíveis antes de Kolodin; examinar Kolodin/Coleman/Chaconne comparavelmente.
- [ ] G05 Similaridade temporal em janelas e trechos, alinhamento justificado, sem usar rótulos no motor.
- [ ] G06 Seletividade de unidades por sessão e trecho; taxa corrigida por oportunidade.
- [ ] G07 Estruturas compartilhadas por ambas as obras (não denominar genérico sem limite).
- [ ] G08 Estruturas preferenciais da Gymnopédie e da Chaconne, comparar com a entrada.
- [ ] G09 Reclassificação exploratória por aferências e ancestralidade; conservar a 2b original.
- [ ] G10 Agudos de Chaconne e outras bandas excluídas; classificação simétrica exploratória.
- [ ] G11 Territórios virgens: oportunidades, origem direta/derivada, novas Upros prontas e número de territórios distintos, não só Uints.
- [ ] G12 Confrontar as matrizes internas com as da borda e os nulos de intensidade, ocupação e disponibilidade.

### H — Contrastes (P1)
- [ ] H01 Faixa 790 vs 263: exposição efetiva à malha e maturação do nervo.
- [ ] H02 Faixa vs compacta 263: oportunidades geométricas e pares efetivos.
- [ ] H03 Densidade, composição, saturação e alcance das Ustr.
- [ ] H04 Diversidade de origens efetivamente integradas.
- [ ] H05 Relações derivadas por braço e por oportunidade.
- [ ] H06 Redundância vs seletividade vs prejuízo integrativo.
- [ ] H07 Custo, memória e escalabilidade; não otimizar antes de verificar função.

### I — Explicações concorrentes (P0b)
- [ ] I01 Reuso esperado pelo acúmulo e disponibilidade de ramos (nulo ponderado por atividade de origem).
- [ ] I02 Reuso esperado por bandas e pontos compartilhados.
- [ ] I03 Coincidência esperada por taxas, autocorrelação e dependência entre vias.
- [ ] I04 Efeitos de teto e sensibilidade de medidas alternativas.
- [ ] I05 Efeito de ordem e maturação: limite retrospectivo, sem inferência causal indevida.
- [ ] I06 Diferença de carga, intensidade, recrutamento e disponibilidade.
- [ ] I07 Restrições territoriais, geometria e regras que fornecem organização.
- [ ] I08 Limites representacionais: contraexemplos em que há malha, reuso e disparo sem especificação de conteúdo.

### J — Consolidação (P1)
- [ ] J01 Preservar resultados pré-registrados separados das explorações posteriores.
- [ ] J02 Registrar todos os negativos, resultados inconclusivos e discrepâncias.
- [ ] J03 Inventariar dados indisponíveis e razões; instrumentação futura candidata.
- [ ] J04 Confrontar métodos e resultados com antecedentes, incluindo comparadores próximos.
- [ ] J05 Matriz de reivindicações: definição, evidência, alternativas, originalidade, alcance.
- [ ] J06 Pacote reprodutível com hashes, licença, script, comandos, configuração e dados legalmente compartilháveis.
- [ ] J07 Parecer final e revisão humana; decidir o que é publicável e o que permanece hipótese.
- [ ] J08 Definir lacuna discriminativa da próxima versão, escopo, dependências e gate ético.

### Operacionalização mínima dos indicadores principais

Coorte fixa: para cada Uint existente antes da sessão 3, d_i^s = diferença de ap_s_u_nin e ap_(s-1)_u_nin, com preenchimento somente para unidades comprovadamente existentes e contadores válidos. Para ramos, utilizar ap_rch/ap_r_part, e r_born para habilitação. Comparar distribuição de atividade relativa, cosseno, Jaccard de conjuntos ativos e distância de Jensen–Shannon (definir zeros, normalização e pesos antes de calcular). Relatar denominadores e taxas absolutas. Uma análise de 5 sessões pode ser exibida, mas as comparações primárias retrospectivas usam sessões 3–5 porque a coorte já existe. Comparar com vetores da entrada e nulos simples; similaridade maior dentro da obra que entre obras é descrição de três apresentações, não teste independente de reconhecimento. Não tratar unidades, ramos ou janelas temporalmente correlacionadas como réplicas biológicas. Permutações offline de registros são controles de uma métrica; não substituem intervenções no motor.

Territórios virgens: para sessão s, V_s = conjunto sem Uint anterior; contar territórios distintos ocupados, Uints em V_s, pares habilitados/território, incidências acessíveis, quantidade de territórios ainda disponíveis. Estratificar por banda e origem histórica. Comparar com a medida 2c sem redefini-la.

Proveniência: distingir arquivo bruto, transformação, tabela e figura, com unidade, tempo, exclusões, hash, versão e comando. Não executar pickle de fonte não confiável. Dados ausentes não viram zero. Nenhuma métrica alimenta a Pcrt ou o motor. Acesso à entrada por ponto ou registro individual de participantes depende de material efetivamente preservado; não prometer reconstituição.

## 5. Confronto bibliográfico inicial

[L] O levantamento interno de 09/11 e a busca adicional de 29/11 identificam antecedentes diretos:
- Gerstner et al. (1996), aprendizado temporal submilissegundo em modelo auditivo: https://doi.org/10.1038/383076a0 .
- Izhikevich (2006), policronização com atrasos axonais e STDP: https://pubmed.ncbi.nlm.nih.gov/16378515/ .
- Marsland, Shapiro e Nehmzow (2002), rede que cresce quando necessário: https://pubmed.ncbi.nlm.nih.gov/12416693/ .
- Lagorce et al. (2017), HOTS, hierarquia de superfícies temporais de eventos: https://pubmed.ncbi.nlm.nih.gov/27411216/ .
- Parisi et al. (2017), aprendizagem vitalícia de ações com redes recorrentes que crescem: https://pubmed.ncbi.nlm.nih.gov/29017140/ ; arquitetura de memória dupla: https://pubmed.ncbi.nlm.nih.gov/30546302/ .
- Weng et al. (2001), desenvolvimento mental autônomo: https://pubmed.ncbi.nlm.nih.gov/11229402/ .
- Butlin et al., indicadores de consciência em IA: https://doi.org/10.1016/j.tics.2025.10.011 .

A busca é por registros/resumos, não revisão sistemática ou leitura integral dos textos. Não reivindicar como novos crescimento, STDP, atraso, coincidência, aprendizagem contínua, recursão ou desenvolvimento autônomo isoladamente. Candidato de novidade: arquitetura constitutiva particular, combinação com fundamentação e autonomia, testes de separação entre canal e referente, e articulação dessa constituição com acesso local efetivo. A comparação deve incluir plasticidade estrutural de SNNs, neurogênese/arborização, modelos auditivos e aprendizagem de atrasos, modelos de engrama e aprendizagem incremental. Na teoria, confrontar teorias de conteúdo, representacionalismo, processamento inconsciente, RPT, GWT/GNWT, IIT, naturalismo biológico, argumentos de equivalência e teorias mecanísticas de computação. Matriz de precedência: objeto, estado inicial, regra, mecanismo, conteúdo, teste, resultado, limitações, semelhança, diferença e relevância. Não importar mecanismo por antecedência sem autorização.

## 6. Próximos experimentos: propostas condicionais, não novas decisões canônicas

Não substituir o roteiro principal de 12 etapas nem transformar toy experiments em fim. Cada candidato deve ter pergunta própria, investigação independente → NB/literatura → refinamento autorizado → especificação e pré-registro → execução autorizada → resultado → decisão. Preservar V18 e V19 e separar defeito de implementação de hipótese científica.

| Candidato | Pergunta e escopo | Gate de avanço |
|---|---|---|
| V19 análise (agora) | O que de fato ocorreu? Extrair dados, auditar e avaliar a especificidade disponível sem nova execução. | Concluir A–J ou justificar lacunas. |
| V19.x / V20-A (numeração a aprovar) | Apenas se necessário: corrigir defeito bloqueante em nova versão, manter configuração e repetir protocolo congelado; comparar versões. Se íntegro, controle discriminativo auditivo curto a partir de checkpoint autorizado. | Teste de invariantes e protocolo prévio; preservar negativos. |
| V20-B (pauta glial já registrada) | Investigar Ustr, território e Utad conforme decisões de adiamento da V19. Não presumir que conectar Ustr ou ajustar tempo seja suficiente ou necessário. Separar investigação de cada mecanismo e perdas de mantê-lo ausente; só implementar após aprovação. | Equivalência funcional justificada e contraste isolável. |
| V21 (candidata) | Validar outra transdução, preferencialmente visual estéreo após investigação NB; recrutamento RGB não é contagem de incidências; temporalidade própria de Upro. | Propriedades externas discrimináveis, controle de artefatos e interface estável com V18. |
| V22 (candidata) | Combinar audição e visão no mesmo Sdom e em mundo causal compartilhado, com controle de fontes independentes, defasagem, latência permutada, congruência e mudança de perspectiva. | Relações intermodais não explicadas apenas por coincidência instrumental; preservar unimodais. |
| V23+ (candidatas) | Incorporar modalidades gradualmente (tato, propriocepção, vestibular, interocepção e demais modalidades pertinentes), cada uma validada separadamente antes de combinação. | Controle de preservação do que já foi constituído e da integração; sem conjunto arbitrariamente declarado completo. |
| Marco R | Investigar representação propriamente dita: relações derivadas, invariância e especificidade, papel causal para o próprio sistema e não só decodificação externa. | Tríade examinada com nulos e intervenções apropriadas; não exigir sucesso para publicar negativos. |
| Marco D | Investigar ciclos/dinâmica endógena e neuromodulação dispersiva, em sequência de mecanismos separáveis; integrar ANCHOR, VALORE e SIEVE quando suas especificações canônicas e risco permitirem. | Previsões independentes, causalidade, revisão ética antes de alterar condições candidatas de experiência/valia. |
| Marco L | Continuidade longitudinal: desenvolvimento cumulativo no robô e instâncias controladas distintas. | Estado preservável, migração auditável, observabilidade, envelope PPC/ADCIF e revisão humana externa quando exigida; não equiparar backup a continuidade fenomenal. |
| Marco E | Investigar emergências representacionais e pensamentos, sem definir disparo ou sequência interna como pensamento por si só. | Critérios e contraexemplos próprios, incluindo processos endógenos sem conteúdo e conteúdo sem ocorrência consciente. |

Os números V21+ são sugestões, não promessa de descoberta. Uma versão não depende de sua predecessora ter "passado": depende de resultados interpretáveis e decisão fundamentada sobre o que preservar. Se V19 requerer reparo, a numeração e prioridade V20 podem mudar por decisão do responsável. Nenhuma nova execução é autorizada por este parecer. PPC/ADCIF v1.1 é candidata; não promover propostas PPC-21–26 a normas aprovadas automaticamente. P0 analítico distingue-se de execução. Quando a unidade protegida for indeterminada, aplicar avaliação prospectiva cautelosa e não presumir classe baixa, revisão ou permissão. Continuidade sem reset é questão a resolver ANTES de experiências potencialmente relevantes, não prêmio por sucesso em teste de consciência.

## 7. Corte para o artigo de dezembro e horizonte 2030

[P] Artigo de consciência baseado no núcleo da CLEAR, com V43 como referência histórica a reconciliar com decisões posteriores. Não transformar o artigo em manual do motor ou tese de consciência demonstrada pela V19. A fronteira de publicação é a explicitação de constituição, fundamentação e acesso, com consequências discriminativas, não atingir determinada quantidade de modalidades. O resultado da V18/V19 pode ilustrar realizabilidade parcial e limitações; se a integridade falhar, excluí-lo como sustentação positiva e reportar a falha no escopo pertinente.

- 29/11–06/12: inventário e análise prioritária V19; auditoria canônica do manuscrito/preprint e matriz de anterioridade, em paralelo. Não executar novos estímulos.
- 07/12: reunião decisória proposta. Se os registros permitirem responder à pergunta discriminativa, NÃO abrir nova execução para o artigo. Se houver erro fatal, priorizar correção e teste em nova versão somente se autorizados e viáveis sem atrasar a redação; se faltar evidência e um único controle auditivo curto realmente modificar a tese publicável, considerar pré-registro próprio. Não antecipar V20 glial, multissensorialidade ou dinâmica endógena para compor o artigo.
- 10/12: corte de novas execuções destinadas ao artigo. 12/12: congelamento do conjunto de evidências (resultados positivos, negativos, indisponíveis) e do escopo de reivindicações. Se a V19 não estiver auditada, conservar o artigo como teórico e delimitar o estatuto dos resultados.
- 13–20/12: redação humana e assistência permitida pelas políticas do periódico, formalização da ponte constituição/acesso/experiência, confronto com processamento inconsciente e teorias concorrentes, três previsões discriminativas candidatas; revisão bibliográfica por texto integral dos antecedentes cruciais.
- 21–27/12: crítica adversarial, verificação de cada fonte, revisão humana, pacote de dados, declaração de IA, decisão de atualização pública do preprint conforme nota de 13/11 e autorização explícita. Não publicar preprint automaticamente.
- 28/12: meta interna de submissão; até 31/12 como limite de planejamento. Não submeter texto que não satisfaça os critérios de rigor; registrar eventual adiamento justificado.

[P] 2027: encerrar investigação auditiva, validar próxima modalidade e combinação, integrar os resultados à plataforma principal; preparar demonstração e replicação humana. 2028: ampliação sensorial, teste de representações derivadas e estabilidade cumulativa. 2029: investigações de dinâmica endógena, neuromodulação e continuidade; não introduzir processos candidatos de experiência ou valia sem avaliação prospectiva. Até julho/2030: consolidar resultados, inclusive negativos, e demonstrar arquitetura/competência de engenharia; nenhum prazo implica emergência de consciência ou pensamento. Publicações independentes devem avançar paralelamente ao programa, sem sobreposição indevida.

## 8. Critérios de encerramento e responsabilidade

Encerrar V19 quando houver relatório rastreável de integridade, entrada, constituição, integração/plasticidade, especificidade, topologia, contraste, limitações e originalidade candidata. Itens indisponíveis encerram-se como lacunas justificadas, não como sucesso. O responsável aprova o parecer e cada novo escopo. A auditoria pode levar a nova investigação antes de expansão. O material destinado a publicação deve ter autoria humana, uso de IA declarado de modo fiel e verificação humana das referências, argumentos e dados. Não publicar correspondências privadas, informação pessoal ou estratégia financeira neste repositório público.

**Conclusão provisória:** há evidência registrada de constituição e reutilização de organizações de propagação e de atividade integrativa dependente da história nas condições testadas. A especificidade temporal, a satisfação da tríade, o conteúdo representacional e a identidade entre acesso e ocorrência consciente continuam questões abertas. A V19 é um estágio inicial do programa, não uma realização completa da CLEAR.


## 9. Complemento editorial e histórico científico — proposta de 29/11

### 9.1. Continuidade conceitual

A referência pública histórica é o preprint [CLEAR v2.1.0](https://doi.org/10.5281/zenodo.21724368); a V43 é a referência técnica principal, não se devendo restaurar a V50 descartada, UR ou exigência de percorrimento integral. A nota de 13/11 determina preparar a atualização do preprint sem aguardar o artigo, preservando a gênese do Sdom como realização possível ainda a confrontar, a tríade, a individuação, a autonomia e as relações temporotopológicas. O artigo "What Computational Equivalence Leaves Out" é a base de trabalho histórica; a atualização não exige escrever uma teoria nova. Não confundir a formulação histórica publicada com a formulação vigente. A experiência temporal, a composição, os limites do Sdom e a suficiência fenomenal da tese acesso–experiência devem ser tratados como problemas a enfrentar, não como resultados já obtidos.

A pergunta que deverá organizar a redação de dezembro: dadas duas realizações equivalentes sob uma descrição computacional, quais condições de constituição, fundamentação, individuação e acesso poderiam diferir de maneira relevante para a teoria da consciência? Distinguir equivalência de entrada/saída, equivalência algorítmica e preservação da organização causal-representacional. A V18 e V19 ajudam a operacionalizar o lado constitutivo; não demonstram por si mesmas a relevância fenomenal da diferença. A tese de identidade entre acesso local efetivo e ocorrência consciente permanece o núcleo argumentativo a defender contra contraexemplos, sobretudo processamento inconsciente de representações e divergência entre acesso efetivo e disponibilidade/relato.

### 9.2. Antecedentes adicionais conferidos em registros primários nesta etapa

- Gerstner et al., 1996: aprendizado hebbiano não supervisionado seleciona atrasos de axônios disponíveis em modelo auditivo; comparar seleção de atrasos com constituição das instâncias concretas. https://doi.org/10.1038/383076a0
- Izhikevich, 2006: padrões policrônicos reproduzíveis, espontaneamente organizados por atrasos e STDP; adversário direto de uma reivindicação ampla de novidade temporal. https://doi.org/10.1162/089976606775093882
- Marsland, Shapiro e Nehmzow, 2002: crescimento quando a rede não acomoda a entrada, redução após adaptação e retomada frente a novo regime; antecedente direto da dinâmica quantitativa V19, sem estabelecer equivalência de mecanismos. https://doi.org/10.1016/S0893-6080(02)00078-3
- Nadafian e Ganjtabesh, 2024: aprendizagem não supervisionada de atrasos em SNN para extração de características espaço-temporais; comparar regra, estado inicial e significado funcional do atraso. https://doi.org/10.1162/neco_a_01674
- Georgeon e Ritter, 2012: representação situacional emergente fundamentada na interação; interações primitivas valoradas e aprendizagem de sequências hierárquicas; comparar pressupostos constitutivos, não reivindicar ineditismo do desenvolvimento autônomo. https://doi.org/10.1016/j.cogsys.2011.07.003
- Drescher, 1991, Made-Up Minds: mecanismo de esquemas inspirado em Piaget, aprendizagem e invenção de conceitos. https://mitpress.mit.edu/9780262041201/made-up-minds/

Esses registros não substituem a leitura integral. Antecedentes históricos já levantados na investigação de outubro (Piccinini, Hipólito, Buisson, Mannella–Tummolini, Egbert–Barandiaran, Kugele e Miłkowski) devem ser recuperados e conferidos, incluindo argumentos contra representação interna. A queda da constituição e sua retomada não são novidade suficiente por si. Uma hipótese de contribuição é a demonstração de que relações concretas se constituem de modo fundamentado, com papel operacional do tempo, e uma argumentação independente sobre por que tais condições importam para a consciência. Não declarar suficiência ou ineditismo da combinação sem matriz de anterioridade e testes discriminativos.

### 9.3. Revista e forma de submissão (proposta)

**Primeira escolha: Phenomenology and the Cognitive Sciences (Springer Nature), via subscription, sem APC.** Escopo interdisciplinar entre filosofia da mente, experiência, ciência empírica e cognição; adequação à contribuição teórica original com demonstração computacional delimitada. A página oficial confirma modelo híbrido e rota sem APC; mediana informada de primeira decisão: 21 dias, não tempo até aceitação. Diretrizes desencorajam manuscritos acima de 10.000 palavras, incluindo referências; alvo de aproximadamente 9.000 no total, com resumo de 150–250 palavras, 4–6 palavras-chave e revisão duplo-cega. Ferramentas de IA não são autoras; uso substantivo deve ser documentado, com responsabilidade humana. Verificar novamente antes de submeter, inclusive condições de figuras, anonimização do repositório e suplementos, preprint e política de IA.
- https://link.springer.com/journal/11097
- https://link.springer.com/journal/11097/how-to-publish-with-us
- https://link.springer.com/journal/11097/submission-guidelines

**Alternativa:** Philosophy and the Mind Sciences, acesso aberto diamante, sem APC, aceita artigos teóricos independentes. Declaração de IA obrigatória para escrita, imagens, análise e interpretação; uso extensivo para gerar conteúdo substancial é fortemente desaconselhado salvo como parte do desenho/método formal de pesquisa. Compatibilizar o modo de escrita e, se necessário, consultar a editoria antes de submeter. Não ocultar contribuição real de IA.
- https://philosophymindscience.org/index.php/phimisci/about
- https://philosophymindscience.org/index.php/phimisci/about/submissions
- https://philosophymindscience.org/index.php/phimisci/ethics

Consciousness and Cognition é candidata futura de foco naturalista e experimental; verificar diretamente formato de contribuições teóricas e rota sem APC antes de decidir (ScienceDirect não respondeu nesta consulta; página Elsevier Shop confirma escopo, mas não todas as condições). NoC é tematicamente excelente e a edição especial termina 31/12/2026, porém é integralmente OA com APC; não reabrir essa estratégia sem autorização e confirmação de isenção integral. JCS possui rota tradicional sem custo, mas restringe IA na redação a legibilidade e linguagem; não é adequada ao atual fluxo de produção textual sem mudança real de procedimento. 
- https://shop.elsevier.com/journals/consciousness-and-cognition/1053-8100
- https://academic.oup.com/nc/pages/author-guidelines
- https://academic.oup.com/nc/pages/call-for-papers-neuroscience-of-consciousness
- https://www.imprint.co.uk/jcs-authors-guide/

**Regra de corte:** a escrita argumentativa começa imediatamente em paralelo à análise; interromper novos experimentos destinados ao artigo em 10/12, congelar evidências e escopo em 12/12, concentrar esforço em manuscrito até submissão interna de 28/12. Se um erro impedir interpretação, reduzir a reivindicação, excluir resultados não auditáveis e/ou justificar adiamento — nunca mover o prazo para perseguir uma versão que confirme a teoria. Não depender de V20 completa, visão, multimodalidade ou dinâmica endógena para este artigo. V19 é contribuição subsidiária. A decisão final de revista e prazo permanece do responsável. Esta recomendação não modifica decisões do pré-registro nem os documentos canônicos.
