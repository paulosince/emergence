# T04–T06 · Como comparar sem assumir equivalência

**Não é uma implementação nem um aceite.** A portagem serial em Rust aguarda os critérios de passagem do [plano](https://github.com/paulosince/emergence/blob/auditoria/arquitetura-v20/PLANO-TESTES-REFATORACAO.md). Os traços do T03 são entradas de referência para investigar diferenças; não funcionam como oráculo para mudanças intencionais.

| Propriedade | Comparação a preparar | Resultado que bloqueia |
|---|---|---|
| Identidade e topologia | Igualar origem, unidade, ramo, destino e encadeamento ponto a ponto nos mecanismos declarados como preservados. Se IDs forem codificados diferentemente, publicar bijeção explícita. | Origem colapsada, ramo trocado, conexão espúria ou observação sem registro nativo. |
| Tempo simulado e causalidade | Registrar unidade, precisão e eventual quantização. Comparar carimbo nativo e ordem causal por evento; empates físicos não impõem ordem causal entre eventos independentes. | Inversão de ordem constitutiva, perda de diferença distinguível ou atraso positivo transformado em comunicação instantânea. |
| Estado da integração | Separar chegada, armazenamento, expiração, consumo e disparo. Comparar no primeiro evento divergente, com estado anterior e entradas preservados. | Fusão indevida de entradas, contribuição subtraída duas vezes ou disparo sem causa registrada. |
| Mudança intencional T05 · limiar | V19: igualdade dispara. Contrato novo: igualdade não dispara. Rodar o mesmo caso e controles abaixo/acima; registrar lado a lado. | Tratar a diferença esperada como regressão ou aprovar sem rodar o caminho novo. |
| Mudança intencional T05 · fim da refratariedade | V19: reavalia em chegadas. Contrato novo: reavaliar no fim, ainda que sem chegada. Comparar casos acima e no/abaixo do limiar, sem usar agregados. | Emitir cedo, esperar uma chegada nova quando o estoque ainda excede o limiar, ou confundir vencimento com tempo de execução do job. |
| Geometria do observador | Conservar o traço nativo separado do Float32 e da interpolação visual. | Inferir equivalência do motor por imagens parecidas ou usar a tolerância visual de 4 µm para aprovar eventos. |

## Evidência mínima por execução (T06)

Fixar revisão imutável do motor e do fixture; dados e hashes; versões do ambiente e compilador; flags de compilação e arquitetura; valores/unidades, limites e sementes (ou justificar ausência); traço bruto e seu schema; resultado esperado pré-declarado, observado, razão de aceite e o primeiro desvio. Preservar execuções falhas como falhas. Em comparação de duas implementações, registrar também transformações do observador e perdas conhecidas. Guardar o ID e digest do artefato e a versão que permite regenerá-lo; link sozinho não é guarda permanente.

Traços já disponíveis: [V20.4, topologia e crescimento](https://github.com/paulosince/emergence/actions/runs/49413910031/artifacts/16818288428), [V19, integrações e disparo no limiar](https://github.com/paulosince/emergence/actions/runs/49417419775/artifacts/16819663771). Parte do T06 é demonstrada nesses recortes; falta evidência pareada do outro lado. Não usar o benchmark Rust de infraestrutura como substituto.
