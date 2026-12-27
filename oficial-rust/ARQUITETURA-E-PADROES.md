# EMERGENCE em Rust · arquitetura e padrões

**Registro de trabalho · 27/12/2026.** Este documento consolida as decisões de Paulo e as orientações arquiteturais discutidas para a implementação oficial em Rust. Ele orienta trabalho futuro; não é evidência de que todos os módulos ou mecanismos já funcionem.

**Alcance:** esta árvore [oficial-rust](README.md) é a área ativa do trabalho em Rust. As referências históricas permanecem disponíveis para consulta e comparação, sem migração presumida nem alteração retroativa.

## 1. Propósito e estatuto

O EMERGENCE investiga a constituição de unidades e relações a partir de condições e mecanismos declarados. A arquitetura deve permitir observar o que decorreu da dinâmica sem introduzir respostas por conveniência de implementação, interface ou análise.

- **Decisão registrada**: compromisso aprovado pelo responsável; pode ser revisto explicitamente.
- **Padrão arquitetural de trabalho**: orientação adotada para estruturar o código; mudanças devem explicitar motivo e consequências.
- **Proposta ou pendência**: requer especificação, decisão ou teste adicional; não é mecanismo aprovado.
- **Implementado/testado**: somente quando houver código, revisão e evidência no escopo correspondente. Um documento não demonstra execução.

Priorizar rastreabilidade, reprodutibilidade e honestidade quanto a lacunas. Possibilidade, necessidade e suficiência são perguntas distintas. Não inferir emergência, representação, consciência ou equivalência de implementações a partir de estruturas de dados, imagens ou saídas isoladas.

## 2. Universo comum

**Decisões registradas:** um universo tridimensional compartilhado para o trabalho oficial em Rust; espaço discreto de voxels cúbicos de **1 pm de lado**; tempo discreto de **1 fs por instante**. Esses são os menores elementos do modelo, não afirmações de granularidade física universal. Ver [decisão do universo](DECISAO-UNIVERSO.md).

A resolução fundamental, a extensão endereçável e a escala de trabalho são questões distintas. A representação provisória com coordenadas `i64` não estabelece uma fronteira física aprovada. O limite global e o endereçamento continuam pendentes.

O espaço não exige alocar todos os voxels vazios. Estruturas compactas e índices podem ser usados desde que respeitem os contratos espaciais efetivos; um índice é instrumento de busca, não prova de ocupação ou contato. A equivalência de uma representação compacta com a regra discreta deve ser examinada, não presumida.

## 3. Organização por responsabilidades

A divisão abaixo não impõe uma pilha nem diz que todos os caminhos passam por cada grupo em sequência.

| Organização | Responsabilidade | Limite |
|---|---|---|
| Universo | Espaço, tempo e coordenação do estado físico e causal | Saber simular o mundo não fornece conhecimento global a uma entidade. |
| Entidades físicas | Sala, caixas acústicas, robô, partes do corpo e demais objetos, com propriedades próprias | Não antecipar representações ou respostas. |
| Mecanismos de interação | Sensores, transdução, atuadores e emissão de estímulos, associados às entidades que os possuem | O fato de terem uma organização comum não os torna mecanismos equivalentes. |
| Sdom e constituição | Upro, Uint, Ustr e relações e dinâmicas locais; a interface de Utrd com a transdução exige definição precisa | Não fornecer fatos externos que não tenham chegado por mecanismos permitidos. |
| Observação | Interface, relatórios e registros | Observar e apresentar não é criar atividade nem determinar a dinâmica. |

Utrd é fronteira importante entre transdução e domínio. Sua localização operacional e sua relação exata com o processo de constituição devem ser conciliadas com as decisões científicas; não duplicar mecanismos nem presumir que a Utrd já pertença a um Sdom constituído.

### Jarbas · organização do primeiro robô

**Decisão de Paulo:** o primeiro robô chama-se **Jarbas**. Tudo que é específico do robô fica sob `backend/core/src/jarbas/`; dentro dessa área, tudo que pertence ao Sdom fica em `jarbas/sdom/`. Corpo e processos endógenos que não pertençam ao Sdom ficam fora dessa subpasta. Os testes específicos acompanham a mesma organização em `tests/jarbas/sdom/`.

O universo, espaço, tempo e ferramentas comuns não pertencem ao robô e permanecem compartilhados. `corpo/` e `endogeno/` são espaços reservados, não mecanismos já implementados. Utrd, transdução e Pcrt exigem conciliação de fronteiras científicas; a existência de uma pasta não decide sua função ou pertencimento. A bancada `sdom/ensaio` usa um relógio do universo para testar a Uint, mas não contém um universo próprio do robô como premissa arquitetural.

### Paradigmas e escolhas

- **Regras locais como transformações explícitas:** privilegiar funções com entradas e saídas claras; quando adequadas, funções puras facilitam comparação e teste.
- **Estado mutável encapsulado:** Rust permite atualizações eficientes; o comportamento observável deve respeitar o contrato local.
- **Eventos e tempo explícitos:** usar onde o mecanismo depender de emissão, percurso e chegada; não presumir que toda dinâmica tenha de ser simulada por uma única técnica.
- **Composição:** entidades reúnem propriedades e mecanismos próprios. Não impor uma herança ou um padrão ECS sem necessidade e medição.
- **Interface reativa:** organizar câmera, seleção e apresentação como estado da interface; esse estado não é o universo.

Função pura, orientação a eventos ou uso de Rust **não garantem por si só localidade, determinismo, correção científica nem eficiência**. Uma função pura que recebe informação global não autorizada ainda pode falsear o modelo.

## 4. Fonte autoritativa e fronteiras de informação

Cada propriedade tem um responsável explícito. O universo pode conter o estado necessário à simulação; cada mecanismo recebe apenas informação disponível por suas relações e processos.

Exemplo: a cena pode conter posição das caixas e orelhas; isso permite calcular efeitos nos sensores conforme um modelo físico declarado. O Sdom não recebe diretamente a localização da fonte como resposta. A observação pelo pesquisador tampouco se torna dado para o sistema.

A posição das partes do robô pode depender da pose de outras partes. Definir quem guarda a informação autoritativa e quem calcula valores derivados; não manter duplicações independentes que possam divergir silenciosamente. Estado atual, acontecimentos passados, informações disponíveis ao sistema e conteúdo representado não são a mesma coisa.

Uma entrada de ensaio fornecida manualmente deve ser identificada como tal: não é evidência de que uma Upro a tenha produzido ou de constituição autônoma.

## 5. Tempo, eventos e determinismo

- Usar o instante comum em fs sem exigir processamento de cada tick.
- O escalonador é infraestrutura; não escolhe resultados científicos nem cria informação acessível às entidades.
- Definir contratos para lotes simultâneos, ordenação, dependências, expiração, refratariedade e eventos em trânsito antes de integrá-los.
- Uma ordem de percurso de lista ou de execução de threads não deve virar causalidade sem regra justificada.
- O universo não pode ultrapassar prazos relevantes sem processá-los conforme o contrato. A verificação de prazos locais existente ainda não é uma agenda geral.
- Posições no momento da emissão, durante o percurso e na chegada não são automaticamente iguais.
- Sementes e fluxos aleatórios, onde usados, devem ter procedência e estado suficientes para reprodução.
- Fixar escopo de determinismo: mesmas entradas, configuração, versão e hipóteses de ambiente. Concorrência e substratos exigem testes próprios.
- Relógio de parede, tempo simulado, tempo de áudio e reprodução visual não são intercambiáveis.

Frequências como 48 kHz e 30 Hz não geram períodos inteiros em fs. A política para instante, resto e erro acumulado deve ser especificada por mecanismo e testada; não presumir que um mesmo arredondamento sirva a tudo.

## 6. Réguas, relógios e escalas

O [mapa de tamanhos, réguas e relógios](TAMANHOS-REGUAS-RELOGIOS.md) relaciona grandezas, fontes, escalas propostas e pendências.

- Usar unidades adequadas ao fenômeno e ao público: por exemplo, m/cm para distâncias na sala e µm/nm para dimensões microscópicas quando fizer sentido.
- Não confundir unidade de configuração, escala de cálculo, resolução fundamental e formato de relatório.
- Diferenciar arredondamento **de apresentação**, que preserva o valor armazenado, de arredondamento **na entrada ou no cálculo**, que altera o valor usado.
- Uma interface pode apresentar valores arredondados sem interromper o usuário. Se a configuração ou a dinâmica mudar por arredondamento, a política e o valor efetivo devem ser rastreáveis conforme o protocolo; não exigir confirmações a cada operação.
- Conversões críticas devem expor resto, precisão ou resultado inexato quando isso for relevante. O código atual de `medidas` usa quociente e resto; isso não proíbe apresentação arredondada.
- Não presumir que a escala de trabalho seja suficiente para decisões próximas a fronteiras. Refinar quando necessário e possível; dado descartado na entrada não pode ser recuperado depois.

## 7. Núcleo numérico e inspeção

**Direção proposta por Paulo:** manter funções comuns e módulos específicos para escalas, operações inteiras sensíveis e pontos em que float venha a ser necessário, facilitando inspeção, testes e rastreamento.

### Responsabilidades propostas

| Área | Função pretendida | Estado |
|---|---|---|
| Medidas | Unidades, conversões, escalas de apresentação e quantização explícita | `medidas.rs` existe parcialmente; políticas de arredondamento ainda não foram implementadas. |
| Inteiros e capacidade | Operações e conversões que podem exceder faixas; restos, divisões e limites bem definidos | Organização ainda a projetar. |
| Geometria discreta | Predicados e operações espaciais exatos ou certificados segundo os contratos adotados | Não integrada ao core; há ensaios na auditoria histórica. |
| Ponto flutuante | Fronteiras de entrada, cálculo e saída que realmente precisem ou justifiquem `f32/f64`, com política e limites | Ainda não há autorização genérica para usar float em decisões constitutivas; usos concretos precisam ser justificados. |
| Tempo e taxas | Operações de duração, frequências, conversão e resíduos | Instantes/durações existem; frequência e resíduo ainda pendentes. |

A centralização é uma regra de projeto para **operações compartilhadas e fronteiras numéricas sensíveis**, não uma afirmação de que toda multiplicação ou comparação literal deve ser encapsulada, nem de que um arquivo único tornará impossível qualquer erro numérico fora dele. Evitar duplicar regras críticas; revisar tipos, conversões e consumidores nos pontos de integração.

Para cada operação sensível, registrar conforme seu escopo:

1. grandeza, unidade e domínio aceito;
2. tipo e limites de entrada, saída e intermediários;
3. exatidão, erro ou incerteza, política de arredondamento e tratamento de restos;
4. overflow, valores inválidos e comportamento de erro, sem transformar falha em resultado válido;
5. se pode afetar disparo, contato, ordem temporal ou outra decisão constitutiva;
6. origem da regra e testes aplicáveis.

### Float: uso contextual, não proibição absoluta

Ponto flutuante pode vir a ser adequado em interfaces, dados sensoriais externos, visualização ou em cálculos específicos; sua adequação depende do contrato e ainda deve ser avaliada caso a caso. Não usar float bruto para uma decisão constitutiva só por ser conveniente ou rápido. Um filtro certificado com recurso a cálculo exato é uma possibilidade a estudar, não uma solução já integrada.

Quando um valor de float entrar no modelo discreto, especificar unidade, faixa, conversão, arredondamento, casos especiais e tratamento de valores não finitos. Uma conversão que altere a dinâmica precisa ter sua política registrada. Arredondamento visual pode ser automático sem alterar estado.

Centralizar utilitários não retira do módulo científico a responsabilidade por escolher uma regra coerente com seu mecanismo: `teto`, `piso` e outras políticas não são intercambiáveis.

## 8. Padrões de módulos, código e dependências

A organização deve ser clara por responsabilidade, com interfaces pequenas e dependências explícitas. Não impor profundidade máxima artificial nem construir abstrações sem uso demonstrado.

- Tipos devem distinguir conceitos quando isso impedir confusão relevante: instante/duração, posição/deslocamento, estado/efeito e unidade/valor.
- Identidades técnicas não devem injetar significado interpretativo no mecanismo.
- Evitar estado global mutável acessível indiscriminadamente. Conceder a cada operação somente o que ela precisa para cumprir seu contrato.
- O motor não depende da interface. Visualização pode consumir dados do motor ou gravações por uma fronteira definida.
- Se um mecanismo ainda não estiver especificado, assinalar a lacuna em vez de substituí-lo por regra oculta.
- Valores científicos, parâmetros configuráveis, convenções instrumentais e preferências de interface devem ser distinguíveis.
- Reusar uma função não basta para demonstrar equivalência entre versões; comparar entradas, contratos, ordens, saídas e efeitos.

### Organização conceitual de referência

```text
oficial-rust/
  backend/core/       universo, medidas e mecanismos do modelo
  interface/          observação e controles autorizados
  documentação        decisões, padrões e protocolos
```

Essa árvore descreve responsabilidades; a divisão concreta de arquivos/módulos evoluirá com os contratos. Não mover código histórico apenas para satisfazer um diagrama.

## 9. Evidência, testes e alterações

- Para mudança de mecanismo, definir comportamento e casos de fronteira antes de afirmar equivalência.
- Distinguir testes de conversão numérica, unidade isolada, integração entre módulos e experimento oficial.
- Comparar com oráculo independente quando pertinente; registrar o que foi testado, versão, entradas, seed, ambiente e limitações.
- Os testes devem cobrir fronteiras, simultaneidade, erros e transições relevantes, não apenas repetir a implementação.
- Comparar otimizações com referência definida, incluindo decisões e traços pertinentes; desempenho deve ser medido em cargas representativas.
- Não tratar reprodução de resultado, visualização, fixture ou execução parcial como validação científica ou campanha integrada.
- Repositório e CI são a via de trabalho em nuvem; não executar localmente sem autorização.
- Preservar as decisões científicas existentes, identificar divergências e não inventar regras para fechar uma lacuna.

## 10. Estado atual e pendências

O [core atual](backend/core/README.md) contém tipos espaciais e temporais e medidas; na pasta de Jarbas, uma bancada de Sdom liga uma Uint instrumental ao relógio, com bloqueio de certos prazos locais. O teste pareado cobre um traço; não demonstra equivalência global. Cadastro explícito e entrega manual de incidências não demonstram constituição autônoma.

Permanecem pendentes, entre outros: capacidade global e endereçamento; geometria e ocupação discreta; agenda geral e simultaneidade; física da sala; corpo e sentidos; fronteira operacional Utrd/Pcrt/Sdom; Upro, Ustr e suas relações; transdução e propagação; políticas numéricas específicas; conexão da interface. O documento não autoriza presumir esses mecanismos como concluídos.

## Referências do projeto

- [Decisão do universo](DECISAO-UNIVERSO.md)
- [Tamanhos, réguas e relógios](TAMANHOS-REGUAS-RELOGIOS.md)
- [Core em Rust e escopo atual](backend/core/README.md)
- [Decisões e proveniência científica](../docs/settings-fontes.md)
- [Plano e registro de testes](../REGISTRO-TESTES-V20.md)
