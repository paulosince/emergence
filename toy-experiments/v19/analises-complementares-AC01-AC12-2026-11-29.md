# V19 — Investigações complementares AC01–AC12 (Clara)

**29/11/2026.** Investigação retrospectiva autorizada após confronto das análises independentes. Base: [Clara, 100 itens](https://github.com/paulosince/emergence/blob/1ba9065271d9e68e9729119d6cc5d8b2f6ec54fa/toy-experiments/v19/analise-independente-clara-A-J-2026-11-29.md), [Claudia, 100 itens](https://github.com/paulosince/emergence/blob/fc4ca63b2265d1e6ea03eb492100fe5799ed6c76/toy-experiments/v19/investigacao-100-itens-claudia-2026-11-29.md), [scripts de Claudia](https://github.com/paulosince/emergence/tree/fc4ca63b2265d1e6ea03eb492100fe5799ed6c76/toy-experiments/v19/analise), [motor congelado](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/sdom_c.py), [executor](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/teste_c.py), [decisões V19](decisoes-em-construcao.md), [pacote 24/11](pacote-de-numeros.md), [pré-teste de ramos](../pre-v17-ramos/pre-registro.md), [errata](../pre-v17-ramos/results.md), [engine pré-teste](../pre-v17-ramos/engine.mjs).

**Limites:** as novas contas são derivadas dos números reportados por Claudia, não medições brutas independentes. Li código e documentos; não tenho acesso aos npz/pkl/logs locais nem aos json analíticos excluídos do Git. Não executei motor ou transdução. Não modifiquei código experimental, pré-registro ou resultados. O novo [extrator de leitura complementar](analise/complementar_clara.py), commit 88318ae, foi escrito para execução local; ainda não foi executado/validado por Clara. Revisar antes de executar; não carregar pkl de origem não confiável. O relatório separa resolução documental/analítica de lacunas empíricas. A ordem dos braços é 790/263/compacta.

## AC01 — Regra B: resolução documental, decisão canônica pendente

15/11 §4: soma >= limiar E pelo menos duas contribuições distintas. Mesma emissão por vários ramos soma mas conta como uma. 16/11 errata: chave Upro+emissão. 27/11 altera chegada para força × magnitude, não encontrei revogação explícita do mínimo de duas contribuições. O motor V19 soma todas chegadas vivas, testa limiar e não testa cardinalidade das chaves. A regra de novembro permite autocorrelação entre emissões distintas da mesma Upro, não disparo por uma emissão multiplicada. Exemplo matemático: 5 ramos rápidos, m=1, F0=1,5/4,6, soma=1,6304, cardinalidade=1: V19 pode disparar; regra B do pré-teste não. O resultado de 24/23/7% dos anéis finais são janelas acima do limiar recalculadas sem refratariedade e pendência, não porcentagem de disparos. Recomendação: Paulo explicita a precedência e se o mínimo deve permanecer; não substituir pela antiga regra A. Não confundir regra B de integração com regra B espacial da V19. Se preservada, testar mesma emissão em N ramos não dispara, duas emissões distintas da mesma Upro podem disparar, duas Upros distintas podem disparar; preservar soma dos ramos e força. A decisão não altera retroativamente os dados.

## AC02 — Territórios cheios: parcial, defeito confirmado
| Medida | 790 | 263 | compacta |
|---|---:|---:|---:|
| Uints fora de mem / total | 16,87% | 17,01% | 0% |
| Disparos de fora / total | 1,60% | 0,78% | 0% |
| Disparos acumulados / Uint fora | 8,36 | 4,72 | — |
| Disparos acumulados / Uint inscrita | 104,49 | 123,76 | 47,16 |
| Pares novos diretamente suspeitos / total | 2,67% | 2,82% | 0% |

Os pares 2.759/3.362 são suspeitos pelo nascimento após primeira Uint fora e envolvendo membro zero; não limitam o impacto global. O script usa >, omite empates. Coincidência indevida também incrementa p_cnt de par preexistente, modifica extremos de atraso e habilitação; cascatas podem alcançar territórios não cheios. Invariantes pslot consistentes não excluem falsidade causal da atribuição: registram coerentemente o par errado. Extrator AC02 amplia para pares antigos e ramos associados, inclui empates; é envelope de exposição estrutural, não inferência contrafactual. Ausência de trace não permite contar contaminação efetiva. Compacta é referência mais íntegra neste aspecto; não é controle idêntico nem imune aos demais riscos.

## AC03 — Variantes e teto: defeito estático, prevalência pendente
A janela W=.3ms e cubo=66,7us dão ±4,5 cubos. Em aritmética ideal com arredondamento ao par (numpy), j=-4..4; excluindo zero há 8 variantes. Portanto teto 8 praticamente coincide com espaço discreto imposto pela janela; medianas de amplitude 8,1/8,4/9,0 cubos e 35,2/39,2/63,9% dos pares com variantes no teto não demonstram adaptação seletiva ao referente. O mesmo if condiciona criação E habilitação a not supr e p_nv<MAXVAR; uma variante incompleta quando o par chega a 8 pode ficar bloqueada mesmo após p_cnt suficiente. Supressão por base participante também congela habilitação; base compartilhada pode participar por outro par. No estado final contar variantes inativas de pares com p_cnt>=12*r_len, estratificar teto e promoção dos bases; se no teto e bases nunca participantes, o bloqueio pelo teto é demonstrável pelo código e condição final. Se promoção ocorreu, distinguir supressão intencional de efeito do teto exige cronologia. Não chamar toda inativa de defeito. A regra aprovada fala parar de ganhar candidatas, não explicitamente interromper crescimento das existentes; resolver antes de editar. Extrator AC03 fornece contagens.

## AC04 — Denominadores comparáveis: resultado aproximado, valores exatos locais
Claudia compara base participante/candidatos (27–28%) com variante participante/habilitados (92–95%). Com Bc=(1-v)*R, Bp=b*Bc, Vp=P-Bp, Vh=Vp/q, Bh=H-Vh, onde R,H,P totais de ramos, v proporção variante, b taxa base participante/candidato, q variante participante/habilitado. Variando v na faixa nominal ±0,5 ponto percentual, b=.27–.28, q=.92–.95, obtém-se envelope ilustrativo para Bp/Bh:
- 790: 63,5–67,9%;
- 263: 67,5–71,9%;
- compacta: 60,1–64,3%.
Não são intervalos estatísticos nem valores observados: números de entrada arredondados e faixas agregadas. Mesmo sob aproximação, diferença permanece, mas menor que 27 vs 95. Condicionar à habilitação pode selecionar variantes particulares e confundir idade/força/oportunidade. Comparar por candidato, habilitado, percorrido, participações/passagens, tempo de habilitação, mesma origem/destino e oportunidade; não concluir superioridade causal. Extrator AC04 calcula valores exatos dos arrays.

## AC05 — Plasticidade e sedimentação: efeito cumulativo recuperável
A atualização exclusiva de força no motor é F0 na criação, +g em cada participação e −F/60 na punição. Assim a perda acumulada por ramo é
L_r=F0+g P_r−F_final,r = soma de F_imediatamente_anterior/60 nos eventos punitivos.
Não é contagem de punições; é o montante total de força subtraída, recuperável exatamente salvo ponto flutuante, se manifesto e contadores coerentes. Sem timestamps não recupera sequência, força máxima histórica ou mecanismo causal da correlação. F0+gP é limite superior conservador da força histórica. Força final máxima abaixo do limiar não demonstra máximo histórico abaixo. Compacta: promoções aproximadas por sessão 2,8/4,0/4,2/2,7/2,1 M; punições 6,4/8,4/8,5/5,5/4,1 M; razões ~2,29/2,10/2,02/2,04/1,95. Número de punições maior não implica perda maior que ganho, pois punição proporcional à força. Comparar perda e ganho por passagem, idade e coorte, preservar participação versus disponibilidade. Maior idade e atividade não demonstram sedimentação basal: exposição desigual, ausência de poda e decaimento explícito. Extrator AC05 calcula perda e coortes locais.

## AC06 — Ancestralidade, aferência e integração: distinção operacional
Genealogia G(u) = união das bandas ancestrais dos dois emissores do primeiro par criador. Aferências operacionais A_t(u) = conjunto de bandas alcançáveis pelos caminhos habilitados até t (fecho transitivo no grafo, inclusive ciclos). Grafo de participação P_s(u) = alcançabilidade pelas arestas que participaram durante sessão s, não cadeia causal. Integração I_j(u) = origens/emissões efetivamente presentes e participantes no limiar j; não recuperável integralmente. G não implica A nem I. O "todas as aferências" de retro.py usa bmask[p_a] e bmask[p_b] (genealogia inicial), em todos pares finais, sem filtrar habilitação/idade; não propaga bmask_all recursivamente, não é grafo efetivo em cada sessão. Não invalida resultado exploratório G09, mas limita significado. Extrator AC06 calcula ponto fixo sobre arestas habilitadas e participantes, por sessão, nunca o denomina conteúdo ou integração simultânea. Nenhum novo experimento necessário para os dois primeiros; trace futuro para I.

## AC07 — Mono/multibanda: diferença funcional normalizada, controle de idade pendente
Usando F10 (fração de disparos e contagem ancestral) e totais:
| Braço | Uints mono | Uints multi | Disparos/Uint mono | Disparos/Uint multi | Multi/mono |
|---|---:|---:|---:|---:|---:|
| 790 | 51.218 | 3.812 | ~94,36 | ~6,37 | 6,75% |
| 263 | 57.745 | 4.287 | ~110,75 | ~5,99 | 5,41% |
| compacta | 5.773 | 35.815 | ~231,01 | ~17,52 | 7,59% |
A atividade acumulada por candidata multibanda é aproximadamente 13,2x menor na compacta, 14,8x e 18,5x nas faixas. Não atribuir causalmente à multibanda: idade, acesso, força, oportunidades, topologia, ancestralidade e defeitos variam. Candidatas nunca ativas incluídas. Classificação ancestral, não composição de cada disparo. A compacta tem maior fração de atividade multibanda global porque tem muito mais candidatas dessa classe. Hipóteses concorrentes: menor correlação temporal entre fontes, dificuldades de integração, especialização seletiva ou disponibilidade de ramos. Extrator AC07 usa coorte fixa pré-Kolodin, estratos de nascimento, taxas por candidata e por chegadas; ainda não é intervenção causal.

## AC08 — Recorrência: estrutura e uso, não fechamento causal
| Medida | 790 | 263 | compacta |
|---|---:|---:|---:|
| Uints em SCC >1 / todas | 2,17% | 2,19% | 1,12% |
| Ramos internos SCC percorridos | 99,86% | 99,97% | 98,83% |
| Ramos internos SCC participantes | 82,26% | 84,14% | 91,41% |
| Demais ramos habilitados participantes | 82,60% | 84,14% | 80,57% |
Compacta: ramos internos SCC participam mais frequentemente (diferença descritiva 10,84 pontos percentuais) que outros habilitados. Viés: um SCC surge de unidades ativas, ramos/pares que contribuíram para crescimento; comparação não independente, não demonstra função especial de recorrência. Requer cronologia por r_born, SCC em snapshots, participação por sessão, idade e graus. Extrator AC08 faz snapshots. Ciclo estrutural + todas arestas usadas em algum momento não equivale a percurso causal fechado; não declarar atividade autossustentada, pensamento ou consciência. Heap vazio ao fim é compatível com cessação da atividade no corte, não demonstra capacidade/incapacidade geral endógena.

## AC09 — Similaridade: resultado exploratório promissor, baseline incompleto
Coorte fixa anterior à terceira sessão (G04):
| medida | 790 mesma/diferente | 263 | compacta |
|---|---:|---:|---:|
| entrada por banda | .988/.757 | igual | igual |
| passagens | .99/.81 | .99/.77 | .99/.81 |
| disparos | .78/.38 | .77/.41 | .75/.39 |
Diferença mesma−diferente: banda .231; passagens .18/.22/.18; disparos .40/.36/.36. Disparos ampliam contraste por esta métrica, mas também reduzem similaridade entre interpretações, não apenas entre obras. Não inferir generalização, conteúdo temporal ou reconhecimento; ordem, instrumento e carga confundidos. I02 retro2.py usa coorte anterior à quinta, não à terceira; não misturar os dois denominadores. G06/G08 usa todas as unidades e soma duas sessões de retorno, não coorte fixa; exclusividade pode ser nascimento tardio. G05 última janela tem 14s (o script aglutina 4s residuais), não 18 janelas idênticas; ajustar separadamente. A comparação por tempo sem alinhamento não demonstra invariância temporal. Extrator AC09 calcula três contrastes, participações, entrada por ponto/banda e magnitude, mesma coorte. Para ramos habilitados antes de sessão 3, a contagem de passagens é essencialmente emissão da origem repetida por cada ramo (salvo limites de sessão); decompor comparando a origem externa e os disparos internos observados. Usar disparos internos como preditor é identidade mecânica, não nulo de especificidade. Para um nulo discriminativo offline, comparar a saída com transformação de entrada de taxa, intensidade, correlação e disponibilidade equivalentes; sem contrafactual não atribuir especificidade à arquitetura.

## AC10 — Territórios virgens: normalização territorial
| medida Chaconne | 790 | 263 | compacta |
|---|---:|---:|---:|
| virgens início | 2267 | 1679 | 2040 |
| ocupados | 656 | 415 | 529 |
| ocupados/virgens | 28,94% | 24,72% | 25,93% |
| Uints por virgem ocupado | 4,03 | 4,15 | 2,71 |
| origem primeiro par entrada–entrada (reportado) | 73% | 61% | 85% |
A compacta tem menor intensidade de crescimento por território novo, não menor cobertura que faixa263. A expansão é majoritariamente diretamente associada à entrada; logo não atribuir novidade da Chaconne à representação derivada. Denominador correto distingue território do encontro (emissores) do território da Uint destino (que pode diferir). Número de virgens com ≥2 Upros prontas no próprio território é apenas proxy de acessibilidade, não conjunto de todos destinos alcançáveis; expansão por pares derivados e vizinhos pode ocorrer sem essa condição. Extrator AC10 calcula taxas condicionadas ao proxy início/fim e ocupações fora do proxy, todas sessões. Para exposição efetiva, integrar pares disponíveis × tempo, separar tipos e geometria, construir mapa de destinos admissíveis; dados de coincidências repetidas não existem completos.

## AC11 — Tempo de primeira coincidência e nulo: discrepância documental
O script entrada_resumo.py calcula espera=pt−max(pr_a,pr_b) sem subtrair nervo, e nulo 1/(2 W f_a f_b), taxas médias Alciatore inteira, só pares que coincidiram até 184s. Como pr é tempo em que tr_cnt atinge TRP, a primeira chegada de cada Upro só ocorre em evento subsequente + TRS. Logo para pares legítimos de entrada, pt−max(pr) >= TRS (52,667 ms no 790, 17,533ms nos 263), pois a criação de par pressupõe que ambas chegaram. No 790 e faixa263 os 11/12ms reportados só podem ser esperas já descontadas ou discrepância de medida/código (incluindo possível erro de atribuição). Não subtrair duas vezes. Extrator AC11 devolve ambos, contagem abaixo do limite causal, nulo aproximado. As razões reportadas 11/144, 12/276, 40/218 (se descontadas) são 0,076/0,043/0,183: não demonstram excedente causal após corrigir seleção e taxas. Média de espera de processo independente estacionário é aproximação, não mediana (mediana exponencial ln2/λ); comparação de medianas das expectativas por par com mediana observada não é teste da distribuição. Há censura dos pares que não coincidiram e seleção por prontidão; taxa local após pronta difere da média da sessão; Ustr compara fracassos e mantém apenas último, não todas emissões. Controle offline deve preservar taxas marginais não estacionárias, autocorrelação e dependência intrabanda, e contabilizar pares censurados. Sem stream bruto, resolução das séries de 1/10ms é insuficiente para janela 0,3ms. Não usar novos estímulos sem autorização.

## AC12 — Reivindicações admissíveis e decisão para dezembro

| Reivindicação | Estado |
|---|---|
| Constituição computacional de instâncias e relações particulares por dinâmica local | Evidência inicial, condicionada às regras e auditoria; compacta referência mais íntegra territorialmente |
| Distinção constituição/habilitação/passagem/participação | Sustentada por contagens diferentes |
| Organização derivada e recorrência estrutural | Sustentada nos registros, sem conteúdo ou fechamento causal |
| Reutilização de caminhos | Sustentada, efeito parcialmente mecânico de divergência e disponibilidade |
| Transformação das diferenças pela integração | Resultado exploratório descritivo; controle de origem e estímulo pendentes |
| Expansão espacial diante da Chaconne | Sustentada no desenho fixo, majoritariamente direta; não isola identidade da obra |
| Superioridade de variantes, compacta ou multibanda | Não demonstrada |
| Integração conforme regra B | Divergência documental/implementação, requer decisão canônica |
| Representação, conteúdo temporal, sedimentação basal, atividade endógena e consciência | Não demonstrados |
| Novidade, necessidade e suficiência da arquitetura | Não estabelecidas |

**Recomendação:** executar somente extrator retrospectivo e revisão de seus resultados antes de encerrar V19. A01 exige decisão de Paulo sobre contribuição distinta. Se preservar B, criar versão corretiva separada (numeração a aprovar); não alterar V19 congelada. Corrigir falha territorial e revisar supressão/habilitação das variantes, com testes unitários de propriedades antes de um controle discriminativo. Não é autorização para nova rodada. Para artigo: não condicionar submissão ao sucesso da V20, nem usar V19 como demonstração de consciência. Manter corte de execução de 10/12 e escopo/evidências de 12/12 como propostas anteriores, sujeitos à aprovação. Se correção não viável no prazo, declarar V19 exploratória e limitar contribuição computacional. A pergunta central teórica sobre acesso efetivo e ocorrência consciente permanece independente dos resultados de constituição.

**Estado dos trabalhos:** AC01 resolvida quanto ao texto e ao código, precedência pendente; AC02–AC05, AC07–AC11 resultados retrospectivos parciais e extração local pendente; AC06 distinções e auditoria concluídas, quantificação local pendente e composição de integrações indisponível; AC12 síntese candidata, não decisão final. Não houve nova execução do motor. Todas as contas acima são reproduzíveis pelos números e fórmulas apresentados, não verificação independente dos arquivos brutos.
