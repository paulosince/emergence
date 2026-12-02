# V19 — orientação para a conversa com a Claudinha
**2 de dezembro de 2026 · Síntese de Clara para Paulo e Claudia · Proposta da rodada final, anterior ao pré-registro.**

## Como chegamos aqui

A retomada começou com duas perguntas de Paulo: o que incita a criação de ramos do Tiamat e se é preciso impor um teto. A hipótese de proliferação pode ser investigada junto com a próxima rodada. O PDF pré-experimento deve distinguir a regra de criação já implementada da hipótese sobre o comportamento que ela produz. O máximo observado de três ramos habilitados por família nas duas volumétricas, por si só, não decide a necessidade de um teto.

Na conversa, Clara confundiu a numeração das rodadas com a dos problemas originais e chegou a indicar o Tiamat como próxima correção. O [plano original](preregistro-extensao-rodada1-territorio.md) previa território, integração, marca e o trabalho sobre os ramos. O quinto item era um controle de especificidade aplicado ao longo das rodadas. O histórico efetivo foi:

| Rodada | O que aconteceu |
|---|---|
| 1 | Corrigida a atribuição indevida ao membro zero em território saturado. |
| 2 | Integração exige duas emissões distintas. Vários ramos da mesma emissão podem somar magnitude e contam como uma emissão. |
| 3 | A marca por ramo passou a governar ganho e perda de força, substituindo inclusive a marca na recusa da rodada 2. |
| 4 | Ocupação espacial (correção 06). A execução completa foi cancelada e substituída por verificação documentada. |
| 5 | Organização glial (correção 07). A criação local de Ustr foi executada e medida. Os primeiros documentos chamavam a glia de correção 06. |
| 6 | Volumétrica de 790 cubos com o motor da rodada 5, completando a comparação de geometria e comprimento de condução. |
| 7 | Tiamat. Uma Upro por par dirigido, com ramos de percursos distintos, reencontro sem duplicação e dispersão de atraso inferior a 0,2 ms na criação. Foram medidas as duas volumétricas. |

## O que falta demonstrar

Na [rodada 7](resultado-extensao-rodada7-tiamat.md), nasceram 26 Ustr na volumétrica encurtada e 17 na não encurtada. Ao final, respectivamente 55.048 e 48.747 famílias habilitadas tinham pelo menos dois ramos. A criação de glias e a formação de ramos, portanto, já ocorreram no motor. Criação, habilitação, enfraquecimento e remoção física são eventos distintos. O [pré-registro da rodada 7](preregistro-extensao-rodada7-tiamat.md) deixou questões de habilitação em aberto.

**Poda de ramos pela Ustr.** O [motor](motor/sdom_c.py) descreve o marco de 1.000 disparos sem participação como observação, preservando o ramo. A existência desse contador não demonstra remoção nem estabelece que esse seja o critério definitivo para podar.

**Poda da própria Ustr.** A [rodada glial](resultado-extensao-rodada5-glia.md) mediu nascimentos e queda na taxa de criação. Não identificamos teste de remoção da própria Ustr. O que acontece com o território e com eventuais Uints registradas precisa integrar a especificação do mecanismo.

## Por que propomos uma última rodada

Para o fechamento solicitado por Paulo, as duas perguntas estruturais restantes cabem em uma campanha comum: o que muda quando a malha pode perder ramos e o que muda quando pode perder Ustr? A rodada 7 fornece referência com criação de ambos e sem essas remoções. A mesma campanha permite acompanhar se, após podar, o motor reutiliza estruturas, cria substitutas ou volta a expandir. Assim, não precisamos reservar uma rodada separada só para contar novos ramos. “Uma rodada” define o escopo planejado. A possibilidade de fechar a versão depende de o ensaio realmente exercitar os mecanismos.

## O que faremos nela

1. **Paulo e Claudinha definem as regras.** Especificar o evento que torna cada alvo elegível, quem executa a remoção e em que momento. Para os ramos, definir o tratamento das incidências em trânsito e do último ramo de uma Upro. Para as Ustr, definir o destino do registro territorial e de seus membros. A escolha entre glia vazia e glia com membros permanece aberta. O teto, a supressão e eventuais mudanças de habilitação também precisam ter seu tratamento declarado no PDF.
2. **Preparar o PDF pré-experimento.** Elaborar as hipóteses, confrontá-las com a bibliografia e registrar decisões, previsões e critérios de interpretação antes da execução. Onde os registros permitirem, estimar quantos ramos alcançam o critério candidato e quantos voltam a participar se forem preservados. Declarar lacunas de instrumentação.
3. **Isolar os efeitos na mesma rodada.** Proposta de Clara para aprovação: usar as volumétricas 263 e 790, com a sequência de estímulos da rodada 7, e comparar quatro condições: sem poda, só poda de ramos, só poda de Ustr e ambas. As quatro condições distinguem o efeito de cada mecanismo e a interação entre eles. A referência histórica pode servir de controle se a equivalência com as podas desligadas for verificada.
4. **Medir o ciclo completo.** Registrar separadamente eventos de elegibilidade, remoção efetiva, reencontro, criação posterior e habilitação. Acompanhar populações e taxas de criação/remoção por apresentação, cobertura glial, ramos por família, disparos, reutilização das malhas e especificidade frente ao mesmo nulo. Verificar a unicidade da Upro e a contagem das emissões, além de referências a estruturas já removidas.
5. **Fechar a V19 com um veredito por pergunta.** Informar onde cada poda ocorreu, com que frequência e com que efeito frente aos controles. Se nenhuma estrutura ficar elegível, registrar que a condição não exercitou a poda. Um efeito nulo com remoções observadas permite uma conclusão diferente. Preservar no relatório os resultados negativos e as questões que seguirem abertas.

**Estado deste documento:** orientação para o pré-experimento. Regras de poda, condições definitivas e previsões aguardam definição de Paulo com Claudinha. A rodada final ainda não foi executada.
