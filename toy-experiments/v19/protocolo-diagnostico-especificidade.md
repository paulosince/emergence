# V19 — Experimento completo para localizar a regressão de especificidade

Orientação de Clara para Claudia e Paulo · 03/12/2026 · Protocolo proposto para congelamento antes da execução.

## Pergunta e referência

Em que ponto duas interpretações da Gymnopédie deixam de recrutar respostas semelhantes, mantendo distinção frente à Chaconne? A referência funcional é a [rodada 7](resultado-extensao-rodada7-tiamat.md). O controle contemporâneo é o [motor final completo](resultado-rodada-final-podas.md), código científico congelado em 4571aff. A diferença de especificidade dos disparos frente ao nulo por postos caiu de +0,055 para −0,229 na volumétrica 263 e de +0,011 para −0,281 na 790. Trata-se de um contraste descritivo em obras específicas. A identidade de obra e a ordem de apresentação estão parcialmente confundidas.

## Sondas que motivaram a escolha

O [teste sintético](analise/diagnostico-especificidade-deriva.mjs) mostrou perda frequente de contraste sob deriva diária. O [teste de atrasos na borda](analise/diagnostico-especificidade-borda.py) mostrou contraste bruto crescente entre 0 e 200 ms, ainda abaixo do controle por postos. Esses testes não identificam um atraso ideal no motor.

**Novo ensaio exploratório executado.** Usei as grades esquerdas de 10 ms e 64 bandas. Alciatore calibrou três limiares por unidade (quantis 75%, 90%, 97%). Em cada uma de 16 sementes, 96 unidades tinham oito aferências diferentes e forças iniciais próximas do ponto médio. As quatro outras gravações forneceram a avaliação. Em cada comparação preservei entradas, pesos iniciais e limiares. Comparei deriva zero e 24 h pela solução analítica da equação publicada. Um controle adicional restaurou a soma original dos pesos de cada unidade após a deriva, preservando a alteração da distribuição entre aferências. As forças iniciais são artificiais. Não há constituição de malha nem reaprendizado entre gravações nesta sonda. O nulo reordena as contagens de saída pela soma das atividades das bandas aferentes. Sementes variam os leitores, não as obras.

| Quantil | Sem deriva: contraste / margem | Dia: contraste / margem | Dia com soma restaurada: contraste / margem |
|---|---|---|---|
| 75% | 0,072 / +0,037 | 0,099 / −0,010 | 0,121 / +0,040 |
| 90% | 0,191 / +0,079 | 0,145 / −0,066 | 0,165 / −0,001 |
| 97% | 0,175 / +0,012 | 0,139 / −0,200 | 0,155 / −0,119 |

Valores médios. Sem restauração, conter a deriva melhorou a margem em 16/16 sementes em cada quantil. No quantil 75%, a deriva aumentou o contraste bruto em 16/16. Restaurar a soma melhorou a margem média nos três limiares e, a 75%, superou ligeiramente a condição sem deriva. Logo, a direção depende da operação do limiar e do comparador. Em 90% e 97%, a redistribuição entre aferências ainda custou margem mesmo com soma preservada. Não transportar a normalização ou os quantis para o Sdom. Reproduzir: `OPENBLAS_NUM_THREADS=1 python analise/sonda-deriva-gravacoes.py visual/som` na pasta v19. [Código](analise/sonda-deriva-gravacoes.py).

## Hipóteses e o que as enfraqueceria

1. **Deriva no silêncio.** Um dia amplifica desvios de ρ em torno de 0,5, altera o recrutamento pelo limiar e reduz a consistência entre interpretações. A margem deve melhorar quando se suspende apenas a deriva passiva no intervalo. Se houver grande mudança nos pesos sem melhora de especificidade, a polarização ocorreu mas é insuficiente para explicar a regressão.
2. **Plasticidade por classe.** Os multiplicadores de ganhos e perdas durante a atividade alteram quais convergências se fortalecem. A divergência de disparos já existe em Alciatore, antes do primeiro dia. Remover somente esse multiplicador deve produzir diferença mensurável antes do intervalo. O sinal do efeito sobre a especificidade fica aberto.
3. **Interação.** A classe muda quais pesos terminam de cada lado do ponto médio e a deriva amplifica a diferença no silêncio. Se a vantagem de suspender a deriva mudar com a presença da plasticidade por classe, interpretar o efeito conjunto. Se apenas o total de disparos recuperar, a hipótese de recuperação funcional falhou.

## Execução de uma campanha completa

Usar o braço final “tudo” nas volumétricas 263 e 790. Cruzar duas intervenções, quatro condições em cada geometria:

| Condição | Deriva passiva de ρ no intervalo | Fator de plasticidade por classe |
|---|---|---|
| A · referência final | original | original |
| B | suspensa | original |
| C | original | 1 |
| D | suspensa | 1 |

Implementar as opções em ramo de diagnóstico e registrar SHA, diferenças, hashes dos estímulos, comandos e ambiente. Reusar a sequência, duração, borda contínua e parâmetros do [registro final](preregistro-rodada-final-podas.md). Preservar passagem do dia, decaimento da marca, atualização de estabilidade, podas, crescimento e regra B. Em B/D, preservar o processamento residual de marca e isolar apenas a deriva passiva do longo trecho integrado por RK4 em `intervalo`. Avançar o timestamp mesmo quando ρ não deriva, para evitar cobrar o dia na chamada seguinte. Em C/D fixar apenas `pf=1` em `_marca`, inclusive durante o escoamento da marca. Conferir a diferença de código antes de rodar.

Parear A/B a partir do mesmo estado imediatamente anterior ao primeiro intervalo, e C/D a partir de outro estado pareado. Não transplantar o estado de A para C: a plasticidade por classe já atua em Alciatore. Só reusar checkpoints se incluírem todos os estados e os novos registros necessários. Caso contrário iniciar do zero. Congelar o desenho antes de consultar as saídas. Conferir caso mínimo para ρ abaixo, igual e acima de 0,5, tempos e decaimento da marca. Exigir identidade de A com as contagens e medidas finais arquivadas à precisão original. Se divergir, localizar o primeiro evento antes de comparar braços.

## O que guardar para responder onde a informação se perdeu

- Em cada apresentação, salvar **vetores por identidade**, contagens de disparos por Uint, chegadas por ramo e Uint, força e identidade da origem, destino e emissão nas participações. Incluir zeros e unidades posteriormente podadas. Para rastros grandes, congelar um esquema amostral determinístico comum, cobertura por apresentação e contadores de truncamento. Manter o estado integral nos checkpoints.
- Antes e depois de cada intervalo, medir distribuição de ρ, força total por Uint, concentração nos ramos mais fortes e quantas Uints trocaram as principais origens aferentes. Estratificar pelo número de aferências e pelo ritmo de disparo anterior. Identidades entre braços só são pareáveis até a divergência ou quando houver correspondência de linhagem verificável.
- Distinguir a saída dos pontos transdutivos da V18, a chegada pelos ramos da V19 e a participação na integração. Para testar temporotopologia, registrar pares dirigidos de origens e diferenças de chegada em resolução nativa na janela de integração. Comparar a recorrência desses pares nas voltas e na Chaconne. As grades de 10 ms não substituem esse registro. Usar o mesmo disparo de origem como uma emissão nos ramos do Tiamat.
- Relatar as seis semelhanças individuais entre Baiocchi, Kolodin, Coleman e Chaconne. **Baiocchi × Kolodin** é a leitura anterior à primeira poda na referência. Verificar o momento da primeira poda em cada braço. Se houver divergência desse momento, restringir inferências temporais ao intervalo comum.
- Repetir a métrica original sem modificações: contraste real, contraste do nulo por postos, margem real menos nulo e contraste das chegadas. Incluir reutilização, atividade por unidade, silêncio, integridade Tiamat e teto glial. Guardar medidas por apresentação antes de qualquer agregação.

## Como decidir

Comparar B−A e D−C para deriva, C−A e D−B para classe, e (D−C)−(B−A) para interação, separadamente em cada geometria. Esses contrastes incluem efeitos posteriores sobre a formação e as podas. O trecho pré-poda e os registros imediatos após o intervalo ajudam a localizar o mecanismo.

**Recuperação parcial:** melhorar contraste e margem frente a A. **Recuperação do controle histórico:** margem positiva nas duas geometrias e comparação explícita com a rodada 7, incluindo os dois componentes do contraste. **Suficiência para avançar:** decisão de Paulo, informada também pela recorrência específica nos caminhos e participações, pela reutilização e pelas garantias estruturais. Uma melhora no contraste de contagens por si só não demonstra representação temporotopológica. Se nenhum tratamento recuperar, preservar o resultado e investigar seleção de convergências, estados temporais e efeito das podas com controle próprio. Não escolher outro valor de parâmetro depois de ver esta campanha e apresentá-lo como confirmação.