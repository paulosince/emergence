# Core Rust · base compartilhada

**Diretriz de Paulo, 27/12/2026:** as implementações do EMERGENCE em Rust devem compartilhar a mesma base espacial no core. As unidades e mecanismos devem usar a mesma referência e operações espaciais; a visualização é uma camada de observação. Uma estrutura de busca, como uma grade auxiliar, não determina por si só a resolução do espaço.

## Estado

- [Uint isolada em Rust](../../../auditoria/nucleo-local/uint.rs): componente e contrato testados no respectivo escopo.
- [Configurações e conferência](../../../auditoria/nucleo-local/): constantes e verificação; isso não prova uso integrado em um motor.
- [Geometria em bancada](../../../auditoria/benchmarks/cg-geometria.rs): investigação de predicados, não core integrado.
- Espaço compartilhado, motor integrado e equivalência completa: **não demonstrados nas fontes consultadas**. Esta pasta é um índice; não contém uma implementação de core.

## Decisões em aberto

Resolução espacial, representação numérica, política de conversão e incerteza, limites de capacidade e tratamento de overflow dependem de análise e decisão. Os resultados de T21–T24 não fixam uma resolução suficiente nem autorizam tratar uma grade como descrição exata do contínuo.

O inteiro exato e filtros certificados foram investigados; a recomendação de adotá-los como candidatos não é uma decisão de implementação nem demonstra suficiência do modelo. [Resultados e limitações](../../../auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md) · [T23](../../../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md).
