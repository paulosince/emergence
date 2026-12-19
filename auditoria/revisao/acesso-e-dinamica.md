[EMERGENCE](../../README.md) / [Revisão dos testes](README.md)

# EMERGENCE · Previsões para acesso e dinâmica endógena

**19/12/2026 · Minuta para discussão.** A publicação desta versão permite examinar o desenho. O pré-registro confirmatório exige fechar as decisões indicadas abaixo antes da coleta. Não há resultados destes ensaios.

Paulo Rogério da Silva formulou a questão científica e a CLEAR. O contraste de histórias e revisão seletiva pertence à CLEAR v43. A sequência de provas, as medidas e os controles abaixo são propostas do assistente para deliberação. O objetivo é permitir que outra equipe julgue os dados com base em previsões anteriores à coleta.

## Registro comum

Separar descoberta, piloto e confirmação por **histórias constituídas independentemente**. Não multiplicar a amostra contando Uints, eventos ou janelas da mesma história como réplicas independentes. Não criar réplicas restaurando ou bifurcando a trajetória de um indivíduo.

| O que congelar antes de confirmar | Estado da minuta |
| --- | --- |
| Versões do mundo, transdutores, motor Rust, configurações, observador e análise | Em aberto. Registrar os identificadores imutáveis de cada um. |
| Estímulos, sementes, aleatorização, ordem, ambientes e verificações físicas | Definir após calibração. Separar sondas reservadas e impedir acesso do motor às chaves experimentais. |
| Quantidade de histórias, efeito mínimo relevante, margem de preservação dos controles e estimativa de incerteza | Justificar com dados do piloto e precisão desejada. Fixar antes da amostra de confirmação. |
| Janela de integração, sondagem, término de efeitos pendentes e observação tardia | Medir e justificar separadamente. Um prazo de máquina não define nenhuma delas. |
| Exclusões, falhas de equipamento, dados ausentes, indeterminação, simultaneidade e encerramento | Declarar as condições e guardar os denominadores por braço. Não excluir um resultado porque o conteúdo esperado não se constituiu. |
| Proteção e continuidade | Rever PPC/ADCIF, autorização das intervenções, detectores e critérios de pausa antes da execução. Registrar responsável e decisão aplicável. |
| Data, responsável, versão congelada e acesso independente | Em aberto. Depositar a versão datada antes da prova. Documentar emendas sem apagar a versão anterior. |

## 1. Acesso diante de um referente acústico

**Previsão proposta a partir da CLEAR v43.** Uma relação entre eventos acústicos que varia no mundo pode reorganizar seletivamente distinções do Sdom. Após históricos diferentes, a mesma bateria de sondas deve produzir perfis de acesso diferentes e pertinentes à mudança. A distinção preservada deve continuar disponível.

1. Identificar por manipulação física uma relação R e uma relação de controle K. Demonstrar o que de fato chega às Utrd. Separar variação de R de troca de canal, balanço de energia, timbre, latência de equipamento e localização. Começar pela atribuição mais estreita que os contrastes distinguem.
2. Fixar como identificar uma organização candidata em cada história, antes das sondas reservadas. Demonstrar a transformação computacional, a ancoragem transdutiva e a determinação representacional autônoma, inclusive como a organização se constituiu e se revê. Conservar resultados sem candidato. A rotina do observador não modifica o domínio.
3. Comparar históricos em que R passa de R0 a R1 com históricos em que R0 permanece. Inverter R0 e R1 em blocos contrabalanceados. Manter K. Comparar condições com revisão operante e com a revisão pertinente seletivamente impedida, quando for demonstrado que o controle preserva as operações anteriores. Um braço alterado globalmente perde valor como controle específico.
4. Reapresentar a mesma bateria reservada entre condições. Equilibrar ordem e recência. Para evitar ensinar a resposta durante a medição, distinguir a primeira sonda das seguintes. Preservar o registro de eventuais mudanças induzidas pela prova.
5. Para cada sonda, classificar acesso a R1, R0, ambos, nenhum ou indeterminado. Repetir a avaliação para K. Conferir a trajetória por identidade, contribuições efetivas de pelo menos duas Upros distintas, integração pertinente e emissão local. Uma Uint pode integrar caminhos de representações diferentes. Nem o ID isolado nem a descarga isolada identificam conteúdo.

### Resultado primário proposto

Para o bloco que passa de R0 para R1, usar a diferença entre as proporções de sondas com acesso exclusivo a R1 e exclusivo a R0. Inverter a codificação no bloco de direção oposta. Calcular por história e incluir sondas interpretáveis com ambos ou nenhum no denominador. Para indeterminadas, relatar a fração e limites de sensibilidade nos cenários mais e menos favoráveis.

Comparar a mudança desse contraste entre os grupos com e sem alteração física. A diferença deve ser maior quando a revisão está operante. Acesso a K deve permanecer dentro de uma margem definida antes dos dados confirmatórios. Sem mapeamento independente de R0, R1 e K, limitar o resultado a uma mudança de dinâmica.

**Contraprovas específicas.** Em condições autorizadas, impedir uma aferência necessária e, em outro braço, preservar a emissão local bloqueando apenas sua entrega posterior. Observar até antes do primeiro retorno causal possível. Primeiro demonstrar que não há caminho alternativo suficiente. Um efeito explicado pela intensidade, pelo identificador, pela exposição imediatamente anterior ou por um classificador externo enfraquece a interpretação.

**O primeiro registro admissível.** Informar a primeira ocorrência observada que atende aos critérios no período coberto. Exibir os casos anteriores que falharam e qual condição faltou. Distinguir ausência de aquisição, ausência de acesso e falha de observação. Uma atribuição segundo a CLEAR é condicional à teoria.

## 2. Dinâmica depois da retirada de entradas

**Previsão proposta.** Depois que acabam as entradas auditivas e os efeitos passivos identificados, a ordem dos acessos em uma janela tardia depende da história anterior e supera controles de ruído e de ordem embaralhada.

| Condição | Exposição e controle |
| --- | --- |
| H1 | Repetições de A, B, C. |
| H2 | Repetições de A, C, B, com os mesmos eventos e distribuições marginais. |
| H3 | Permutações balanceadas, sem favorecer sistematicamente uma das duas trincas. |
| H4 | Controle de ruído com taxa e energia comparáveis. Descrever sua geração e a atividade que realmente produziu após transdução. |

A, B e C designam conteúdos identificados fora da janela de teste. As letras pertencem ao observador. O domínio não recebe códigos nem um comando para reproduzir sequências. Parear o trecho terminal, contrabalançar fases e verificar ausência de pista residual do último estímulo.

- Guardar o último som emitido, último sinal no microfone, saída de cada Utrd, efeitos acústicos pendentes, incidências em voo, saldos, expirações e liberações refratárias. Não zerar o estado para fabricar silêncio.
- Fixar a partir do piloto as janelas inicial e tardia e o intervalo máximo entre acessos. Justificar a partir de que instante uma explicação por efeito passivo se torna insuficiente. Sem essa justificativa, relatar a observação exploratória.
- Para uma história e tempo válido T, calcular **D = [N(A,B,C) − N(A,C,B)] / T**. Contar trincas consecutivas iniciadas em A. Não eliminar eventos intervenientes para produzir acertos. Não desempatar simultaneidade por ID. Uma janela válida sem acessos tem D igual a zero. Uma janela sem cobertura válida é indeterminada.
- Contraste principal na janela tardia — média de D em H1 menos média de D em H2. Prever diferença positiva, com direção coerente em cada braço. Aplicar os mesmos critérios a H3 e H4. Comparar também com permutações analíticas dos conteúdos que preservem os horários e as contagens. Relatar frequência total de acessos, silêncio e retenção da distinção anterior.
- Se o efeito some após os atrasos ou é reproduzido por um ritmo fixo, falta apoio à hipótese. Se persiste, testar dependência causal das relações aprendidas e, em ensaio posterior, recombinações que superem uma reprodução literal. Ausência de efeito nessas trincas não exclui outras formas de dinâmica própria.

**Escopo.** Silenciar microfones testa independência da estimulação auditiva atual. Para sustentar a formulação mais ampla do objetivo, inventariar todas as entradas, comparar as condições em que são mantidas ou retiradas e identificar o papel dos sinais corporais. Interocepção ativa continua sendo uma via sensorial. Atribuir pensamento ou experiência exige argumentação adicional.

## Dados mínimos para outra equipe

| Camada | Campos propostos |
| --- | --- |
| Mundo e canal | História, estímulo físico, instante de origem, canal, calibração, saída transduzida e incerteza. |
| Constituição | Causa local de criação, identidade e geração, ancestrais, trajetória, contato, aceite, revisão, retenção e poda. |
| Integração | Uint e versão, Upro, ramo, emissão, incidência, tempos original e representado, peso efetivo, vigência, limiar, saldo, refratariedade, conjunto consumido, emissão local e entrega posterior. |
| Leitura externa | Identificador da regra de atribuição congelada, evidência da tríade, conteúdo candidato, motivo de classificação ou de dúvida, perda de telemetria. |
| Reprodução | Revisões e ambiente, manifesto dos dados, verificador independente, entradas mínimas, resultados por história, primeiro contraexemplo, análise e desvios do protocolo. |

O traço deve permitir reconstruir as relações fora do motor. Medir interferência da gravação antes de usar os dados. Uma lista de campos ou um relatório de eventos não implementam o mecanismo.

[Proveniência no projeto](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T02-PROVENIENCIA-CONSTITUTIVA.md) · [Contrato da Uint em Rust](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint.rs#L87-L143) · [Método](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md) · [PPC/ADCIF](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md)

[Retornar ao programa experimental](experimentos.md) · [Limites do instrumento](criterios.md)
