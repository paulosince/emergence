# EMERGENCE — benchmark pré-alteração do algoritmo (15/12/2026)

**Objetivo:** separar ganho/perda da substituição de stack e de representações internas do ganho/perda de uma mudança algorítmica. Não se presume ganho por adoção de Rust. A pedido de Paulo, preservar esta linha de base antes de avançar o algoritmo. Nenhum motor publicado foi alterado; o componente Uint local experimental B (já testado separadamente) não participa deste benchmark.

## Comparações e limites

| Par | A | B | Propriedade controlada | Limite |
|---|---|---|---|---|
| V19 — integração | Núcleo de soma histórica extraído literalmente de simular, Numba JIT, endereçamento adaptado ao fixture | Mesmo cálculo, ordem, Float64, janelas, Rust serial | Bits de TODAS as somas; entradas de 1/8/32/64 entradas do anel; ativas, mistura e expiradas | Não mede transporte, regra B, regulação, disparos, heap nem driver Python. O anel histórico tem 64 posições; não extrapolar além de seu limite. |
| V20.4 — crescimento | etapasCpro do Node congelado | Portagem serial do T04, sem mudar procura, fila, círculos, ocupação ou auditoria | Traço completo antes de cronometrar: instantes, coordenadas, proprietários, predecessores, recusas, penetração e passagem | Não compara todo o organismo nem a campanha de 29h; representações de contêineres e alocadores diferem. A auditoria retrospectiva é instrumentação histórica, distinta do crescimento operacional. |

V19 congelada: `2d488e6478a493afd886cb52baa99dda61c6a4f5`; V20.4 congelada: `0e512180f461338ddb34a011b6e8dcf569d90e6e`. Workflow submetido: [49669360261](https://github.com/paulosince/emergence/actions/runs/49669360261), commit `4882d94055059377cb05c54e556fff070fb5ce9c`.

## Método e resultados a recolher

- Dois pares de VMs por recorte, execução serial no mesmo núcleo lógico permitido em cada par, ordem invertida (A→B e B→A). Não comparar tempos absolutos de VMs diferentes como se fossem uma única medição. Sem carga sintética concorrente; isso NÃO é T58a/T58b.
- Rust `-C opt-level=2` (mesma configuração da portagem T04, sem fast-math, sem paralelismo); Node 22; Python 3.12.11/Numba 0.65.1. Registrar versões efetivas, CPU, OS, compilador, afinidade e dependências.
- 11 lotes cronometrados por caso após aquecimento; mesma quantidade de trabalho por lote em cada par. Mediana, mínimo, máximo e p90 dos lotes; não são percentis de latência de uma incidência individual. Primeira chamada Numba inclui JIT e primeira execução. Compilação Rust separada, RSS e tempos do processo incluindo partida observados separadamente (não comparar RSS como tamanho exato do estado científico).
- Scan: 4096 linhas por perfil x 4 tamanhos x 3 distribuições; 49.152 somas verificadas, 128 repetições por lote, sem I/O no intervalo medido. Somente a soma observada, não toda a Uint histórica. Um conjunto de arrays contíguos por linguagem, com saída prealocada. Numba compila o lote; overhead de chamada por lote incluído. 
- Crescimento: 14 fixtures de referência, 4 densidades sintéticas adicionais, nenhum caso divergente será cronometrado. 8 perfis selecionados para tempo (passagem, bloqueio, competição, obstáculo, densidades 4–32); repetição e resumo visível, dados de todos os casos no artefato. Excluída serialização do traço, medição de fases operacional/auditoria, checksum de contadores e checagem bit a bit independente. Os dois motores usam layouts e contêineres nativos diferentes; as alocações são parte do que desejamos observar, não escondê-las.
- Registrar amostras individuais, diferenças, limites e razões de exclusão; nada de tolerância posterior para fazer resultados coincidir. Evitar transformar um quociente de microbenchmark em promessa do motor inteiro.

## Próxima comparação, somente após leitura da linha de base

Para isolar um ganho algorítmico, usar Rust vs Rust, mesma semântica, mesmo input, mesmas saídas (por exemplo, varredura sob o contrato novo vs acumulador incremental e agenda local, evitando confundir a mudança de regra de integração com a mudança de estrutura de dados). Manter as referências separadas. Medir escala, latência, throughput, memória, concorrência e horizonte causal depois, com motor representativo. Não avançar C pela simples conclusão deste benchmark. 

**Status:** submetido, resultados pendentes. Critérios do plano permanecem 17/70; nenhum T58 aprovado.
