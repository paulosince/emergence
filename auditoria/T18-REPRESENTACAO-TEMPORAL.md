# T18 — representação temporal: largura, resolução e tempo de execução

## Proveniência e escopo

Paulo: eventos precisam ser distinguidos no tempo; a física limita sua influência; processamento local, sem comunicação instantânea à distância; testar hardware em repouso e sob carga antes de declarar tempo real. Não impor quantum pela resolução de relógio de parede. A autoria de tais premissas é de Paulo; a representação numérica abaixo é uma proposta de engenharia, não uma hipótese neurobiológica nova.

**Intervenção T18:** caracterizar candidatos discretos ns/ps/fs/as, cada um com u64 e u128, sem decidir resolução nem horizonte oficial. O relógio simulado não é relógio monotônico do hardware. A capacidade de representar um instante não demonstra capacidade de processá-lo em tempo real. Simultaneidade, arredondamento e conversão física pertencem também a T19/T23; nenhuma decisão de velocidade física, atraso, janela, magnitude ou estado foi alterada.

### Implementação exata

- Fonte operacional preservada, `auditoria/nucleo-local/uint.rs`. No diretório temporário da bancada no Actions, copiar código intacto para u64 e derivar uma segunda fonte trocando literalmente **só** `pub type Tick = u64;` por `pub type Tick = u128;`. A alteração se propaga a campos temporais da Arrival/Config/Effect/Uint e à chave da agenda. Magnitude, ID, lógica incremental, propriedade local, validações, consumo e limiar permanecem os mesmos. Não implantar a variante 128.
- Em cada largura, escolher fator de representação (ticks por ns) 1, 1000, 1.000.000 ou 1.000.000.000. Converter parâmetros e carimbos exatos por multiplicação inteira verificada, antes do cronômetro. A fixture em ns é comum e representável nas quatro escalas; comparar estados e efeitos após normalizar carimbos e durações para a coordenada de entrada, exigindo resto zero. Não confundir equivalência de uma entrada alinhada com equivalência de quantização de instantes arbitrários.
- Provar adjacência de um tick perto do limite superior, expirações distintas, recusa de negativo, soma de atraso e refratariedade com overflow sem alterar estado, rejeição de duração zero, chegada/disparo/vencimento válido exatamente em MAX. Não wrap/saturação silenciosa. Testes de negativos na fronteira de tipo (conversão e parsing), não de entrada sensorial ainda inexistente.
- Capacidade: `MAX / ticks_por_segundo`, resto exato em ticks; verificar se durações de 1 s, 1 min, 1 h, 24 h, 29 h, 365 d e 100×365 d cabem. 29 h aqui é **horizonte simulado hipotético**, não os 29 h de processamento da V19. Horizonte até MAX idealizado a partir de zero: para executar um evento com duração/refratariedade, ainda precisa sobrar capacidade para o respectivo futuro. Não exigir nenhum desses horizontes como duração científica oficial.
- Custo: mesma Uint, 5 cargas (ocupação 1/64/4096, disparo frequente, vencimento agrupado), 8 representações; 2 VMs com ordem invertida, rodízio das 8 variantes em 11 lotes, compilação opt-level 2, afinidade com um core por par. Cronometrar criação, processamento serial de todas as ativações, retorno e destruição; excluir geração e conversão de entrada, logging/validação externa. Comparar efeitos completos em execução separada, conservação contábil e checksums; medir tamanho estático de Tick e Arrival (não RSS ou tamanho total do estado). Mesma semântica e fonte, exceto largura temporal; diferentes valores de chave podem afetar custo e não se pode atribuir diferença exclusivamente às instruções de aritmética.
- Fonte: [bancada](benchmarks/t18-tempo.rs); [workflow](../.github/workflows/testes-t18-tempo.yml) commit `074a65c503844d9f3279011e6ed896ea8626856b`. Registro e preservação da evidência antes de prosseguir T19.

**Status:** rodada pareada e controle de épocas longas concluídos; evidência verificada e preservada. 18/70; seleção definitiva pendente.


## Rodada pareada observada

[Run 49675834208](https://github.com/paulosince/emergence/actions/runs/49675834208), jobs 153011854500 e 153011855085 aprovados. [JSON, incluindo todas as variantes, percentis dos lotes, extremos, fronteiras e hashes](benchmarks/t18-resultados.json). Cada execução: cinco perfis, 33.355 ativações, 90.112 incidências e 179 disparos no traço; oito representações confrontadas campo a campo com normalização exata, conservação e checksums iguais. Oito representações não significam oito fenômenos independentes. 
- BORDAS: u64 e u128 passaram as mesmas verificações no MAX de cada largura. Tamanho observado Tick 8→16 bytes; Arrival 56→80 bytes (+24 bytes, ~42,86%; inclui alinhamento, não é medição de RAM total da unidade).
- HORIZONTE desde zero em u64, com MAX representável: ns = 18446744073,709551615 segundos (584,94 anos de 365 dias); ps = 18446744,073709551615 segundos (~213,50 d); fs = 18446,744073709551615 segundos (~5,12 h); as = 18,446744073709551615 segundos. u128 mesmo em as: 340282366920938463463,374607431768211455 s (~10,79 trilhões de anos de 365 dias). Não significa que um Sdom tenha essa duração, nem que o hardware suporte essa frequência.
- Testes de cabimento: u64 ns comporta até o último horizonte hipotético 100×365d; ps comporta 29h e 24h, não 365d; fs comporta 1h mas não 24h; as comporta 1 s, não 1 min. u128 comporta todos os horizontes testados, em todas as escalas. Atraso e refratariedade positivos precisam ainda caber no horizonte restante. 

### Desempenho (medianas de ns por ativação, extremos de escala; ps/fs no JSON)

| Perfil | VM 1 u64 ns | VM 1 u128 ns | VM 1 u64 as | VM 1 u128 as | VM 2 u64 ns | VM 2 u128 ns | VM 2 u64 as | VM 2 u128 as |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| steady_1 | 111.60 | 105.31 | 111.85 | 104.87 | 159.87 | 155.30 | 159.60 | 155.15 |
| steady_64 | 125.41 | 124.45 | 124.87 | 123.91 | 190.34 | 182.68 | 188.67 | 182.61 |
| steady_4096 | 139.44 | 135.57 | 139.73 | 134.34 | 183.22 | 185.48 | 182.61 | 184.68 |
| frequent_fire | 687.96 | 753.32 | 685.79 | 756.45 | 880.41 | 892.71 | 877.38 | 891.59 |
| cluster_expiry | 2961.02 | 3127.07 | 2966.72 | 3101.72 | 4014.69 | 4231.16 | 4007.10 | 4206.68 |

Comparando ns e as **dentro de cada largura e mesma VM**, as medianas mudam muito pouco; não confundir escala numérica pré-convertida com custo de conversão física T19. Comparando larguras com ns, u128 tem menor mediana em ocupação 1/64 nas duas VMs, em 4096 menor na primeira e ligeiramente maior na segunda; aumento no perfil com disparos de 9,50%/1,40%, e expiração agrupada de 5,61%/5,39%. Não atribuir os desvios exclusivamente ao hardware ou tipo aritmético: alinhamento, agenda, alocação e cache também mudam.

Limite: a rodada inicial tem época em 1 s; até mesmo u128 as ainda guarda valores representáveis em u64 na trajetória. A fronteira MAX verifica a palavra alta não nula, mas não o custo prolongado nesse regime. Por isso, controle adicional submetido, commit `56f841f7fd93c4b01c6bf8fb4f313ca92cb8e7f1`: repetir mesmos eventos deslocados integralmente para 29h e 100×365d de época simulada, confrontar normalizados e shift completo, executar u64 ns, u128 ns e u128 as na mesma VM sem mudar a fonte de Uint. A simulação é deslocada artificialmente; não é execução durante 100 anos. Preservação dos dois ZIPs simultânea. T18 ainda em análise.


## Controle adicional e preservação durável

[Run 49676180103](https://github.com/paulosince/emergence/actions/runs/49676180103), job 153013055372 concluído com sucesso. Para três perfis (64, 4096, disparos frequentes) repetimos 24.642 ativações em cada época (1s, 29h, 100×365d), confirmando o deslocamento exato de todos os instantes, durações inalteradas e identidade/efeitos invariantes. u128 as tem palavra superior não nula em 29h e 100y, comprovado pela comparação com u64::MAX. Configurações u64 ns, u128 ns e u128 as comparadas levando o traço inteiro para a época correspondente. Median de 11 lotes, ns/ativação, uma VM, ordem em rodízio.

| Perfil | u128 as 1s | u128 as 29h | u128 as 100y | u64 ns 100y |
|---|---:|---:|---:|---:|
| steady_64 | 114.60 | 114.27 | 113.82 | 110.12 |
| steady_4096 | 136.89 | 137.00 | 136.80 | 130.34 |
| frequent_fire | 720.42 | 717.12 | 717.75 | 644.11 |

Não observada deterioração sistemática por deslocar timestamps as para além de u64 nessa VM. Isso não substitui uma execução de longa duração, nem valida resolução física em as. u128 pode representar horizontes muito longos, mas custa 24 bytes a mais por Arrival no layout observado; diferença de tempo depende do perfil. **Não há seleção oficial de u64/u128, ns/ps/fs/as, nem mudança do código de produção:** a decisão depende de T19 (conversões positivas), T20 (erro/limiar), T21–T23 (geometria/compilador/resolução/convergência) e requisitos de horizonte e memória. Evitar quantização artificial para fazer tempo real; qualquer atraso físico positivo requer representação e política de aproximação explícita.

[ZIPs, manifest e controle de épocas longas](evidencias/2026-12-15-t18) preservados no commit `198ed0494909e5afd8bc73e6928665e92d4f7c17`. Manifest SHA256 `b0bd3fd7fdbf18a5b2d7dae649ec014b6768139e1df2769b23ac6cd882b22538`; digests conferidos após push. T18 concluído no escopo de caracterização previsto, **18/70**; resolução e horizonte definitivos pendentes. Próximo T19, apenas após explicar o contrato dimensional e a política de quantização.
