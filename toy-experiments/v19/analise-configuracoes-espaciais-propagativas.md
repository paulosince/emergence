# V19 — análise das três configurações espaciais propagativas

**Destinatária:** Claudinha  
**Estado:** análise retrospectiva preliminar; não altera o motor nem os dados da campanha.  
**Data:** 01/12/2026

## 1. Terminologia

A V19 compara **três configurações espaciais propagativas**:

- **Faixa 790:** disposição em faixa, percurso de 790 cubos.
- **Faixa 263:** disposição em faixa, percurso de 263 cubos.
- **Compacta 263:** disposição volumétrica compacta, percurso de 263 cubos.

As três são configurações do mesmo experimento, não arquiteturas independentes. A comparação Faixa 790 × Faixa 263 examina o efeito associado à redução do percurso mantendo a disposição em faixa. Faixa 263 × Compacta 263 examina o efeito da reorganização espacial mantendo o percurso nominal. Faixa 790 × Compacta 263 combina as duas mudanças e, isoladamente, não permite atribuir a diferença a apenas uma delas.

## 2. Resposta curta: há uma vencedora?

**Não há uma vencedora geral demonstrada.** A Compacta 263 é a melhor candidata a configuração de referência provisória para continuidade, mas isso não equivale a demonstrar que seja a mais próxima do modelo neurobiológico (NB), a que melhor realiza a teoria em todos os critérios ou a mais rápida computacionalmente.

A avaliação precisa separar três perguntas que não são intercambiáveis.

## 3. Proximidade ao modelo neurobiológico (NB)

**Resultado: inconclusivo; vantagem morfológica provisória da Compacta 263, ainda não demonstrada como maior fidelidade NB.**

- A Compacta 263 é a única das três que distribui a organização em volume, em vez de concentrá-la numa faixa. Isso a torna uma candidata mais plausível quando o aspecto em exame é a organização tridimensional.
- A auditoria geométrica anterior indicou que a Compacta redistribui oportunidades de encontro: cerca de 26% dos pares possíveis ficam na mesma banda e 55% em bandas vizinhas. Na faixa, cerca de 98% ficam na mesma banda. Isso descreve oportunidades geométricas, não coincidências funcionais nem fidelidade biológica.
- A semelhança com a cóclea/nervo auditivo não pode ser decidida apenas por ser volumétrica. Exigiria confrontar dimensões, topologia, distribuição de canais, trajetos, distâncias, atrasos e regras de incidência com o referente NB pertinente.
- A Compacta também não deve ser chamada de “mais biológica” sem qualificar em que propriedade e segundo qual medida.

**Leitura:** se o critério for apenas deixar de ser planar e permitir relações entre bandas vizinhas em três dimensões, a Compacta 263 é a candidata mais coerente. Se o critério for fidelidade NB global, os dados disponíveis não permitem ordenar as três com segurança.

## 4. Comportamento previsto pela teoria

**Resultado: as três satisfizeram parte importante das previsões; a Compacta 263 apresenta o conjunto mais consistente de resultados observados, mas não uma vitória inequívoca.**

Na campanha principal registrada no painel da V19:

- A previsão de reutilização de ramos preexistentes nas apresentações de retorno foi confirmada nas três configurações.
- Para a obra diferente (Chaconne), os critérios de passagem majoritária por ramos preexistentes e de maior nascimento de Uints em territórios virgens foram confirmados nas três.
- A previsão de concentração do reuso nas bandas comuns às duas obras foi confirmada na Faixa 263 e na Compacta 263, mas não na Faixa 790.

Percentual de passagens por ramos preexistentes, conforme os dados da campanha principal:

| Apresentação | Faixa 790 | Faixa 263 | Compacta 263 |
|---|---:|---:|---:|
| Baiocchi | 93,24% | 97,63% | 97,86% |
| Kolodin | 98,32% | 98,50% | 98,87% |
| Coleman | 99,10% | 99,30% | 99,37% |
| Chaconne | 87,12% | 94,64% | 95,82% |

A Compacta 263 apresenta os maiores percentuais nas quatro apresentações. A diferença, porém, é descritiva: sem replicações independentes, estimativa de variabilidade e teste de sensibilidade, não se deve convertê-la em superioridade geral ou evidência de maior capacidade representacional.

**Ressalva de integridade:** a auditoria anterior identificou um defeito territorial na Faixa 263 (Uints fora das listas territoriais esperadas). A Compacta 263 não apresentou esse defeito confirmado. Isso torna a Compacta uma referência retrospectiva mais confiável para análise dos resultados atuais, mas não prova que sua configuração seja intrinsecamente superior. O defeito precisa permanecer registrado como limitação da Faixa 263, não ser apagado pela comparação dos percentuais.

Há também uma discrepância relevante entre o ensaio D e a campanha principal para Baiocchi na Faixa 790 (21,59% no ensaio D versus 93,24% na campanha principal). Não atribuir essa diferença a uma causa sem auditar versões, parâmetros, entradas e condições exatas.

## 5. Eficiência computacional

**Resultado: não há medição direta suficiente para declarar uma vencedora em tempo de execução.**

As contagens estruturais da campanha principal fornecem indicadores de carga produzida, mas não são medidas de tempo de CPU, memória de pico ou custo energético:

| Indicador | Faixa 790 | Faixa 263 | Compacta 263 |
|---|---:|---:|---:|
| Uints | 55.030 | 62.032 | 41.588 |
| Ramos | 435.646 | 501.919 | 343.291 |
| Pares | 103.298 | 119.304 | 71.733 |
| Pares com reuso de Uint | 48.096 | 57.099 | 30.107 |
| Ustr | 5.552 | 5.552 | 6.739 |

Leitura estritamente descritiva:

- **Faixa 790:** não é a mais econômica em volume estrutural; produziu mais ramos que a Compacta 263, embora menos que a Faixa 263.
- **Faixa 263:** apresentou o maior volume de Uints, ramos e pares; é a configuração com maior carga estrutural nesses indicadores.
- **Compacta 263:** apresentou os menores totais de Uints, ramos, pares e pares com reuso, mas o maior número de Ustr. Isso sugere menor carga em alguns componentes, não necessariamente menor custo computacional total.

A geometria compacta pode introduzir custos próprios de busca espacial, vizinhança e manutenção de coordenadas. Sem cronometragem controlada e medição de memória, não é válido concluir que menos estruturas geradas significa execução mais rápida.

Para uma comparação computacional conclusiva, registrar por execução: tempo total e por etapa, memória de pico, quantidade de operações de busca/consulta espacial, volume de dados persistido e parâmetros de hardware/software. Usar a mesma entrada, versão do motor, parâmetros, ambiente e sementes; repetir execuções suficientes para estimar dispersão. Separar custo de geração do custo de visualização/exportação.

## 6. Síntese comparativa

| Critério | Melhor candidata atual | Grau da conclusão |
|---|---|---|
| Proximidade NB | Compacta 263, somente para a propriedade de organização volumétrica | Provisório; fidelidade global não avaliada |
| Comportamento previsto na teoria | Compacta 263 | Vantagem descritiva modesta; sem replicação independente |
| Eficiência computacional | Não determinada | Faltam medições diretas de tempo e memória |

## 7. Encaminhamento metodológico

1. **Manter as três configurações como referências experimentais da V19.** Não descartar nenhuma: cada comparação responde a uma pergunta diferente.
2. **Usar a Compacta 263 como referência provisória para a próxima análise**, porque combina percurso de 263 cubos, distribuição volumétrica e ausência do defeito territorial confirmado na Faixa 263. Isso é uma decisão pragmática de referência, não uma declaração de vencedora científica.
3. **Não alterar o motor para favorecer a Compacta** antes de formular a hipótese e os critérios que justificariam a alteração.
4. **Não repetir automaticamente a campanha completa nas três configurações a cada correção.** Fazer regressão curta para correções técnicas; comparação dirigida quando a alteração puder afetar uma propriedade espacial; campanha completa quando a pergunta científica exigir comparação entre as três.
5. **Antes de uma conclusão sobre eficiência**, instrumentar e medir as execuções. Contagens de estruturas são proxies de carga, não benchmark.
6. **Antes de uma conclusão sobre proximidade NB**, explicitar as propriedades neurobiológicas que serão comparadas e a métrica correspondente. “Tridimensional” não é, por si só, sinônimo de “mais próximo do NB”.

## 8. Conclusão

A resposta mais defensável hoje é: **Compacta 263 é a melhor referência provisória, mas não existe vencedora geral demonstrada.** Ela é a candidata mais promissora para explorar organização espacial volumétrica e teve o perfil mais consistente nos indicadores observados da campanha principal. A Faixa 263 continua útil como controle para isolar o efeito da mudança espacial, apesar do defeito territorial identificado. A Faixa 790 permanece como controle de percurso longo. A eficiência computacional ainda está em aberto e requer benchmark direto.

Esta análise é retrospectiva e baseada nos registros e números já extraídos da V19. Não constitui nova execução, replicação independente, auditoria integral dos arquivos binários ou validação empírica do modelo neurobiológico.
