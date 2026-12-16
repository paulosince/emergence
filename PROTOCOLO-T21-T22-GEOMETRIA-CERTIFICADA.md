# EMERGENCE — Protocolo complementar T21/T22: geometria certificada e segurança aritmética

**Data:** 16/12/2026  
**Estado:** protocolo pré-execução; candidato de engenharia, não resultado de teste.  
**Destinatária:** Claudinha (implementação e ensaios).  
**Ordem:** após T21 e a caracterização de CPU do T22, antes de T23. Não constitui um novo número no conjunto de 70 testes.  
**Vínculos:** [plano canônico](PLANO-TESTES-REFATORACAO.md), [T21 — precisão espacial](https://github.com/paulosince/emergence/blob/auditoria/testes-v20/auditoria/T21-PRECISAO-ESPACIAL.md), [T21 — 100 pm](https://github.com/paulosince/emergence/blob/auditoria/testes-v20/auditoria/T21-DESEMPENHO-100PM.md), [T22 — PR #29](https://github.com/paulosince/emergence/pull/29). A execução CPU do T22 permanece sujeita a aceite; GPU permanece pendente.

## 1. Imperativo constitutivo estabelecido por Paulo

No modelo CLEAR, um disparo de Uint constitui conteúdo mínimo desvelado e habilita ou desabilita relações e malhas a jusante. Um erro que induza, suprima ou altere indevidamente o instante de um disparo pode modificar o conteúdo desvelado e a trajetória constitutiva do Sdom. O mesmo vale para erros que alterem topologia, propagação, chegada, integração, expiração e refratariedade.

**Não é admissível que uma decisão constitutivamente relevante seja determinada por imprecisão computacional, ordem artificial de execução, overflow ou otimização que viole as relações definidas pelo modelo.** A eficiência é imperativa, mas subordinada à preservação dessas propriedades.

Tolerância de aceitação: **zero decisões discretas divergentes e zero operações constitutivas silenciosamente perdidas**, comparadas ao oráculo correto para entradas representadas e contrato explicitado. Uma operação intermediária pode ser aproximada se houver demonstração de que seu erro não altera a decisão. Isso não significa exigir representação exata de todo número real, nem confundir equivalência aritmética na representação escolhida com validade física ou teórica.

## 2. Arquitetura candidata a comparar (não adoção definitiva)

| Objeto | Candidato | Condição |
|---|---|---|
| Coordenadas e raios de entrada | i64 assinado para coordenadas, em unidades de 100 pm (0,1 nm); raios não negativos, largura explicitada | A escala é independente de 1 ns. Testar suficiência e política de quantização em T23. |
| Cálculo geométrico | Float64 (f64), como caminho rápido | Só autoriza decisão se o respectivo predicado for certificado. |
| Decisão geométrica não certificada | Aritmética exata, sem arredondamento indevido | Deve resolver também os casos que excedem i128, sem descarte ou falsa decisão. |
| Tempo lógico | u64, 1 ns/tick, parametrizável por ensaio | Preservar atraso físico positivo e testar resolução efetiva em T23. |
| Magnitudes de integração | Inteiro escalado, com escala ainda a determinar | Operações e reduções exatas dentro de faixa demonstrada; evitar overflow. |

Não presumir que o comprimento derivado de dois pontos pertença à mesma grade de suas coordenadas. Coordenadas inteiras não implicam distância euclidiana inteira. Não arredondar comprimento intermediário por conveniência. A representação persistente e todas as conversões de unidades terão de ser especificadas quando incorporadas ao motor. Não alterar dados ou regras de versões consolidadas.

## 3. Ensaio A — Predicado geométrico filtrado

### 3.1. Referências

Reutilizar sem alteração os casos e fontes do T21/T22. Fixar commits, hashes, parâmetros, convenção de contato e oráculo antes de executar. Os 6.181 casos do T22 são o ponto de partida: 1.321 do T21 original + 4.860 do T21-escalas/100 pm. Não tratá-los como 6.181 geometrias independentes: os 4.860 incluem múltiplas representações dos mesmos 972 cenários físicos.

Comparar no mínimo:

- F: Float64 algébrico não certificado, controle de desempenho e contraprovas, sem autorização operacional.
- E: predicado exato de referência, que resolva integralmente o domínio de teste (incluindo casos antes recusados).
- H: híbrido Float64 certificado + recurso ao exato.

Oráculo independente: manter o cálculo racional de referência do T21 (Fraction, distância ao quadrado e relação ternária). O mecanismo exato do candidato Rust não pode ser seu próprio oráculo. Python, se usado, é somente instrumento de auditoria, não runtime.

### 3.2. Contrato e prova

Antes de medir, documentar a semântica do predicado: relação menor/igual/maior entre distância e limite; regra binária de colisão vigente; tangência; condições degeneradas; seleção de candidatos. Preservar a semântica do T21 — não introduzir tolerância geométrica arbitrária, mudar regra de contato ou definir desempate científico novo.

O filtro deverá:
1. Calcular em f64 o predicado ou sua aproximação.
2. Calcular um limite de erro conservador e matematicamente justificado (por exemplo, um intervalo que contenha o valor matemático de referência).
3. Aceitar a decisão somente quando todo o intervalo implique a mesma decisão. Se contiver a fronteira, recorrer ao exato. Não inferir igualdade a partir de resultado flutuante zero.
4. Garantir as condições de cada ramificação que puder influir na decisão: classificação de projeção, degenerescência, determinante, parâmetros do ponto de distância mínima, comparação final e regras de saída antecipada. Certificar apenas o sinal final não basta se outra ramificação anterior puder ter sido tomada erroneamente.
5. Encaminhar ao exato quando não puder certificar a decisão, inclusive entrada não exatamente conversível, underflow/overflow, valor não finito, condição não coberta pela prova ou ambiguidade.

Especificar a derivação do limite de erro, suas hipóteses (modo de arredondamento, operações, faixa de valores, tratamento de subnormais e valores não finitos), e a correspondência entre expressão provada e código compilado. Se usar intervalos computacionais, demonstrar que os próprios limites não se arredondam para dentro. Não substituir demonstração por testes ou por um epsilon experimental.

Em binary64, inteiros representáveis de forma contígua até magnitude 2^53 podem ser convertidos exatamente; isso não garante que seus produtos/somas sejam exatos. Validar a conversão. Quando útil, transladar para origem local com diferenças calculadas exatamente em largura suficiente **antes** da conversão, comparando o custo com o caminho global. Não converter primeiro e esperar recuperar bits perdidos ao subtrair. Preservar a invariância por translação. Não extrapolar a faixa de i64 para a precisão contínua de f64.

FMA (mul_add), associação diferente, SIMD e opções de compilação podem mudar o modelo de arredondamento. Cada variante autorizável deve ter prova compatível e evidência própria. Não habilitar fast-math ou escolher flags sem registrar e demonstrar as consequências. Iniciar pela expressão Float64 base do T21 para isolar a mudança; variantes são comparações independentes.

### 3.3. Via exata e overflow

O T21 já demonstrou rejeições em intermediários i128. O filtro não pode depender exclusivamente de um caminho exato que recuse casos válidos. Reutilizar as verificações existentes e medir opções de ampliação de capacidade, por exemplo, intermediários inteiros de largura suficiente para o domínio provado, ou precisão arbitrária quando o domínio não couber. A escolha depende de prova, custo e reprodutibilidade; não adotar biblioteca/dependência implicitamente.

Não confundir "não certificado" com colisão, ausência de colisão, tangência ou autorização de descartar a interação. Se o predicado exato não puder resolver uma entrada válida, preservar o contraexemplo, marcar o ensaio inconclusivo/reprovado quanto à completude e não devolver uma decisão arbitrária. Falha explícita de recurso computacional não é um resultado geométrico. Esta bancada não implementa política operacional de recuperação nem bloqueio global no runtime.

### 3.4. Corpus e critérios de aceitação

1. Reproduzir todos os 6.181 casos originais, sem alterar entradas ou excluir casos desfavoráveis.
2. Acrescentar corpus adversarial fixado previamente: limites de contato (abaixo/igual/acima), tangências, segmentos degenerados, paralelos e quase paralelos, extremos assinados, translações próximas e além de 2^53 ticks, amplitudes locais e amplas, raios zero e máximos admitidos, diferenças e intermediários perto dos limites de tipos, casos antes rejeitados por i128.
3. Variar translação, permutação de segmentos e inversão de extremos quando a relação geométrica de referência for invariante. Para casos representados por escala distinta, comparar com oráculo correspondente, sem atribuir diferenças de quantização à aritmética.
4. Testar AABBs como filtro conservador: zero falsos negativos frente ao oráculo. Falsos positivos são admissíveis na seleção de candidatos, mas devem ser contados e encaminhados à fase de decisão; jamais equivalem a interação confirmada.
5. Testar as escolhas locais de crescimento já existentes no T21, preservando regras e relações de empate. Caso outras operações geométricas de crescimento ainda não tenham contrato/predicado certificado, registrar lacuna sem presumir cobertura.

**Aceite A:** zero decisões ternárias divergentes; zero colisões indevidas/omitidas; zero falsos negativos de AABB; zero escolhas de crescimento incorretas nos casos cobertos; zero entradas válidas silenciosamente descartadas. Toda decisão rápida deve estar coberta pela prova; toda decisão incerta deve alcançar a via exata, que deve resolver todos os casos válidos do corpus. Registrar separadamente rejeições legítimas de entradas inválidas. O oráculo e o conjunto de casos completos devem estar verificáveis. Não declarar correção universal a partir de corpus finito: a extensão da garantia decorre da prova e do domínio de aplicabilidade.

## 4. Ensaio B — Custo total do híbrido

Executar F, E e H em GitHub Actions, x86-64 e ARM64, preferencialmente duas réplicas por arquitetura, com ordem alternada/rotacionada. Fixar versão do compilador e flags; registrar CPU, sistema, frequência/condições disponíveis, afinitização e metodologia.

Medir o **caminho completo** de H (conversão, prova de faixa, filtro, ramificação, preparação, alocações e recurso ao exato), não apenas o custo de f64 após preparação. Se medir subcomponentes, identificá-los como diagnóstico separado. Medir também E completo, com a mesma saída correta; comparar F no corpus completo como diagnóstico de custo de uma alternativa que pode errar, não como implementação equivalente. Não excluir entradas difíceis/overflow para favorecer desempenho; se faltar capacidade, revelar cobertura e não declarar speedup global. Opcionalmente medir subconjunto com mesma decisão em todas as variantes, reportando seu tamanho e exclusões.

Por arquitetura, perfil e variante, informar contagens, throughput, tempo por decisão (mediana, p95 e p99 quando houver amostragem individual adequada; se forem lotes, rotular percentis de lotes), dispersão, memória/alocações, custo de preparação e taxa de recurso ao exato. Separar perfis regulares, fronteira adversarial, degenerados, extensões até/acima de 100 µm, escala e casos recuperados de overflow; não confundir proporções sintéticas com frequência real do Sdom. Verificar resultados/digest fora e dentro da medição de forma comparável; os mecanismos instrumentais de observação não constituem regra do motor.

O ganho desejado não é critério para aprovar incorreção. Depois de cumprir A, comparar H versus E. Se H não superar E de forma relevante, reportar onde e por quê; reconsiderar a estratégia. Não determinar vencedor antes dos resultados. Não extrapolar ganho do kernel para o runtime completo.

## 5. Ensaio C — Magnitudes inteiras e redução não bloqueante

O T22 encontrou divergência entre ordens de soma Float64 (334/744 casos adversariais) e ganho de 4–8× nas reduções Float64 em faixas. Esse ganho não foi demonstrado para inteiros. Medir a redução de magnitudes inteiras, reusando as entradas adversariais do T22 e os contratos/controles de T16/T17/T20.

Comparar somas inteiras sequencial, em faixas, em árvore e, quando realizável, SIMD efetivamente emitido pelo compilador e redução em múltiplas threads para entradas equivalentes. Documentar organização do trabalho, custo real de junção e sincronização; confirmar SIMD por evidência de código gerado quando reivindicado. Não introduzir fila global, lock ao longo de percurso, espera por consequências ou etapa de ida e volta no runtime.

Incluir situações abaixo/igual/acima do limiar estrito, zero, grandezas mistas, valores próximos do limite e overflow; confirmar toda soma pela referência inteira/racional independente e controlar os limites de intermediários. Para chegadas simultâneas do mesmo tick, preservar a convenção temporal T16; não agregar eventos de timestamps distintos para obter speedup. Se extensões a chegadas/expirações e consumo forem testadas, comparar o mesmo traço discreto, não apenas a soma final. A ordem das tarefas jamais pode fabricar um disparo.

**Aceite C:** zero divergências de decisão de limiar, nenhum overflow silencioso; explicitação de casos de capacidade insuficiente (não convertê-los em não disparo). Medir tempo por parcela, throughput, latência de redução, custos de sincronização e escala de paralelismo. Não adotar magnitude/quanta definitivos a partir desse benchmark isolado.

## 6. Comprimento → atraso: preparar T23, não decidir a discretização

Para um segmento entre pontos inteiros, distância ao quadrado é inteira na escala espacial ao quadrado, mas a raiz pode ser irracional. Evitar arredondar primeiro comprimento e depois atraso; isso introduz dois arredondamentos potencialmente relevantes. Investigar uma conversão direta para ticks temporais, usando comparações exatas de grandezas quadradas quando a velocidade é uma razão positiva conhecida e as unidades foram compatibilizadas.

Como exemplo de ensaio, se distância ao quadrado é Q em ticks espaciais quadrados e velocidade é p/q ticks espaciais por tick temporal, p,q inteiros positivos, a política candidata de teto do atraso de um segmento seria o menor inteiro n não negativo tal que (n p)^2 >= Q q^2. Para Q>0, n>=1; testar por oráculo independente e evitar overflow nos intermediários. Não é necessário arredondar a raiz. Esta expressão é somente um exemplo de política testável, não uma decisão de que teto por segmento seja a política do EMERGENCE.

Não generalizar essa solução para soma de comprimentos irracionais, percursos poligonais, velocidades variáveis, trajetórias curvas ou diferentes regimes de propagação sem derivação própria. Avaliar no T23 a acumulação de atrasos, a discriminação de eventos, empates artificiais, erro de quantização e convergência; comparar uma política declarada de arredondamento em conjunto com Paulo. Nesta rodada, pode ser apresentado contraexemplo/estudo de viabilidade isolado, não alteração operacional de atrasos ou escolha definitiva de quantum. Nenhuma comunicação física positiva pode se tornar instantânea por acidente.

## 7. Integridade do ensaio, correções do T22 e entrega

- Executar **todos os ensaios, inclusive compilação e smoke tests, nas VMs do GitHub Actions**, não localmente. Orquestração/preparação de código não altera isso.
- Corrigir o workflow de comparação do PR #29: validar explicitamente os quatro jobs, quatro builds e oito traços por build esperados (32 arquivos por job), igualdade de conjuntos de arquivos, hashes e presença em todas as matrizes. Falhar se faltar algo, se houver duplicatas inesperadas ou divergência. Não basta imprimir identical=false. Não transformar diferença científica em sucesso de CI. A segunda run T22 registrou 32/32 identidades entre quatro jobs; a correção evita aprovações falsas futuras. Distinguir identidade de traços (incluem bits onde registrados) de identidade bit a bit de intermediários não observados. Não afirmar SIMD emitido sem evidência.
- Fixar fontes, oráculo, fixtures, sementes e hipóteses antes da medição. Preservar logs de falhas, primeira divergência, correções, flags, ambiente, resultados brutos, amostras, manifest e SHA-256 dos artefatos preservados; conferir digests e preservação após push.
- Trabalhar em branch de auditoria/PR separado, não em main; não reescrever T19/T20/T21, cena do robô, versões, dados históricos ou motor operacional. Se o PR #29 ainda estiver aberto, partir de sua revisão explícita e manter as mudanças identificáveis; se já mesclado, partir do commit de auditoria correspondente. Não mesclar sem aceite. Ajustar o gatilho de workflow ao branch correto quando aplicável.
- Não usar GPU por simulação de equivalência. GPU continua bloqueada até haver hardware e evidências pertinentes. Não autorizar variante de implantação native, FMA ou fast-math por extensão dos resultados atuais.
- Entregar relatório que distinga prova, resultado observado, hipótese, limite e decisão: (i) cobertura e contraprovas; (ii) tabelas A/B/C e desempenho por CPU; (iii) custo/frequência de fallback e casos anteriormente rejeitados; (iv) recomendação fundamentada de arquitetura; (v) pendências e links rastreáveis para commits/runs/artefatos.
- Manter o placar de 70 testes sem incrementar pela criação deste complemento. Não declarar T22 completo sem aceite do escopo CPU e registro da pendência GPU. Sem iniciar T23 nem mudar o runtime sem apresentar os resultados desta rodada a Paulo.

**Pergunta decisória ao término:** a arquitetura híbrida preserva as decisões constitutivas no domínio demonstrado e conserva vantagem de desempenho sobre o caminho inteiramente exato, considerando todo o custo e não apenas o caminho rápido? Se não, apresentar alternativas e limites antes de avançar.
