# EMERGENCE — V19
## Correção 06 — Constituição e expansão glial
**Destinatária:** Claudinha  
**Status:** diretriz científica para elaboração e pré-registro  
**Prioridade:** executar antes das correções 07 e 08.

### 1. Lacuna identificada

As Uints podem constituir-se e expandir-se tridimensionalmente durante a atividade do Sdom. Entretanto, as Ustr são preestabelecidas espacialmente e não dispõem de mecanismo correspondente de constituição de novas unidades durante a execução. A organização glial inicial permanece estática enquanto a organização representacional cresce.

A meia-esfera da Volumétrica encurtada é uma disposição inicial, não uma fronteira do Sdom. Não há justificativa para confinar as Uints a ela. A correção deve permitir que a organização glial acompanhe o crescimento representacional, sem impor confinamento às Uints.

### 2. Relevância científica

Como as Ustr condicionam a comparação local de incidências, uma distribuição glial fixa pode limitar artificialmente as oportunidades de constituição de novas relações. Isso pode afetar tanto a densificação em regiões já ocupadas quanto a expansão para regiões ainda não assistidas.

A hipótese levantada por Paulo é que essa lacuna pode influenciar enormemente os resultados da V19. A direção e a magnitude do efeito permanecem desconhecidas. Não presumir que a correção favorecerá a disposição volumétrica, nem interpretar os resultados anteriores como inválidos de antemão: eles descrevem o comportamento do motor sob organização glial estática.

### 3. Auditoria anterior à implementação

Confirmar no estado vigente do motor, registrando commit e linhas relevantes:

- Como uma Uint recém-constituída é associada a uma Ustr, incluindo alcance da busca, capacidade territorial e comportamento quando não há Ustr elegível.
- Se há Uints sem cobertura, territórios saturados, incidências não comparadas ou associações indevidas. Investigar especialmente índices sentinela negativos e limites de armazenamento; não presumir que esses defeitos efetivamente ocorreram.
- Distribuição espacial e temporal dessas ocorrências nas três disposições já testadas: Planar, Planar encurtada e Volumétrica encurtada.
- Se os dados existentes permitem reconstruir essas ocorrências. Caso contrário, declarar a lacuna de observabilidade e instrumentar o motor antes de inferir efeitos.

Referências internas para conferência: `toy-experiments/v19/motor/sdom_c.py`, `motor/coordenadas.py`, `auditoria-coordenadas.md` e `decisoes-em-construcao.md`, na branch `claude/v19`. Os caminhos relativos a motor e documentos referem-se ao diretório da V19. Esta diretriz se baseia na auditoria anterior, não em nova inspeção do commit vigente.

### 4. Princípios da correção

Elaborar primeiro uma hipótese de mecanismo constitutivo local para novas Ustr. Distinguir duas demandas:

- **Densificação:** capacidade organizacional insuficiente em região já assistida.
- **Expansão:** atividade representacional alcançando região sem cobertura organizacional suficiente.

Investigar se ambas podem decorrer de uma mesma regra local. Não pressupor que contagem de Uints, distância ou carga, isoladamente, seja condição suficiente. Não criar uma grade global antecipadamente, nem usar a meia-esfera como limite de crescimento. A disposição inicial permanece como condição experimental.

A proposta deve explicitar o que desencadeia a constituição de uma Ustr, quem detecta essa condição, como a posição é determinada, como se estabelece seu território e como se preservam incidências, estados e relações existentes durante eventual redistribuição territorial. Deve também esclarecer como a demanda pode ser detectada fora da cobertura das Ustr existentes, evitando circularidade: exigir uma Ustr local para constituir a primeira Ustr daquela região pode impedir a expansão.

Prever controles contra multiplicação ilimitada, duplicação de comparações, dependência arbitrária da ordem de processamento e perda silenciosa de eventos. Limites computacionais devem ser explícitos e não confundidos com regras constitutivas do Sdom.

Não antecipar a interligação glial prevista para a V20. Não alterar regras de integração, marca, plasticidade ou propagação além do estritamente necessário e explicitamente aprovado.

### 5. Protocolo experimental proposto

1. Congelar a referência imediatamente anterior à correção 06, preservando as cinco correções precedentes e seus resultados.
2. Apresentar a auditoria e a proposta de mecanismo para avaliação de Paulo e Clarinha antes de implementar ou executar a campanha.
3. Pré-registrar hipóteses, critérios de avaliação, parâmetros, controles e tratamento de casos-limite. Registrar separadamente quaisquer testes de fumaça e ajustes exploratórios.
4. Comparar organização glial estática e dinâmica em cada uma das três disposições espaciais já testadas, mantendo constantes os demais fatores, incluindo estímulos, condições iniciais, parâmetros, ordem de apresentações e sementes quando aplicáveis.
5. Testar isoladamente expansão e densificação, caso o mecanismo permita ablações interpretáveis. Se forem inseparáveis, declarar que o contraste estima o efeito conjunto.
6. Somente após análise da correção 06, prosseguir às correções 07 e 08. Preservar a Volumétrica não encurtada (790 cubos) para o teste previsto ao final das correções.

### 6. Medidas e critérios de avaliação

Registrar, por apresentação e ao longo do tempo:

- Ustr iniciais e constituídas, localização, motivo de constituição, ocupação e carga territorial; cobertura das Uints, distâncias e ocorrências de saturação.
- Incidências recebidas, comparadas, não comparadas e eventualmente duplicadas; perdas de eventos e associações inválidas.
- Distribuição tridimensional das Uints, ramos, pares, disparos, reuso representacional e especificidade frente ao controle nulo, preservando as definições vigentes.
- Tempo de execução e memória, separadamente dos contadores estruturais.

Avaliar se o mecanismo resolve efetivamente os problemas de cobertura e capacidade sem introduzir novos artefatos. Crescimento de Ustr, Uints ou pares, por si só, não constitui evidência de melhora representacional. Comparar efeitos absolutos e relativos por disposição; usar replicações independentes para sustentar afirmações de robustez, quando viáveis. Não escolher parâmetros para produzir superioridade de uma disposição.

### 7. Entrega esperada nesta etapa

Documento de auditoria, proposta fundamentada de mecanismo, alternativas e riscos, plano de instrumentação e minuta de pré-registro. A implementação e a campanha ficam condicionadas à aprovação do mecanismo e do protocolo.

A constituição recíproca da organização glial e representacional é uma hipótese de investigação, não uma conclusão. A correção 06 deve remover a restrição organizacional estática sem substituir essa restrição por uma arquitetura global predeterminada.

**Nota de escopo:** a numeração e a precedência da correção 06 foram determinadas por Paulo. O conteúdo das correções 07 e 08 não foi especificado nesta conversa. Os critérios e o protocolo acima são propostas de Clarinha, não decisões já aprovadas. Não houve nova execução experimental, alteração de código ou confronto bibliográfico nesta elaboração.
