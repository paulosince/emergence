# Ensaios e evidências em Rust

| Linha | Onde consultar | O que não prova |
|---|---|---|
| Componentes e fronteiras | [Núcleo local](../../../auditoria/nucleo-local/) · [índice de auditoria](../../../auditoria/README.md) | Equivalência ou execução do motor integrado. |
| Geometria e precisão | [T21/T22](../../../auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md) · [T23](../../../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) | Suficiência de uma resolução para todos os fenômenos ou taxa de erros em uma simulação representativa. |
| Presença e busca espacial | [T24](../../../auditoria/T24-CAIXAS-PRESENCA.md) | Validação de toda a ocupação e dinâmica integradas. |
| Evidências brutas | [Diretório de evidências](../../../auditoria/evidencias/) · [registro de testes](../../../REGISTRO-TESTES-V20.md) | Os artefatos devem ser interpretados com o protocolo e o commit de cada execução. |

Em 27/12/2026 foi repetido um job da [comparação geométrica](https://github.com/paulosince/emergence/actions/runs/49795111634), com o corpus adversarial já existente: [job](https://github.com/paulosince/emergence/actions/runs/49795111634/job/161063504630). O aceite compara as alternativas exatas/certificadas com um oráculo racional. O controle Float64 diverge em parte dos casos; isso não é estimativa de frequência em uma campanha real. O job repetido não é uma campanha científica oficial integrada.

Ensaios históricos em Rust continuam no diretório de auditoria; este índice não os move nem os transforma em componentes operacionais.
