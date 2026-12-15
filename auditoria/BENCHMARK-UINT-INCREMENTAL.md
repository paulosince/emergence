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

Workflow submetido no commit `186e99107dd4d72c6987d692d1ffdf1622514c92`. **Status: aguardando execução e resultados. Critérios 17/70 inalterados.**
