# Core Rust · base compartilhada

**Diretriz de Paulo, 27/12/2026:** as implementações do EMERGENCE em Rust devem compartilhar a mesma base espacial no core. As unidades e mecanismos devem usar a mesma referência e operações espaciais; a visualização é uma camada de observação. Uma estrutura de busca, como uma grade auxiliar, não determina por si só a resolução do espaço.

**Atualização de 27/12/2026:** Paulo decidiu 1 pm por voxel e 1 fs por instante. O [novo core oficial](../../../oficial-rust/backend/core/) começa com tipos espaciais e temporais; consulte a [decisão](../../../oficial-rust/DECISAO-UNIVERSO.md). A geometria, dinâmica e integração continuam em aberto.

## Estado

- [Uint isolada em Rust](../../../auditoria/nucleo-local/uint.rs): componente e contrato testados no respectivo escopo.
- [Configurações e conferência](../../../auditoria/nucleo-local/): constantes e verificação; isso não prova uso integrado em um motor.
- [Geometria em bancada](../../../auditoria/benchmarks/cg-geometria.rs): investigação de predicados, não core integrado.
- O novo pacote é uma base inicial, sem ocupação nem dinâmica; motor integrado e equivalência completa ainda não foram demonstrados. Esta pasta é um índice.

## Decisões em aberto

O quantum inicial é 1 pm, a grade é a realidade do modelo e o tempo usa 1 fs; conversão de entradas externas, limites das operações e tratamento de capacidades dependem de análise. Os resultados de T21–T24 não fixam uma resolução suficiente nem autorizam tratar uma grade como descrição exata do contínuo.

O inteiro exato e filtros certificados foram investigados; a recomendação de adotá-los como candidatos não é uma decisão de implementação nem demonstra suficiência do modelo. [Resultados e limitações](../../../auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md) · [T23](../../../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md).
