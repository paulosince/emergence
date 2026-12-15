# Primeira otimização: acumulação incremental da Uint

**Regra de engenharia aprovada por Paulo:** a cada avanço algorítmico, medir novamente, antes de avançar o seguinte. Registrar ganho/perda, onde ocorre, como varia com a carga, segurança científica e limitações. Preservar as referências, inputs, fontes, versões, parâmetros e resultados brutos. Se a mudança for semântica, primeiro comparar implementações com a MESMA semântica, separadamente dos efeitos científicos da nova regra. Não usar tempos de workloads diferentes para calcular aceleração. Não declarar equivalência global.

## O que se mede

A Uint experimental já passou as verificações funcionais T05/T07–T17, mas sua eficiência não foi medida. Referência congelada: `auditoria/nucleo-local/uint.rs`, commit de código `143d97d97ab842480c756b74822c65d2b7464a30`; o arquivo não foi alterado. A bancada [uint-incremental.rs](benchmarks/uint-incremental.rs) e [workflow](../.github/workflows/benchmark-uint-incremental.yml) não são código de produção.

| Implementação | Mecanismo | Finalidade |
|---|---|---|
| Incremental | Somar lote e subtrair balde vencido; agenda BTreeMap, HashSet de identidades | Código candidato efetivo |
| TreeScan | Mesmas estruturas e API; recalcula a soma de todos os baldes não vencidos | Isolar impacto do acumulador mantendo a agenda e as validações |
| FlatScan | Vetor contíguo, recalcula soma e menor vencimento, retira expiradas; HashSet e saída consumida por balde | Contrastar alternativa de varredura com layout contíguo, incluindo custo de agenda, ver ponto de cruzamento |

TreeScan é derivado mecanicamente da fonte operacional na VM, somente substituindo o bloco de cálculo. FlatScan é oráculo independente para o contrato novo, não o motor histórico V19. A representação é a mesma dos testes da bancada: u64 instrumental, sem adotar quantum científico. Cada passo inclui validações, expiração, chegada, integração, eventual consumo/disparo, retorno e destruição dos efeitos. Todos recebem as mesmas incidências e chamadas geradas previamente pelo scheduler de bancada; resultados comparados campo a campo, inclusive identidade, instante, magnitude, expiração, consumo, fim refratário, disparo, integração, próximo vencimento e conservação. Controles de entrada inválida igualmente exigidos. O schedule não é escalonador do motor integrado.

## Protocolo

- Dois pares de VMs GitHub Actions ubuntu-24.04, mesmo binário Rust opt-level=2, mesmo núcleo lógico por execução; rodízio de ordem dos três motores em 11 lotes, invertido na segunda VM. O tempo de cada lote inclui criação/destruição da Uint e todo o processamento; não inclui geração de fixtures, verificação ou I/O. Checksum do caminho quente deve coincidir. 
- Perfis de ocupação 1/8/32/64/256/1024/4096 vivas, chegada esparsa, lotes de 16, expirações agrupadas, disparo frequente e refratário denso. Medir ocupação real e counts, não chamar duração ou taxa de densidade sem conferência. Peak antes do consumo inclui chegada e exclui expiração. 
- Medianas, percentis dos 11 lotes, extremos e ns por ativação. Separadamente, instrumento por ativação para tipos de ação (chegada, chegada+expiração, só expiração, disparo, fim de refratário sem chegada), inclui custo do cronômetro, classificação e destruição; a emissão das linhas ocorre após cada medição. Não confundir média por ativação de lote com latência física de uma incidência; p99 de poucas amostras deve ser lido com cautela.
- RSS observado no processo completo, inclusive construção comum de agenda de fixture pelo FlatScan: não mede memória exclusiva da unidade, serve como limite contextual.
- Comparação estritamente serial, uma unidade, sem GPU, armazenamento, transporte ou carga concorrente artificial. Não fecha T58/T62 nem define limite real do Sdom. Nenhuma comparação nova com Python/Node diretamente, porque a nova regra não é a antiga.
- Não presumir que varredura é sempre inferior; estruturas e verificações têm custo fixo e dependente da carga; observar as duas VM antes de tomar decisões.

Workflow submetido no commit `186e99107dd4d72c6987d692d1ffdf1622514c92`. **Status: medição executada, verificada nas duas VMs e evidências brutas preservadas. Critérios 17/70 inalterados.**


## Resultados observados

[Run 49671337963](https://github.com/paulosince/emergence/actions/runs/49671337963), jobs 152995974648/152995975281 aprovados; [resultados JSON](benchmarks/uint-incremental-resultados.json) inclui estatísticas por tipo de evento, verificação, RSS e hashes; artefatos [forward](https://github.com/paulosince/emergence/actions/runs/49671337963/artifacts/16939869078) e [reverse](https://github.com/paulosince/emergence/actions/runs/49671337963/artifacts/16939699627). Todos os 12 perfis e 153.703 ativações por VM, 253.952 incidências, 188 disparos, verificados campo a campo entre os três motores; os controles de entrada inválida passaram. Mesmas entradas, sem perdas, dupla subtração ou antecipação. Não são 153.703 eventos independentes para inferência estatística: são chamadas da trajetória determinística. Checksums dos lotes idênticos.

### Medianas (ns/ativação) e fatores de aceleração

Medianas por lote, colunas I = incremental, T = TreeScan, F = FlatScan. Ganho >1 significa que incremental é mais rápido. Sub-1 significa desvantagem. Não misturar tempos absolutos em máquinas distintas.

| Perfil | Pico | VM forward I/T/F | VM reverse I/T/F | T/I forward/reverse | F/I forward/reverse |
|---|---:|---:|---:|---:|---:|
| steady_1 | 1 | 101.79 / 100.57 / 75.70 | 149.91 / 149.10 / 112.28 | 0.99× / 0.99× | 0.74× / 0.75× |
| steady_8 | 8 | 106.43 / 110.79 / 85.15 | 153.61 / 163.92 / 131.10 | 1.04× / 1.07× | 0.80× / 0.85× |
| steady_32 | 32 | 113.36 / 157.41 / 129.44 | 175.71 / 232.39 / 186.85 | 1.39× / 1.32× | 1.14× / 1.06× |
| steady_64 | 64 | 116.86 / 223.80 / 183.54 | 177.52 / 299.07 / 265.17 | 1.92× / 1.68× | 1.57× / 1.49× |
| steady_256 | 256 | 130.99 / 642.21 / 523.69 | 198.43 / 813.21 / 701.48 | 4.90× / 4.10× | 4.00× / 3.54× |
| steady_1024 | 1024 | 156.96 / 2004.76 / 2127.49 | 227.92 / 2871.96 / 2500.97 | 12.77× / 12.60× | 13.55× / 10.97× |
| steady_4096 | 4096 | 169.24 / 6839.46 / 6810.98 | 222.39 / 15092.98 / 7905.55 | 40.41× / 67.87× | 40.24× / 35.55× |
| sparse | 1 | 56.69 / 56.96 / 47.33 | 85.37 / 85.59 / 71.78 | 1.00× / 1.00× | 0.83× / 0.84× |
| mixed_batch | 276 | 518.48 / 721.03 / 780.25 | 680.63 / 843.20 / 1054.62 | 1.39× / 1.24× | 1.50× / 1.55× |
| cluster_expiry | 4096 | 3061.68 / 3763.53 / 5783.37 | 4178.32 / 5166.56 / 7230.08 | 1.23× / 1.24× | 1.89× / 1.73× |
| frequent_fire | 135 | 639.49 / 846.36 / 679.67 | 809.83 / 1021.50 / 884.07 | 1.32× / 1.26× | 1.06× / 1.09× |
| dense_refractory | 4096 | 360.91 / 1575.73 / 3099.66 | 454.95 / 2888.57 / 3523.51 | 4.37× / 6.35× | 8.59× / 7.74× |

No perfil steady (limiar máximo instrumental, uma chegada por tick, expirando sucessivamente, sem disparos), ganho incremental aumenta com a ocupação. Na VM forward 1→4096 pico: 101,79→169,24 ns no código incremental, 100,57→6839,46 ns na mesma árvore com varredura e 75,70→6810,98 ns no vetor. Na VM reverse: 149,91→222,39 ns incremental, 149,10→15092,98 ns TreeScan e 112,28→7905,55 ns FlatScan. Não afirmar custo constante assintótico: agenda e HashSet ainda têm custos, layout e caches influenciam. Nas duas VMs o vetor vence para pico 1 e 8, incremental vence para 32–4096; cruzamento observado no intervalo 8–32, não limiar universal, dependente do workload.

### Onde o ganho muda

- Lote misto pico 276, média 254: 1,24–1,39× vs árvore, 1,50–1,55× vs vetor; custo de validar/inserir lotes e expirar varias entradas reduz o ganho relativo da soma.
- Expiração agrupada pico 4096, 8 eventos de vencimento conjunto de 4096: 1,23–1,24× vs árvore, 1,73–1,89× vs vetor no lote inteiro; só as expirações instrumentadas tiveram medianas incremental 48,3/66,8 µs, árvore 48,9/60,9 µs, vetor 59,1/87,9 µs. Na VM reverse a árvore teve menor mediana multi-expiração. Poucas amostras, não conclusão sobre percentis extremos. A otimização elimina recálculo de vivos, não elimina a necessidade de modificar 4096 incidências reais vencidas no instante. Não alterar temporalidade para esconder custo.
- Disparo frequente (179 disparos, pico 135): ganho 1,26–1,32× vs árvore e 1,06–1,09× vs vetor por lote. Na instrumentação de chegada isolada, vetor vence (401/531 ns, incremental 621/811 ns); no disparo, incremental 1,17/1,56 µs vs vetor 5,22/6,22 µs. A transferência de posse da agenda consumida evita reagrupar as contribuições que o vetor precisa devolver por balde.
- Refratário denso (9 disparos, pico 4096, média 2049,5): 4,37–6,35× vs árvore, 7,74–8,59× vs vetor. No disparo instrumentado do perfil, incremental 18,4/36,5 µs vs vetor 199,1/239,7 µs; árvore 20,8/35,4 µs. O efeito de consumo de agenda é próprio da estrutura de dados, não todo atribuído à soma incremental.
- Steady_4096, chegada e expiração concomitantes: 12.288 chamadas por VM; medianas instrumentadas I/T/F = 217/8737/8745 ns (forward), 311/18755/10389 ns (reverse). P99 I 480/711 ns, T 12365/28785 ns, F 11985/18645 ns; essas amostras instrumentadas incluem timer e classificação e não são os mesmos números do lote nem latência de ponta a ponta.
- RSS do processo completo (inclui fixture construído pelo oráculo): variações pequenas entre motores, não demonstra vantagem de memória da estrutura. Para steady_4096: 8500/8464/8484 KiB (I/T/F forward), 8340/8360/8364 KiB (reverse).

### Decisão de engenharia

A primeira otimização demonstrou efeito dependente da ocupação e tipo de evento, não superioridade universal. Fortemente favorável ao perfil com muitas contribuições vivas e pequena alteração por ativação; custo real permanece em expirações simultâneas e descarte/consumo de muitas incidências. Manter a implementação incremental candidata como referência para próximos avanços sem introduzir autonomamente uma árvore adaptativa, threshold heurístico de troca, ou mudança científica. Se baixa ocupação predominar no motor representativo, investigar estrutura local compacta, mantendo contrato (inclusive identidade, prazo, validação e ordenação de observação); medir antes/depois. O cruzamento não é uma regra científica. Nunca comparar os ns do cálculo isolado histórico com estes ns/ativação completa.

**17/70 inalterados.** O ganho foi observado sob uma unidade serial, fixtures exatos e escala instrumental; sem estimativa de redução da campanha inteira ou aprovação T58. Preservação dos ZIPs submetida em `a1699d5cee284da68feb0ba13dac86113a6f6a8b`. C não iniciado; não houve mudanças nos motores, somente bancada, documentação e evidência.

[Preservação concluída](https://github.com/paulosince/emergence/actions/runs/49671595221), job 152996889504 sucesso, commit `e84075d16ccb25be6d898094e2980c4755a5ead2`: [ZIPs brutos e manifest](evidencias/2026-12-15-uint-incremental), SHA-256 manifest `1bd365742f11f7bcba4054c5e6c9b4559e43e70cb2b70df0d017d8f550f45685`, hashes conferidos contra serviço e novamente após push.
