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

**Status:** primeira rodada executada e verificada; diagnóstico e preservação em andamento. Critérios do plano permanecem 17/70; nenhum T58 aprovado.


## Resultado observado — primeira rodada

Quatro jobs aprovados no Actions, dois por recorte, em pares com ordem invertida. [JSON de resultados e recursos](benchmark-portagem/resultados-pareados.json) preserva medianas, extremos, p90, fases, hashes e IDs dos ZIPs. Não juntar valores absolutos de VMs distintas. 

### Crescimento — Node / Rust, medianas em ms por caso

| Caso | Node primeiro | Rust primeiro | Aceleração Node/Rust |
|---|---:|---:|---:|
| passagem_0 | 1.464 / 0.044 | 1.147 / 0.042 | 33.273× / 27.31× |
| bloqueio_0 | 1.634 / 0.045 | 1.567 / 0.042 | 36.311× / 37.31× |
| competicao_0 | 1.554 / 0.043 | 1.674 / 0.041 | 36.14× / 40.829× |
| sem_avanco_20_0 | 2.248 / 0.286 | 2.122 / 0.268 | 7.86× / 7.918× |
| densidade_4 | 1.931 / 0.097 | 1.87 / 0.087 | 19.907× / 21.494× |
| densidade_8 | 2.395 / 0.214 | 2.195 / 0.197 | 11.192× / 11.142× |
| densidade_16 | 4.647 / 0.542 | 2.916 / 0.501 | 8.574× / 5.82× |
| densidade_32 | 7.074 / 1.211 | 6.783 / 1.13 | 5.841× / 6.003× |

As 18 fixtures têm traços idênticos nas duas VMs (3212 linhas por execução: 856 + 160 + 316 + 628 + 1252). Oito foram cronometradas. Identidade científica neste recorte, não equivalência global. A vantagem cai com densidade, de aproximadamente 20–21× em quatro Upros para ~6× em 32. Exemplo: 32 Upros, crescimento operacional Node 3,729 vs Rust 0,594 ms (VM1) e 4,529 vs 0,554 ms (VM2); auditoria Node 2,085 vs Rust 0,604 ms (VM1) e 2,072 vs 0,561 ms (VM2). Medianas de fases não necessariamente somam a mediana total. No caso de obstáculo sem avanço, crescimento ocupa quase todo o tempo. P90 de médias por lote em 32 Upros: Node 8,682/7,980 ms; Rust 1,227/1,144 ms. RSS de processo (não estado isolado): Node 143996–185000 KiB, Rust 2764–3304 KiB. 

A implementação Node `Pontos` reserva blocos com 65.536 posições (4 Float64 e 2 Uint32 por posição, 2.621.440 bytes de capacidade por bloco); a Rust usa Vec de Point. Estoque realmente usado nas fixtures é menor; diferença de alocação é uma hipótese concreta para o custo fixo, não uma decomposição quantitativa comprovada. Node usa JIT/GC e Rust usa alocação/desalocação nativa; não atribuir toda diferença à GC sem perfil. As grades também usam contêineres nativos distintos. As mudanças de estrutura de dados observadas no porte não equivalem a uma troca isolada exclusivamente da linguagem.

### Integração — Numba / Rust, medianas em ns por soma

| Perfil | Entradas | Numba primeiro | Rust primeiro | Aceleração Numba/Rust |
|---|---:|---:|---:|---:|
| ativas | 1 | 1.287 / 1.213 | 3.481 / 3.408 | 1.061× / 1.021× |
| ativas | 8 | 4.752 / 7.86 | 11.602 / 18.381 | 0.605× / 0.631× |
| ativas | 32 | 18.569 / 30.909 | 31.283 / 54.969 | 0.601× / 0.569× |
| ativas | 64 | 34.157 / 60.765 | 56.341 / 101.175 | 0.562× / 0.557× |
| mistas | 1 | 1.587 / 1.189 | 3.352 / 3.235 | 1.335× / 1.036× |
| mistas | 8 | 4.929 / 7.286 | 11.223 / 17.126 | 0.677× / 0.655× |
| mistas | 32 | 17.496 / 30.57 | 30.381 / 53.786 | 0.572× / 0.565× |
| mistas | 64 | 33.125 / 55.656 | 54.932 / 107.171 | 0.595× / 0.513× |
| expiradas | 1 | 1.01 / 0.865 | 2.299 / 2.153 | 1.168× / 1.068× |
| expiradas | 8 | 3.056 / 3.912 | 7.848 / 9.652 | 0.781× / 0.813× |
| expiradas | 32 | 12.597 / 16.565 | 31.061 / 38.181 | 0.76× / 0.814× |
| expiradas | 64 | 24.383 / 28.664 | 42.915 / 61.88 | 0.851× / 0.694× |

Quociente abaixo de 1 significa Rust mais lento. Nos perfis de 8/32/64, Numba vence nos dois pares. Nas somas ativas de 64 entradas, Numba é ~1,78–1,80× mais rápido. Com apenas uma entrada Rust vence em ambos os pares. 49.152 somas bit a bit por VM; nenhuma divergência. Primeira chamada Numba 375,3/419,4 ms (compilação JIT + uma execução); compilação Rust 0,80/1,44 s fora do runtime. RSS processo completo Numba 233536/235212 KiB, Rust 10388/10256 KiB. Diferenças absolutas entre VMs ilustram por que pareamento importa. Numba já é código de máquina LLVM no laço quente; o Rust não ganha por compilação simplesmente existir. Ainda não demonstrado se a diferença vem de checks de índices, unrolling, target CPU ou outros detalhes de codegen.

### Diagnóstico de engenharia a seguir

[Workflow diagnóstico](https://github.com/paulosince/emergence/actions/runs/49669783167) varia somente flags de compilação Rust (opt2, opt3, opt3 native), verifica exatidão após cada build, registra LLVM IR, e testa aquecimento prolongado do Node além de rastreio de GC/deopt em execução separada. O algoritmo de referência e a versão Rust congelada permanecem os mesmos. Os dados brutos da rodada inicial estão sendo preservados em ZIP verificado na branch. **Não avançar o algoritmo até registrar as observações.**
