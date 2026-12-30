# Diário de pesquisa e decisões experimentais — EMERGENCE

**Iniciado em 29/12/2026.** Registro cumulativo do programa CLEAR/EMERGENCE.
Não é um documento de especificação do motor nem substitui o registro de testes
e artefatos. O objetivo é recuperar, sem repetir trabalho, a cadeia
**pergunta → hipótese → justificativa → protocolo → resultado → conclusão →
decisão → questões em aberto**. Resultados nulos, alternativas abandonadas,
mudanças de posição e limitações devem ser registrados com o mesmo cuidado
que resultados positivos.

## Convenções de leitura e manutenção
- **Pergunta (P):** problema que motivou a investigação, com data e contexto.
- **Hipótese (H):** proposição anterior ao teste ou identificada explicitamente
  como hipótese posterior aos resultados; não apresentar hipótese como fato.
- **Método (M):** entradas, versão, alterações permitidas, condições,
  pressupostos, critérios de comparação e parâmetros do observador.
- **Resultado (R):** observado e verificável; link para código, run, dados e
  visualização. Resultados negativos não são apagados.
- **Interpretação (I):** leitura fundamentada e alternativas concorrentes,
  distinguindo correlação, possibilidade, equivalência e causalidade.
- **Decisão (D):** adotada, rejeitada, adiada ou apenas proposta. Indicar
  quais decisões são do responsável e quais são sugestões.
- **Pendência (Q):** o que falta testar, medir ou esclarecer. Não converter
  naturalmente uma hipótese arquitetural em regra oficial sem aprovação.
- Entradas adicionais devem ser acrescentadas cronologicamente; correções
  recebem nova entrada apontando a anterior. Links estáveis preferem commits
  ou runs específicos. Os artefatos brutos de Actions têm retenção limitada
  (30 dias nas rodadas abaixo); scripts, estímulos, parâmetros, métricas e
  relatórios permanecem no repositório. Registrar a necessidade de retenção
  durável dos brutos para evitar reexecuções. Não confundir uma visualização
  observacional ou ensaio de referência com um experimento oficial do motor.

## Documentos de contexto anteriores
- [Registro dos testes V20](../REGISTRO-TESTES-V20.md): evidência e escopo da
  auditoria, diferenças entre versões e ensaios.
- [Checklist de continuidade Rust](https://github.com/paulosince/emergence/blob/auditoria/checklist-rust-20261229/oficial-rust/CHECKLIST-CONTINUIDADE.md):
  separação entre backend e frontend, integridade numérica, etapas em aberto.
- [Etapas experimentais propostas para V21](https://github.com/paulosince/emergence/blob/auditoria/checklist-rust-20261229/oficial-rust/V21-ETAPAS-EXPERIMENTAIS.md):
  mesma obra, interpretação diferente, obra nova, reutilização, transposição,
  memória episódica, preparação e acesso endógeno; backend congelado durante
  as comparações.
- Referencial metodológico: identificar propriedades constitutivamente
  relevantes antes de alegar equivalência entre implementações. O
  EMERGENCE não deve instalar rótulos, resultados ou representações para
  satisfazer uma expectativa do pesquisador.

---

## 2026-12-29 — E01 · Por que retornar à formação de malha?

**P.** Paulo desejava alcançar a representação transdutiva com utilização
efetiva perante o referente e processamento próximo do tempo real. A
migração Rust estava em andamento, com componentes e contratos auditados,
mas sem experimento integrado oficial que demonstrasse esses objetivos.

**D.** Antes da V21, avaliar integridade dos quanta, temporotopologia e
aritmética de disparo; nenhum erro de float, overflow ou conversão pode
decidir silenciosamente se uma Uint dispara. Separar frontend do
backend. Planejar apresentações sucessivas sem mudanças de código entre
elas, preservando resultados, inclusive negativos. Quanta no universo
e Sdom foram propostos pelo responsável precisamente para esse propósito,
sem presumir que sua mera existência valida precisão operacional.

## E02 · Reconstruir independentemente o “cubo mágico”

**P.** Paulo relatou uma análise prévia de três notas de BWV565 feita com
Claudinha em 25/12: agrupamentos de propriedades convergentes e
não convergentes, volumes e centros, buscando uma orientação para
unidades integradoras. Agora solicitou reprodução independente de nove
ataques, gerar primeiro o áudio e só após aprovação gerar as incidências
conforme V18; depois, análise tridimensional de convergências.

**H.** Relações que se repetem em conjuntos de incidências podem fornecer
pistas para padrões reutilizáveis e hipóteses de organização espacial.
Não se presume correspondência entre um cluster do observador e uma
Uint que o sistema constituiu.

**M.** Produzir nove ataques de BWV565 da edição pública de 1867, com
órgão sintético próprio. V1 soou mecânica e abrupta; o responsável pediu
rubato, sustain, timbre de órgão e estéreo. V2 ainda não correspondia à
interpretação esperada; Paulo constatou que estava apegado a uma
interpretação específica. V3 acelerou a descida; V4 inseriu pausa maior
antes da quarta nota, Sol sustentado quase unido ao Fá, pausa antes do
Ré final e sustain. V4 aprovada, 7,5 s, WAV estéreo 48 kHz. Não se
aplica julgamento estético aos resultados científicos.

**D.** Congelar exclusivamente a V4 aprovada como entrada desta análise;
não alterar V18 nem a V21. O [estímulo](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/estimulo-v4.json)
tem tempos e hash registrados, com [renderizador](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/render_v4.py).

## E03 · Primeiro espaço: região, intervalo, atraso binaural

**M.** Entrada estéreo adaptada a 44,1 kHz, pressuposta por V18; conversão
V18 normal para 48 kHz, erro de ida/volta medido e registrado. Cena original:
duas fontes a 0,6/1,4 m, pressão de pico RMS de 85 dB SPL pela regra
V18, sem reflexões adicionais. O modelo preserva fase, reserva e
refratariedade originais. Arquivar eventos com t, origem, magnitude e
orelha; confirmar identidade dos blobs do motor.

Eixos:
1. Região coclear (faixa ERB).
2. Intervalo entre incidências da mesma origem.
3. Atraso D–E de pares mutuamente mais próximos da mesma faixa/índice,
   até ±1 ms. Pareamento analítico, não conexão do Sdom.

Voxel: 1 faixa × 0,1 ms × 0,025 ms; intervalo até 40 ms. Contar origens
distintas por voxel e eventos separadamente; suavizar o suporte de
origens e delimitar volumes por máximos locais/watershed no quantil 75
dos voxels ocupados. Rótulos das notas são usados APENAS para avaliação.

**R.** 20.744.175 incidências: 10.851.996 E, 9.892.179 D. 3.631.494
pares mútuos ±1 ms. 7.216.490 incidências tinham os três eixos
utilizáveis (34,79%); não inventamos atraso para as demais. 203.878
voxels ocupados, 78.832 comuns a pelo menos duas janelas de nota, 451
às nove. 166 volumes, 6.460.759 incidências dentro deles. Lâminas e
formas irregulares emergiram no espaço analisado.

**R.** Sobreposição normalizada do suporte de origens: 25,3% entre
repetições de mesma altura, 17,3% entre alturas diferentes; diferença
+8,0 p.p. Região isolada: 74,9% vs 77,0%, portanto menos favorável
isoladamente. Lá longo e Ré final atingiram 34,3%, mais que os pares
de mesma altura. Região × atraso mostrou +8,6 p.p., superior à
diferença do espaço 3D nessa amostra específica.

**I.** Combinar características pode ajudar a distinguir padrões, mas
não estabelece invariância da altura. Duração, contexto, ressonância e
estado da reserva são confundidores. Pico em 5,35 ms próximo do
intervalo correspondente à taxa sustentada calibrada da V18 (186 Hz,
aprox. 5,38 ms): hipótese alternativa de efeito do aparato transdutivo,
não prova causalidade.

**Evidências:** [run V18](https://github.com/paulosince/emergence/actions/runs/52524436211),
[run volumes](https://github.com/paulosince/emergence/actions/runs/52524765144),
[run comparação](https://github.com/paulosince/emergence/actions/runs/52525110059),
[relatório completo](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/RESULTADOS-V18.md).

## E04 · Girar o cubo: trocar um eixo pela magnitude

**P.** “Se fizermos outra seleção de três eixos… será que os discriminantes
mudam? A organização pode ser mais ‘suitable’ para generalizar, abstrair
e reutilizar?” Paulo reconheceu o procedimento como seu cubo mágico.

**H.** Combinações diferentes das mesmas propriedades podem favorecer
diferentes distinções. Uma propriedade que discrimina um evento pode
precisar ser abstraída para reconhecer aspecto compartilhado.

**M.** Mesmas 7.216.490 incidências, sem nova transdução. Substituir um
dos eixos pela magnitude repassada (reserva de efeito V18, não
intensidade acústica), em resoluções 0,01, 0,025 e 0,05. Controle
reproduziu exatamente a matriz anterior.

**R.** Passo M=0,025:
| Eixos | Mesma altura | Alturas diferentes |
|---|---:|---:|
| Região · intervalo · atraso | 25,29% | 17,25% |
| Região · intervalo · magnitude | 7,07% | 10,54% |
| Região · atraso · magnitude | 9,94% | 17,07% |
| Intervalo · atraso · magnitude | 8,98% | 14,10% |

A tendência se inverteu nas três resoluções. Os dois Lás passaram de
25,30% para 0,13% ao trocar atraso por magnitude no espaço
região/intervalo. Magnitude não ficou demonstrada como inútil: pode
distinguir propriedades do evento, em especial estado/história da
transdução.

**I.** A relevância de uma propriedade depende da distinção. Não exigir
uma combinação única de todas as propriedades para representar tudo.
Não se conclui que o motor deve eliminar magnitude.

**Evidências:** [run](https://github.com/paulosince/emergence/actions/runs/52527460531),
[relatório](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/CUBO-MAGICO.md).

## E05 · Escolha de eixos e neurobiologia

**P.** Sdom é tridimensional. Paulo sugeriu que precisamos fornecer
previamente propriedades organizadoras, pois a biologia dispôs de
longos processos evolutivos. Quais três propriedades para audição?

**H proposta.** Origem tonotópica, intervalo intraorigem e defasagem
interorigens (não exclusivamente binaural). Magnitude permanece
integrativa. Propriedades orientam preferências de organização, não
predefinem conteúdo/malha final.

**Fundamentos NB.** [Leake et al. (2002)](https://pubmed.ncbi.nlm.nih.gov/12012373/)
encontraram tonotopia antes da audição funcional em gatos, com
refinamento posterior. [Baumann et al. (2015)](https://doi.org/10.7554/eLife.03256)
encontraram preferência por modulação temporal aproximadamente
perpendicular à tonotopia em A1 de macacos. [Oliver et al. (2003)](https://pmc.ncbi.nlm.nih.gov/articles/PMC6740450/)
não encontraram um mapa simples ponto a ponto de atraso da oliva para
colículo inferior em gatos. Referências não demonstram equivalência
entre emissão da V18 e periodicidade biológica.

**D.** Testar terceiro eixo ampliado; não instalar a hipótese antes de
examinar evidência. [Documento de hipótese e fundamentos](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/HIPOTESE-ORGANIZACAO-AUDITIVA.md).

## E06 · Defasagem entre origens distintas

**M.** Mesmas incidências V18; candidatos amostrados por faixas ±1,4,12,24,
ambas orelhas, índice relativo de limiar; vizinhos de índice na mesma
faixa e o par original binaural. Pares mútuos dentro de ±1 ms. A
defasagem mista é destino menos âncora; o controle original D–E. Não
é busca exaustiva, nem o pareamento é mecanismo do Sdom.

**R.** 20.540.474 âncoras distintas (99,02% das incidências) e
132.289.425 relações dirigidas. 339 volumes. Contagem de relações
não é contagem de incidências independentes (uma âncora participa de
várias relações). 22.449 voxels nas nove janelas.

| Relação | Mesma altura | Diferentes | Diferença (p.p.) |
|---|---:|---:|---:|
| Binaural original | 25,29% | 17,25% | +8,04 |
| Intra-aural mesma faixa | 39,02% | 38,62% | +0,40 |
| Intra-aural faixas distintas | 42,52% | 34,64% | +7,89 |
| Interaural faixas distintas | 42,69% | 33,51% | +9,17 |
| Todos, misto | 45,09% | 38,07% | +7,02 |
| Misto nas mesmas âncoras do controle | 38,60% | 30,19% | +8,41 |

**I.** O novo eixo aumentou muito a cobertura de relações candidatas
e, na mesma amostra, manteve diferença média de discriminação próxima
com maior sobreposição. O agrupador não demonstrou representação
autônoma ou reconhecimento. Rótulos de notas, história e duração
permanecem confundidores.

**Evidências:** [run](https://github.com/paulosince/emergence/actions/runs/52528743706),
[relatório](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/RESULTADOS-INTERORIGENS.md),
[comparador 3D](https://paulosince.github.io/emergence/ensaios/bwv565-v18/).

## E07 · Qual a relação entre cluster e Uint?

**P.** Paulo guiou a discussão: “O que é um cluster? Como você forma
um? Agora… o que é uma Uint (conceitualmente)? Qual a relação entre
a forma que você criou clusters e uma Uint? Mas as regras são as mesmas”.

**I.** O cluster observacional é agrupamento de observações por
propriedades próximas. A Uint integra incidências de acordo com suas
relações físicas, temporais e efeitos; dispara quando a integração
satisfaz a condição de disparo. O conteúdo de um acesso pode ser
desvelado pelas aferências efetivamente participantes e pela Uint.
A semelhança funcional é agrupar através de relações convergentes.
A equivalência operacional ainda não foi demonstrada: o agrupador
pode combinar eventos distantíssimos no tempo e usa suavização,
quantil e watershed que não são regras da PCRT.

**H.** A localização e existência de uma Uint dependem não só da
convergência mas de uma condição estrutural local. Não converter
automaticamente 339 volumes em 339 Uints constituídas; os centros
são candidatos do observador.

## E08 · Ustr precede a Uint: disponibilidade estrutural condiciona agrupamentos

**P.** Paulo propôs semear Ustr aleatoriamente antes de agrupar,
restringir a criação à proximidade de Ustr e, na ausência de suporte
local, criar uma Ustr antes da Uint. Pergunta: muda, melhora, piora?
Qual a relação adicional?

**M.** Mesmo campo de densidade; 256/1.024/4.096 Ustr, raio 4%/6%/8%
em cinco condições, três sementes. Distâncias no cubo normalizado,
não coordenadas físicas. Teste da restrição de CENTRO e, separadamente,
hipótese adicional de restrição de TODO TERRITÓRIO. Nascimento
adaptativo em regiões sem Ustr, por densidade, não cronologia ainda.

**R.** Raio 6%, média de três sementes:
| Ustr iniciais | Centros inicialmente possíveis | Ustr novas | Centros após nascimento |
|---:|---:|---:|---:|
| 256 | 75,7 | 163 | 339 |
| 1.024 | 204,7 | 97 | 339 |
| 4.096 | 328,3 | 13,3 | 339 |

Na regra de centro, os máximos voltam *por construção* com nascimento
adaptativo ilimitado, sem custo/tempo. A regra de território reduziu
cobertura: 1.024 Ustr, 66,5% inicial → 84,2% adaptativa. Ustr
existente pode viabilizar múltiplos centros; não há bijeção imposta.

**R adicional.** Agregar todo suporte em rótulos de cluster reduziu
o contraste mesma/diferente altura de +7,02 p.p. no nível de voxel
a +0,044 p.p. no nível de rótulo dos 339 volumes. Com 256 Ustr iniciais
(centro), caiu a −2,97 p.p. Cobrir relações não equivale a preservar
as distinções internas.

**I.** A disponibilidade estrutural condiciona a granularidade e
pode introduzir dependência histórica; não autoriza impor território
máximo a todas as conexões. A importância da identidade das
aferências efetivas não pode ser substituída por um rótulo de cluster.

**Q.** Ordem temporal real, custo e duração de nascimento, ocupação
anatômica, crescimento e integração não incluídos. Testar a
cronologia de eventos sem fornecer agrupamentos de antemão.

**Evidências:** [run](https://github.com/paulosince/emergence/actions/runs/52531311802),
[relatório](https://github.com/paulosince/emergence/blob/auditoria/bwv565-estimulo-9-notas/oficial-rust/ensaios/bwv565-9-notas/RESULTADOS-USTR.md).

## E09 · Visualização observacional Ustr/Uint

**P.** Exibir clusters transparentes e Ustr/Uint neles, mapa interativo
de tela inteira sem legendas sobrepostas.

**R.** 339 volumes transparentes, 339 centros candidatos, 210 Ustr
usadas (118 iniciais + 92 nascidas, configuração representativa
1.024, semente 18, raio 6%). 906 Ustr iniciais não usadas não aparecem
no mapa principal. Marcadores não são Uints/arquitetura oficial;
anel laranja Ustr existente, roxo Ustr nova, losango branco centro
candidato. Sem inferir integração real da aparência. [Mapa](https://paulosince.github.io/emergence/ensaios/bwv565-ustr/),
[run](https://github.com/paulosince/emergence/actions/runs/52532687564).

## E10 · Rotacionar sistematicamente o cubo e estimar a distribuição estrutural

**P. (11h47 BRT)** Paulo solicitou testar combinações de três propriedades
para a audição, distinguir tom, timbre e frequência, preservar magnitude
e duração como propriedades do som e identificar os três conjuntos
de eixos mais promissores. Investigar também quantas Ustr e qual
distribuição permitem a constituição livre; poucas podem limitar e
muitas podem eventualmente interferir. Confirmou a interpretação.

**H.** A melhor organização para altura isolada pode não ser a melhor
para todas as propriedades auditivas; distintas tripletas podem
preservar diferentes relações. Magnitude repassada na V18 reflete
reserva e deve ser testada contra nível acústico físico, não
presumida equivalente. A melhor distribuição inicial de Ustr pode
ser um compromisso entre disponibilidade local, custo e ocupação,
porém a ocupação geométrica real não está implementada neste exercício.

**M. congelado antes da análise.** [Aquisição](https://github.com/paulosince/emergence/blob/935ee89b9866f294839de0e05afec1074ade7131/oficial-rust/ensaios/cubo-magico-auditivo/01_aquisicao.py):
54 sons sintéticos controlados, 3 F0 (220, 330, 440 Hz), 3 espectros
(seno, harmônicos com fundamental, sem fundamental), 3 níveis
físicos (65,75,85 dB SPL), duração 0,25/0,55 s. Mesma cena, uma
fonte próxima, por condição estado inicial V18 novo e ganho físico
para nível prescrito. Não impor amplitude equivalente a magnitude.

Seis propriedades disponíveis nas incidências: região, intervalo,
defasagem interorigens, magnitude repassada, recrutamento na janela
causal de 10 ms, persistência local desde lacuna >25 ms.
Todas as 20 tripletas, com 16/32/64 bins. Todas as tripletas usam a
mesma amostra relacional em cada condição. A avaliação do observador
exclui do treinamento os valores de todas as demais propriedades
da condição sob teste, para medir discriminação em contexto novo.
Ranking maximin por acurácia ajustada à chance nas cinco avaliações
(F0, frequência de senoide, timbre, nível, duração) e três resoluções;
desempate pela média. Não utilizar conhecimento de rótulos na
transdução ou feature construction.

A distribuição estrutural será comparada sem rótulos nos três espaços
mais promissores: sorteio uniforme versus estratificado aleatório,
seis densidades, cinco sementes, raios de proximidade 6%/8%, e
ocupação geométrica hipotética de dois raios de corpo. Critério
condicional explícito: menor N com cobertura mínima ≥95% e
ocupação máxima ≤5%. Não se trata de dimensão anatômica, não
determina ótimo físico sem ocupação e crescimento reais.

**Status às 11h54:** aquisição e análise em execução na nuvem.
[Run aquisição](https://github.com/paulosince/emergence/actions/runs/52545490774);
[análise pré-especificada](https://github.com/paulosince/emergence/blob/2838de4e022ea87baa55e43628432e74b5ab41eb/oficial-rust/ensaios/cubo-magico-auditivo/02_analise.py).
Resultados e decisões serão acrescentados após conclusão, sem
alterar retrospectivamente o protocolo.

## E11 · Registro como contribuição científica

**D (11h52).** Paulo solicitou um diário amplo e permanente de todas as
perguntas, hipóteses, raciocínios científicos, testes, resultados e
decisões, para recuperar por que escolhas foram feitas e permitir
construção do artigo sem reconstruir o caminho. Observou que as
decisões do cubo mágico podem sustentar novas pesquisas por outros
autores, ampliando o alcance do programa.

**I.** O protocolo, os resultados nulos e os critérios de comparação
podem constituir uma contribuição metodológica independente da
escolha final de eixos. A organização auditiva específica não precisa
ser generalizada a outras modalidades sem experimentação. Preservar
a separação explícita entre dados, hipóteses, decisão de engenharia e
constituição autônoma do Sdom.


## E12 · Calibração concluída: 54 condições e revisão dos critérios

**R. Aquisição:** 49.142.479 incidências, 38.711.941 âncoras elegíveis,
62.110.828 relações candidatas. Nove shards V18 concluíram.
[Run](https://github.com/paulosince/emergence/actions/runs/52545490774).
[Análise pré-especificada](https://github.com/paulosince/emergence/actions/runs/52545859953).
[Dados da análise original](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-calibracao-auditiva/oficial-rust/ensaios/cubo-magico-auditivo/resultado/resumo.json).

**R. Intensidade:** em 18/18 contextos emparelhados, maior nível físico
levou a maior recrutamento e quantidade de incidências na janela de
20–120 ms após onset. Medianas de 65/75/85 dB: 10.780/16.457/20.273
origens recrutadas, 193.496/299.519/372.767 incidências. Magnitude
média repassada decresceu com nível em 16/18 contextos no trecho
inicial e 10/18 na janela posterior. A sustentação local da atividade
aumentou em 27/27 pares de duração.

**I.** Existe informação transdutiva sobre intensidade, mas magnitude
repassada não ficou demonstrada como a propriedade intensidade do
som: é efeito condicionado pela reserva e histórico, podendo covariar
inversamente com nível. Não descartar magnitude na integração nem
atribuir a ela sozinha o código de intensidade. Duração física deve
ser investigada em relações temporais; a disponibilidade dessa
informação no observador não demonstra representação pelo Sdom.

**Auditoria de decisão.** O pior desempenho ajustado à chance de
RLP, RLM e RMN era exatamente 1/12. A primeira classificação ordenou
RLM acima de RLP por diferenças de representação de ponto flutuante
da ordem de 1e-16, antes do critério de desempate pela média. A revisão
implementou frações exatas nas acurácias e no desempate, sem repetir
a aquisição; RLP, RLM, RMN é a ordem correta. Preservamos a primeira
rodada, corrigimos em documento e código separados.

**D/H.** Para avaliar a distinção explicitada por Paulo entre
discriminantes e propriedades, acrescentamos uma análise de
sensibilidade: maximizar o pior desempenho de F0/altura física,
timbre e frequência pura, sem permitir que intensidade/duração
fiquem ao acaso ou abaixo nas três resoluções. Não é substituição
retrospectiva do protocolo geral; são objetivos diferentes.

| Tripla | F0 | Timbre | Freq. pura | Nível | Duração |
|---|---:|---:|---:|---:|---:|
| RIM | 74,1% | 55,6% | 100% | 37,0% | 100% |
| RIP | 74,1% | 55,6% | 100% | 37,0% | 100% |
| RMP | 55,6% | 64,8% | 100% | 37,0% | 98,1% |
| RIN (controle relevante) | 57,4% | 59,3% | 100% | 57,4% | 55,6% |
| RLP (geral 1º) | 55,6% | 63,0% | 100% | 40,7% | 98,1% |
| RLM (geral 2º) | 55,6% | 63,0% | 100% | 38,9% | 98,1% |
| RMN (geral 3º) | 38,9% | 51,9% | 88,9% | 53,7% | 90,7% |

R: região, I: intervalo, L: defasagem, M: magnitude, N: recrutamento,
P: persistência. Mostradas acurácias balanceadas a 32 bins, ranqueamento
considera 16/32/64. Frequência pura = senoides; F0 físico não é
percepção de altura demonstrada; o classificador externo utiliza
treinamento fora de contexto, não revela capacidades de acesso do Sdom.
Acaso: 33,3% para três classes e 50% para duração.

**I/D proposta (não aprovação de código):** nenhum espaço se revelou
excelente em todas as propriedades. Região aparece nos três melhores
segundo ambos os critérios. Clara prefere testar RIP como primeira
organização auditiva, pela interpretabilidade da persistência em
contraste com magnitude/história de reserva, com RIN como alternativa
mais informativa sobre nível e RIM como controle empírico. A escolha
da distribuição inicial é hipótese arquitetônica que precisa
comparação causal no motor; não instalar rótulos ou clusters.

**R. Ustr:** a primeira varredura não encontrou nenhuma solução sob
os limites analíticos de 95% de cobertura e 5% de ocupação hipotética.
A revisão acrescentou densidades intermediárias e mediu cobertura
do domínio inteiro, independentemente dos poucos máximos dos tons.
Distribuição aleatória estratificada, raio de suporte 8% no cubo
normalizado:

| Ustr | Cobertura mínima do domínio | Ocupação máxima proxy (raio corpos 1,5%) | Menor cobertura de centros |
|---:|---:|---:|---:|
| 1.728 | 99,44% | 2,48% | 80% (98% média, até 1 Ustr adicional por cenário) |
| 2.197 | 99,92% | 3,16% | 100% |

1.728 foi a menor quantidade testada atendendo a cobertura do
domínio e a ocupação; 2.197 a menor atendendo também a cobertura
mínima dos centros. Ao dobrar o raio hipotético dos corpos para 3%,
nenhuma configuração atendeu aos dois limites. A maior densidade
pode aumentar ocupação, mas essa foi uma proxy geométrica; nenhum
impedimento físico a crescimento foi demonstrado.

**D proposta.** Distribuição aleatória estratificada por combinar
menores vazios e aleatoriedade. Preferência provisória pela variante
mais econômica (1.728 no espaço observacional, permitindo nascimento
adaptativo) em vez de semear excessivamente. **Não transpor a quantidade
absoluta para Sdom** antes de conhecer dimensões físicas, raio de
suporte, tamanho e custo/tempo real de ocupação e crescimento.
A hipótese de uma quantidade ótima física continua em aberto.

**Q.** Mais F0, espectros, posições e durações independentes; testar
causalmente incremento de estrutura inicial, constituição temporal,
reutilização, generalização e abstração pelo motor. Não confundir
acurácia do classificador externo com reconhecimento. Não assumir
que os três eixos de maior acurácia sejam necessariamente dimensões
anatômicas; revisar a correspondência com NB e as condições
temporotopológicas antes da implementação.

**Evidências da revisão:** [run](https://github.com/paulosince/emergence/actions/runs/52546621569),
[script revisão](https://github.com/paulosince/emergence/blob/3cf686ede5bada4c50810cf08b00d1e0f1a0e9de/oficial-rust/ensaios/cubo-magico-auditivo/03_revisao_criterios.py),
[relatório consolidado](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-calibracao-auditiva/oficial-rust/ensaios/cubo-magico-auditivo/RESULTADOS-EIXOS-USTR.md),
[ranking exato e dados](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-calibracao-auditiva/oficial-rust/ensaios/cubo-magico-auditivo/resultado-revisao/resumo.json).


## E13 · Mudar a natureza do som: violino rápido e piano expressivo

**P. (12h02 BRT)** Paulo propôs duas novas sonoridades, violino e piano,
e repetir o cubo mágico para verificar se o tipo de som modifica os
espaços organizadores mais úteis. Pediu Vivaldi, Quatro Estações,
um trecho energético e rápido, e sugeriu procurar uma passagem com
três repetições de notas para investigar reutilização. Clara sugeriu
*Verão* III, Presto, e *Clair de lune* de Debussy para contraste
expressivo, com ataques de piano, sustentação e acordes.

**H.** As propriedades discriminantes e generalizáveis podem mudar
conforme material sonoro, timbre instrumental, articulação, densidade
temporal e estrutura espectral. Repetições permitem investigar
convergências compartilhadas entre acessos potenciais. Esta hipótese
não foi testada ainda; a comparação de obras/instrumentos diferentes
combina múltiplas variáveis e não isolará causalmente timbre sem
uma condição complementar de mesma sequência em instrumentos diferentes.

**M. em preparação.** [Partitura Le Cène 1725 de Vivaldi, Violino Principale
p.8](https://commons.wikimedia.org/wiki/File:Il_cimento_dell%27armonia_e_delle_inventione_._Concerti_a_4_e_5_consacrati_all%27illustrissimo_signore_il_Signor_Venceslao_conte_di_Marzin..._da_Antonio_Vivaldi..._Opera_ottava._Libro_primo_-_bpt6k320397r_(22_of_40).jpg);
[Debussy Fromont 1905, transcrição pública Mutopia](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1778).
Renderizações próprias por instrumentos virtuais, estéreo, sem
gravações musicais externas. Vivaldi parte isolada de violino nos
quatro primeiros compassos do Presto, candidato à passagem lembrada
por Paulo; Debussy quatro compassos da abertura como contraste.
[Script candidato](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-violino-piano/oficial-rust/ensaios/cubo-magico-musical/render_vivaldi_debussy.py).

**D.** Aprovação auditiva primeiro, depois gerar incidências V18 e
comparar os mesmos critérios de espaços de propriedades. Não presumir
que a hipótese de melhores eixos seja invariável; registrar mudanças
e resultados negativos. **Status:** candidatos em renderização,
nenhuma nova transdução autorizada antes de aprovação sonora.


## E14 · Revisão dos estímulos musicais (29/12, 12h08–12h10 BRT)

**R.** [Render inicial](https://github.com/paulosince/emergence/actions/runs/52548349367): Vivaldi 45 ataques, 6,96658 s, estéreo 48 kHz; Debussy 32 ataques em quatro compassos, 15,4037 s. Ambos candidatos sem nova transdução. Paulo confirmou que o motivo de Vivaldi era exatamente o que tinha em mente, mas pediu a continuação em que a mesma figura aparece em altura mais elevada; isso permite observar repetições temporais e a reutilização de relações sob mudança de altura, sem pressupor que sejam a mesma representação.

**D.** Paulo recuperou a preferência de piano em 6/12: a obra que confundira com Clair de lune era *Für Elise*, Beethoven, identificada naquela conversa pelo assobio dele. Em vez de fabricar mais uma interpretação, recuperar a prévia lenta com rubato que aprovou (“Bézier com freio”); buscar o arquivo-mestre no repositório, preservando a versão anterior. Debussy permanece candidato arquivado, não será usado sem nova decisão. Comparar Bach, Vivaldi ampliado e Beethoven. A transdução e a análise permanecem pendentes da confirmação do recorte de Vivaldi.

**R. (12h12–12h15).** Paulo confirmou novamente o MP3 de *Für Elise* com rubato. Arquivo original de 428.588 bytes recuperado da Biblioteca, transferência binária sem reprocessamento (autorização somente para transferência na máquina da Clara). SHA-256 `4b3d186f4aa9688b35acbeaf08e5bb4c2430801b48b2abff154e95c229f364cf`; blob Git `ba77dd2b745d55abd06cf16354571bd68b5770c8`. [Cópia conferida](https://github.com/paulosince/emergence/blob/5aacd08ab4bc351e540f3f0802f456aac52858a0/oficial-rust/ensaios/cubo-magico-musical/Beethoven-Fur-Elise-com-rubato.mp3). Vivaldi v2: leitura da primeira edição p.8, repetição da mesma figura uma quinta acima. Primeira tentativa de render falhou na instalação por usar Python 3.14 no runner; corrigido para 3.11 como no render inicial. Não houve teste V18 nesta fase.

## E15 · Fala humana como quarto tipo de estímulo

**P. (12h14).** Paulo propôs um minuto de fala de Anil Seth, numa homenagem ao pesquisador. A pergunta experimental é se a distribuição discriminante se modifica em fala natural (transições fonéticas, contornos prosódicos, pausas, espectro variável) comparada aos sons musicais e tons controlados. Não se presume que tal organização seja específica da fala nem que representação linguística tenha sido constituída.

**H.** Diferentes tipos de entrada podem favorecer combinações de propriedades diferentes. Comparar tempos iguais de observação, sem instalar rótulos fonêmicos ou semânticos no motor. Se o ranking variar, identificar o que é explicado pela diferença entre estímulos e o que permanece em testes controlados.

**M.** TED excluído devido à [restrição de uso](https://www.ted.com/about/our-organization/our-policies-terms/ted-com-terms-of-use) para pesquisa/IA. Alternativa identificada: [Conversation with Anil Seth, Being You – SDSN](https://www.youtube.com/watch?v=NQJCp7j8gtI), cuja descrição oficial explicita CC BY-NC-SA. [SDG Academy Library](https://sdgacademylibrary.mediaspace.kaltura.com/media/Conversation%2Bwith%2BAnil%2BSeth,%2BBeing%2BYou/1_63c0n504/123653171) e [política de conteúdo aberto](https://sdgacademy.org/faqs/). Selecionar trecho contínuo de voz de Seth, sem música ou outros falantes, marcar tempo e fonte, guardar atribuição e licença não comercial separada da licença do código. Não tratar como endosso. Nenhuma aquisição de áudio de TED.

**D (12h21 BRT).** Paulo aprovou Vivaldi ampliado e solicitou executar o cubo mágico para verificar se as conclusões persistem; Beethoven também aprovado. [Vivaldi v2](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-violino-piano/oficial-rust/ensaios/cubo-magico-musical/vivaldi-verao-presto-v2.wav): 12,1531 s, 90 ataques, segunda frase inicia 5,18658 s, elevação de sete semitons; SHA-256 2db6b58ab2d63634a5a6ec4a577371ec99103db9826a9ec773a67ebe703c1e0e. [Run de render](https://github.com/paulosince/emergence/actions/runs/52550547389).

**M prospectivo (12h21).** Reexecutar três estímulos já validados (Bach BWV565, Beethoven, Vivaldi) independentes em V18 preservada, mesma sala original, RMS máximo de 125ms a 85 dB SPL no microfone mais forte (não isola nível absoluto de cada interpretação), relógio bilateral compartilhado. Preservar incidências brutas por faixa/orelha. Mesmos seis atributos R,I,L,M,N,P, mesma regra de pares mutuamente próximos, 20 combinações e 16/32/64 bins da calibração. Avaliação comparativa por janelas completas de 250ms, primeiros 7s comuns e obra integral; dissimilaridade entre histogramas de suporte (Hellinger/Bhattacharyya) comparada a diferenças acústicas da própria entrada (espectro, cromas como proxy de altura, nível RMS, variação e ocupação temporal de envelope). Excluir janelas imediatamente adjacentes. Correlações de Spearman são novas métricas de associação, **não** equivalentes à acurácia factorial da matriz 54 tons. Em Vivaldi, contraste adicional entre barras correspondentes transpostas e não-correspondentes. Estrutura: reavaliar cobertura de máximos e ocupação geométrica proxy pelas distribuições estratificadas de 1.728 e 2.197 Ustr observacionais (cinco sementes, raio suporte 8%, raio corpo proxy 1,5%); sem inferir número absoluto em Sdom. [Script](https://github.com/paulosince/emergence/blob/efde12ae37b22e9952b5957f61e25adad8f923f0/oficial-rust/ensaios/cubo-magico-musical/cubo_musical_v18.py).

**R parcial da fala.** Transcript oficial do podcast identifica SPEAKER_00 (Sachs) e SPEAKER_01 (Seth), cujo turno 95,6–165,52s permite recorte 100–160s. O servidor de mídia do podcast negou acesso ao runner (403); nenhum áudio foi baixado. Procurar na biblioteca da própria SDG Academy uma via de aquisição autorizada, e verificar alinhamento do tempo no vídeo (duração diferente). Não atrasar a análise musical.

## E16 · Cubo musical: resultados da comparação independente (29/12, 12h33 BRT)

**R.** [Aquisição e análise, três jobs concluídos](https://github.com/paulosince/emergence/actions/runs/52551534747), [consolidação](https://github.com/paulosince/emergence/actions/runs/52553180449), [resultado completo](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-violino-piano/oficial-rust/ensaios/cubo-magico-musical/resultado-comparativo.json). V18 com hashes verificados e mesma cena; nenhum código oficial alterado. Áudio Bach 7,5 s: 10.851.996 E + 9.892.179 D = 20.744.175 incidências (**reproduziu exatamente a contagem anterior**). Beethoven 17,7917 s: 35.544.560 E + 33.152.892 D = 68.697.452. Vivaldi 12,1532 s: 25.188.045 E + 23.617.676 D = 48.805.721. Total: 138.247.348 incidências; relações observacionais nas janelas completas: 20.003.103, 69.227.478 e 49.776.912 respectivamente. Dados brutos e histogramas em artifacts 18155724725, 18156738793, 18156533734, retenção de 30 dias; resultados JSON completos persistidos. Erro RMS de adaptação 44,1→48 kHz por canal: Bach 0,000139/0,000133; Beethoven 0,000189/0,000198; Vivaldi 0,000127/0,000178, sem presumir equivalência exata.

**R eixos.** Mesmo protocolo de seis atributos R/I/L/M/N/P e mesmos bins; avaliação desta etapa é **correlação de Spearman da distância dos histogramas com diferenças acústicas (espectro e chroma, esta última proxy de altura, não identidade da nota)**, não comparação direta de acurácia da calibração factorial. 18 contrastes por tripla (2 proxies × 3 obras × 3 resoluções). Ranking por pior associação, média como desempate; 7s comuns e integral. Primeiro RIL, segundo RIP, terceiro ILN, quarto RIN, quinto RLP em ambas as janelas. 

| Espaço | Mínimo 7s | Média 7s | Mínimo integral | Média integral |
|---|---:|---:|---:|---:|
| RIL | 0.086 | 0.428 | 0.086 | 0.405 |
| RIP | -0.018 | 0.274 | -0.018 | 0.248 |
| ILN | -0.080 | 0.240 | -0.080 | 0.227 |
| RIN | -0.097 | 0.281 | -0.097 | 0.255 |
| RLP | -0.098 | 0.215 | -0.098 | 0.165 |

RIL único espaço com todas as 18 correlações positivas; média nos 7s: espectro 0,557, chroma 0,299, nível 0,508, envelope 0,391, ocupação temporal 0,278. Na análise integral: espectro 0,504, chroma 0,306, nível 0,644. RIM e RMP (candidatos na calibração) perderam robustez. Beethoven primeiros 7s: ILP primeiro, RIM segundo; integral RIL primeiro nas três obras. **Não confundir** diferença de conteúdo/tempo/timbre/fonte e não inferir causalidade exclusiva do instrumento. 

**R transposição.** Vivaldi, 4 barras originais e 4 uma quinta acima: semelhança Bhattacharyya nas barras correspondentes vs. outras barras da segunda frase (resolução 32). RIL 0,9243/0,9197, contraste +0,00456. ILP 0,9578/0,8276 (+0,13025), INP 0,9158/0,7850 (+0,13082), LNP 0,9694/0,8488 (+0,12067), RIP 0,8054/0,6909 (+0,11448). ILP contraste +0,11755 a 16 bins, +0,13933 a 64; INP +0,11556 e +0,13767. Persistência P aparece nos quatro espaços de maior contraste a 32 bins. 

**H interpretação (Clara).** RIL pode favorecer distinções acústicas; ILP/INP podem favorecer conservação de relações temporais ao mudar altura. Esta interpretação exige controle adicional (outros motivos, transposições, intérpretes, mudanças de ritmo e comparação com estímulos adversariais). Similaridade de suporte e posição de barra não demonstram reutilização causal, acesso ou entidade. Não instalar no Sdom os rótulos do observador. 

**R Ustr.** Para RIL, 1.728 pontos estratificados, raio de suporte 8% normalizado, raio corpo proxy 1,5%: 100% dos máximos em todas as obras e sementes, zero nascimentos adaptativos, cobertura mínima do domínio 99,438%, ocupação máxima 2,484%. 2.197 também cobriram 100% e domínio 99,924%, com ocupação 3,156%. RIP com 1.728: cobertura mínima 94,444%, média 99,259%, até 1 nova Ustr; RLP menor cobertura 91,667% e até 2 novas. Portanto a escolha de 1.728 no cubo analítico continua parcimoniosa, sem inferir equivalência anatômica, densidade física ou ausência de interferência real. 

**D proposta, ainda não aprovada:** RIL como candidato inicial para V21; RIP/ILP como comparação para preservação temporal em transformação de altura, RIN/ILN como contraste de recrutamento/nível. Fala humana continua em aberto: o próprio [site de Anil Seth](https://www.anilseth.com/listen/) lista a [conversa SDG Academy](https://sdgacademylibrary.mediaspace.kaltura.com/media/Conversation%2Bwith%2BAnil%2BSeth,%2BBeing%2BYou/1_63c0n504/123653171), cuja página e tag verificadas no navegador explicitam CC BY-NC 4.0. A mídia do podcast retorna 403 e o botão de download do vídeo original não completou no navegador. Paulo preferiu **não** contatar terceiros. Nenhuma mensagem externa foi enviada nem áudio de fala adquirido; não atrasou a rodada musical. 

## E17 · Hipótese de organizações simultâneas no mesmo Sdom (29/12, 12h38 BRT)

**P/H. Paulo:** em vez de escolher exatamente uma combinação de três propriedades para organizar o núcleo coclear, investigar se duas ou três organizações podem coexistir no mesmo espaço físico. Suspeita que o custo não seja necessariamente triplicado, porque algumas convergências podem ser equivalentes entre as organizações. A hipótese é registrada antes de novas análises.

**M proposta, não executada.** Distinguir coordenada espacial da organização de convergências: Sdom permanece tridimensional; as projeções RIL, RIP e ILN (três primeiras no ranking musical global) são visualizações alternativas de propriedades das mesmas incidências. ILP é comparação orientada a repetição transposta. Verificar sobreposição pelo conjunto de origens e respectivas incidências temporalmente relacionadas que compõem cada candidata, não por coordenada idêntica ou rótulo de cluster. Preservar grupos que têm participantes, temporalidade ou acesso funcional diferentes; compartilhar Ustr, caminhos e eventualmente unidades somente quando as relações constitutivas efetivamente se preservarem. Comparar número, cobertura, conflitos espaciais e custo da união de candidatas com as organizações isoladas. Não instalar clusters pré-definidos como Uints. Nenhuma alteração do motor autorizada ou realizada por esta conjectura.

**NB (pesquisa após registro da hipótese).** [Carney (1990)](https://doi.org/10.1152/jn.1990.64.2.437) manipulou relações temporais entre descargas de aferentes auditivos com espectro de magnitude fixo; algumas células do núcleo coclear anteroventral de gatos foram sensíveis à mudança e outras não. [Cao e Oertel (2010)](https://doi.org/10.1152/jn.00451.2010) mediram em camundongos diferenças de convergência, força e plasticidade de sinapses de aferentes auditivos em tipos de células do núcleo ventral. São precedentes para múltiplas formas de integração dos mesmos canais de entrada no complexo coclear, **não** evidências de eixos RIL/RIP/ILN simultâneos, nem da deduplicação de Uints. Hipótese específica de Paulo continua em aberto; proposta de teste observacional antes do motor. 

**H adicional (Paulo, 12h40 BRT):** “seria quase o equivalente a rodar o cubo mágico em três, quatro organizações diferentes no mesmo espaço, reaproveitando as Uints que 'já estão lá', apenas ligando-as a origens diferentes, tornando-as polivalentes”. Isso retoma a distinção CLEAR entre identidade da Uint e conjunto de aferências efetivamente participantes do acesso. Uma Uint compartilhada pode participar de relações distintas; não se segue que todas sejam a mesma representação. Acrescentar aferências pode alterar limiar, tempo, participantes, refratariedade e criar convergências híbridas. Testar reutilização em contraste com constituição independente: cenários A e B isolados, A+B com conjuntos íntegros e mistos/parciais, variações temporais/magnitude e estado anterior; comparar disparo, tempo, participantes, relações preservadas e novas relações, sem impor reconhecimento. A polivalência é hipótese emergente a avaliar; não obrigar a conectar novos caminhos a uma Uint existente apenas por economia. Sem alteração do motor nesta etapa.

## E18 · Bancada de polivalência, autorizada às 12h40 BRT

**D.** Paulo aprovou testar a coexistência de organizações, reutilização de Uints e polivalência (e não alterar o núcleo oficial). Dois braços complementares em GitHub Actions:

1. **Observacional:** usar exatamente as incidências V18 arquivadas dos três estímulos aprovados, sem nova transdução. Quatro mapas RIL, RIP, ILN (top três do ranking musical), ILP (transposição), mesmas seis propriedades, relações dirigidas e 32 bins. Campos pooled das janelas ativas de 250ms, suavização sigma 1 e watershed de máximos; quantis 0,60/0,75/0,90 como sensibilidade analítica. Medir cobertura de cada observação dirigida idêntica em 0–4 mapas; interseção/Jaccard de conjuntos de observações entre clusters, origem auditiva com identidade de ouvido, coatividade em bins absolutos de 1ms. Coatividade não é integração. União hipotética por vínculos completos, sem fundir dois candidatos do mesmo mapa, critérios Jaccard 1,00, 0,95, 0,90, 0,80, 0,70 e 0,50. Somente 1,00 é equivalência exata de observações neste recorte, nunca garantia de equivalência funcional. Não sobrepor coordenadas dos eixos analíticos como se fossem coordenadas físicas de Sdom; custos/posição de Ustr físicos requerem modelo adicional.
2. **Componente Rust Uint:** fonte integral intacta, blob e3ca7e5e4e11f679d7d0b741fd5a544c6264cfad. Contrastar duas unidades isoladas e compartilhamento forçado de uma unidade somente para medir efeitos, não como regra de constituição. Grupos de três origens com zero, uma e duas origens comuns; todas as combinações de subconjuntos; atrasos 0, 0,5, 1, 2, 3ms; magnitudes instrumentais iguais (1) e alternantes (1/2); limiar >2, duração 1ms, refratariedade 2ms. Comparar também apresentações íntegras sucessivas A e B. Comparar instantes de disparo e IDs de aferências consumidas, não apenas número de disparos; contabilizar acessos preservados, perdidos e adicionais mistos, sem declarar erro sem referente. Valores instrumentais não são parâmetros neurobiológicos nem do núcleo definitivo. Sem instalar classificadores, sem modificar código oficial.

[Scripts da bancada](https://github.com/paulosince/emergence/tree/auditoria/cubo-multiplo-polivalencia/oficial-rust/ensaios/cubo-polivalencia).

## E19 · Fala científica licenciada de Claudia D. Vargas

**P/D (Paulo, 12h42–12h43).** Necessário testar voz humana mesmo se Anil Seth não estiver acessível; buscar outro cientista, podcast aberto ou Wikimedia. Identificamos gravação do CEPID NeuroMat no [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Learning_(and_compressing)_stochastic_sequences_of_events_by_the_brain.webm), *Learning (and compressing) stochastic sequences of events by the brain*, Claudia D. Vargas, ICMNS 2022, licença explícita CC BY-SA 4.0, com atribuição CEPID NeuroMat. Paulo aprovou a escolha e celebrou a representação de uma mulher cientista. Preparar candidato de 60s (2:00–3:00 da palestra, não abertura/encerramento), conferir presença de fala única e ausência de música antes da transdução. Primeira tentativa de recorte remoto deu 429 em requisições de faixa; nova aquisição única do arquivo acadêmico original (não publicar o vídeo) e recorte somente da fala. [Branch e licença](https://github.com/paulosince/emergence/tree/auditoria/cubo-magico-voz-neuromat/oficial-rust/ensaios/cubo-magico-musical).

**R (12h46).** [Render de fala](https://github.com/paulosince/emergence/actions/runs/52555776494) concluído: 60,000s, áudio nativamente mono 44.100 Hz da gravação de Claudia D. Vargas, sem alteração de timbre ou ritmo. SHA-256 do recorte PCM 8c5c4a1454bc638e10b67ba5c9573c23a0645f48856d264c7f99c8671f8f6650, fonte original 952d39f300e0a5198b3b4831cf79809f3e343a5d6dafacc2b1208881b4338ede. [Arquivo](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-voz-neuromat/oficial-rust/ensaios/cubo-magico-musical/claudia-vargas-neuromat-60s.wav). Aguardando confirmação auditiva. Não artificializar estéreo; documentar mapeamento de mono aos alto-falantes para comparação e separar efeito da geometria de fonte se rodar fonte única.
**R parcial E18:** [run polivalência](https://github.com/paulosince/emergence/actions/runs/52555967136) iniciado com quatro jobs independentes (três obras e Uint Rust), sem alterações na V18 ou no core Rust.

## E20 · Resultado da bancada de quatro organizações e Uint compartilhada (29/12, 12h50 BRT)

**R.** Todos os quatro jobs concluíram [run observacional e Uint](https://github.com/paulosince/emergence/actions/runs/52555967136); [consolidação](https://github.com/paulosince/emergence/actions/runs/52556444912) preservou os resultados por obra, [sumário](https://github.com/paulosince/emergence/blob/auditoria/cubo-multiplo-polivalencia/oficial-rust/ensaios/cubo-polivalencia/resumo-polivalencia.json), e [rastros instrumentais da Uint](https://github.com/paulosince/emergence/blob/auditoria/cubo-multiplo-polivalencia/oficial-rust/ensaios/cubo-polivalencia/casos-uint.tsv). Nenhum código do motor alterado. A contagem de linhas dirigidas das janelas completas foi exatamente a do ensaio musical anterior em cada obra. 

**R observacional, quantil 0,75.** Conjuntos de observações de pares, não disparos Uints. 

| Obra | Relações nas janelas ativas | Em todos os quatro mapas | Em ao menos um | Clusters isolados RIL/RIP/ILN/ILP | União com Jaccard=1,0 | União Jaccard≥0,80 | União Jaccard≥0,50 |
|---|---:|---:|---:|---|---:|---:|---:|
| bach | 20003093 | 93.22% | 98.67% | 8/16/6/14 | 44 | 44 | 39 |
| beethoven | 69227469 | 92.19% | 98.88% | 9/14/3/11 | 37 | 35 | 33 |
| vivaldi | 49776891 | 92.46% | 98.95% | 8/18/4/14 | 44 | 44 | 41 |

Nos quantis 0,60/0,75/0,90, nenhum par de clusters tem conjunto de observações exatamente idêntico; em toda análise também não houve fusão analítica no limiar ≥0,90. A cobertura compartilhada diminui conforme o quantil (mais seletivo); portanto não se deve transformar o número de regiões em número de Uints. As seis relações entre os mapas (Jaccard de cobertura) variam aproximadamente de 0,951 a 0,983 no quantil 0,75. 

**Exemplo concreto:** Beethoven RIL cluster 1 vs ILN cluster 1: 25.188.352 observações dirigidas comuns, Jaccard de observações 0,756157; Jaccard das origens (identidade banda, ponto, ouvido) 0,994482; 34.097/34.220 origens, apenas 156 adicionais em ILN em relação a RIL; coatividade nas janelas absolutas de 1ms Jaccard 0,976200. Isso é evidência de amplo reaproveitamento potencial de origens/percursos, não de identidade de acesso. A elevada coatividade pode inclusive aumentar o risco de mistura se conexões forem fundidas sem regra causal. Beethoven ILN vs ILP melhor par Jaccard de observações 0,803974; Vivaldi ILN vs ILP 0,773567; Bach comparável 0,662387. 

**R Uint (parâmetros estritamente instrumentais).** Das 1.120 configurações de subconjuntos, 857 apresentaram traço exato compartilhada vs. duas isoladas (inclusive configurações sem disparo), 263 divergiram. Dos 568 acessos isolados, 389 foram preservados exatamente, 179 perdidos; 207 acessos adicionais mistos, 207 configurações com mistos, 157 com perda. Entre 30 pares de apresentações íntegras sequenciais, 10 preservaram traço exato, 20 tiveram perda, 6 acessos mistos adicionais. A contagem é condicional à grade experimental e não estima taxa de sucesso real de Sdom. Exemplo com origens 0,1,2 (ABC) e 3,4,5 (DEF), limiar estrito >2 e magnitudes 1: ABD não dispara em nenhuma Uint isolada, mas a Uint compartilhada dispara consumindo ABD. Com grupos disjuntos simultâneos e magnitudes 1, 24/64 configurações coincidem e 40/64 geram um disparo misto adicional; com separação 3ms (1ms de duração, 2ms de refratariedade), 64/64 coincidem. 

**C.** Polivalência pode preservar relações conforme os tempos e participantes, mas não é consequência automática de compartilhar origem ou de alta semelhança de projeções. A hipótese de Paulo tem suporte observacional forte quanto ao reaproveitamento de origens, mas não está confirmada como redução do número de Uints; não houve equivalência exata de clusters e a fusão forçada sob regras instrumentais pode alterar comportamento constitutivo. Uma organização de campo dominante e distintas convergências complementares, com reutilização condicionada à efetiva acessibilidade das relações, deve ser comparada com múltiplas organizações independentes sem instalar rótulos ou perseguir economia como meta. Próximo passo: incluir fala após aprovação da audição e estudar regras locais de constituição/retrodicção — nenhuma nova regra foi incorporada ao motor.


### E21 — 29/12/2026, 12h59 BRT | Estímulo de fala aprovado

**P.** A seleção dos eixos e a hipótese de compartilhamento de origens se mantêm quando o referente acústico é fala, e não música? Paulo pediu um minuto de voz humana de origem legítima. O recorte de Claudia D. Vargas (CEPID NeuroMat), 2:00–3:00 da palestra licenciada CC BY-SA 4.0, foi confirmado por Paulo às 12h59: “Tá perfeito!”.

**M.** Áudio aprovado SHA-256 `8c5c4a1454bc638e10b67ba5c9573c23a0645f48856d264c7f99c8671f8f6650`; cronologia contínua de 60 s. Mesmo motor V18, mesma cena e calibragem dos ensaios musicais E16, mesma grade de seis propriedades e vinte triplas, 16/32/64 células por eixo, mesmas medidas de contraste acústico nas janelas completas e nos primeiros 7 s. A entrada original mono será decodificada a dois canais para manter a montagem de dois alto-falantes; não equivale a uma voz emitida por uma única fonte física. Chroma em fala é apenas proxy acústico, não medida de identidade fonêmica. Nenhuma regra de constituição alterada; nenhuma classificação imposta ao motor. Comparar os rankings, cobertura Ustr e sobreposição dos mapas após conclusão.

**Execução.** GitHub Actions, [workflow de fala](https://github.com/paulosince/emergence/blob/auditoria/cubo-magico-voz-neuromat/.github/workflows/cubo-voz-v18.yml), commit `12456dad2696421b6ac523752cb6909f64650e88`. Análise observacional, não rodada oficial V21. Resultados pendentes.

**13h10 BRT — controle de execução:** o commit inicial não retornou run após dez minutos. Reacionado por commit `8c992b6dcc75470ab869c593a92d0da4792a4d52`, sem filtro de caminhos, com grupo de concorrência e proteção contra recursão de bot. O script do ensaio e o motor permanecem inalterados. Aguardando confirmação de início pelo GitHub.

**13h11 BRT — correção da observação de infraestrutura:** a consulta de runs sem filtro de evento não retornou o run, mas com `event:push` confirmou-se que o original já estava em execução. Run [52558515030](https://github.com/paulosince/emergence/actions/runs/52558515030) terminou transdução e vinte projeções sem falhas; 72.234.072 incidências no ouvido esquerdo, 61.068.392 no direito, total 133.302.464; 126.444.113 observações dirigidas nas janelas completas. Pico RSS 9.886.964 KiB. [Artefato 18159594204](https://github.com/paulosince/emergence/actions/runs/52558515030/artifacts/18159594204) íntegro, 1.478.931.210 bytes, SHA256 do ZIP `8ea88cc1d55c50ab8b756f7c2647b514a6c6ababf91fafcc6de5d91fd3fa4636`. Somente publicação do JSON falhou por non-fast-forward, em razão do novo commit. O run secundário 52560665269 foi acionado desnecessariamente devido à consulta incompleta; conferir como replicação, não misturar contagens. Para evitar repetir a transdução, a sobreposição utiliza o artefato original, branch `auditoria/cubo-polivalencia-voz`, commit `22257d2b15d2737eed2edb6321468c22dc0e5bf5`. Script E20 preservado salvo caminho/nome do estímulo e run-fonte. Resultados comparativos pendentes.


### E22 — 29/12/2026, 13h16 BRT | A fala e a complementaridade dos mapas

**P.** A vantagem de combinar projeções se mantém em fala? A combinação dos quatro mapas sobrepostos supera um único mapa? Medimos primeiro cobertura observacional de regiões densas e contraste acústico; não é ainda um teste de constituição, acesso ou reconhecimento.

**Proveniência.** Run [52560873049](https://github.com/paulosince/emergence/actions/runs/52560873049) concluiu com sucesso e recuperou o artefato original do run 52558515030. Resultados versionados: [eixos](https://github.com/paulosince/emergence/blob/auditoria/cubo-polivalencia-voz/oficial-rust/ensaios/cubo-polivalencia/resultado-eixos-voz.json) e [sobreposição](https://github.com/paulosince/emergence/blob/auditoria/cubo-polivalencia-voz/oficial-rust/ensaios/cubo-polivalencia/resultado-voz.json). O motor V18 mantém os cinco blobs exatos do E16; áudio 60 s, 2.880.000 amostras a 48kHz, erro de conversão RMS e máximo zero em relação à referência deste próprio ensaio. 133.302.464 incidências, 86.378.397 âncoras, 126.444.113 observações dirigidas em 240 janelas completas de 250 ms, 215 ativas; a reconstrução independente da sobreposição confirmou 126.444.113 e 126.391.395 nas ativas. O total do corpus musical e fala agora é 271.549.812 incidências (não observações pareadas). A igualdade exata da expressão de cardinalidade por janela com a formulação anterior foi verificada nas quatro primeiras janelas de cada uma das 20 triplas.

**R — eixos.** Ranking maximin de espectro e chroma nas três resoluções (16/32/64) para fala isolada nos primeiros 7 s: RIN mínimo 0,22569; ILN 0,21810; RIL 0,21258 e média 0,36744. Integral: ILM min 0,08742; IMN 0,04668; ILN 0,03377; RIL min −0,01037 (chroma na resolução 16) e média 0,29240. Na comparação conjunta de órgão, piano, violino e voz (24 valores de espectro/chroma, ponderação por estímulo/resolução, não por número de janelas), RIL continua primeiro tanto no comum de 7 s (min 0,08558, média 0,41299) quanto no integral (min −0,01037, média 0,37664); RIP segundo, ILN terceiro. O RIL integral perde a propriedade “todas as correlações positivas” com a inclusão da fala. Chroma é um proxy musical fraco para fala; não é identidade fonêmica. Na resolução 32 e trecho integral, para espectro RIN 0,54788, RLN 0,54707, RIL 0,53879; para nível RLN 0,54104, RIN 0,51229, RIL 0,50768; para envelope ILN 0,35445 e ILP 0,34179; ocupação temporal ILN 0,42448, ILP 0,34900. Associações, não acurácia de identificação ou causalidade.

**R — cobertura dos campos densos no quantil 0,75.** Mesma relação dirigida pode pertencer a diferentes mapas; união conta cada observação uma vez.

| Estímulo | RIL isolado | Melhor isolado | Todos os quatro (interseção) | União | Ganho sobre RIL | Ganho sobre melhor isolado |
|---|---:|---:|---:|---:|---:|---:|
| Órgão | 96,17% | 96,83% | 93,22% | 98,67% | +2,50 pp | +1,84 pp |
| Piano | 95,14% | 96,72% | 92,19% | 98,88% | +3,73 pp | +2,16 pp |
| Violino | 94,77% | 96,94% | 92,46% | 98,95% | +4,18 pp | +2,01 pp |
| Fala | 90,39% | 95,61% (RIP) | 84,30% | 98,06% | +7,67 pp | +2,45 pp |

Na fala, 41 clusters no total (15 RIL/10 RIP/7 ILN/9 ILP), nenhum par exatamente equivalente em nenhum quantil; nenhum agrupamento sequer em Jaccard ≥0,8; 38 candidatos na união hipotética ≥0,5. ILN vs ILP cluster 1: Jaccard origens 99,2751% (37.968/38.179 origens; 244 novas em ILP), Jaccard observações 69,4741%, 40.929.918 observações compartilhadas e coatividade de 94,6051% em bin de 1ms. RIL vs RIP outro par tem 98,9053% de origens e 75,1819% de observações. A ampla origem compartilhada não autoriza fundir Uints.

**R — Ustr.** 1.728 Ustr estratificadas com cinco sementes, raio normalizado de suporte 0,08: cobertura de 100% dos máximos nos quatro mapas, nenhum nascimento adicional no proxy; domínio 99,44–99,65%, ocupação proxy 2,33–2,48%. Com 2.197, domínio 99,92–99,96%, ocupação 3,00–3,16%; também 100% dos máximos. Não são números anatômicos nem demonstram ausência de interferência física ou dinâmica de constituição.

**C.** A fala apoia complementaridade dos espaços e a oportunidade de reaproveitamento de origens, e apresenta o maior ganho de cobertura analítica entre os quatro estímulos (inclusive comparado ao melhor mapa isolado). Contudo a união de conjuntos aumenta cobertura mecanicamente; ganhos em discriminação, invariância e custo precisam de testes comparativos com orçamento equiparado e dados fora da amostra. O RIL é candidato de referência, não vencedor absoluto de todas as propriedades. A voz é um único trecho mono replicado em ambas as fontes da cena; variedade de locutores, fonemas, ruído, controle de fonte e repetição requerem estudo posterior. Próxima hipótese: RIL sozinho versus RIL+ILP e quatro mapas; medir discriminação, retenção de relações nas variações, interferências e carga estrutural, sem instalar rótulos no motor. Nenhuma conclusão de reconhecimento de fala, constituição de entidade ou V21 oficial.


### E23 — 29/12/2026, 13h30 BRT | Da discriminação acústica à linguagem

**Hipótese prospectiva de Paulo (formulação original, antes de eventual busca bibliográfica):**

> Se a organização das representações consegue identificar as notas e consegue identificar os timbres e deixa a duração e a intensidade como propriedades, ele vai conseguir posteriormente identificar (É uma hipótese minha) os fonemas.
>
> E somando previsão do campo representacional, deve “prever” (como GPTs fazem, **em certa medida**) uma palavra. A próxima, e por aí vai.
>
> Ao relacionar palavras a outras representações “grounded”, a expectativa é de aprendizado de linguagem

**Encadeamento proposto, ainda não demonstrado:** diferenciação de propriedades acústicas e constituição de relações auditivas → generalização fonêmica entre realizações → constituição de relações temporais de sequências fonêmicas e palavras → preparação de campos representacionais e eventual acesso endógeno antecipatório → relação das estruturas sonoras com representações ancoradas em outros referentes e aprendizado de linguagem. A analogia com GPT é limitada à antecipação contextual de continuidades; não pressupõe equivalência entre previsão estatística de tokens e acesso efetivo ou grounding na CLEAR. O EMERGENCE não deve instalar rótulos fonêmicos, léxico, palavras ou um preditor externo no Sdom para obter o resultado. O observador pode usar anotações independentes como teste, não como alvo de constituição. A V21 é uma etapa de verificação de constituição e reutilização perante o referente, não demonstração de linguagem.

**Cuidado metodológico:** testar quais propriedades podem variar sem mudança de identidade e quais tornam-se discriminantes em outros contextos; não fixar universalmente uma propriedade como não discriminante. Contrastar falantes, velocidades, intensidade, contexto, coarticulação, sequências novas e recorrentes. Distinguir preparação sub-limiar, acesso endógeno antes de evidência transdutiva, reconhecimento efetivo diante de referente e ancoragem relacional ulterior. Não interpretar cobertura observacional de mapas como reconhecimento fonêmico. Resultados prévios E16–E22 apoiam complementaridade de medidas, não esta cadeia completa.

**Consulta posterior ao registro da hipótese (29/12, 13h31 BRT).**

- Saffran, Aslin & Newport (1996), [Science, DOI 10.1126/science.274.5294.1926](https://pubmed.ncbi.nlm.nih.gov/8943209/): bebês de oito meses segmentaram fala artificial usando relações estatísticas entre sons adjacentes depois de breve exposição. Saffran et al. (1999), [Cognition, PMID 10193055](https://pubmed.ncbi.nlm.nih.gov/10193055/): bebês de oito meses e adultos segmentaram sequências não linguísticas de tons, com desempenho semelhante a sequências silábicas. Precedente fenomenológico diretamente pertinente ao uso da música como bancada, não demonstra que reconhecer notas seja condição suficiente para reconhecer fonemas.
- [Differences in cue weights for speech perception are correlated for individuals within and across contrasts (2018)](https://pubmed.ncbi.nlm.nih.gov/30424660/): contrastes mínimos com duas dimensões manipuladas mostram múltiplas pistas acústicas e pesos distintos. [Individual differences in cue weights are stable across time: the case of Japanese stop lengths (2012)](https://pubmed.ncbi.nlm.nih.gov/23231125/): duração absoluta e relativa diferenciam geminação; duração pode ser discriminante fonológica, não apenas propriedade acessória. [Adjustment of cue weighting in speech by speakers and listeners (2022)](https://pubmed.ncbi.nlm.nih.gov/35232077/): em tons lexicais mandarins sussurrados, amplitude e duração forneceram pistas na ausência de F0. Isso exige que as propriedades possam adquirir funções discriminantes conforme as relações constituídas; não refuta a separação música/identidade.
- [A hierarchy of linguistic predictions during natural language comprehension (2022)](https://pubmed.ncbi.nlm.nih.gov/35921434/): gravações cerebrais durante audiolivros relacionadas a previsões de GPT-2 indicam assinaturas distintas de previsão semântica, sintática e fonêmica; previsão de palavra informa previsão fonêmica. Compatível com a analogia restrita proposta antes da busca, sem demonstrar que mecanismos de GPT e CLEAR sejam equivalentes ou que tenha havido acesso endógeno no sentido da CLEAR. [Large-scale replication study (2018)](https://pubmed.ncbi.nlm.nih.gov/29631695/): em nove laboratórios (N=334), replicação do efeito no substantivo, mas não no artigo precedente; evidência contra generalizar antecipação fonológica específica como universal. [Parallel processing in speech perception (2022)](https://pmc.ncbi.nlm.nih.gov/articles/PMC8830882/): MEG de fala narrativa sugere modelos paralelos de contexto sublexical, lexical e sentencial; não corresponde literalmente aos eixos do cubo mágico.
- Smith & Yu (2008), [Cognition, DOI 10.1016/j.cognition.2007.06.010](https://pubmed.ncbi.nlm.nih.gov/17692305/): bebês de 12 e 14 meses aprenderam relações palavra–referente a partir de múltiplos episódios com ambiguidade individual. Precedente fenomenológico para relacionar sons a referentes, sem estabelecer a tríade CLEAR nem aprendizado de toda a linguagem.

**Classificação:** suporte fenomenológico parcial às etapas e à analogia preditiva, com ressalva empiricamente documentada sobre duração/amplitude e limites da predição da forma fonológica. A proposição propriamente nova, de que essas capacidades emergem das mesmas regras locais e representações constituídas no EMERGENCE, segue **não testada**. Não alterar o motor nem instalar reconhecimento fonêmico ou lexical como solução.

**13h33 BRT — revisão explícita de Paulo após a evidência sobre duração em japonês:** “E isso mostra que tive viés ao ‘rebaixar’ duração e magnitude a ‘propriedades’; Talvez, de fato, os cubos sobrepostos sejam a melhor escolha”. Consequência: não estipular hierarquia fixa de propriedades discriminantes versus acessórias; a capacidade discriminativa depende do referente, das relações constituídas e do contexto, não de uma categoria intrínseca atribuída de antemão a um eixo. Duração e magnitude (distinguir intensidade acústica e magnitude de incidência) precisam permanecer disponíveis para eventual discriminação. Essa revisão fortalece a candidatura da sobreposição, não decide sua superioridade efetiva. RIL isolado continua controle de referência; testar ganho, custo e interferência antes de congelar V21.


### E24 — 29/12/2026, 13h37 BRT | Auditoria das regras de constituição antes da V21

**P.** Paulo perguntou se as regras de criação e organização espacial de Uints e crescimento/conexão de Upros estão inteiramente estabelecidas. Conferência documental, sem execução nem alteração de código. Fontes: [S-01–S-74 e emendas](../docs/settings-fontes.md), [contrato Uint](../auditoria/UINT-CONTRATO-DE-FRONTEIRA.md), [T24–T30](../auditoria/revisao/criterios.md#t24-a-t30), [constituição](../auditoria/revisao/experimentos.md#1-constituição), [core Rust oficial](backend/core/README.md), [portagem](../organizacao/rust/equivalencia/README.md), [R11–R19](https://github.com/paulosince/emergence/blob/auditoria/checklist-rust-20261229/oficial-rust/CHECKLIST-CONTINUIDADE.md), [ramo descartado de 26/12](https://github.com/paulosince/emergence/blob/discarded/motor-sdom-madrugada-2026-12-26/LEIA-DESCARTADO.md). Não tratar os ensaios do ramo descartado como resultados; preservar somente decisões de 25/12 explicitamente mantidas. As unidades de 100 pm/1 ns dos documentos S antigos devem ser reconciliadas com 1 pm/1 fs do novo universo, conservando grandezas, não números brutos.

| Frente | Definido/reutilizável | Pendente antes de integrar |
|---|---|---|
| Uint: operação interna | Soma independente por duração, expiração, ultrapassagem estrita, consumo e refratariedade; referência Rust isolada e adaptação ao relógio do universo aprovadas nos escopos instrumentais | Contrato de magnitude integrado, auditoria numérica, contribuição real de Upros e traço de participantes |
| Uint: nascimento | S-50–S-55: nascer sob demanda na região de integração, Ustr sorteada entre elegíveis, sem Uint representacional pré-semeada; 15 µm (S-68). E21–E23: quatro projeções candidatas, RIL controle; Ustr inicial estratificada proxy | Resolver S-51/S-52/S-72 (posição coincide com corpo Ustr de 8 µm e a Uint não pode sobrepor); delimitar região de integração/marcadores e mapear projeções para efeitos locais, sem usar centros dos clusters do observador como pontos de nascimento. Resolver S-50/S-53/S-55: ligação parcial permanece, mas falta precedência no caso sem disparo confirmado ao vencer prazo. |
| Ustr | S-36–S-37, S-58–S-64: sinal 60 µm/s, dispersão à rede representacional, vínculos explícitos por sobreposição estrita de território de 50 µm; rede inicial fornecida, expansão e plasticidade previstas | Critério local de expansão, plasticidade da rede, alcance/influência e mecânica de seleção sem oráculo, conversão exata para mundo oficial; 1.728 Ustr em cubo normalizado é medida observacional, não escala física já autorizada. |
| Upro: crescimento | S-03–S-16: janela 100 ms nos disparos de origem; velocidade basal 0,8 µm/min e teto 58 µm/h, relógio de procura separado e marca 24h; tempo de exploração 60 min, contato 1 min; distância inferida pelo tempo de ida/volta na rede Ustr. S-38–S-42: filopódios 3 µm, direção sorteada, 5–10 min, 1–6 tentativas por exploração. S-69–S-71: 0,8 µm na origem, divisão de área em filhos iguais até piso 0,2 µm; condução S-74 0,37 m/s. Portagem T04 V20.4 em 14 casos, escopo histórico. | Formalizar nascimento/ramo provisório sem destino predefinido, concorrência por volume, regra de desvio após encostar; preservar as decisões de 25/12 (avaliar aceite antes de desviar de Uint; tubo reto entre Ustrs; desempate maior comprimento, sinal mais antigo, sorteio com semente). Não importar fuga persistente de obstáculo do ramo descartado. T25/T26/T28. |
| Aceite e plasticidade | S-43–S-49: aceite binário, janela 100 ms, estabilidade inicial de 0,1–0,5 com exponencial normalizada τ33ms; confiança inicial 0,1; repetição antes do aceite não muda nada, usar primeira marca do grupo. S-56–S-57, S-66: autapse permitida, ramos mesma origem não se ligam em revezamento, contato/tangência permite avaliar, não cria vínculo automaticamente. S-19–35: consolidação confiança×estabilidade, classes/curvas/limites de calibração. | Resolver casos de aceitação nos limites, revezamento Upro↔Upro, confiança por confirmação/contradição e aritmética inteira das curvas sem erro de decisão, poda e destino de incidências em trânsito; verificar T29/T30/T52–56. |

**C.** Muitos mecanismos estão decididos com valores registrados. A escolha do campo inicial de projeções e suporte Ustr está bem informada por E01–E23, mas ainda não há regra executável do nascimento/reutilização de Uint que preserve localidade ao sobrepor mapas. O core oficial não incorpora Upro, Ustr, Utrd, PCRT, crescimento, ocupação ou agenda completa. Não reabrir decisões fechadas ou usar a constituição descartada; atacar as pendências explícitas, depois integrar a cadeia em Rust, auditar e congelar antes de P01–P06. O índice T continua 24/70; as 29 funções de teste não validam a cadeia inteira.


**Adendo de verificação E22 — 29/12/2026, 13h41 BRT.** O run secundário [52560665269](https://github.com/paulosince/emergence/actions/runs/52560665269) concluiu com sucesso. Comparados os relatórios JSON de primeira execução (blob `91b7b1ffe285edd1a00a97461e80fa3c24d68f95`) e secundária (blob `e74801b387ac338ec04acf2b289692cd0900782c`): hash de estímulo, cinco blobs V18, contagens por ouvido (inclusive contadores auxiliares), âncoras, total de observações e janelas, erros de conversão e resultados Ustr **idênticos**. Os relatórios NÃO são idênticos bit a bit: 270 valores do bloco de correlações diferem no máximo 4,7993×10⁻⁸; dez valores na série acústica diferem no máximo 1,4211×10⁻¹⁴. Ordenamentos maximin de todas as vinte triplas (7 s/integral) e cobertura Ustr idênticos. As diferenças estão exclusivamente nos cálculos de ponto flutuante do observador registrados nos JSON, não em contagens nem na decisão de uma Uint; não mudam a conclusão publicada. A comparação não estabelece identidade de todos os eventos brutos, pois não comparou seus hashes por faixa. Nenhuma terceira execução necessária. O resultado E22 permanece baseado exclusivamente no primeiro artefato e na reconstrução independente de sua sobreposição.


### E25 — 29/12/2026, 14h05–14h07 BRT | Decisões e auditoria arquitetural

**Decisão de Paulo:** “E seguimos o que estamos fazendo agora, com os cubos sobrepostos e a distribuição aleatória das Ustrs, com expansão da malha astrocitária quando necessário.” Candidato RIL/RIP/ILN/ILP; RIL isolado como comparação. Isto confirma a direção geral, não define pela análise do observador as posições, conteúdo das Uints, número absoluto de Ustr ou destinos. Ver [auditoria de pendências V21](AUDITORIA-PENDENCIAS-V21.md), commit 3139c752cf778596bc81f3f927c0b921319b6dd9: oito frentes de decisões, árvore efetivamente exportada no core, avaliação float/int, réguas/escalas e fronteira PCRT versus dinâmica de acesso, mais proposta arquitetural explicitamente ainda não aprovada. Constatado: `medidas.rs` possui conversões inteiras com restos e capacidade verificada; não decide refinamento sob demanda nem taxas/resíduos; `geometria.rs` replica conversão mm→pm; integração tem aritmética inteira instrumentada, não existe módulo central de fronteiras numéricas; PCRT separado da dinâmica de acesso não existe operacionalmente no core; falta agenda causal e transdução. Inspeção documental, não execução.

**Orientação posterior:** Paulo pediu que Clara identifique apenas decisões que dependem dele e comece as perguntas; **implementar depois de fecharmos**. Início da rodada: P01 — uma convergência com regiões favoráveis distintas em mapas sobrepostos deve ter oportunidade de constituição/reutilização em ambas as regiões, mediada pelas Ustr locais, ou procurar uma região física única determinada pela combinação dos mapas? A primeira é proposta, ainda pendente. Importante: as propriedades de projeção da análise E16/E22 precisam de uma definição local e causal; correspondência por vizinho temporal mútuo, agrupamento retrospectivo e janelas do observador não são automaticamente mecanismos do motor. Fechar isso antes de converter cubos em regras. Não iniciar implementação enquanto decisões constitutivas necessárias estiverem em discussão.

**14h11 BRT — P01, decisão de Paulo:** “Eu penso que se o RIL Sugere uma convergência, mas o ILN sugere outra, acaba que são duas uints e não uma só”. Convergências efetivamente distintas não são fundidas só porque as projeções coexistem fisicamente ou compartilham origens. Interpretação operacional: duas oportunidades de constituir/reutilizar Uints distintas, sujeitas aos mesmos critérios locais; não é autorização para pré-criar uma Uint por cluster, nem resolve por si só como a região causal é formada. A identidade de convergências e sua realização local ainda exigem definição, sem rótulos do observador. P02 perguntado: nascimento junto à Ustr em volume livre mais próximo dentro da região de convergência, sem direção privilegiada (não no centro de seu corpo). Aguarda decisão.

**14h14 BRT — P02 fechado:** Paulo respondeu “Sim” à proposta de a Uint nascer junto à Ustr mediadora, no volume livre mais próximo dentro da região de convergência, sem direção privilegiada; centros não coincidem e corpos não se sobrepõem. Isso reconcilia S-51/S-52/S-72; falta contrato discreto de distância, volume e desempate entre locais igualmente admissíveis, não escolher direções por conveniência de processamento. P03 perguntado: Uma Uint acessada por A+B+C recebe tentativa de D numa nova convergência A+B+D; se D satisfaz o aceite temporal, permitir vínculo com a existente sujeito à confirmação/contradição, sem pressupor identidade do conteúdo entre as duas convergências, ou criar outra Uint? Aguarda decisão.

**14h24 BRT — P03, decisão de Paulo:** “Generalização é um processo posterior. Se a convergência nova identificada é ABD sem C, não dá pra usar a Uint de ABC”. Não fundir as convergências ABC e ABD como uma só Uint simplesmente pela partilha de A e B ou pela aceitação temporal isolada de D; a convergência nova identificada deve passar por constituição própria. Generalização é posterior, não uma regra de fusão/inclusão a priori. Isso **retifica a proposta do assistente** de permitir D na Uint de ABC no exemplo; não exclui autapses, plasticidade ou regras aprovadas de aceite fora desse exemplo. A identificação causal/local de um novo grupo segue por formalizar, sem usar rótulos ABC no motor. P04 perguntado: expansão da Ustr se falta mediadora na região, estendendo o gatilho a caso em que há Ustr próxima mas nenhuma pode criar a Uint por indisponibilidade de volume livre, quando ainda houver espaço para expansão. Aguarda decisão.

**14h26 BRT — P04:** Paulo distinguiu capacidade de atendimento da Ustr de volume físico disponível; Clara esclareceu tratar-se exclusivamente de volume suficiente para uma Uint de 15 µm, sem propor limite de Uints por Ustr. Paulo: “Se não tem espaço, não tem jeito, tem que ir pra onde tem”. Portanto procurar volume disponível próximo, expandir a malha Ustr quando necessário para mediá-lo; sem sobreposição de corpos, sem limite artificial de atendimentos, sem inventar espaço. O alcance efetivo e escolha local de direção/posição ainda dependem do contrato físico vigente. P05 perguntado: contornar obstáculo quando toque não permite aceite e retomar direção indicada pelas Ustrs quando houver passagem livre; não manter direção de fuga indefinidamente. Aguarda resposta.

**14h28 BRT — correção de Paulo sobre P04:** “Detalhe que há, sim, distância e quantidade de Uint por Ustr. Esses números devem vir do método, pesquisando substrato NB”. Corrige formulação anterior de Clara, que não deveria ter inferido ausência de limite funcional da rejeição de limites arbitrários. Distinguir espaço livre físico, raio/alcance da Ustr e capacidade de atender Uints; a criação pode depender dos três. 

**Investigação NB (após a correção).** [Bushong et al. 2002](https://pmc.ncbi.nlm.nih.gov/articles/PMC6757596/) — territórios anatômicos individualizados em CA1; volume 65.900 µm³, d equivalente ~50 µm já adotado em S-62. [Halassa et al. 2007](https://pmc.ncbi.nlm.nih.gov/articles/PMC6672436/), integral, figuras 1–3: córtex de camundongos 6–12 semanas; 4 somas neuronais em média por astrócito e máximo 8 na amostra, critério de contato ≥50% da superfície do soma. 300–600 segmentos dendríticos estimados não equivalem a somas nem a Uints. [Refaeli et al. 2021](https://doi.org/10.1002/glia.24044), resumo e trechos: CLARITY >30 mil astrócitos, quase 14 somas piramidais por domínio CA1 e 5 na amígdala; número varia com posição e região. [Valderrama-Canales et al. 1993](https://pubmed.ncbi.nlm.nih.gov/8265113/), resumo: morfologia/distribuição e relação glia-neurônios variam nas três subdivisões do núcleo coclear de rato; não fornece contagem por unidade no resumo disponível. [Neuron–astrocyte interactions in the medial nucleus of the trapezoid body, 2010](https://pmc.ncbi.nlm.nih.gov/articles/PMC2888059/), trechos: bloquear sinalização de cálcio de um astrócito reduziu ocorrência de correntes lentas em neurônios principais na faixa de 20–50 µm (1/6 versus 4/6 acima de 50 µm), evidência de interação local em núcleo auditivo, não limite anatômico universal nem medida de capacidade de neurogênese. [Yao et al. 2023](https://www.nature.com/articles/s41586-023-06812-z): subtipo Astro-NT 5217 enriquecido inclusive VCO/DCO; composição celular não equivale a capacidade funcional por astrócito. Não foi encontrada medição direta de número de somas por astrócito do núcleo coclear que permita fixar um máximo específico.

**Proposta de calibração (não aprovação):** preservar diâmetro de território 50 µm (raio 25 µm como alcance de criação), adotar 8 Uints por Ustr como referência experimental conservadora baseada no máximo cortical observado de somas envolvidas (não um limite biológico universal), comparar 4, 8, 14 em teste de impacto. Separar suporte/atendimento de neurogênese, distribuição anatômica, propagação Ustr↔Ustr e alcance de dispersão; declarar a abstração agnóstica, perdas e ausência de medida de limite funcional no núcleo coclear. Região sem capacidade ou espaço suficiente busca volume próximo e malha poderá expandir conforme decisão preexistente. Nenhuma implementação até Paulo aprovar valores; P05 ainda aguarda resposta.

**14h30 BRT — P04 calibração aprovada.** Paulo: “Podemos. Esses números tem que ir para o settings com a pesquisa que justificou sua escolha em arquivo separado”. S-75 raio de criação 25 µm (território 50 µm); S-76 capacidade 8 Uints por Ustr, alternativas de impacto 4/14. [Fundamentação NB](../docs/literatura-capacidade-alcance-ustr-2026-12-29.md), [settings-fontes](../docs/settings-fontes.md#alcance-e-capacidade-da-ustr); valores registrados também em `auditoria/nucleo-local/settings.rs` (referência de 100 pm, raio 250.000 unidades) e `oficial-rust/backend/core/src/adam/sdom/parametros.rs` (1 pm, raio 25.000.000). Apenas constantes e asserção de conversão; não são implementação do mecanismo. Nenhum teste novo foi executado. P05 pendente: desvio Upro.

**14h33 BRT — P05 aprovado:** “Sim. Ela basicamente ‘dá a volta’, tentando seguir seu percurso original para continuar sendo guiada à Uint.” Contato que não permite/aceita ligação desencadeia desvio temporário ao redor do obstáculo, procurando retomar direção de guiamento original assim que existir passagem livre. Não manter direção de fuga indefinidamente, não usar seleção global de destino; preservar regra de avaliar aceite antes de desviar de Uint. Algoritmo exato de contato/contorno e concorrência será derivado e verificado em geometria discreta, sem alterar regra. P06: conexão parcial ABC, A e B conectam, C não chega e nenhum disparo até prazo; precedência S-50/53 versus S-55. Proposta de preservar vínculos existentes sujeitos à poda/decaimento, sem classificar como representação validada; aguarda Paulo.

**14h34 BRT — P06 aprovado/conciliado:** Paulo: “Aqui a questão é, A e B conseguiram conectar. Posteriormente elas Vão entregar incidências à unidade integradora disparou. Se ela nunca dispara, ela vai acabar morrendo. Se ela disparar, ela vai receber reforço, estabilidade, etc.” Quando apenas parte do grupo conecta antes do prazo, a Uint permanece com relações existentes; se nenhuma sobreviver, morre segundo as regras aplicáveis. A ausência de disparo no prazo de procura não remove automaticamente a Uint parcialmente conectada (precedência S-55 nesse caso); a dinâmica posterior de disparo/reforço/estabilidade, decaimento/poda deve determinar a sobrevivência. Não chamar estado provisório de representação demonstrada. P07 perguntado: se A+B disparam uma Uint com A,B,C ligadas mas C não entregou incidência, distinguir mera ausência de contradição efetiva; não pressupor penalização por inatividade. Aguarda Paulo.

**14h35 BRT — P07, 1ª decisão:** Paulo: “No neurobiológico não existe essa punição porque uma aferência não entregou incidência. Tanto que o normal é ter milhares por soma e elas não disparam todas. E nem por isso elas sofrem um decaimento punitivo. O que vai acontecer é que quanto mais tempo elas ficam sem entregar, mais o decaimento por tempo age”. Aferência ausente durante disparo da Uint não é evidência de contradição e não recebe penalização de confiança; preserva-se o decaimento por tempo/inatividade conforme regras de estabilidade. A fala expressa justificativa do responsável, não nova verificação bibliográfica. P07 segue: chegada de C sem disparo é apenas ausência de reforço ou gera revisão de confiança? Pergunta distinguiu isso de erro reconhecido e localizado por retrodicção. Aguarda resposta.

**14h36 BRT — P07, 2ª decisão:** Paulo: “Sem punição aqui”, quanto à chegada de incidência sem disparo da Uint. Nem disparo sem determinada aferência nem incidência sem disparo constituem, por si, motivo de penalização de confiança. Decaimento e ausência de reforço permanecem conforme regras aprovadas. Revisão de confiança por erro efetivamente identificado continua questão separada, não automatizar retrodicção/contradição a partir de um evento isolado. P08 perguntado: parâmetros de início (limiar, duração de contribuição, refratariedade) comuns fundamentados no NB, ou determinados pelas condições de constituição? Evitar calcular limiar para impor o resultado esperado do grupo de origem. Aguarda Paulo.

**14h36 BRT — P07, 3ª decisão (emenda):** Paulo: “O que existe de punição numa entrega de incidência é se a unidade integradora disparou antes da incidência chegar. Aí tem punição pela dessincronia”. Distinguir (i) aferência não entrega, (ii) entrega sem disparo, ambos sem punição adicional; (iii) a Uint já disparou antes daquela entrega, sanção por dessincronia. Falta indicar propriedade afetada (confiança ou estabilidade ou ambas) e delimitação temporal/causal da chegada associada à convergência anterior, sem punir eventos independentes posteriores. Pergunta enviada. P08 continua em aberto.

**14h37 BRT — recuperação da decisão original P07 (solicitada por Paulo):** conversa de 05/12/2026 às 18h34 BRT: “A confirmação está definida. A punição também. Incidir atrasado a um disparo é dessincronia. Investigue esse mais a fundo no NB. Esse leva ao decaimento. Mas esse decaimento está sujeito ao estado de consolidação da Upro (lembra dele? - confiança x estabilidade)”. Conferido no [PCRT-DESSINCRONIA-001](https://github.com/paulosince/emergence/blob/v19-revisada/toy-experiments/v19/revisao/PCRT-quatro-marcas-NB.md#pcrt-dessincronia-001--atraso-ap%C3%B3s-disparo-e-consolida%C3%A7%C3%A3o), [estudo NB complementar](https://github.com/paulosince/emergence/blob/v19-revisada/toy-experiments/v19/revisao/PCRT-dessincronia-confianca-estabilidade-consolidacao-NB.md) e [PCRT-CONFIANCA-001](https://github.com/paulosince/emergence/blob/v19-revisada/toy-experiments/v19/revisao/MAPA-DECISOES-V19-R7-V19-REVISADA.md#pcrt-confianca-001--confian%C3%A7a-estabilidade-e-consolida%C3%A7%C3%A3o). Punição = decaimento da **confiança** condicionado à consolidação; resistência, não imunidade. Confiança aumenta por confirmação (participação efetiva), estabilidade distinta e consolidação produto, poda no zero. As duas marcas sem disparo/sem entrega no disparo permanecem observacionais. E25 retifica a pergunta sobre propriedade afetada; não reabrir decisão. Os documentos explicitam que a janela de atribuição da chegada ao disparo, função quantitativa de decaimento por dessincronia e vínculo Upro/cabeça ainda precisam especificação; settings S-19–35 tratam estabilidade, não fornecem uma curva de penalidade por atraso. Não inventar parâmetros nem importar a janela de 1 ms ou os 5 ms do ensaio NB automaticamente.

**14h58 BRT — P08, ressalva de Paulo (em aberto):** à pergunta sobre limiar, duração da contribuição e refratariedade iniciais comuns derivados de NB, Paulo respondeu: “Calma que esse me parece perigoso. Explica melhor”. Esclarecimento: limiar regula o disparo; duração regula o intervalo em que cada incidência contribui; refratariedade restringe disparos sucessivos. Uma janela muito longa pode unir eventos distintos; muito curta pode eliminar convergências legítimas; um limiar mal escolhido pode criar ou impedir disparos. Não derivar parâmetros do grupo cuja constituição se espera; não presumir homogeneidade entre Uints nem equivalência com janela hebbiana de constituição. Recuperar decisões e settings prévios, pesquisar NB e distinguir parâmetros iniciais, dinâmicos e constantes antes de congelar o motor experimental. Não houve autorização para definir valores, alterar a dinâmica ou iniciar a V21; P08 continua aberta.

**14h59 BRT — P08, correção de princípio:** Paulo: “Por que seria induzir o resultado? Seria criar a partir da constituição, ué. Se foi criado daquela forma, tem que funcionar daquela forma. Eu acho que não é problema nenhum”. Retificação: parâmetros iniciais determinados localmente pelas condições efetivas de constituição são admissíveis; isso não equivale a ajustar parâmetros retrospectivamente para obter a resposta desejada pelo observador. Regras de constituição comuns não exigem valores comuns. Recuperação em C07/PCRT-DISPARO-001 (MAPA-DECISOES-V19-R7-V19-REVISADA.md): não exigir todas as aferências constituintes para disparar; magnitude, participação efetiva e identidade do acesso são distintas. Regra posterior de 06/12/2026: emissões da mesma origem somam, mas não podem sozinhas causar disparo; preservar identidade sem duplicar emissão ramificada. A janela de seleção de candidatas não fornece automaticamente a janela de integração. Pergunta restante: se limiar e tempo de contribuição se determinam por magnitude/defasagem no nascimento, refratariedade é própria da Uint ou também deriva da constituição? Fórmulas/valores e evidência NB ainda pendentes, nenhuma alteração do motor.

**15h07 BRT — P08, refratariedade:** Paulo: “Acho que a refratariedade pode ser obtida do NB”. Levantamento prospectivo: [Mc Laughlin et al. 2008, Fig. 2](https://doi.org/10.1523/JNEUROSCI.2735-08.2008), 39 axônios globular bushy de gatos, menor ISI 0,68 ms, maioria >0,8 ms. Proposta de calibração 0,7 ms para bloqueio absoluto de novo disparo, distinguindo refratariedade relativa e a refratariedade de reforço. Dossiê independente em [literatura-refratariedade-uint-2026-12-29.md](../docs/literatura-refratariedade-uint-2026-12-29.md). Aguardar aprovação antes de adicionar valor aos settings; nenhum motor alterado. Limiar e duração da contribuição continuam a discutir a partir da constituição.

**15h08 BRT — P08, refratariedade aprovada:** Paulo: “Concordo”. S-77 = 0,7 ms de refratariedade absoluta inicial (700.000.000.000 fs), recepção de incidências preservada. Atualizados catálogo de settings, fonte NB e constante oficial/legada; não acoplado ao motor nem executado ensaio. Permanecem em aberto as leis de constituição do limiar e do tempo de contribuição.

**15h10 BRT — P08, limiar e adaptação:** perguntado se a Uint motivada por ABC mas inicialmente conectada apenas a AB recebe limiar da convergência original ou das incidências efetivamente entregues, Paulo respondeu: “C não chegar faz parte. O sistema se adapta”. Ausência de C é parte da dinâmica, não erro a corrigir artificialmente. Ainda não se inferiu a lei quantitativa do limiar, nem se a adaptação é apenas via força efetiva das relações (confiança/modulação) ou envolve alteração do próprio limiar; pergunta enviada. Preservar P06 (sobrevivência sem garantia de disparo, reforço/estabilidade/poda naturais) e P07 (sem punição pela mera ausência).

**15h10 BRT — P08, adaptação diante de ausência:** à pergunta se a adaptação se dá via confiança ou própria mudança do limiar, Paulo: “Não necessariamente”; “Precisaremos ver e entender”. Não estabelecer de antemão alteração automática do limiar pela ausência de C; registrar separadamente magnitudes efetivamente entregues, confiança, disparos e não disparos, eventual poda, e mudanças intrínsecas se uma regra fundamentada vier a ser aprovada. O mecanismo de adaptação é questão a investigar, não critério de sucesso a impor. Retomar a origem do limiar e da duração com os registros prévios e pesquisa NB.

**15h11 BRT — P08, pesquisa NB:** [Cochlear Amplification Modulates Synaptic Transmission at the Endbulb of Held Synapse in the Cochlear Nucleus (2026), Fig. 6–7](https://pmc.ncbi.nlm.nih.gov/articles/PMC13022529/), texto integral: camundongos Prestin−/− com atividade auditiva reduzida mostraram potencial de repouso mais despolarizado, resistência de entrada maior, pós-hiperpolarização menor/mais breve; limiar de corrente e voltagem, latência e constante temporal sem alteração significativa. Não é teste de retirada de uma aferência, mas ilustra que adaptação da excitabilidade não implica necessariamente mudar limiar. Proposta: observar consequências da ausência sem reajuste automático; estudar plasticidade intrínseca posteriormente. [Ferragamo e Oertel (2002)](https://doi.org/10.1152/jn.00587.2001), texto/trechos da discussão: aproximadamente 1/10 a 1/2 das aferências de octopus sincronizadas podiam produzir disparo sob choque; citam Golding et al. 1995 e dados não publicados. Mapeamento de fração de aferências para fração de magnitude local NÃO demonstrado. Hipótese explicitamente experimental: comparar 10%, 30%, 50% da magnitude de referência constitutiva (a referência local ainda exige definição causal e dimensional compatível com a magnitude pós-Upro), sem exigir número de aferências ou todas as origens; preservar regra de mais de uma origem. [McGinley e Oertel 2006](https://doi.org/10.1016/j.heares.2006.02.006), resumo: janela efetiva 1,4±0,3 ms octopus, 5,3±1,8 ms bushy; T stellate sem limite equivalente de taxa de despolarização. Janelas não são duração retangular de contribuição nem janela hebbiana de 100 ms. Nenhum número aprovado para limiar/duração; solicitação de aprovação de bancada enviada. Não rodado teste.

**15h12 BRT — P08, ensaio autorizado:** Paulo: “Sim” à comparação 10/30/50% da magnitude de referência. E26: [bancada isolada em branch dedicada](https://github.com/paulosince/emergence/tree/auditoria/v21-calibracao-limiar/oficial-rust/ensaios/calibracao-limiar). Protocolo congelado antes de rodar: 2.268 casos sintéticos cruzando magnitudes/perfis/espalhamento temporal/ausência de origens, 0,4/1,4/5,3 ms como braços de sensibilidade (não settings aprovados), S-77 0,7 ms fixo. Guarda de duas origens não existe no core instrumental atual; acrescentada somente em cópia temporária no job para respeitar decisão de 06/12. Oráculo independente de lista viva, permutação de entradas, debug/release. Não classificar toda ausência como erro, medir grupos consumidos por disparo. Workflow GitHub Actions commit e997ee05f920e58b7d7452b43bf385c1290f11db, sem alteração do core oficial; aguardando resultado. Não equivale a V21 ou demonstração de constituição de representação.

**15h14 BRT — E26 concluída:** [relatório com todas as combinações](RESULTADO-E26-LIMIAR.md) e [dados agregados duráveis](resultados/E26-limiar-resumo.json). [Run 52583326793](https://github.com/paulosince/emergence/actions/runs/52583326793) sucesso; [artefato 18172090215](https://github.com/paulosince/emergence/actions/runs/52583326793/artifacts/18172090215). 2.268 casos, correspondência de traços com oráculo independente, inversão de ordem e CSV debug/release idêntico. Core oficial sem guarda de origem disparou sozinho em controle; cópia instrumental respeitou a guarda e todos os controles (324/324). Contribuição 1,4 ms: limiares 10/30/50%, com chegada total espalhada por 200 µs, múltiplos disparos 18/24, 14/24 e 0/24; com 25% da magnitude e simultaneidade, 12/12, 0/12, 0/12; com 50%, 12/12, 12/12, 0/12. Limiar estritamente maior que a integração não dispara em igualdade. Resultados variam com duração; nenhum ótimo universal; 30% compromisso candidato, ainda não congelado. Múltiplos disparos são eventos distintos, não necessariamente erros. Sem V21 oficial nem alteração da dinâmica oficial. Paulo informado.

**15h48 BRT — E27/P08, origem única:** Paulo questionou a obrigatoriedade de >1 origem, recordando que pode ter excluído a regra, e pediu pesquisa explícita se um único axônio, mesmo ramificado, pode fazer outro neurônio disparar. [Pesquisa NB independente](../docs/literatura-disparo-origem-unica-2026-12-29.md): resposta positivamente demonstrada no cálice de Held, Mc Laughlin et al. 2008 (fidelidade in vivo); Sätzler et al. 2002 (reconstrução de 554 contatos sinápticos em um cálice P9); Eccles et al. 1966 (fibra trepadeira suscita disparo complexo em Purkinje). Uma origem excitatória suficiente não exclui outras entradas/influências. Recomendação: remover exigência universal de duas origens na **dinâmica de acesso**, não confundir com regra para constituição/nascimento da Uint; preservar identidade de emissão, contato e ramo, não duplicar efeitos por erro de registro. Retificação da leitura E26: disparo do core original por uma origem não é necessariamente defeito; braço guardado é contrafactual instrumental, seus resultados não demonstram adequação da guarda. Aguardando confirmação para revisar contrato/novo braço; motor oficial não alterado.

**15h50 BRT — S-78 aprovada / E26-B:** Paulo confirmou: “Sim, podemos prosseguir dessa forma”. Disparo condicionado ao limiar e à refratariedade, independentemente da quantidade de origens. Emenda ao contrato e settings; core oficial já permite origem única, não alterado. Repetir a E26 com os mesmos 2.268 casos sintéticos e oráculo independente sem guarda, usando o código oficial do commit base e preservando a E26-A guardada. Branch `auditoria/v21-limiar-origem-unica`, workflow commit e8b3752620dcd89a709a0388fc7f7d851d9294f4. Placar informado: 7/8 frentes conceituais, P08 2/4 (refratariedade, origem única concluídas; limiar e duração pendentes). Parâmetros operacionais de outras frentes ainda precisam fechar, e execução V21 não iniciada.

**15h52 BRT — E26-B concluída:** [relatório](RESULTADO-E26B-LIMIAR.md), [dados agregados](resultados/E26B-limiar-sem-guarda-resumo.json), [GitHub Actions 52590069912](https://github.com/paulosince/emergence/actions/runs/52590069912) e [artefato 18172619474](https://github.com/paulosince/emergence/actions/runs/52590069912/artifacts/18172619474). 2.268 casos, debug/release byte a byte iguais, traços conferidos pelo oráculo e por permutação. 108/108 rajadas de origem única acima do limiar dispararam, 108/108 não conectadas ficaram sem disparo; 66/108 separadas por 6 ms tiveram algum disparo por magnitude unitária suficiente. Em contribuição 1,4 ms, 200 µs espalhamento, limiares 10/30/50%: múltiplos disparos 24/24, 24/24, 0/24; acesso com todas as origens 0/24, 0/24, 5/24. Limiares 10/30/50% preservaram respectivamente 12/12, 12/12, 0/12 casos simultâneos com metade da magnitude de referência; 25% só dispara no braço de limiar 10%. 30% proposto ao usuário como calibração intermediária, não ótimo comprovado; aguardando aprovação. Duração e limiar interagem e duração precisa ser estabelecida. Sem alteração do motor oficial. Placar 7/8 frentes, P08 2/4.

**15h53 BRT — P08, S-79 aprovada:** Paulo: “Sim” a 30% como limiar inicial de calibração após E26-B. Registrar coeficiente 3/10 exato (sem float), sem declarar ótimo nem estabelecer mudança automática de limiar pela ausência de aferência. Comparação estrita em aritmética exata com checagem de overflow; referência constitutiva causal/local ainda requer especificação operacional, não usar rótulo de cluster do observador. Settings e catálogos atualizados, sem acoplar à dinâmica ou rodar V21. Placar 7/8 frentes, P08 3/4; duração da contribuição pendente.


**16h34 BRT — P08, duração:** Paulo: “Independente”, “Proveniente do NB”. A duração inicial não deriva da defasagem do grupo constitutivo. [Dossiê NB](../docs/literatura-duracao-contribuicao-uint-2026-12-29.md): Golding et al. (1995), 34 registros octopus, EPSPs de cerca de 1 ms; outros tipos celulares diferem. Proposta inicial S-80 = 1 ms (1.000.000.000.000 fs), explicitamente uma aproximação retangular da duração do efeito, não equivalência com EPSP variável no tempo nem janela hebbiana. Aguardar confirmação quantitativa; auditar a influência nos disparos, expiração e refratariedade sem ajustar em função de reconhecimento desejado. Placar conceitual 8/8, P08 escolha de origem do parâmetro 4/4; valor e pendências operacionais ainda em aberto, V21 não iniciada.

**18h14 BRT — S-80 aprovada:** Paulo respondeu “Ok, aceito” à duração inicial de contribuição de 1 ms, independente da defasagem constitutiva, baseada no NB. Registrado em settings com conversões exatas (1.000.000.000.000 fs oficial; 1.000.000 ticks legados), em [dossiê](../docs/literatura-duracao-contribuicao-uint-2026-12-29.md) e no contrato. 8/8 frentes conceituais, P08 4/4, todos os quatro parâmetros/regras aprovados. Não se inferiu equivalência fisiológica da contribuição retangular; não está acoplado ao motor, nem houve nova execução. Pendências operacionais mantidas na auditoria; não iniciar V21 antes da implementação, verificação e congelamento.


**18h23 BRT — portão V21 e T25:** após Paulo pedir a lista exclusivamente pré-rodada, [triagem](PORTAO-V21.md) propõe 26 critérios restantes para o portão (T25–31, T37–49, T51–56), 20 posteriores/condicionais; IN01–06 em paralelo sem somar ao denominador histórico. Paulo: “Sigamos”. Implementação instrumental T25 em branch `auditoria/v21-t25-influencia`, [protocolo prévio](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/t25/PROTOCOLO.md): envelope de influência causal distinto de presença/entrega, velocidades exatas S-36/S-74, sem raio imposto quando limite desconhecido, atraso mínimo axial conservador, falha explícita em capacidade. 4.096 fixtures, oráculo Fraction independente, testes debug/release, artefato rastreável. [Run 52617067587](https://github.com/paulosince/emergence/actions/runs/52617067587) em andamento; não executa Adam, não libera T25 integrado nem V21 oficial. Dispersão sem limite comprovado não pode ser truncada. Aguardando resultado.


**18h25 BRT — T25 recorte instrumental validado:** [relatório](RESULTADO-T25-INFLUENCIA.md), run 52617067587, artefato 18185632335. 35 funções debug/release passaram cada; 4.096 casos, 0 falsos negativos e 2.102 candidatos excedentes conservadores, 1.374/1.024/1.698 antes/no/depois do limite axial. Traço idêntico, SHA-256 71ca0e61409d66a69851f0c3f2058ba6c791fa51e13c401e5bb5382fb7256c2f. Limite espacial desconhecido não autoriza descarte; propagação real exige agenda e transporte. T25 permanece parcial; preservar recorte e seguir com ferramentas de busca T26 enquanto se formaliza transporte/dispersão. 0/26 no portão, sem iniciar V21.


**18h28 BRT — T26 recorte instrumental:** índice espacial reutilizável do core na branch `auditoria/v21-t25-influencia`, com célula de engenharia independente da resolução do universo, atualização local, erro explícito de capacidade antes da alteração. [Relatório](RESULTADO-T26-INDICE.md), run 52617472861, artefato 18185651539. 38 funções debug/release passaram, T25 repetiu resultados, T26 3.120 consultas, três tamanhos de células, zero divergências contra oráculo exaustivo, 2.064 eventos por grade, traços iguais. Sem invisibilidade por fronteira, ID duplicado ou caixa fantasma nos fixtures; detecção física exata e integração dinâmica ainda pendentes. Placar portão 0/26 integral; duas frentes com componentes implementados e validados. Para avançar, integrar agenda causal/ocupação e mecanismos reais de transporte; não confundir AABB com contato. Pesquisa NB preliminar sobre dispersão: [Hatashita/Wu et al. 2023](https://doi.org/10.1002/glia.24392) eventos ATP locais em 50–250 µm², não raio físico universal; [Hung & Colicos 2008](https://pmc.ncbi.nlm.nih.gov/articles/PMC2577300/) ondas regenerativas guiam a distâncias maiores, não equivalentes à dispersão direta. Nenhum novo parâmetro científico adotado.


**18h30 BRT — R12, agenda causal:** implementada agenda serial reutilizável no core da branch `auditoria/v21-t25-influencia`. Ela usa Instante/Universo, protege prazos, agrupa chegadas conhecidas no mesmo instante, não ordena causalmente eventos por posição no vetor, permite resolver efeitos locais no lote aberto, rejeita reabertura de instante fechado e estouro. Teste instrumental integra duas Uints com chegadas iguais, expiração, liberação e ausência de nova chegada, permutação de entrada. Controlador de bancada entrega lote completo e não constitui Sdom. Referência de limiar 30 nesta bancada é valor exato sintético (não implementação de S-79). [Run 52617880550](https://github.com/paulosince/emergence/actions/runs/52617880550) aguardando verificação. Não cria caminho físico, não fecha T25/T26 nem altera regras.


**18h31 BRT — R12 recorte aprovado:** run 52617880550, [artefato 18184249535](https://github.com/paulosince/emergence/actions/runs/52617880550/artifacts/18184249535), revisão 536a27003c500bebcdd1659c843162f0a857be57. 41 funções de teste passaram em debug e release (três novas da agenda); T25/T26 traços repetiram hashes. Duas Uints: disparos em 0 (Uint 1, duas contribuições), 0,7 ms (Uint 1, sem chegada nova) e 1 ms (Uint 2, após expiração e nova chegada); traço igual com entradas invertidas. Falha explícita ao saltar prazo, reabrir instante fechado ou exceder u128. R12 parcial, falta coordenação dos mecanismos reais; sem alteração em main. Componentes verificados em branch, não contados como critérios científicos integrais.


**18h31 BRT — lacuna S-58/T25:** proposta encaminhada a Paulo (não aprovada): dispersão de partículas no local em que Ustr recebe o sinal, propagada pelo ambiente sem destino predefinido; compatível em princípio com eventos locais ATP (Hatashita/Wu et al. 2023, DOI 10.1002/glia.24392), mas não afirma equivalência fisiológica nem define alcance/velocidade. Não usar soma ou território inteiro como fonte por pressuposição. Aguardando resposta; continuar engenharia reversível independente quando aplicável.


**18h35 BRT — S-81, origem espacial da dispersão:** Paulo: “As unidades estruturais têm um formato de estrela. Quando elas captam a dispersão do sinal de plasticidade de propagação, elas encaminham esse sinal através da sua rede, ou seja, através da conexão que elas têm umas com as outras e vão liberar esse sinal pelas pontas da estrela, pelos seus spikes, por aquelas protuberâncias que saem dela.” Corrige a proposta 18h31: captação, retransmissão por conexão explícita S-64, propagação até extremidades e emissão exterior são distintas; não presumir emissão no ponto de captação nem soma. S-72 mede soma; S-62 território. [Dossiê NB](../docs/literatura-morfologia-ustr-2026-12-29.md): Bushong et al. 2002 CA1 rato ~5–10 ramos principais; Valderrama-Canales et al. 1993 diferenças entre subdivisões do núcleo coclear, sem contagem no resumo; não equivalem ao número real de pontos de liberação. Propor faixa inicial de protuberâncias, sem fixar por conveniência; não confluir velocidade da rede com difusão exterior nem criar destino programado. S-81 adicionado aos settings como regra sem parâmetros numéricos adicionais. T25 parcial; escopo do motor permanece intacto até a definição de geometria e dispersão.


**18h38 BRT — S-82 aprovada:** Paulo: “Sim. Mas se forem aleatórias, após o sorteio isso terá que ficar registrado para o front constituir adequadamente”. Faixa de 5–10 protuberâncias iniciais com direções sorteadas dentro do território. Backend mantém identidades e coordenadas/dimensões realizadas como estado persistido; frontend apenas reproduz a mesma geometria. Sem sorteio repetido pelo frontend ou reconstrução baseada só em seed. Paulo perguntou “Seus tamanhos e ‘cones’ serão fixos?”; resposta: comprimento/abertura ainda não definidos, sugestão de variar ao constituir e manter fixos salvo regra explícita de plasticidade. Não aprovada ainda, consultar NB antes de propor faixas. S-82 registrada nos settings. Nenhuma execução V21.


**18h39 BRT — S-83 aprovada:** Paulo: “Ok, proceda” para pontas 10–25 µm do centro (6–21 µm desde superfície do soma), base 1,6 µm de diâmetro, extremidade 0,25 µm e cone truncado de abertura derivada, geometria fixada após sorteio. [Pesquisa NB](../docs/literatura-morfologia-ustr-2026-12-29.md) inclui Sheikhbahaei et al. 2018, medidas GFAP de nervo óptico e Oberheim 2008. Valores são calibração (não distribuição medida no núcleo coclear). Implementar representação e registro canônico em backend, front apenas observador. Propriedades de propagação exterior e regras de reemissão ainda não definidas. Sem iniciar V21.


**18h42 BRT — implementação Ustr S-82/S-83:** Paulo reiterou “Aprovo” às 18h40. Branch `auditoria/v21-t25-influencia`: módulo de geometria Ustr, [contrato de dados](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/ustr-geometria/CONTRATO.md). Sorteio único backend de 5–10, amostragem uniforme dos pontos de volume da casca discreta admissível (não uniforme em comprimento) e disco terminal inteiro no território, sem seed no JSON para desenho. O registro canônico guarda coordenadas reais em inteiros, IDs, dimensões, semente, versão; restituição sem novo sorteio. JSON somente leitura com strings decimais para evitar perda JavaScript >2^53. Cone truncado definido pela geometria e base embutida no soma, predicado físico e integração do armazenamento ainda pendentes. Não emite partículas nem constitui relações. [Run 52620055548](https://github.com/paulosince/emergence/actions/runs/52620055548) 1.024 geometrias, oráculo independente, debug/release; aguardando resultado.


**18h44 BRT — geometria Ustr e contrato backend/frontend verificados:** [relatório](RESULTADO-USTR-GEOMETRIA.md), runs 52620055548 e 52620255245; [artefato 18187107063](https://github.com/paulosince/emergence/actions/runs/52620255245/artifacts/18187107063). 1.024 geometrias instrumentais, 7.664 protuberâncias, contagens 5–10: 156/180/185/173/175/155. Zero divergências TSV/JSON pelo oráculo Python e JavaScript BigInt; reprodução sem sorteio, inclusive posições acima de 2^53; 44 funções Rust debug/release aprovadas, traços T25/T26 e geometrias idênticos. SHA registro 817a8afae94422b98990691aa1739a73c55ba082b0327bef285bdcc41571c7b5 e JSON 61dbb47581603aac635f7b1e2e27221274bbe9b8060ddeaefd4ea9b25b116639. Front leitor puro, não alteração da cena publicada. Falta integração do armazenamento, geometria física de contato, transporte e dispersão; sem fechar T25/T26 integrais.


**18h44 BRT — questão de transporte Ustr:** ao retornar o mesmo sinal de plasticidade via outro caminho/ciclo a uma Ustr que já o retransmitiu, repetir encaminhamento ou não? Distinguir episódios distintos, chegada física e nova emissão; não introduzir guarda de deduplicação ou refratariedade sem decisão. Aguardando resposta.


**18h59 BRT — S-84 aprovada, transporte feedforward:** Paulo respondeu à pergunta de 18h44: “Feedforward. Ele não recircula”. O mesmo sinal de plasticidade não deve voltar a causar novo encaminhamento ou nova emissão por Ustr que já o propagou; sinais de episódios distintos não são bloqueados por esta regra. Não implica uma rede topologicamente acíclica: impedir a recirculação de cada sinal, não eliminar enlaces físicos. A chegada duplicada pode ser observada, sem reemissão. Distinguir identidade causal do sinal de sua trajetória; não confundir com refratariedade generalizada, nem com prazo de validade de marca. Pendentes propagação e dispersão exterior e integração à dinâmica real.

**19h00 BRT — complemento S-84:** Paulo: “O que pode ‘voltar’ é o sinal de volta, da Uint, não o mesmo de ida”. O retorno previsto em S-11 (relógio de percurso ida e volta) é um novo sinal emitido pela Uint, distinto do de ida, podendo atravessar Ustrs que encaminharam a ida. Não bloquear por episódio inteiro, não apagar associação causal ida/volta, não converter isso em recirculação nem selecionar rota por IDs. O estado local registra a identidade do sinal efetivamente encaminhado; sem definir aqui tempo de expiração, dispersão, ou rota do retorno.

**19h02 BRT — S-84, estado local verificado:** [run 52623065253](https://github.com/paulosince/emergence/actions/runs/52623065253), commit `3b74a5ef68859cf5d44ad96894a718274e33e9e0`. Implementada primitiva `ustr_encaminhamento.rs` no branch de auditoria, com identidade distinta de ida (Upro/ramo/emissão) e volta (Uint/emissão/ida referenciada). Estado por Ustr; sem conjunto global de visitados e sem expiração arbitrária. Bancada instrumental de quatro unidades, anel e diagonal: para cada um dos três sinais (ida, volta, nova ida), 11 chegadas, quatro encaminhamentos, sete retornos/chegadas redundantes suprimidos. A volta e nova ida atravessam unidades já usadas. Dois testes novos e 44 regressivos aprovados em debug/release, overflow checks ativos; oráculos anteriores e hashes preservados. Tempo de trânsito unitário da bancada é instrumental, não parâmetro físico. O mecanismo não realiza transporte, liberação química, confirmação de chegada ou constituição; exige integração transacional com agenda, estado persistido/limpeza causal e malha real. T25 continua parcial. Sem iniciar rodada V21.

**19h04 BRT — registro da rede Ustr S-64/S-65:** implementação `ustr_rede.rs` no branch de auditoria. Usa índice espacial T26 para selecionar candidatos e predicado estrito euclidiano sobre quadrados inteiros para criar enlace explícito simétrico no nascimento, sem confundir AABB ou tangência com vínculo. [Run 52623415657](https://github.com/paulosince/emergence/actions/runs/52623415657), commit `0a0d71c8887571bd3c75910538bfa1628caec563`: 128 Ustrs instrumentais, 8.128 pares no oráculo exaustivo, 430 enlaces, três índices e duas ordens de registro com conjuntos idênticos (seis comparações). Fronteira axial/diagonal, extremos i64, capacidade insuficiente sem nascimento parcial e ID duplicado testados. 49 funções Rust passaram em debug/release e oráculos anteriores. Não estabelece formação morfológica, plasticidade do enlace, comprimento efetivo do percurso interno ou transporte. T26/T25 parciais; V21 oficial não iniciada.

**19h05 BRT — questão pendente de trânsito em enlace Ustr:** proposta (não aprovada) calcular atraso por distância euclidiana entre centros, usando S-36 (60 µm/s) e arredondamento de atraso para cima; aproximação declarada de onda efetiva célula a célula, não medição de percurso intracelular. Kuga et al. (2011, doi:10.1523/JNEUROSCI.5319-10.2011) fornece velocidade regenerativa de referência; o artigo não estabelece que o percurso químico real seja uma reta entre centros. Este cálculo não especifica dispersão exterior nem roteamento de volta. Aguardando Paulo.

**19h14 BRT — correção S-85:** após esquema que distinguiu soma/estrela, território e registro lógico, Paulo esclareceu: “Sim, minha intenção era exigir contato efetivo entre protuberâncias”. S-61/64/65 emendadas: sobreposição territorial é filtro de busca, não ligação. A ligação explícita só existe com contato efetivo entre as protuberâncias físicas sorteadas de duas Ustrs. Os 430 enlaces da bancada 19h04 são reclassificados como 430 candidatos de território, não conexões físicas; resultados numéricos permanecem rastreáveis. Não alterar a proposta de atraso nem inferir conexão B pela proximidade. Bloquear mecanismo antigo até implementar predicado físico certificado; distinguir tangência de interpenetração e investigar como a rede se constitui quando sorteio não produz contatos. Não iniciar V21.

**19h17 BRT — S-86 esclarecimento:** Paulo: “Quando as esfera de influência de duas Ustr se tocam ou se sobrepõem, esse é o gatilho para conectar as protuberâncias, uma de cada, naquela direção. Faça desenhos pra me mostrar que entendeu”. O contato/sobreposição de territórios é gatilho para constituir a conexão material, não só filtro para verificar protuberâncias previamente sorteadas; S-85 mantém exigência do contato material final. Tangência de esferas também inicia (corrige S-65). Não impor conexão lógica instantânea; não pressupor criação de ponta adicional ou redirecionamento. Aguardando validação visual. Não avançar a implementação dessa regra até distinguir os detalhes geométricos e receber validação; a alteração anterior apenas removeu o falso vínculo por território.

**19h18 BRT — S-86 validada visualmente:** Paulo respondeu “Isso” ao esquema separando esferas afastadas, toque ou sobreposição, e constituição de conexão física por duas protuberâncias orientadas uma à outra. Próxima pergunta: constituir protuberância dedicada para cada conexão ou redirecionar uma das 5–10 sorteadas? Não inferir resposta a partir do esquema. Sem alterações no motor até fechamento geométrico.

**19h19 BRT — S-87:** Paulo respondeu “Se houver uma naquela direção, utiliza. Se não, rearranja as posições das existentes. E atualiza esse rearranjo de posição”. O encontro territorial aciona a constituição; priorizar uma protuberância pré-existente na direção, ou rearranjar as existentes. Forma inicialmente fixa S-83 passa a admitir essa reorganização explícita, registrada como nova geometria efetiva autoritativa. Não inventar nova protuberância por padrão, não deixar renderer re-sortear, nem equiparar sobreposição das esferas à ligação consumada. Pendentes seleção entre múltiplas pontas, uso de ponta já ocupada, cenário de saturação, comprimento/contato físico e geometria na tangência.

**19h20 BRT — questão pendente da saturação Ustr:** se todas as protuberâncias existentes já estiverem conectadas e surgir nova Ustr próxima, deixar sem essa conexão ou permitir ramificação de protuberância conectada? Nenhuma opção tomada como regra antes da decisão.

**19h22 BRT — hipótese de distribuição e saturação:** Paulo: “Por isso as esferas de influência. Ela agem como um campo magnético que não permite aproximação além do que ‘fecharia os espaços vazios’; com isso limita-se, também, quantas podem surgir ao redor. S calcular direitinho… não dá pra ultrapassar a capacidade de protuberâncias”. Interpretação: campo de repulsão geométrico para evitar ocupação excessiva, não magnetismo físico nem rejeição arbitrária de vínculos já constituídos. Hipótese de que limitação espacial sozinha pode garantir capacidade de pontas analisada após enunciado (transcrito aqui depois da consulta). Em 3D o número de contatos de esferas congruentes sem interpenetração é 12; [Musin, The kissing problem in three dimensions](https://arxiv.org/abs/math/0410324). Contraexemplo exato na grade 1 pm: 12 centros de vizinhos pelas permutações cíclicas de (±30, ±40, 0) µm. Todos a 50 µm da Ustr central (30²+40²=2500); menor separação mútua ao quadrado 2600 µm² > 2500; portanto não se tocam entre si e tocam a central simultaneamente. Ainda há espaços vazios. Resultado: repulsão isotrópica que apenas evita interpenetração de territórios iguais não garante 5–10 pontas suficientes, independentemente de raio uniforme. Não refuta toda possibilidade de campo local adaptado; refuta somente essa parametrização. Proposta em aberto: intensidade/alcance de repulsão do campo espacial considerar disponibilidade efetiva de protuberâncias, impedindo nascimento em posição incompatível antes do gatilho S-86; não definir fórmula, distância mínima ou aceitação sem decisão. Nenhuma implementação nova.

**19h24 BRT — objetivo de cobertura e teto:** Paulo: “Tem que fechar espaços vazios (pra uma Uint não cair num limbo). Se precisar, aumente o número máximo para 12”. Autoriza avaliar elevação 5–10 iniciais para teto 12 quando necessário (limite geométrico para esferas iguais que não interpenetram, não número NB). Cobertura tem prioridade: nenhuma Uint em região sem Ustr apta, mantida expansão sob demanda S-59/P04. A cobertura integral de esferas estritamente não sobrepostas não é garantida: em empacotamento compacto um vazio tetraédrico de centros a 50 µm entre si está a 50√6/4≈30,62 µm do centro de cada Ustr, fora dos 25 µm de influência; vazio octaédrico chega a 50/√2≈35,36 µm. Testar separação mínima/repulsão versus amostras de cobertura e incidências de grau de vizinhança >10/>12, sem alterar o motor ou escolher geometria com base em reconhecimento. Não confundir vizinhos candidatos com conexões materializadas. Todas as distâncias no experimento em inteiros.

**19h25 BRT — nova hipótese de Paulo, antes da bancada:** “Talvez aumentar o diâmetro das esferas de influência”. Hipótese: ampliar raio pode fechar espaços sem Ustr. Avaliação separa diâmetro de influência de distância mínima entre centros; caso se escalem ambos proporcionalmente a geometria relativa não muda. Medir cobertura amostral e grau de contato (gatilho S-86), além de fronteiras certificáveis; não assumir que cobertura garante capacidade física nem que uma mudança de território conserva dinâmica de Uints. Usar bancada espacial periódica com sorteio reprodutível, nenhuma alteração de settings oficial até resultado/discussão.

**19h26 BRT — hipótese geométrica alternativa de Paulo, antes de consultar NB:** “Ou essa esferas podem não ser ‘esferas’, mas serem ‘elásticas’, grudando em cubos ao se tocarem”; “Ou outra geometria”. Hipótese: domínio de influência deformável, ocupando lacunas e ajustando fronteiras a vizinhos, pode ser mais adequado do que ampliar esferas. Uma tesselação por proximidade (por exemplo Voronoi) é candidata analítica, não regra aprovada. Propriedade de cobertura não garante número de vizinhos <=12 nem alcance funcional máximo; medir ambos, pesquisar domínios astrocitários NB e avaliar geometria local adaptativa sem preimpor cubos ou grade de Ustr. Nenhuma alteração oficial.

**19h28 BRT — analogia de Paulo:** “Pensei em ‘bolhas de sabão’ que se tocam”. A hipótese é uma espuma de domínios que se deformam ao contato, compartilham paredes e ocupam lacunas. Analogia geométrica; não inferir tensão superficial, composição química ou regra física de bolhas no Sdom. Verificar geometria de espumas e a possibilidade de mais de 12 faces antes de eleger mecanismo. Não inferir que cada parede compartilhada seja necessariamente conexão material (S-86 precisa de revisão se o gatilho passar de contato esférico para domínio deformado).

**19h29 BRT — análise da proposta de diâmetro e deformação:** [Dossiê NB/geométrico](../docs/literatura-territorios-ustr-2026-12-29.md) registra hipóteses originais e evidência: concorrência adaptativa/tiling em NB (Abdeladim 2019, Bushong 2002), modelo computacional Voronoi + contornos elásticos com adesão/repulsão (2021), reconstrução 3D de Laguerre (Zisis 2021) com 15±3 territórios adjacentes, mais que junções comunicantes; espuma ideal Weaire–Phelan de 12/14 faces. Correspondência parcial: deformação adaptativa tem precedentes, não prova mecanismo biológico idêntico. [Bancada esfera](RESULTADO-USTR-COBERTURA.md), run 52627204011: 168 casos 42 condições ×4 sementes, 27 mil amostras. Nenhuma condição atingiu 100% amostral e grau máximo<=12. Para separação40µm: diâmetro60→89%/máximo12, 70→98,852%/18, 80→99,995%/24. Aumentar diâmetro fecha lacunas mas eleva grau. Resultados preservados; segundo ensaio compara vizinhos por faces de Voronoi certificadas em inteiros, não constitui rede. Sem seleção oficial.

**19h30 BRT — comparação territórios elásticos (proxy Voronoi):** [resultado](RESULTADO-USTR-COBERTURA.md#comparação-territórios-poligonais-tipo-espuma-voronoi), run 52627691763. Segunda implementação Python padrão reproduziu integralmente os 42 resumos das esferas (sem NumPy); mesmo conjunto de centros e testemunhos racionais de adjacência por face, unicamente em grade de observação. Toda partição cobre espaço geometricamente, mas o grau de vizinhança superior a 12 foi demonstrado em 419/524 Ustrs nas distribuições 35–50 µm, com pelo menos 20 em uma unidade. Limite inferior; caixa periódica com menos de 13 centros em algumas condições não é representativa para provar teto. Não é espuma relaxada, nem prova propagação/alcance. Explicação a Paulo: saturação das protuberâncias (uma por vizinho requerido pela S-86), distinta da capacidade de Uints por Ustr (S-76). Hipótese de formas elásticas favorece cobertura geométrica, não garante teto geométrico de conexões. Aguardando decisão, não mudar o motor.

**19h32 BRT — analogia adicional:** Paulo: “Esse é o problema da bola de futebol. Com pentágonos e hexágonos, pra fechar a superfície. O contrário deve valer, também…”. A resposta distingue fechar superfície 2D curvada e tesselação volumétrica 3D. Candidato geométrico: dodecaedro rômbico (Voronoi da malha FCC), 12 faces romboidais e cobertura sem lacunas, com 12 vizinhos por face em malha regular. [Artigo de geometria, seção 4.4.2](https://doi.org/10.1007/s10107-024-02149-1); [Kumar e Kumaran 2005](https://chemeng.iisc.ac.in/kumaran/publications/2005-2003/vkumaran_JChemPhys_123_074502_2005.pdf#page=6) observam que perturbar posições do FCC pode gerar 12–18 faces, média próxima de 14. Não garante teto para sorteio arbitrário. Tampouco basta contato em aresta/vértice; 12 conta apenas vizinhos com face de área positiva. Questionar deformação preservando topologia versus rearranjo autônomo e expansão; não adotar FCC fixa como decisão. Sem implementação.

**19h33 BRT — geometria candidata 14:** Paulo: “14 me parece fechar a ‘rosa dos ventos’ tridimensional”. A interpretação geométrica é seis direções axiais mais oito diagonais de corpo; corresponde à célula de Voronoi BCC (octaedro truncado, seis faces quadradas/oito hexagonais). Candidata de comparação com FCC, não adoção oficial. Uma tesselação regular tem 14 vizinhos por face, cobre todo o espaço, mas centros independentes e expansão local podem alterar grau; não inferir limite biológico ou autorização definitiva para substituir teto 12. Avaliar estabilidade com pequenas perturbações/deformação e extensão dos campos em relação ao volume NB.

**19h34 BRT — teste autorizado por Paulo (“Teste”):** comparar FCC (12 faces) e BCC (14: 6 axiais/8 diagonais) em volume-alvo comum 65.900 µm³ por Ustr (referência NB de domínio, não imposição de alcance), passo convencional arredondado para pm par mais próximo e erro volumétrico registrado. Células periódicas com 3³ células convencionais, 0/0,5/2/5 µm de perturbação aleatória independente por eixo (três sementes exceto controle). Recorte em semiespaços com frações racionais, vizinhanças por faces de área positiva (não ponto/aresta), prova por simetria das faces e soma exata dos volumes da caixa, distância máxima de um vértice ao centro. Diferencia Voronoi recalculado após jitter de deformação contínua dos próprios territórios com topologia preservada. [Run 52628697228](https://github.com/paulosince/emergence/actions/runs/52628697228), revisão 1da7c9eff4272cb386e1db98b4aaf6033b9d96cb. Teste observacional; nenhum parâmetro oficial modificado.

**19h36 BRT — resultado da rosa dos ventos:** [relatório](RESULTADO-USTR-ROSA-VENTOS.md), run 52628697228, 20 configurações, 1.620 células. Em 20/20 soma de volumes exata e simetria. FCC ideal 108/108 com 12 faces, perturbado ±0,5 µm por eixo já até 17. BCC ideal e perturbado até ±5 µm: 540/540 com exatamente 14 vizinhos por face, inclusive três sementes por amplitude. Alcance máximo ideal BCC 28,448770 µm, FCC 32,059135; pior em ±5 BCC32,905334, FCC35,122903. O candidato BCC parece mais robusto para malha estratificada perturbada. Não é prova universal; não avalia expansão autônoma, alcance exterior nem contato matérico. Aguardar decisão quanto ao teto 14 e outras regras; V21 não iniciada.

**19h59 BRT — S-89 aprovada:** Paulo confirmou (“Sim ☺️”) adotar como candidata inicial a tesselação BCC levemente perturbada e até 14 protuberâncias conforme vizinhanças efetivas, não 14 obrigatórias. Não implica contato físico automático, nem revoga a capacidade S-76 de 8 Uints. Verificar expansão (inserção local de Ustr), graus de vizinhança, alcance físico e preservação de conexões. V21 permanece não iniciada. O alcance geométrico máximo já excede os 25 µm anteriores; não confundir domínio geométrico com alcance funcional.

**20h00 BRT — verificação e expansão:** run 52625401484 concluído com sucesso (filtro esférico inclusivo apenas de candidatos; não é conexão e ficou como ensaio histórico após S-89). Novo ensaio de inserção BCC [run 52632586925](https://github.com/paulosince/emergence/actions/runs/52632586925), revisão 7fb59989ef1b8019c5c65861a0cf9cb16e6f8411: seis configurações (0, 2, 5, 8, 10 µm, duas sementes em 5), três sítios de inserção por configuração, recalculando células exatas, comparando graus e faces antigas perdidas/adicionadas, alcance máximo e número de células que ultrapassam raio25 µm. Sítios pré-escolhidos para estresse, não mecanismo de expansão Sdom. Aguardar evidência; não mudar motor oficial.

**20h01 BRT — resultado de expansão S-89:** [relatório](RESULTADO-USTR-INSERCAO.md), 18/18 inserções com volume exato e simetria, mas grau >14. Mesmo ideal, novo centro tem grau8 e quatro/seis Ustrs antigas chegam a15; uma/duas faces antigas deixam de existir. ±8/10 µm já excedem14 antes da inserção; máximo após17. Todas as células têm algum ponto além de 25 µm. Não confundir desaparecimento de face geométrica com perda autorizada de conexão física. BCC é candidata inicial, mas recomputar Voronoi por inserção livre não resolve expansão respeitando as restrições. Alternativa a discutir: subdivisão/reorganização local condicionada por conexões existentes e capacidade; testar densidade/escala para alcance antes de mudar parâmetros. Não mudar motor.

**20h04 BRT — manutenção do teto 14 e analogia geométrica:** Paulo: “Teto de 14. Imagino que fechando um teto de 14, colocando um máximo de unidades estruturais em volta, vai ter alguma forma parecida com aquele balão de festa junina, que é quase um diamante, só que ele tem acho que quatro lados. Eu não sei o nome desse formato. É como se fosse uma pirâmide de quatro lados, virada de cabeça para baixo e na base outra pirâmide de quatro lados.” A figura descrita é um octaedro (oito faces triangulares, seis vértices); truncar adequadamente os seis vértices dá o octaedro truncado (6 quadrados + 8 hexágonos), a célula candidata BCC que tessela o volume. A analogia não implica que qualquer distribuição limitada a 14 vizinhos resulte nessa forma; manter teto como restrição e investigar expansão compatível. Nenhuma mudança oficial do motor.

**20h06 BRT — hipótese dos setores associados aos spikes:** Paulo: “numa possibilidade com o máximo de unidades estruturais uma em volta da outra, seria essa a figura das figuras geométricas de cada spike. Então cada spike teria esse formato, fechando em volta da USTR”. Visualização de conferência: octaedro truncado central dividido radialmente em seis setores piramidais de base quadrada e oito de base hexagonal, um por vizinho de face. Cada eixo centro–vizinho atravessa o centro da face correspondente. Soma central e protuberância física estreita são distintos dos setores de influência hipotéticos; não presumir setor sólido nem substituir a geometria anterior sem confirmação. A união dos 14 setores volumétricos cobre a célula; ainda não garante transmissão/alcance, nem expansão. Desenho solicitado para verificar a interpretação.

**20h09 BRT — confirmação da hipótese:** Paulo aprovou o desenho dos 14 setores: “É isso aí, e acho que com isso a gente consegue fechar todo o espaço ao redor das USTRs e fazer elas conectarem umas às outras sem deixar nenhum buraco onde uma Uint poderia ficar desassistida, concorda?”. S-90: usar setores de influência radiais que, na geometria BCC ideal, fecham o espaço em torno da Ustr. Uma face aponta à conexão a constituir; não é conexão física já realizada. A confirmação geométrica não equivale a suporte funcional: validar distância/capacidade/propagação e expansão com ≤14, preservando conexões existentes. Para BCC ideal com passo convencional a, raio máximo da célula = a√5/4; logo com alcance 25µm, a≤100/√5≈44,721µm, volume por célula a³/2≈44.721µm³ no limite. Com deslocamento |j| por eixo, condição suficiente de cobertura em interior/periódica é a√5/4+√3 j≤25µm (aumentar densidade ou reduzir amplitude de perturbação). Não garante teto 14 após perturbação/expansão, nem é valor NB aprovado. Nenhuma alteração oficial de parâmetro.

**20h10 BRT — hipótese de elasticidade e rearranjo na expansão:** Paulo: “esse território das USTR pode ser expansível e retraível para que ele possa se conectar sem precisar sobrepor um ao outro. Então, se a distância entre duas unidades estruturais for maior do que a área de influência de uma terceira, elas se aproximam com a criação da terceira para se conectarem. E se for menor, elas se afastam, entendeu?”. Interpretação candidata: rearranjo local ao nascimento, aproximação na folga, afastamento na falta de espaço; fronteiras deformáveis em contato sem superposição de interiores. Não assumir que distâncias (comprimento) e área (superfície) sejam comparáveis: operacionalizar por extensões territoriais na direção relevante. Pergunta aberta: é deslocamento dos somas Ustr ou apenas expansão/retração dos territórios e spikes? Ustrs podem já sustentar Uint/Upro, logo o movimento material afeta constituição, contato e atraso; não implementar até esclarecer. Teto14 permanece.

**20h11 BRT — S-91:** Paulo esclareceu: “Eu não acho que elas precisariam se deslocar. Acho que só a área de influência delas”. Somas fixos; territórios de influência elásticos, expansíveis/retraíveis sem superpor interiores; protuberâncias devem ajustar-se às fronteiras conforme regras já aprovadas. Não deslocar Uint/Upro devido apenas à deformação territorial; permanência de posição não garante manutenção de contato, apoio ou atrasos. Ensaio candidato: partição de potência ponderada com centros fixos (modelo matemático de expansão/retração, não mecanismo NB). Variar pesos ao nascer Ustr, medir teto14, cobertura exata, alcance e faces antigas perdidas. Se todas as Ustrs preexistentes têm 14 conexões, é matematicamente impossível adicionar conexão nova sem redistribuir alguma ligação anterior ou disponibilizar capacidade; não apagar ligações reais com base na partição geométrica.

**20h12 BRT — bancada S91:** run [52634436036](https://github.com/paulosince/emergence/actions/runs/52634436036), commit dcfc22e075d1162d5a2b41034e4e56b5c6c1826a. 45 cenários: 3 níveis de perturbação inicial (0/2/5 µm), 3 sítios, 5 pesos de tamanho da Ustr nova (-80, -40, 0, +40, +80% da distância ao centro existente mais próximo ao quadrado), centros fixos, Voronoi ponderado/power diagram. Pesos positivos expandem, negativos retraem; não modela forças, nem funções NB. Verificar todos os centros dentro de seus domínios, volume exato, reciprocidade, grau e faces antigas perdidas. Nenhuma alteração oficial.

**20h12 BRT — S-92: número fixo de protuberâncias.** Paulo: “Acho inclusive que a gente não precisa fazer teto. Toda USTR tem 14 protuberâncias, fechado. E aí a questão é que elas podem se conectar ou não dependendo da proximidade de outra. Isso deve facilitar todo o processo. É uma simplificação que a gente deixa declarada”. Substitui sorteio de quantidade 5–10 da S-82 e teto variável de S-88/S-89 por 14 protuberâncias em cada Ustr desde sua constituição. Quantidade fixa de protuberâncias não implica 14 conexões, nem 14 Uints suportadas (S-76 distinta). Posições/identidades geométricas registradas e rearranjadas em backend, respeitando regras S-85–87/S-91. Simplificação de modelagem declarada, não alegação NB. Questão operacional: se território tiver mais de 14 faces vizinhas, distinguir contato territorial de conexão material; não descartar apoio territorial nem apagar conexão existente automaticamente. Verificar conectividade do grafo e alcance no ensaio; sem alteração oficial.

**20h14 BRT — S-93:** Paulo: “É justamente por isso que eu falei que seria importante ter deformação do campo de influência. Assim, se um número maior estiver próximo, esses campos podem se retrair ou se expandir para que tenha intermediários e cada um tenha somente 14 ao redor. Entendeu a ideia?”. Não se autoriza apenas suprimir uma conexão por falta de spike: a deformação territorial deve modificar as adjacências (ou constituir intermediárias) de modo que o grau efetivo por face não supere 14, com soma fixo e cobertura sem limbos. Hipótese geométrica, não garantia matemática de solução para toda configuração. A eventual troca de vizinhas pode alterar conexões materiais e tempos de propagação; não presumir equivalência causal nem apagar ligações em uso sem regra explícita. Ensaio S91 confere se pesos de expansão/retração de uma Ustr bastam; demais campos podem exigir deformação local conjunta.

**20h15 BRT — resultado S91:** [relatório](RESULTADO-USTR-ELASTICIDADE.md), 45/45 volume exato e reciprocidade, 0/45 grau máximo≤14. Alterar apenas o peso global da Ustr nova (centros imóveis) resultou em grau máximo15–16. Não refuta deformação direcional/territórios não convexos. Paulo acrescenta: “Pensei inclusive que esse do decaedro não precisa ser homogêneo. Então você pode ter uma protuberância mais longa e outra mais curta”. S-94: setores não homogêneos; comprimentos diferem conforme deformação direcional; geometria do octaedro truncado regular é referência inicial não molde rígido. Alcance físico, necessidade de suporte aos Uints e contato de spikes continuam requisitos. Candidata concreta para teste: subdividir setor da Ustr A na direção de vizinha B, colocando nova Ustr C num subvolume contíguo à face A–B; a fronteira completa passa de A–B a C–B e surge A–C, sem aumento de grau de A/B e sem mover somas. Em BCC ideal pode-se usar um tronco de pirâmide radial; em território arbitrário usar geometria efetiva. Trata-se de construção candidata, não regra aprovada de troca de ligações em uso. Auditar alcance e causalidade: não presumir equivalência A→B / A→C→B.

**20h15–20h17 BRT — teste S94 autorizado ('Perfeito, faz o teste então com essa possibilidade'):** bancada de subdivisão direcional, revisão 78f816035ca3134f3e1baa020e2b89b805b195da. Seis configurações BCC com passos 50,890706/42/40/38/38/29µm, jitter 0/0,5/1/2/2/5 µm. Cada face de cada célula é testada em três profundidades de frusto (1/4, 1/2, 3/4) como subvolume para Ustr intermediária C; centro C arredondado para pm dentro do frusto. A e B ficam fixas. Certifica volumes por dois cálculos racionais independentes (diferença das pirâmides e triangulação do frusto), mantém demais vizinhas por construção, e verifica alcance máximo 25µm, posição das Ustrs (somas diâmetro8µm), interseções dos eixos A–C/C–B nas faces e comprimentos originais de protuberância 10–25µm. Testa candidatos de posição escolhidos geometricamente, não nascimento causal conforme PCRT; não constitui conexão física, não resolve incidências em trânsito e não presume equivalência entre trajetos. Verificar se partes independentes de cobertura e comprimento se sustentam simultaneamente. Sem alteração no motor.

**20h19 BRT — resultado S94:** [relatório](RESULTADO-USTR-DIRECIONAL.md), 13.638/13.638 cobertura exata, 9.072/13.638 cumprem juntos os critérios geométricos (grau≤14, alcance25 µm, distância entre centros dos somas≥8 µm, eixos de ligação atravessam interior das faces). Quatro grupos: passos42/40/38/38µm e jitter0,5/1/2/2µm. Não é teste de suporte de todas as Uints ou de conexão material. 0/13.638 respeitaram quatro comprimentos radiais antigos de 10–25µm; alguns eixos ficam abaixo do raio do soma e são fisicamente inválidos. Não fixar novo mínimo sem pesquisa/teste. Paulo celebrou e pediu, condicionado ao êxito, vídeo da ligação/deformação e fechamento das lacunas. Preparar visualização dos estados geométricos exatos e interpolação claramente identificada como ilustração, não dinâmica já implementada. Critérios de escala/posição da nova Ustr ainda não são regra do PCRT.

**20h23 BRT — vídeo direcional:** [animação MP4](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/ustr-rosa-ventos/midia/USTR-deformacao-direcional.mp4), [geometria](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/ustr-rosa-ventos/midia/geometria.json), run 52636066407, commit de mídia 9e3002b. 10s, 240 quadros, 1120×800, H264, decodificação verificada; quadro final inspecionado. Primeira renderização (52635847373) falhou apenas pela indisponibilidade do codificador ffmpeg do runner, resolvida pelo pacote portátil. Caso real do ensaio: passo42µm, jitter0,5µm, semente1701, A31/B30, t1/4, C cabe no frusto com raio de soma4µm e alcance máximo13,131774µm. Quatro eixos 5,191425/7,787136/7,786100/20,762932µm; não passam intervalo anterior 10–25µm. Visualização interpolada entre estados certificados, não trajetória temporal simulada. Entregue link a Paulo. Sem mudança no motor oficial.

**20h51 BRT — retomada dos três pontos restantes (Paulo: “Sigamos”):** primeiro comprimento mínimo. [Dossiê NB](../docs/literatura-comprimento-protuberancias-ustr-2026-12-29.md): Aten et al. 2022 reconstruíram contatos astro-astro em interfaces, sobretudo leaflets; Savtchenko et al. 2018 e Rǎdulescu et al. 2022 indicam processos terminais na escala 0,5–1,25µm, não ramos primários radiais, e Derouiche et al. 2013 localizam puncta Cx43 também centralmente. Não há comprimento mínimo universal transferível para contato Ustr. Ensaio de sensibilidade [run 52640627594](https://github.com/paulosince/emergence/actions/runs/52640627594), revisão 1099a2df19217269fb8f16500b5b943f31038757: radial >4 (soma), 4,5/4,7/5/5,25/6/10µm, máximo25µm. Reusar 13.638 geometrias S94, acrescentando esfera de soma C inteiramente no frusto, soma A livre da face interna, margem de projeção da ponta de 0,125µm nas duas faces. Critérios geométricos, não prova completa de cones/volume/propagação. Não ajustar settings até avaliar e obter decisão.

**20h54 BRT — resultado de sensibilidade:** [relatório](RESULTADO-USTR-COMPRIMENTOS.md), run 52640627594. Dos 9.072 casos S94 geometricamente qualificados, 4.826 incluem esfera soma C integralmente contida e margem projetada da ponta, soma A livre. Mínimos radiais em µm (máximo25): >4→4826; 4,5→2540; 4,7→1502; 5→912; 5,25→328; 6/10→0. Propõe-se 4,5µm radial (=0,5µm exposto a partir do raio4), sustentado como calibração de ordem de grandeza de processos finos NB, não como medida direta de ramo primário. Resta verificar volumes reais dos cones, colisões e constituição de conexões; possível candidato, aguardar aprovação. Não ajustar para maximizar caso positivo automaticamente.


**21h07 BRT — S-95 aprovada:** Paulo: “Sim”, em resposta à proposta de mínimo exposto de 0,5 µm (distância radial 4,5 µm), mantendo máximo de 25 µm. Registrar em settings; não alterar raio do soma, diâmetros nem capacidade. Evidência NB de ordem de grandeza, não medida equivalente. Geometria completa e implementação permanecem pendentes. Placar operacional Ustr 1/3.

**21h08 BRT — questão 2/3: transição de conexão em uso.** Ao inserir C entre A e B, não presumir que A→B e A→C→B são temporal ou causalmente equivalentes. Proposta para discussão: concluir transmissões que já atravessam a ligação antiga antes de substituí-la; novas transmissões após a troca seguem exclusivamente pelos contatos materiais novos. Distinguir sinal já emitido em trânsito, chegada consumada e futuros eventos; não duplicar, reiniciar, transportar instantaneamente nem conservar forçosamente a latência antiga. A troca deve ocorrer em fronteira causal local, mantendo S-84 e 14 protuberâncias; verificar o caso de uma nova emissão enquanto o contato antigo termina e os novos ainda não existem. Aguardando decisão do responsável.

**21h08 BRT — formulação final da questão 2/3 apresentada:** preferir causalidade física à drenagem obrigatória proposta inicialmente. Se o sinal já atravessou a junção antiga A–B, segue em B; se a junção se desfizer antes da travessia, a transmissão por ela é interrompida; sinais posteriores passam pelos novos contatos A–C–B somente quando materialmente constituídos, com seus próprios atrasos. Sem buffer artificial, duplicação ou entrega garantida; não presumir o efeito sobre sinal ainda em uma protuberância deformada, a ser especificado de acordo com geometria e transporte. Aguardando decisão de Paulo.


**30/12/2026 08h03 BRT — correção S-96 (Paulo):** “Calma lá… tem algo errado aqui e eu notei isso no vídeo, mas não quis gastar tokens na hora, mas agora preciso. Se A e B (estamos falando de Ustrs) já estão conectadas… não há motivo algum pra surgir C entre elas… não deveria acontecer”. Acrescentou: “Isso estava errado no vídeo também”. A bancada e animação S94 impuseram uma terceira Ustr em um contato existente para testar a geometria; isso não é um gatilho de nascimento válido. Retirar a interposição como proposta operacional e a pergunta 2/3 sobre transição automática A–B→A–C–B. Não apagar resultados numéricos: são provas condicionais de partição/alcance, não evidência de constituição ou plasticidade guiada por necessidade. Reclassificar vídeo como contraexemplo de cenário causal inválido. Manter regra S-59 de expansão por necessidade; recuperar condições de suporte e volume livre, preservar contatos existentes quando não há causa para mudá-los, e só discutir reorganização se houver necessidade real independente. Mínimo S-95 permanece calibração aprovada, mas a bancada de interposição não demonstra que esse comprimento é necessário em nascimentos válidos. Não há teste novo nem modificação no motor.


**30/12/2026 08h06 BRT — S-97: precedência de expansão sobre nascimento.** Paulo: “Só surge entre se houver espaço vazio de esferas de influência de duas, onde não dá mais para simplesmente aumentar a influência (já está no máximo da regra)”. A expansão dos territórios existentes precede a constituição de nova Ustr; um nascimento entre duas requer uma lacuna territorial residual que não possa ser coberta dentro dos limites vigentes. Não criar C em uma ligação funcional, nem aplicar corte de frusto como mecanismo de nascimento. Distinguir volume sem influência, volume material disponível e quantidade de Uints servidas. A próxima bancada causal deve começar de territórios com lacuna real (situações recuperáveis e irrecuperáveis por expansão), respeitar alcance e contatos, e conferir a necessidade da nova Ustr; não escolher a sua posição a priori pelo observador. Aprovada a regra funcional, teste e implementação pendentes.


**30/12/2026 08h07 BRT — S-98:** Paulo: “E aí sim, as influências anteriormente ‘esticadas ao máximo’ se acomodam em relação a C”. Sequência correta: lacuna inicialmente observada → tentativa de expansão das Ustr existentes respeitando limites → se lacuna residual persistir, nascimento justificado de C → deformação/retração dos territórios anteriores para acomodar C sem deslocar somas → ajuste das protuberâncias e constituição material dos novos contatos. Não usar uma ligação A–B preexistente como sítio de nascimento. A próxima bancada deve verificar essa sequência e separar casos que já se resolvem antes do nascimento de C. Não fixar uma forma final ou posição por uma classificação global que ignore a causalidade local. Nenhum novo teste executado nesta confirmação.

**30/12/2026 08h17 BRT — retomada (“Seguimos?”):** bancada S97/S98 de corredor volumétrico local, com A/B fixas, distância d=12–120µm mais casos a ±1pm dos limites 50 e 100µm, meia largura transversal w=4/6/8/10/12/15µm e alcance inicial ilustrativo 15/20/25µm. O alcance máximo aprovado permanece 25µm; classificar cobertura inicial, possibilidade de expansão sem nascimento, lacuna lateral (não autoriza C no eixo), lacuna axial residual após expansão máxima e se uma candidata C no ponto da demanda permite cobertura do corredor e contatos. C não é inserida se o ponto já for atendível; candidato insuficiente não é declarado sucesso. Usar aritmética inteira/racional e verificar vértices, volumes, não colisão dos somas e margem de diâmetros no setor, não todo o conjunto de 14 protuberâncias. Não é teste causal do motor nem geometria definitiva de todos os territórios. [Bancada](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/ustr-rosa-ventos/lacuna_residual.py), [run 52738946177](https://github.com/paulosince/emergence/actions/runs/52738946177). Nenhuma mudança oficial do motor.

**30/12/2026 08h18 BRT — resultado:** [relatório S97/S98](RESULTADO-USTR-LACUNA-RESIDUAL.md), run52738946177 concluído com sucesso: 2.034 casos, 313 previamente cobertos, 215 solucionados apenas por expansão, 192 com lacuna lateral mas sem lacuna axial (não autorizam C no eixo), 579 lacuna axial e C candidata cobre corredor, 735 lacuna axial mas uma C é insuficiente. C no ponto da demanda é hipótese geométrica local e não regra geral de nascimento; outras Ustrs podem alcançar esse ponto. Exemplo d52/w8: expansão máxima deixa lacuna axial de2µm, nova C x26µm e contatos candidatos x13/39µm; soma C pode ocupar volume anteriormente influenciado, não matéria existente. Não houve interposição em conexão funcional. Sem mudança de motor integrado.

**30/12/2026 08h19 BRT — questão 3/3: distribuição física inicial.** [Pesquisa NB](../docs/literatura-densidade-ustr-2026-12-30.md): Fuentes-Santamaría et al. 2019 documentam heterogeneidade GFAP no núcleo coclear, sem contagem volumétrica transferível; domínio de Bushong CA1 65.900µm³ equivale aproximadamente a 15.175/mm³ sob tesselação; não é contagem direta. Referência BCC perturbada, passo42µm, jitter ±0,5µm por eixo, densidade nominal ~27.000/mm³ onde houver rede inicial; no estado inicial do teste anterior grau14, alcance23,82974µm. Proposta: usar como candidata de partida (não densidade ótima nem medida NB), sorteio condicionado e registro canônico, aplicada apenas aos volumes inicialmente semeados; comparar densidades e crescimento sob demanda S96–98. Verificar bordas e capacidade 8 Uints, colisões, material, cobertura, contatos e custo. Aguardando decisão.

**30/12/2026 08h21 BRT — S-99 aprovada:** Paulo: “Sim” à referência BCC passo42µm e jitter até±0,5µm/eixo como candidata inicial para comparar densidades e expansão sob demanda. Não é escolha definitiva de densidade ótima, não é medida NB, não preencher Sdom inteiro. 3/3 questões operacionais de Ustr discutidas (comprimento, causa/acomodação do nascimento, referência inicial); implementação e auditoria ainda pendentes. Preparar mecanismos em branch de auditoria, respeitando as decisões S96–98 e separando configuração de estado efetivo.

**30/12/2026 08h22 BRT — início da implementação S99:** branch auditoria/v21-t25-influencia, módulo `ustr_semeadura.rs` gera candidatos em células BCC de região explicitamente passada, sem criar unidade, ligação, território ou iniciar V21. Chaves espaciais estáveis por sítio e seed, pm inteiros, jitter por sorteio com rejeição de viés modular, erro explícito para overflow/capacidade, não clampa borda. Guarda contra alcance máximo é somente predicado radial; estar dentro não significa possibilidade comprovada de expansão, estar fora de todos os centros relevantes não é autorização automática para nascimento. Registro de posições reais, não recálculo pelo frontend. S92/S95/S99 catalogados sem alterar protótipo antigo de geometria/1, que permanece histórico. CI debug/release e referência Python de 1.250 pontos (5 seeds), confirmação de não colisão entre somas candidatos e fronteiras aritméticas. Revisão 1f89ef84571ac579074e2b1bc8671f024c8ff33d. Aguardando execução.

**30/12/2026 08h24 BRT — S99: implementação parcial validada.** [Relatório](RESULTADO-USTR-SEMEADURA-S99.md), run52739634784: 51 testes debug e 51 release, traço idêntico byte a byte, referência Python 1.250/1.250 posições exatas, 155.625 pares sem colisão de somas candidatos. Distância quadrada mínima 1.223.294.971.120.566 pm². Não é teste de ocupação com unidades existentes, geometria das 14 protuberâncias, novas ligações, cobertura de região finita ou expansão. Próximo componente: geometria material e contratos de contato/ocupação; integrar sem substituir relação física por mera adjacência e sem usar o protótipo histórico de geom/1 como fonte atual.

**30/12/2026 08h25 BRT — questão de nomenclatura (Paulo):** “Aproveitando… spike, protuberância… qual é o nome dado no NB?” [Bushong et al. 2002](https://pubmed.ncbi.nlm.nih.gov/11756501/) utilizam primary branches/processes; [Aten et al. 2022](https://doi.org/10.1016/j.pneurobio.2022.102264) descrevem root/branch/branchlet/leaflet em reconstruções 3D. Ramos primários partem do soma; branchlets são ramificações menores, leaflets processos finos; endfeet são terminações especializadas perivasculares, não o nome genérico. Proposta terminológica: **prolongamento da Ustr** (inspirado em primary astrocytic process), evitando spike (potencial de ação) e confusão com ramos da Upro. A geometria abstrata de 14 não equivale à morfologia NB. Sem renomeação de código ou documentos normativos até decisão de Paulo.

**30/12/2026 08h28 BRT — S-100:** Paulo aprovou explicitamente: “Prolongamento”. Novo termo canônico: prolongamento da Ustr, plural prolongamentos. Não altera número14, dimensões, regras de contato, expansão ou propagação. Registros históricos preservados e novos contratos utilizam nomenclatura aprovada; migração dos schemas antigos, se necessária, versionada.

**30/12/2026 08h46 BRT — controles prospectivos da expansão (S97–S99):** A configuração BCC aprovada permite um controle determinístico de ausência de lacuna radial. Onde todos os sítios nominais relevantes estão ocupados, o raio de cobertura ideal é 42√5/4 µm; com jitter limitado a ±0,5 µm/eixo, pela desigualdade triangular o centro mais próximo fica a no máximo 42√5/4 + 0,5√3 ≈ 24,344739 µm. Limite superior inteiro conservador: 23.478.714 + 866.026 = 24.344.740 pm < 25.000.000 pm. Isso não prova influência direcional, contato material, capacidade de suporte, cobertura em bordas recortadas ou nascimento. Controle positivo pareado: remover o sítio de centro de uma célula BCC e colocar uma demanda de teste no seu centro nominal, mantendo passo e jitter; os demais centros ficam a pelo menos 42√3/2 − 0,5√3 ≈ 35,507042 µm. Ausência de sítio sem demanda não autoriza nascimento. Controle de regressão local S98: A=(0,0,0), B=(52,0,0), demanda q=(26,0,0), D=(26,20,0), coordenadas em µm. Embora q esteja fora do alcance máximo de A e B, se D já puder atender efetivamente q no cenário de teste, não nascerá C por essa suposta lacuna. Incluir estes casos na próxima bancada pertinente, separando alcance radial, influência, contato, espaço material e mediação efetiva; não configurar resultado esperado como gatilho do motor. Sem execução nova nem alteração de settings, semeadura S99 ou motor oficial. São deduções geométricas e casos de controle planejados, não resultados empíricos nem testes oficiais da V21.

**30/12/2026 08h51 BRT — S101, componente candidato de geometria dos prolongamentos:** Paulo pediu prosseguir (“Não para, não para, não para não”). Na branch `auditoria/v21-t25-influencia`, implementação de certificado de geometria inicial: usar centros efetivos da semeadura S99 (não a distância nominal), exigir exatamente 14 vizinhos locais e verificar o comprimento radial, disco terminal inteiro contido no alcance, somas, margem das faces contra terceiros e separação angular suficiente para impedir interseção dos frustos radiais fora do soma. O disco terminal comum está na bissetriz dos centros; armazenar numerador (a+b) e denominador 2 como descrição de fronteira geométrica, não como nova coordenada física de Sdom, nem arredondá-lo para declarar ligação. Base de raio 0,8 µm e contida no soma, disco final de raio 0,125 µm; referência analítica convexa, não ocupação discretizada. Sem converter proximidade em registro de conexão ou presumir equivalência entre geometria contínua e quanta de 1 pm. Borda, sítio ausente, grau incompatível ou margem inconclusiva devolvem erro explícito, sem inventar posições para prolongamentos não conectados. Eixos e discos candidatos não constituem ainda as Ustrs. GitHub Actions compara 270 centros interiores em cinco sementes, 3.780 prolongamentos candidatos, debug/release e oráculo Python inteiro independente; a condição de contato em face é verificada contra todos os demais centros e os controles de lacuna pareados foram incluídos. Revisão `2541dba0fcf199e0fd4ef7ae536564de9f80c410`. Resultado pendente. Não modifica motor oficial nem inicia V21.

**30/12/2026 08h52 BRT — S101 validado no âmbito geométrico.** [Relatório](RESULTADO-USTR-PROLONGAMENTOS-S101.md), run 52744071224: debug/release, comparação exata e oráculo independente aprovados. 270 centros interiores, 3.780 prolongamentos geométricos candidatos, 937.440 comparações de face com terceiros, 24.570 pares angulares, controles radiais pareados em cinco sementes. Nenhum desses certificados cria ligação material discretizada ou transporte. Próxima etapa: testar correspondência entre o disco comum e voxels efetivamente ocupados, sem arredondamento ou equivalência presumida, incluindo pontos médios de coordenadas ímpares; decidir o tratamento de voxels de fronteira com base nas consequências constitutivas. Sem alteração no motor oficial.

**30/12/2026 08h54 BRT — S102, testemunhos discretos de contato:** Ao passar da referência geométrica S101 à grade de 1 pm, não presumir que um ponto médio fracionário equivale a uma coordenada do universo nem declarar duas células ocupando o mesmo volume. Bancada implementa uma convenção candidata de células centradas nos índices de voxel, classificando centros por distância quadrada aos dois somas, com a geometria da ponta respeitada (subconjunto de frustos por projeção e raio terminal). Comparar três políticas prospectivas para centro exatamente na fronteira: vazio, lado do soma lexicograficamente menor, lado do maior. Nenhuma política é eleita pelo resultado; não transformar o primeiro contato testemunhado em centro de transmissão ou ligação. Testar contatos por faces entre índices cuja distância Manhattan é de exatamente 1 pm, sem dupla ocupação e sem tolerância float; janela local 4³ é testemunho, não área total. Controles ideal axial com ponto médio inteiro, ponto médio de meio pm, casos extremos e invariância à ordem da dupla. Repetir os 3.780 candidatos S101 e registrar quantidade de contatos, posições diferentes e empates de fronteira. Oráculo Python usa diferença de quadrados, produto vetorial e enumeração de face-adjacências. Revisão `571eef7339827b49bee319983740c661ae36d588`, GitHub Actions. Resultado pendente; nenhuma alteração oficial, sem congelar política de ocupação.

**30/12/2026 08h55 BRT — S102 resultado:** [relatório](RESULTADO-USTR-CONTATO-S102.md), run 52744581907, debug/release e oráculo Python confirmados. 3.780/3.780 testemunhos de contato face-a-face nas três políticas, 453 casos com centros sobre a fronteira, 4 casos com primeira face distinta entre as duas atribuições. Controle axial ideal com ponto médio inteiro: deixar a fronteira vazia gera uma camada de 1 pm sem contato, atribuir a qualquer dos lados produz contato, porém em posições distintas; com ponto médio meio pm a política vazia também produz contato. Contagens iguais não equivalem a posições/tempos iguais: manter as políticas explícitas, sem eleger uma por conveniência. A próxima implementação classifica o frusto integral e o soma sem floats, deixando a política de fronteira parametrizada e sem presumir ocupação real ou transporte. Nenhuma alteração de motor oficial.

**30/12/2026 08h57 BRT — S103, classificação integral candidata:** após S102, implementar a pertença de centros de voxels em esfera e no frusto radial S101, com as três políticas de fronteira explícitas, sem default. O eixo determinado pelos centros inteiros tem comprimento √N/2; base de raio RB no plano axial √(R²−RB²); seção radial interpola até RT no plano terminal. Comparações exatas de somas, rádios, projeções e extremos. No interior, reduzir a inequação de raio a limites intervalares de raízes calculadas por resto inteiro, refinamento em 0/8/16/24 bits fracionários; não transformar arredondamento ou overflow em decisão de ocupação: se ambos os limites não permitem decidir, devolver `Indeterminado`. Oráculo independente usa interpolação da seção por frações racionais e limites de 80 bits construídos por isqrt inteiro arbitrário, não a fórmula reduzida do Rust. Cinco orientações, posições perto da superfície, fronteiras e extremos; debug/release. Revisão `609396b9f4645248167bb39f69d36e0bc05f05b6` no GitHub Actions. Nenhuma rasterização integral ou ocupação física oficial; não é teste V21.

**30/12/2026 08h58 BRT — S103 resultado:** [relatório](RESULTADO-USTR-OCUPACAO-S103.md), run 52745040261. Classificador integral: 6.420/6.420 decisões coincidentes com oráculo racional independente, 3.830 fora, 2.590 dentro, nenhum indeterminado no corpus; debug/release byte a byte. 59 testes por perfil. Não elimina a possibilidade de indeterminação futura, não prova equivalência entre ocupação analítica e discreta. Prosseguir para consulta de material em rede de candidatas, distinguindo identidade geométrica, exclusividade, conflitos, indeterminação e efetiva presença de ambas as Ustrs. Sem mudança no motor oficial.

**30/12/2026 09h00 BRT — S104, integração de consulta material candidata:** combinar certificados S101, testemunhos S102, classificador S103 e índice T26. Centros de referência/halo não constituem unidades por aparecerem na semeadura; o mapa material recebe explicitamente identidades e centros participantes. Consultas retornam identidades certas e indeterminadas, distinguindo soma/prolongamentos e sem mascarar colisões; unicidade só se uma identidade certa e nenhum indeterminado. Antes de produzir um contato candidato, exigir duas unidades participantes, geometria recíproca, células vizinhas face-a-face e confirmação de identidade material exclusiva dos dois prolongamentos. Não registrar ligação S64 nem transmitir. A política de fronteira permanece parâmetro explícito, sem escolher por conveniência. Comparar consulta indexada e exaustiva, duas escalas de índice e ordem inversa, cinco sementes, 54 interiores por seed, três políticas e todos os pares de unidades; oráculo Python reconstrói posições a partir de sementes, pares, identidades de prolongamentos, faces e exclusão de terceiros. Revisão `9867567ea9e7b0423b50c2e4c79a9a80390ae64b` (branch de auditoria). Resultado pendente; modelo de material candidato, não ocupação real do motor nem teste oficial V21.

**30/12/2026 09h01 BRT — S104 resultado:** [relatório](RESULTADO-USTR-MATERIAL-REDE-S104.md), run 52745417400, 61 testes por perfil; igualdade byte a byte debug/release. 21.465 pares (três políticas), 3.495/3.495 contatos candidatos entre unidades participantes, 17.970 pares sem vizinhança e nenhum inconclusivo no corpus; 7.800 consultas confirmadas por índice/exaustivo, duas escalas e ordem inversa; oráculo independente confirma 1.733.520 comparações com terceiros. Halo não vira unidade, e ausência de unidade não cria contato. As políticas ainda não são equivalentes em localização (S102); permanecem explícitas. Próximo: persistir estado geométrico e identidades em registro versionado, sem ressorteio. Sem vínculo S64, transporte, integração oficial ou teste V21.

**30/12/2026 09h03 BRT — S105 registro geométrico candidato:** atender S82/S87 sem ressorteio pelo frontend ou na restauração. [Relatório](RESULTADO-USTR-REGISTRO-S105.md), run 52745869171; regressão integral S104 run 52745803446. Schema `USTR_REDE_MATERIAL/1` registra política explicitamente, dimensões, centros efetivos de referência, identidades e centros das unidades participantes, identidade inicial e geometria exata de cada prolongamento (normal e numerador da interface); validação por recertificação a partir dos centros registrados, sem RNG. Ordem canônica independente do índice. Resultado: 9 registros, 486 unidades e 6.804 prolongamentos idênticos no oráculo independente, além de posições e IDs maiores que 2⁵³, comparação debug/release e restauração/consultas; corrupção e schema incompatível rejeitados. Não restaura dinâmica, deformação, vínculo nem sinais. Sem alteração no motor oficial.

**30/12/2026 09h05 BRT — S106, registro explícito de enlace candidato:** partindo da rede material candidata restaurável, separar consulta de contato e operação de constituição de enlace S64. O registro candidato empresta a geometria estática de origem, sem persistir silenciosamente através de alteração dessa geometria. Só cria um par se a consulta material confirma duas Ustrs participantes, prolongamentos recíprocos e voxels exclusivos adjacentes; duplicata preserva instante/identidade, tentativa sem testemunho ou unidade ausente não cria vizinhança; ordem temporal anterior é erro explícito. A adjacência consultável contém somente registros constituídos, ainda sem encaminhar sinal, implementar plasticidade ou decidir trajetos/latências. Ensaio com 54 interiores, três políticas, todos os pares e oráculo BCC independente da contagem esperada. Revisão `8cd7e4f164962e9ab37ed52f9b8c308866cb54d6`. Resultado pendente, sem mudança do motor oficial.

**30/12/2026 09h06 BRT — S106 resultado:** [relatório](RESULTADO-USTR-ENLACES-S106.md), run 52746216294, 63 testes por perfil. 233 registros candidatos por política e 1.198 pares recusados em 54 unidades; oráculo BCC confirmou a contagem, debug/release idênticos. Nenhuma consulta cria enlace, duplicata preserva instante e ausência não cria vizinho. Registro estático candidato, sem transporte/plasticidade nem integração oficial. **S107 iniciado:** persistir registros de enlace separadamente da geometria, apenas enlaces explicitamente constituídos, instante e testemunho exatos; restaurar contra o mesmo modelo material sem criar os demais enlaces geometricamente possíveis, preservar último instante mesmo se última tentativa foi recusada; rejeitar registro incompatível. Revisão `295b27f0e02482b25ce5fd5528a4879c2aa19c33`, run 52746417991 pendente.

**30/12/2026 09h07 BRT — S107 resultado:** run [52746417991](https://github.com/paulosince/emergence/actions/runs/52746417991), 64 testes por perfil, S106 preservado e registro separado de enlace restaurado nas três políticas, 9 enlaces no estado gravado, instantes maiores que 2⁶⁴ fs preservados, pares geométricos não registrados continuam sem enlace, tentativa posterior recusada preserva último instante, alterações de testemunho rejeitadas. Não restaura transporte. 

**30/12/2026 09h07–09h08 BRT — S108 aprovada e esclarecida:** Paulo: “Um lado assume o voxel”; em seguida: “Com isso não quero dizer que ambos fiquem com um espaço semiaberto”. Um voxel inteiro de 1 pm³ tem dono único; não dividir cubo nem criar matéria/espaço semiaberto. O contato testemunhado se dá entre cubos inteiros de proprietários distintos que compartilham uma face. Para a rede inicial, atribuir o caso de centro sobre interface ao menor centro espacial lexicográfico, sem recorrer ao ID/cadastro. Ocupação pré-existente durante crescimento permanece com seu dono; a concorrência exatamente simultânea ainda exige regra própria. Preservar controles S102, declarar a convenção de propriedade e distinguir forma analítica usada para classificar centros da matéria discreta autoritativa. [Settings](../docs/settings-fontes.md). A implementação candidata `nova_inicial` e a leitura específica do registro inicial usam apenas a política aprovada; leitores experimentais continuam capazes de verificar alternativas e não aceitam geometria deformada como inicial. Revisão `0e934b0c20b2704ae056c6284f971c29649fcff5`, teste pendente. Nenhuma mudança no motor oficial.

**30/12/2026 09h09 BRT — S108 passou:** run [52746832122](https://github.com/paulosince/emergence/actions/runs/52746832122), 65 testes debug/release; teste explícito do voxel inteiro de dono único, contato por face adjacente, recuperação da configuração inicial aprovada e rejeição das políticas de controle nesse leitor, além do oráculo S104 sem divergência. Não é prova de ocupação do motor integrado. **S109 iniciado:** S36 fixou 60 µm/s = 3 pm/50.000.000 fs; S37 aprovou teto por quantum na V20. Traduzir aos novos quanta de 1 pm/1 fs: teto por pm 16.666.667 fs; distinguir de teto ao fim do comprimento efetivo (50.000.000 fs para 3 pm contra 50.000.001 fs pelo teto por quantum). Aritmética inteira, overflow explícito e avanço acumulado de um mesmo percurso independente de segmentação; não assumir que uma trajetória física seja a distância euclidiana ou Manhattan entre centros. Testar 1.005 distâncias, oráculo de frações racionais, debug/release; revisão `7269b2d055609ccf7938eff4be4079dd8e32160f`. Sem decisão de caminho ou propagação no motor, sem alterar S37 por conveniência.

**30/12/2026 09h12 BRT — S109 resultado e correção de bancada:** run inicial 52747018123 passou Rust debug/release e traços, mas o oráculo falhou na asserção final de número de casos: 1.005 declarado incorretamente; código gera 1.000 + 6 = 1.006. Corrigida apenas a contagem no workflow, sem alterar cálculo ou expectativas dos casos (commit 3ef3592df16121f85bd6aa88da65cacb7d060127). Run [52747334147](https://github.com/paulosince/emergence/actions/runs/52747334147) aprovou referência racional. Para 1 mm, o teto por quantum de 1 pm aumenta o atraso em 333.333.333 fs sobre o teto único racional (aprox. 0,333 µs); esse resultado não presume equivalência à V20, nem modifica S37. O acumulador não acrescenta custo de arredondamento por segmentação do mesmo percurso; capacidade excedida preserva estado.

**30/12/2026 09h12 BRT — S110, questão de métrica:** perguntado a Paulo se comprimento geométrico ou contagem ortogonal de faces deve medir o percurso efetivamente constituído. Exemplo: diagonal de (21,21,21) µm tem norma 36,373067 µm e distância ortogonal 63 µm, sem equivalência temporal. Recomendação: régua geométrica inteira, conservar quadrado da distância e somente quantizar a leitura quando necessário; contato continua face-a-face entre voxels inteiros. Aguardando decisão. Implementados separadamente na régua `DistanciaEntreVoxels` quadrado exato, limites inteiros de raiz e leitura ortogonal; centralizada a raiz inteira utilizada em S103 (regressão 52747370590 aprovada). A razão de velocidade é lida do contrato S36 existente; S110 compara teto temporal direto de uma distância algébrica, teto da leitura em pm + S37 e teto ortogonal, sem converter nenhum deles automaticamente em trajeto físico ou agendamento. Bancada toma os endpoints dos testemunhos e somas reais de S104 com política S108, mede 3 segmentos candidatos por enlace (soma–voxel, face, voxel–soma), não prova percurso integral. Oráculo inteiro verifica as inequações de teto e a leitura das duas métricas. Revisão `b64a80560cc05c72ed8710b0ba8be24edbe94ffd`, run 52747477090 pendente. Nenhuma alteração oficial.

**30/12/2026 09h13 BRT — S110 resultado:** [relatório S109–S110](RESULTADO-USTR-REGUA-TEMPO-S109-S110.md), run 52747477090. 3.495 segmentos candidatos (1.165 pares iniciais S108), respostas idênticas debug/release e oráculo inteiro; maior razão atraso ortogonal/geometria direta 521885627104379/301310925527836 ≈1,73205. Distância ortogonal não equivale ao comprimento geométrico; não instalar transporte por conveniência. **S111 iniciado em paralelo:** guarda da demanda S96–98: sempre separar ausência de demanda, apoio efetivo, possibilidade de expandir, cobertura territorial com falta de capacidade, evidência incompleta, lacuna radial (nenhuma Ustr PRESENTE alcança) e lacuna residual espacial com prova de expansão esgotada. Exigir todos os centros presentes localmente; centro de halo/nominal não constitui apoio; capacidade não é lacuna espacial; não autorizar nascimento ou escolher ponto sem espaço material e acomodação. Testes do terceiro fora do eixo, cinco controles BCC pareados e evidências incompletas; integração com conjunto participante do mapa material candidato. Revisão `828a7598eb53437c63adc5306ffb232a848e2cab`, GitHub Actions pendente.

**30/12/2026 09h15–09h18 BRT — S111/S112 resultados:** [relatório](RESULTADO-USTR-LACUNA-MORFOLOGIA-S111-S112.md), runs 52747811770 e 52748240883 aprovados. Guarda de demanda usa Ustrs participantes, não halo; D fora do eixo, ausência de demanda, indeterminação e capacidade separadas; retorno de lacuna não autoriza nascimento. S112 aceita 14 prolongamentos identificados (livres ou orientados a contato), classificação de extremidade livre sem vizinho fictício, rearranjo candidato mantém ID/soma, registro valida tipo/posição. Não escolher direção ou comprimento inicial dos livres sem regra de território. **S113 iniciado:** mapa candidato geral de formas, com conflitos de dois ocupantes explicitamente expostos, sem dividir voxel nem fabricar ligação; comparação exata com S104 para formas interiores, fixture de duas pontas livres que disputam um voxel, proposta de rearranjo recíproco que atribui o cubo inteiro exclusivamente sob S108. Revisão `5cde3c18fd1d195a9acba82280f045e96d35b61a`, execução pendente. Não commit de ocupação oficial.

**30/12/2026 09h18 BRT — esclarecimento de Paulo sobre transporte:** “Não sei se entendi, mas minha proposta de ‘trilho de percorrimento’ na rede astrocitária inclui os prolongamentos (como trilhos) e os somas (como estações). Isso responde sua pergunta?” Interpretação: a trajetória é física e organizada por soma/estação, prolongamento/trilho, contato, prolongamento, soma; não saltar entre estações por distância de centros, nem transformar presença de uma aresta em chegada imediata. Questão da métrica retomada com exemplo de trilho de 10 µm na diagonal: comprimento do trilho versus soma dos deslocamentos cartesianos. Aguardando confirmação; o modo de percurso e os instantes de passagem na estação devem ser formalizados sem inventar tempo de trânsito.

**30/12/2026 09h20 BRT — S114 aprovada:** Paulo: “É isso. A área de influência serve para conexão da rede astrocitária e ownership das Uints. Apenas”. Métrica geométrica do trilho efetivamente percorrido, sem contagem de passos ortogonais, sem salto soma–soma ou uso do território como meio de transporte. [Settings](../docs/settings-fontes.md). S113 passou (run 52748514481): mapa material genérico com livres e contato candidato, 1.165 contatos comparados exatamente com referência S104, detecta conflito de duas extremidades livres sem dividir voxel e sem criar enlace; rearranjo mantém identidades e produz candidato exclusivo, sem mudar mapa anterior. S114 topologia passou (run 52748970092): 54 estações, 756 trilhos, três junções explicitamente registradas e 230 pares geométricos não registrados excluídos da topologia; nenhum atalho entre somas. 80 testes por perfil.

**30/12/2026 09h25 BRT — S115 resultado:** [run 52749348329](https://github.com/paulosince/emergence/actions/runs/52749348329), 2.330 certificados de continuidade material da própria forma (81 testes por perfil). Prova de existência de sequência face-a-face por entrelaçamento de passos: desvio <=√3 pm da linha, margem de 2 pm no cilindro terminal, monotonicidade de projeção e pertença ao soma antes da base; passos opostos ao eixo, quando houver, antecipados dentro do soma. A cadeia prova continuidade no modelo candidato de voxels; **não mede o tempo por contagem ortogonal**, nem prova exclusividade global do Sdom. O certificado não transforma o primeiro testemunho em ponto fisiológico único, nem define concentração ou propagação.

**30/12/2026 09h25 BRT — S117 aprovada:** Paulo selecionou “Sim, pelo centro do soma” à pergunta sobre percurso até a estação e saída pelos trilhos restantes, contado também trecho interior a 60 µm/s, sem espera artificial. [Settings](../docs/settings-fontes.md). **S116**, em paralelo, implementa referência territorial inicial de Voronoi limitada ao raio25, exclusivamente consulta de *ownership*; centros participantes, não halo; não transporta sinal nem verifica ocupação material. Run [52749779629](https://github.com/paulosince/emergence/actions/runs/52749779629): 2.970/2.970 sondagens concordam com oráculo independente; 1.350 centros permitem soma Uint inteira na região geométrica, 1.620 têm proprietário geométrico único no centro mas a esfera cruza um limite. Não são Uints criadas ou seleção de critério. Posição de centro, inclusão integral, volume livre e capacidade são distintos; não decidir ownership por conveniência.

**30/12/2026 09h30 BRT — S117, transporte candidato iniciado:** usar trilhos e junções explicitamente constituídos, material certificado, propriedade exclusiva do terminal, centro do soma como estação e relógio/agenda comuns. Entrada de teste no terminal livre, caminhada material até estação, primeiro encaminhamento S84, saída pelos 14 prolongamentos, cruzamento de junção por face, entrada na outra estação; repetição do sinal não reencaminha. Saída de ponta é registro de terminal alcançado, não dispersão química observada. Geometria sem terminal explicitamente definido causa erro, não caminho fictício. Ambas convenções de tempo (teto direto em fs e teto por pm S37) comparadas sem eleger por resultado; mesmas posições e identidades, nenhum float. Agenda prepara consequências em lote antes de publicar; overflow congela a bancada explicitamente. Fixture de 2 somas, 1 enlace e os demais prolongamentos livres; testemunho real candidato do registro S106 como terminal para o percurso testado, não regra definitiva de seleção de junção. Oráculo Python reconstitui os tempos e ordem causal a partir das posições efetivas; traços de todos os eventos debug/release. Revisão `c693df60db7504afdc70237681769ebe8201846f`, run 52750262937 pendente. Nenhuma alteração de motor oficial ou teste oficial V21.

**30/12/2026 09h31 BRT — S117 primeiro revezamento confirmado:** [relatório](RESULTADO-USTR-TRANSPORTE-S117.md), run 52750262937, 85 testes debug/release, traço idêntico e oráculo independente dos eventos. Na bancada de duas Ustrs: entrada terminal → A em 350.000.000.000.000 fs → B em 1.050.000.000.000.003 fs → retorno suprimido em A em 1.750.000.000.000.006 fs, sob teto geométrico direto. S37 por pm: A 350.000.007.000.000 fs, B 1.050.000.054.333.334 fs, retorno suprimido A 1.750.000.101.666.668 fs. Diferença de 54.333.331 fs na chegada B; preservar e auditar, não presumir equivalência. Cada modalidade: dois encaminhamentos novos, 28 terminais de saída e um duplicado suprimido; overflow explícito bloqueia execução. Sem dispersão química, deformação ou ocupação global. **Questão de ownership:** perguntado a Paulo se o owner da Uint decorre de seu centro dentro da influência ou da inclusão integral do soma, mostrando os 1.620 casos S116 que diferem. Aguardando decisão; não criar Uint nem atribuir owner automaticamente por conveniência.

**30/12/2026 09h33–09h36 BRT — S118/S119 resultados:** [relatório](RESULTADO-USTR-OWNERSHIP-DISPERSAO-S118-S119.md). Run 52750734438 aprovou registro de ownership com dois critérios explícitos, capacidade 8 separada, identidade/tempo, remoção explícita e nenhuma criação por saturação. Não atribuir critério enquanto pergunta aguarda Paulo; fixtures não são Uints reais. S119 separa condução do pedido de dispersão (fonte, instante, identidade, geometria terminal, voxel de referência; nenhum alvo, quantidade ou limite artificial). A atualização do transporte antes de incluir o módulo criou revisão intermediária incompleta, sem resultado científico; revisão integrada `3db90536096a699b0a88f73d770a1012a6c1102c` e run 52751178436 passaram. 28 pedidos por modalidade, mesmos eventos temporais; 1 face sem material Ustr na célula terminal livre observada e 0 no voxel de contato da junção. Não assumir que testemunho de junção é local de emissão. Consulta precisa da superfície terminal e de ocupação de todas as unidades antes de liberar. [Pesquisa NB separada](../docs/literatura-dispersao-ustr-2026-12-30.md) distingue D≈0,32 µm²/ms em CA1, captação e alcance dependente de condições; sem parâmetro químico congelado. Não levar sinal pelo campo de influência nem presumir substância/receptor biológico idênticos à abstração Ustr.

**30/12/2026 09h40–09h44 BRT — S120–S122 resultados:** [relatório](RESULTADO-UINT-VOLUME-OWNERSHIP-S120-S122.md), runs 52751652856, 52751883830 e 52752272280 aprovados. S120 exige voxel inteiro testemunhado para declarar colisão com soma ou prolongamento de Ustr, separação estrita suficiente para livre; devolve indeterminado se não prova. S121 mapa de somas Uint: caso tangência a 15 µm com centro de voxel compartilhado é conflito; 15 µm + 1 pm permite índices exclusivos no controle. S122 transação candidata: prepara ownership (não consome vaga), testa/insere material candidato e somente depois registra owner; falha sem estado parcial, rollback/bloqueio caso inconsistente. Critério de ownership ainda parametrizado, centros territoriais devem coincidir com participantes materiais. Não há Upro, volume físico global, gatilho PCRT, convergência real ou Uint oficial criada. Pesquisa de dispersão acrescentou limite analítico do passeio por faces em 1 pm/fs: D≤1/6 pm²/fs, D≈0,32 de CA1 não cabe nesse passeio simples; alternativas preservando segundo momento não garantem equivalência de trajetórias/captação. Sem congelar parâmetros químicos.

**30/12/2026 09h46 BRT — S123 calibração de integração local iniciada:** recuperar decisões recentes evita restaurar guarda antiga: S78 explicitamente permite disparo de origem única, sem significar constituição ou representação por uma só origem. Manter modo instrumental histórico separado; construtor candidato de Uint constituída recebe magnitude de referência da convergência causal (não atribuir por classe, não inventar referência) e parâmetros iniciais S77/S80 (0,7 ms, 1 ms). Comparar `10×m > 3×referência` exatamente em u128; igualdade não dispara, sem float. Verificar extremos refe/m u64, duração inicial incompatível sem mutação, recepção/expiração com refratariedade. Revisão `3c3a8d6b5a1ae203b4cd7fdf6c55ce2747e4f899`, oráculo racional e regressão integral pendentes. A constituição efetiva da referência, Upros, acesso e agenda unificada permanecem por implementar. Sem mudança oficial.

**30/12/2026 09h47–09h50 BRT — S123/S124/S125/S126 resultados:** [relatório](RESULTADO-UINT-UPRO-S123-S126.md), runs 52752549698, 52752909505, 52753437559 aprovados. S123 limiar 3/10 estrito, 2.004/2.004 decisões coincidentes com frações racionais (inclui origem única permitida S78, sem presumir nascimento). S124 vincula identidade de corpo, owner e integrador local, referência constitutiva explicitamente fornecida; repetição do registro não reinicializa estado temporal, conflito não cria integrador; sem relógio próprio. S125 geometria cilíndrica de Upro S69/S70, raio² exato, sequência de bifurcação 160e9→80e9→40e9→20e9→10e9 pm² e piso, preservação de área antes do piso; 3.042 consultas Rust na regressão S126, geometria ainda candidata, trajetórias externas. S126: 300/300 trajetórias, soma de normas geométricas com teto único em fs a 0,37 m/s, oráculo independente; 260 certificadas em 16 bits, 39 em 24, uma em 32; nenhuma decisão por float. Regressão integral 99 testes por perfil, traço idêntico; raiz refinável centralizada, S103 run 52753304437 aprovado. V21 ainda não congelada, integração oficial pendente.

**30/12/2026 09h50 BRT — status a Paulo:** explicou que já há componentes candidatos e provas de estação/ownership/Uint e Upro, mas restam crescimento/guiamento/contato real, dispersão/expansão, PCRT efetiva, agenda causal comum e persistência, congelamento e experimentos oficiais. O gargalo é integração sem pré-engenharia. S127 iniciado: mapa material candidato Upro conserva origem, ramo e trecho, distingue sobreposições e indeterminações, índice versus busca exaustiva, sem converter contato em ligação.

**30/12/2026 09h54 BRT — esclarecimento metodológico de Paulo:** “O que estamos ‘engenheirizando’ são as regras. A física e o cubo mágico. O resto é unir as peças”. Priorizar união das regras/mecanismos já aprovados, sem fazer novas escolhas por conveniência nem multiplicar bancadas isoladas como se fossem resultados constitutivos. S127 run 52753854591 e S128 run 52754052468 passaram: mapa Upro distingue origem/ramo/trecho e consulta unificada do Sdom candidato conserva categorias (Ustr/Uint/Upro), estados de material e domínio físico, sem transformar ausência de material em autorização de volume integral. S129 run 52754387071 passou: basal 0,8 µm/min = 75.000.000.000 fs/pm, teto 58 µm/h => 62.068.965.518 fs/pm; 600 planejamentos pelo oráculo (400 basal, 200 inviáveis; caso ajustado também testado diretamente), marca/procura e reserva S06/S07 independentes, ausência de trajeto explicitamente desambiguada de chegada confirmada. 104 testes por perfil nessa regressão. Não cria caminho, não acelera fora da faixa.

**30/12/2026 09h58 BRT — S130 integração da agenda única:** separar `ProcessadorUstrCandidato` do wrapper com agenda isolada, e preparar/confirmar lotes locais das Uints sem relógio próprio. `MotorCandidato` usa a mesma Agenda/Universo para ambos, preserva constituição, termo de referência e acesso como responsabilidades distintas. Eventos locais simultâneos agrupados antes de cada confirmação; ordem canônica de identidades é formato de registro, não causalidade; prazos de expiração/refratariedade participam da mesma agenda e wakes obsoletos não criam efeitos. Erro interrompe a bancada, sem publicar consequência parcial. A regressão compara traço Ustr integrado ao trace isolado, efeitos Uint completos ao oráculo local com chegadas simultâneas e prazo de liberação; entradas de Uint são explicitamente instrumentais porque ligação Upro→Uint efetivamente constituída ainda falta. Não inventar efeito de dispersão nem acoplar sinal Ustr a chegada de incidência. Revisão `e617fab1a90fc32f2692b3d31394b15f4a67bc67`, run 52754961917 pendente. Paulo pediu os próximos passos após esta tarefa, portanto fechar este ponto e entregar a sequência, sem abrir nova frente de implementação.

**30/12/2026 09h59 BRT — S130 concluído:** [checkpoint e próximos passos](RESULTADO-MOTOR-CANDIDATO-S130.md), run 52754961917. 105 testes debug/release aprovados em cada perfil e traços de transporte, limiar, geometria Upro, atraso Upro e crescimento byte a byte. Agenda global candidata preserva 34 eventos Ustr e 4 lotes Uint integralmente em relação aos processadores isolados, inclusive coocorrência de chegada à estação com incidências simultâneas na Uint, refratariedade e expiração. A ordem canônica da incidência é de registro, não causalidade. Não há chegada Upro material integrada (entrada Uint instrumental), nem prova de representação; não é motor oficial. Encerrada a tarefa atual conforme instrução de Paulo de receber a sequência ao terminar. Próximo ciclo de trabalho: integração completa do percurso/crescimento Upro, dispersão/expansão Ustr, PCRT, agenda e persistência global, congelamento e V21; não abrir bancadas só para produzir contagem de testes.

**30/12/2026 10h31–10h34 BRT — continuação e portagem auditável (S131):** Paulo: “Prossigamos”; esclareceu “Você vai ‘replicar’ em Rust, é isso?”; confirmamos portagem usando a V18 original em Python como referência independente, com equivalência incidência a incidência, sem reescrever de memória. Inspeção dos ramos `main`, `auditoria/v21-t25-influencia`, `claude/v21`, `claude/motor-sdom`, `auditoria/checklist-rust-20261229`: não encontrou a borda auditiva V18 portada e acoplada em Rust; fonte histórica autenticada em `toy-experiments/v18/borda/{coclea,pontos,motor}.py`. V18 produz emissões Utrd antes de refratariedade de Upro virtual e repasses após reserva/refratariedade (magnitude float32). Não equiparar saída V18 pós-porta a Utrd bruta nem criar Upro física por observar evento. Portar primeiro motor de emissão/reservas com operações e estados na ordem original, float confinado ao módulo de hardware; certificação de decisão/quantização para o Sdom posterior. Exportar comandos e tabela da V18 original para comparação de motor, sinais acústicos elementares 500/3500 Hz, pausa e dois ouvidos, trechos consecutivos; instrumentar cópia temporária apenas para observar pré-porta, verificar repasses e contadores bit a bit contra original. Rust compara ponto, instante float64, passagem e magnitude float32, contadores e ordenação em cada faixa; qualquer divergência bitwise impede declarar equivalência. Coeficientes e comando auditivo ainda provenientes de Python nesta etapa; não é porta integral da cóclea nem integração oficial. GitHub Actions revisão `bdc5440bc997c4ce3623ec6f1827dce7f2466c5a`, pendente. Nenhuma alteração em motor oficial ou arquivos históricos.

**30/12/2026 10h39 BRT — S131 resultado:** [relatório](RESULTADO-TRANSDUCAO-PORTAGEM-S131.md), run 52761522329. Motor Rust V18 com os MESMOS comandos cocleares/pontos do Python original: 349.424 emissões pré-porta Utrd, 315.405 repasses pós-reserva virtual, 34.019 bloqueados; zero divergência bitwise de ponto, instante float64, magnitude float32, passagem, contadores, quantidade e ordem. Debug e release idênticos. A instrumentação de pré-porta também preservou repasses/contadores bitwise em relação ao original. Não prova cóclea, aquisição ou ocupação material do Sdom. **S132:** portar reflexo bilateral, FIR causal, retificação, SOS e divisão por kappa em Rust, ler hardware fixo da fonte V18 e comparar comando produzido desde pressão no microfone. Convolução direta é candidata matematicamente correspondente ao FIR, não presumidamente equivalente ao overlap-add FFT de SciPy. Comparar bits de comando, todos os eventos posteriores e também instantes em quanta de 1 fs (teto explicitamente candidato, cálculo IEEE→inteiro exato). Não aceitar diferenças discretas nem ajustar dados. Revisão `3765123cb737db3de42db452a68821f09c93555b` pendente.

**30/12/2026 10h44 BRT — S132 primeira comparação falhou:** run 52762393473; nível bilateral 0 divergências bitwise, mas atenuação apresentou 5.327 diferenças e máxima ~0,308 dB. Diagnóstico: transcrição incorreta no EXPORTADOR de hardware do vetor de atrasos do reflexo, `[0,10,0]` em vez de `[0,10,10]` de coclea.py original. Não é ajuste para bater resultado: corrigida a própria extração da constante já existente (commit 4a0a345edda7bb94a4f0d5ab72588ed86b322e0f). O resultado inicial (um evento a menos, diferenças de ponto/tempo/magnitude) permanece como falha e não mede equivalência do filtro correto. Reexecutar com parâmetro fiel, sem mudança no original nem tolerância. S133 em paralelo: modo somente Utrd desliga repasse/ref virtual, preserva emissão e reserva Utrd; teste exige mesmo ponto/instante pré-porta independentemente da simulação virtual. A execução efetiva ainda não cria Upro física.

**30/12/2026 10h46 BRT — S132 segunda comparação, S133 confirmado:** [run S132](https://github.com/paulosince/emergence/actions/runs/52762757794), referência de hardware corrigida, nível e atenuação reflexos bitwise idênticos. Dos 983.040 valores de comando coclear, 961.721 têm diferença de ponto flutuante, máximo absoluto 1,943e−15 Pa. 349.424 emissões pré-porta e 315.405 repasses virtuais comparados: zero diferenças de contagem, origem, ordem por faixa, passagem ou magnitude float32; 27.098 timestamps binários64 divergentes, dos quais 80 alteram o quantizado por teto em exatamente 1 fs, sem divergência maior. A asserção falhou corretamente: equivalência discreta ainda não demonstrada; FIR direta versus FFT histórica e operações numéricas precisam de investigação. Não aceitar tolerância ou arredondamento escolhido a posteriori. [Run S133](https://github.com/paulosince/emergence/actions/runs/52762655501) confirmou que somente Utrd emite os mesmos eventos brutos bitwise sem simular Upro/refratariedade virtual. O motor das Upros físicas ainda não foi conectado.

**30/12/2026 10h49 BRT — S134: a própria referência não é temporalmente invariável à partição.** [Relatório](RESULTADO-TRANSDUCAO-PORTAGEM-S134.md), [run 52763227015](https://github.com/paulosince/emergence/actions/runs/52763227015). V18 bloco vs classe histórica CocleaContinua, mesmo hardware e ambiente: 949.253 comandos diferem em bits (de 983.040), 26.574 instantes float64 diferem, 94 eventos mudam 1 fs ao aplicar o teto exato. Zero diferenças de origem, comprimento, passagem ou magnitude pós e 349.424 eventos comparados. Rust vs contínua: 86 diferenças de 1 fs; vs bloco (novo run): 84 (antes 80, não identificar causa sem fixar dados binários e ambiente). Portanto não há equivalência temporal demonstrada e não existe um único resultado binário V18 sem fixar sua partição e procedimento. Não redefinir tolerância a posteriori. Paulo informado por mensagem. S135 integra as duas Utrds candidatas sem Upro virtual, entrada pressão física (reflexo) separada de pressão no microfone, saída tipada com identidade e timestamp original/candidato, sem entregar ao Sdom como oficial. Run 52763401599 pendente. Revisão 3853556c69257d34582c10d9edf32fc11dc29302 corrige workflow para continuar em release mesmo na falha esperada do debug. Nenhuma conexão física Upro presumida.

**30/12/2026 10h51 BRT — S135 confirmado:** [run 52763401599](https://github.com/paulosince/emergence/actions/runs/52763401599). Driver candidato completo pressão→reflexo bilateral→duas cócleas→duas Utrds; 349.424 emissões brutas explicitamente identificadas (ouvido, faixa, ponto), timestamp histórico e quantum candidato preservados contra chamadas dos componentes, debug/release, 66 testes de biblioteca aprovados. Upro virtual desativada, nenhuma Upro física criada; não certifica equivalência V18, nem injeta os tempos divergentes no relógio do Sdom. Próxima decisão: contrato físico que determina o quantum de emissão a partir do cruzamento, com precisão sob demanda se fronteira incerta, sem aceitar erro de arredondamento como causalidade; após aprovação implementar e auditar o contrato, integrar a Upro física material e PCRT. Não tratar coeficientes/resposta de ponto flutuante da V18 como lei de referência.

**30/12/2026 11h07 BRT — S136, contrato temporal aprovado por Paulo:** à pergunta “a emissão da Utrd ocorre no primeiro quantum de 1 fs que não antecede o cruzamento do limiar de emissão. Se a precisão calculada não determinar inequivocamente qual quantum é, aumentamos a precisão sob demanda. Preservamos a dinâmica da V18, não a instabilidade do ponto flutuante. Fechamos essa regra?”, Paulo selecionou literalmente “Sim, primeiro quantum não anterior”. Implementar a fronteira de quantum por teto matemático com intervalo certificado e refinamento sob demanda; se os limites não provarem um quantum único, refinar, nunca escolher/tolerar arbitrariamente. Separar o certificado local de cruzamento da certificação upstream (cóclea, reservas, limiares): arredondar resultado de float não constitui garantia física. Não conectar emissões candidatas desacompanhadas de prova ao Sdom como se fossem certificadas.
