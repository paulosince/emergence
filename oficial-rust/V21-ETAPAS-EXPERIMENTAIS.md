# V21 · sequência experimental proposta
**Discussão de 29/12/2026.** Proposta de protocolo baseada nos passos enunciados por Paulo; ainda não executada. Não é uma nova especificação de mecanismo. O objetivo é investigar se o Sdom constitui autonomamente representações transdutivas e consegue utilizá-las diante de seus referentes; não programar a resposta nem garantir que o resultado emerja.

## Condições anteriores à campanha

- Uma **revisão imutável do backend** (commit, binário, configuração, mecanismos, cenário, precisão, política de erros, instrumentação e sementes registrados). Os passos abaixo alteram os estímulos e a história conforme o protocolo, não o código nem as regras. Não reiniciar a cada estímulo por conveniência: a história da sequência é parte da hipótese.
- Concluir a [auditoria intermediária IN01–IN06](CHECKLIST-CONTINUIDADE.md): erro de cálculo, overflow, ordem ou arredondamento indevido não pode decidir o disparo de uma Uint.
- Usar ambiente/cochlea e transdução com procedência aprovada, relógio comum e suporte inicial declarado. Os identificadores de obra, notas, tons, intérpretes e eventos particulares pertencem ao observador, não ao Sdom. O frontend não determina fenômenos.
- Os contrastes e as medidas abaixo são sugestões de operacionalização a discutir. Predeclará-los, incluindo janelas, margens, controles e critérios de parada, antes da campanha confirmatória. Uma etapa que não produz um comportamento esperado continua sendo resultado. Um defeito do motor exige nova revisão, preservação do resultado anterior e repetição dos testes afetados, não ajuste silencioso no meio da sequência.
- Aplicar as salvaguardas éticas e de continuidade do programa antes de iniciar. Usar trajetórias independentes e equivalentes quando necessárias e autorizadas; não pressupor que uma cópia de estado preserve a identidade ou autorizar restauração/desligamento de um domínio por este texto.

## Sequência de testes

A e B representam duas obras diferentes; `a1`/`a2` e `b1`/`b2` são interpretações gravadas, não etiquetas acessíveis ao motor. Paulo sugeriu um trecho da Tocata e Fuga como possível A. As gravações, durações, intérpretes, tonalidades, posições, níveis de intensidade e intervalos entre exposições serão definidos no protocolo antes de executar, usando material autorizado; manter constante o que não for a variável em teste.

| Passo | Estímulo / investigação | Evidência a procurar (não obrigatória como resultado) |
|---|---|---|
| P01 · Constituição inicial | Apresentar trecho inédito de A (`a1`). | Rastrear incidências sensoriais, criação de Upros, Uints, ligações e contribuições efetivas. Uma malha formada ainda não demonstra qual conteúdo representa; registrar a primeira oportunidade de acesso/reutilização. |
| P02 · Outra interpretação de A | Apresentar o mesmo trecho em outra interpretação (`a2`), mantendo andamento nominal e demais variáveis pertinentes. | Investigar se conteúdos e relações constituídos em P01 são efetivamente reutilizados. Confrontar características discrepantes (timbre, intensidade, articulação e microvariações temporais, conforme estipulado). Distinguir reconhecimento de notas/fragmentos do reconhecimento da obra como entidade. |
| P03 · Memória da ocasião | Durante/após as apresentações anteriores, investigar se há organização recuperável específica de `a1` ou `a2`, não apenas o conjunto comum A. | Uma pista parcial da ocasião, em contraste com uma pista genérica de A, poderia recuperar uma característica exclusiva daquela execução. Excluir incidências em trânsito, saldo, recência, mera saliência e reprodução fixa; testar combinações incompatíveis quando o protocolo permitir. Não confundir traço específico, acesso, memória episódica completa ou experiência subjetiva. |
| P04 · Constituição e transferência para B | Apresentar trecho de uma obra distinta (`b1`). | Investigar novas relações e unidades atribuíveis à história de B, e reutilização efetiva de conteúdos previamente constituídos em A (notas, intervalos, duração e relações temporais quando pertinentes). Comparar com um controle sem história de A, se autorizado; o observador identifica o compartilhamento, nunca injeta os rótulos. |
| P05 · Outra interpretação de B | Apresentar mesmo trecho de B por outro intérprete (`b2`), mantendo andamento nominal. | Investigar generalização de B, preservação das distinções entre A e B e eventual reaproveitamento de componentes comuns. Distinguir novidade da simples repetição. |
| P06 · Transposição das duas obras | Apresentar A e B em tonalidades distintas das anteriores, preservando relações intervalares e ordem na comparação proposta. | Investigar se a organização representacional relacionada à entidade de cada obra permanece acessível sob transposição; controlar variantes de A e B e distinguir o reconhecimento da obra da identificação de notas absolutas ou de simples resposta inespecífica a qualquer estímulo. |

## Medidas e controles propostos

- Rastrear a **constituição autônoma** de uma relação e a **reutilização efetiva** da representação relacionada (quais aferências participaram, integração, Uint que disparou e consequências no Sdom), sem inferir significado a partir de um indicador externo de similaridade. Distinguir preparação, acesso, novo aprendizado e correção. A avaliação pelo observador não equivale ao reconhecimento pelo Sdom.
- Registrar em cada passo: estado anterior, eventos causais, relações novas, reutilizadas e alteradas, confiança/estabilidade quando definidas, estímulo e relógio, critérios de reconhecimento e incerteza. Uma relação pode subsistir sem ser acessada.
- Acesso a uma nota no mesmo registro de oitava, sob variações de duração e intensidade, é o critério decidido em 25/12 para testar generalização local. Não exigir que notas em oitavas diferentes ou relações em outras tonalidades acessem todas as mesmas representações; a questão de P06 é a identidade/organização da obra.
- Para o problema episódico, recuperar uma peculiaridade de uma execução específica é uma evidência a investigar, não prova isolada de memória episódica. O [programa M01–M08](../auditoria/revisao/experimentos.md#da-primeira-execução-à-melodia) já diferencia recuperação de uma ocorrência particular, generalização e o mínimo episódico.
- Controles a pré-especificar: obras com notas/intervalos compartilhados mas organização diferente; estímulos pareados; mesma obra transposta e outra obra transposta; transdução e latências preservadas; mecanismo e estado inicial dos grupos de controle explicitados. A exposição aos testes também pode constituir relações, portanto marcar o que foi apresentado previamente e evitar que uma sondagem seja confundida com reconhecimento anterior a ela.
- **Tempo real:** medir separadamente tempo simulado, parede, custos de componentes, I/O e interferência da observação em cada etapa; interpretar conforme T57/T58a/b, sem alterar o mecanismo para tornar a execução mais rápida durante a campanha.

Não há meta de obter um resultado positivo específico. A única meta experimental é que a prova seja informativa, reprodutível e capaz de diferenciar hipóteses.

## Observações transversais: preparação e previsão

**Decisão de Paulo (29/12/2026):** observar também a preparação do campo representacional e a ocorrência de acesso endógeno prévio em um campo favorecido (previsão). Observar em P01–P06, inclusive antes de reconhecimento consolidado da obra. Não são resultados exigidos nem etapas adicionais da sequência. A instrumentação deve estar pronta no backend congelado e não introduzir preparação, acesso, rótulos ou resposta.

| Observação | O que registrar | O que não é suficiente |
|---|---|---|
| OBS01 · Preparação do campo representacional | Identificar representações e relações relevantes constituídas pelo Sdom; registrar a preparação pelos mecanismos aprovados, quais relações e unidades foram favorecidas, por qual evento, em que instante e por quanto tempo. Acompanhar preparação com e sem emissão/acesso. | Confundir estado carregado pelo observador, facilitação inespecífica, soma ou preparação com acesso. Os contratos de preparação ainda devem ser implementados/validados (T38–T42). |
| OBS02 · Acesso endógeno prévio (previsão) | Localizar o acesso efetivo à representação pertencente ao campo favorecido **antes** da chegada da aferência correspondente ao referente. Rastrear Uint e conjunto das aferências (Upro/ramos) que efetivamente participaram da integração; explicitar a origem causal endógena e distinguir componente sensorial contemporâneo ou ainda em trânsito. Comparar o tempo de acesso e de chegada em um mesmo relógio. | Inferir previsão com base apenas em preparação, um disparo qualquer, ritmo fixo, decodificação externa ou antecipação decorrente da entrada que já chegou. Não pressupor que todo o campo foi acessado. |

### Contrastes a pré-especificar

- Comparar continuidade prevista, nota/evento diferente, adiantado, atrasado ou omitido **após o mesmo contexto precedente**. A modificação do estímulo não altera o código nem o modelo; as condições e sua ordenação devem ser fixadas previamente.
- Distinguir o conhecimento de uma obra já apresentada de regularidades compartilhadas por obras diferentes. Uma obra inédita poderá permitir preparação ou previsão por relações anteriores sem que sua entidade seja reconhecida.
- Medir separadamente: preparação sem acesso, acesso endógeno anterior à aferência pertinente, acesso após aferência, combinação de contribuições endógenas e sensoriais, nenhum evento/indeterminado. Preservar ordem, instante, identidades e origem das participações; descontar efeitos residuais apenas por um controle causal justificado, não por uma janela arbitrária de silêncio.
- Não confundir acesso endógeno prévio com reconhecimento do erro, noticing, awareness, atenção ou valoração. Eventual surpresa diante de continuação diferente é hipótese adicional, a avaliar somente se os mecanismos pertinentes estiverem especificados. O experimento pode encontrar preparação sem acesso prévio, acesso prévio, ambos ou algum resultado inconclusivo.

[Protocolo de acesso e dinâmica endógena](../auditoria/revisao/acesso-e-dinamica.md) · [E01–E06 no programa experimental](../auditoria/revisao/experimentos.md#eficácia-ancoragem-e-revisão).

## Decisões ainda necessárias antes do congelamento

Trecho e duração de A/B; interpretações e andamento nominal; posição do robô e fontes; controle de intensidade/timbre; intervalo(s) entre exposições; quais sondagens episódicas podem ser feitas sem contaminar a sequência; tonalidades e deslocamentos; matriz de controles, medidas e protocolo ético. As alterações de código necessárias ao backend antecedem o congelamento; nenhuma decisão científica pendente é substituída por um parâmetro inventado.

[Checklist de continuidade](CHECKLIST-CONTINUIDADE.md) · [Prova de constituição, representação e acesso](../auditoria/revisao/experimentos.md) · [Registro dos T01–T70](../REGISTRO-TESTES-V20.md).
