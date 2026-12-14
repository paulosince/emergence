# EMERGENCE — Caracterização temporal em Rust (14/12/2026)

**Escopo:** benchmark de infraestrutura, não experimento científico do EMERGENCE. Nenhuma regra constitutiva, versão, resultado científico ou publicação foi modificada.

- Execução: https://github.com/paulosince/emergence/actions/runs/49318089018
- Código e workflow: commit `626c00df0afe44a42c43d82073b72ea50f1ba045`.
- Runner: `ubuntu-24.04`, mesma etiqueta do workflow V20.4; as três instâncias observadas reportaram Intel Xeon 6975P-C, 4 CPUs lógicas, 15.701 MiB de RAM, Rust 1.100.1 (20ddd0171).
- Três jobs independentes, benchmark fixado na primeira CPU permitida. Fases: sem carga induzida; um processo de carga por CPU permitida, incluindo a CPU do benchmark; após cessar a carga. O benchmark de prazos usa espera ativa, portanto sua CPU já fica ocupada na linha de base. A utilização agregada observada por /proc/stat foi 25–27% na linha de base e 100% na contenção. Não constitui garantia de isolamento de host ou de tempo real estrito.
- CLOCK: 100.000 diferenças sucessivas de Instant::now, por fase e runner. Menor diferença observada não é resolução física intrínseca do oscilador.
- DEADLINE: operação mínima, prazo absoluto a cada período, falha por conclusão no ou após o prazo do evento seguinte. Amostras finitas; zero falhas não comprova garantia. A ordem das escalas está fixa; não extrapolar a carga real do motor.
- LOGICAL: 500.000 eventos, janela de fila sintética de 1.024, mesmo intervalo nominal de 0,5 s em todas as representações u64, três repetições por fase e runner, ordem de unidades alternada. A fila é referência diagnóstica, não arquitetura proposta. Confere ordem e timestamp esperado em todos os eventos. O trace usa eventos separados por 1 µs e pares deliberadamente simultâneos; NÃO demonstra a preservação de distinções de 1 as pela geometria/transdução real.

## Resultados: relógio

| Fase | Menor intervalo positivo (ns) | Mediana por VM (ns) | P99 por VM (ns) | Maior intervalo observado (ns) |
|---|---:|---:|---:|---:|
| baseline_before | 24–24 | 26–27 | 28–28 | 16128 |
| contended | 24–29 | 37–37 | 40–40 | 3024514 |
| baseline_after | 23–24 | 26–27 | 28–29 | 16993 |

## Resultados: prazos de execução física

| Período (ns) | Antes: falhas/total | Contenção: falhas/total | Depois: falhas/total |
|---:|---:|---:|---:|
| 10 | 300000/300000 | 300000/300000 | 300000/300000 |
| 50 | 295833/300000 | 299999/300000 | 297608/300000 |
| 100 | 6938/300000 | 258062/300000 | 7101/300000 |
| 500 | 3452/300000 | 176467/300000 | 2839/300000 |
| 1000 | 2930/300000 | 165395/300000 | 2484/300000 |
| 5000 | 476/90000 | 45862/90000 | 211/90000 |
| 10000 | 9/45000 | 22686/45000 | 3/45000 |
| 100000 | 0/4500 | 2225/4500 | 0/4500 |
| 1000000 | 0/450 | 154/450 | 0/450 |
| 2000000 | 0/225 | 75/225 | 0/225 |
| 5000000 | 0/90 | 0/90 | 0/90 |
| 10000000 | 0/60 | 0/60 | 0/60 |
| 20000000 | 0/60 | 0/60 | 0/60 |
| 50000000 | 0/60 | 0/60 | 0/60 |

Menor período testado sem falhas nas 3 VMs: 100 µs em ambas as linhas de base (9.000 eventos total); 5 ms sob contenção (90 eventos). Esses valores não são limites garantidos, nem devem determinar a resolução do relógio simulado.

## Resultados: custo da unidade temporal

Medianas de 9 ensaios por fase e unidade; cada ensaio contém 500.000 eventos, total de 108 ensaios / 54 milhões de eventos.

| Unidade | Antes (ms) | Contenção (ms) | Depois (ms) |
|---|---:|---:|---:|
| ns | 14.455 | 48.712 | 14.579 |
| ps | 14.429 | 48.709 | 14.522 |
| fs | 14.444 | 48.508 | 14.489 |
| as | 14.434 | 48.640 | 14.443 |

Checksum de ordem idêntico em todos os 108 ensaios: `16560454993542630605`. Todos os asserts de ordem e timestamp esperado passaram. Não é equivalência de implementação científica.

| Unidade vs ns | Razão mediana pareada antes | Contenção | Depois |
|---|---:|---:|---:|
| ps | 1.000962 | 0.997858 | 1.001620 |
| fs | 0.999581 | 0.997095 | 0.999526 |
| as | 0.998313 | 0.999214 | 1.000573 |

Não se observou penalidade sistemática de representar a mesma sequência com uma unidade mais fina dentro de u64. Variações pareadas individuais e incerteza estão nos registros brutos. O custo de maior resolução se alterar o número de eventos, os cálculos físicos, acumulação de erro ou necessidade de um tipo mais largo permanece aberto. O teste não estabelece equivalência entre diferentes discretizações do fenômeno.

**Próximo ensaio:** carga representativa do motor, com trace fixo, distinções sub-resolução, conversões distância/velocidade, conflitos causais, densidade espacial e carga concorrente variada; discriminar o fator de tempo real do cumprimento de deadlines físicos. Não definir quantum científico com base exclusiva no jitter do escalonador.

## Registros brutos preservados

Cada bloco preserva os registros de máquina e os resultados de stdout com identificação da réplica. Os logs integrais e artefatos estão vinculados à execução.

### Réplica 1 — job 151753488048

```text
Version: 20261111.635
Image: ubuntu-24.04
Version: 20261129.29.1
RUNNER_OS=Linux RUNNER_ARCH=X64
CPU(s):                                  4
Model name:                              Intel(R) Xeon(R) 6975P-C
NUMA node0 CPU(s):                       0-3
Mem:           15701        1104       13467          43        1456       14596
rustc 1.100.1 (20ddd0171 2026-11-25)
release: 1.100.1
META,cpus=[0, 1, 2, 3],benchmark_cpu=0
META,/proc/sys/kernel/sched_rt_runtime_us=950000
CPUSTAT,baseline_before_start,cpu,1307,0,750,21635,8613,0,7,25,0,0
CPUSTAT,baseline_before_start,cpu0,233,0,177,5705,1959,0,6,9,0,0
CPUSTAT,baseline_before_start,cpu1,310,0,219,5478,2075,0,0,8,0,0
CPUSTAT,baseline_before_start,cpu2,414,0,177,5481,1991,0,0,1,0,0
CPUSTAT,baseline_before_start,cpu3,348,0,176,4969,2586,0,0,6,0,0
CLOCK,baseline_before,n=100000,min_positive_ns=24,p50_ns=27,p99_ns=28,max_ns=15241,zeros=0
DEADLINE,baseline_before,period_ns=10,n=100000,miss=100000,p50_ns=2117551,p99_ns=4171030,p999_ns=4214016,max_ns=4218120
DEADLINE,baseline_before,period_ns=50,n=100000,miss=100000,p50_ns=67944,p99_ns=108798,p999_ns=109655,max_ns=109746
DEADLINE,baseline_before,period_ns=100,n=100000,miss=2671,p50_ns=41,p99_ns=5045,p999_ns=9161,max_ns=10764
DEADLINE,baseline_before,period_ns=500,n=100000,miss=1191,p50_ns=43,p99_ns=1374,p999_ns=7939,max_ns=36223
DEADLINE,baseline_before,period_ns=1000,n=100000,miss=965,p50_ns=48,p99_ns=827,p999_ns=6734,max_ns=13298
DEADLINE,baseline_before,period_ns=5000,n=30000,miss=181,p50_ns=48,p99_ns=2233,p999_ns=9242,max_ns=120953
DEADLINE,baseline_before,period_ns=10000,n=15000,miss=8,p50_ns=48,p99_ns=67,p999_ns=4064,max_ns=74538
DEADLINE,baseline_before,period_ns=100000,n=1500,miss=0,p50_ns=51,p99_ns=74,p999_ns=1172,max_ns=2264
DEADLINE,baseline_before,period_ns=1000000,n=150,miss=0,p50_ns=54,p99_ns=71,p999_ns=71,max_ns=73
DEADLINE,baseline_before,period_ns=2000000,n=75,miss=0,p50_ns=57,p99_ns=72,p999_ns=72,max_ns=79
DEADLINE,baseline_before,period_ns=5000000,n=30,miss=0,p50_ns=54,p99_ns=72,p999_ns=72,max_ns=74
DEADLINE,baseline_before,period_ns=10000000,n=20,miss=0,p50_ns=63,p99_ns=76,p999_ns=76,max_ns=78
DEADLINE,baseline_before,period_ns=20000000,n=20,miss=0,p50_ns=56,p99_ns=76,p999_ns=76,max_ns=79
DEADLINE,baseline_before,period_ns=50000000,n=20,miss=0,p50_ns=58,p99_ns=76,p999_ns=76,max_ns=79
LOGICAL,baseline_before,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14841618,events_per_s=33689049,rt_factor=0.029683,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14921637,events_per_s=33508388,rt_factor=0.029843,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14870105,events_per_s=33624510,rt_factor=0.029740,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14770304,events_per_s=33851707,rt_factor=0.029541,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14801017,events_per_s=33781462,rt_factor=0.029602,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14696502,events_per_s=34021701,rt_factor=0.029393,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14851734,events_per_s=33666103,rt_factor=0.029703,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14827439,events_per_s=33721265,rt_factor=0.029655,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14801523,events_per_s=33780308,rt_factor=0.029603,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14783008,events_per_s=33822616,rt_factor=0.029566,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14887616,events_per_s=33584961,rt_factor=0.029775,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14755931,events_per_s=33884680,rt_factor=0.029512,digest=16560454993542630605
CPUSTAT,baseline_before_end,cpu,1596,0,752,22456,8613,0,7,25,0,0
CPUSTAT,baseline_before_end,cpu0,511,0,177,5705,1959,0,6,9,0,0
CPUSTAT,baseline_before_end,cpu1,313,0,219,5752,2075,0,0,8,0,0
CPUSTAT,baseline_before_end,cpu2,416,0,178,5757,1991,0,0,1,0,0
CPUSTAT,baseline_before_end,cpu3,355,0,176,5240,2586,0,0,6,0,0
META,load_workers=4
CPUSTAT,contended_start,cpu,1676,0,752,22456,8613,0,7,25,0,0
CPUSTAT,contended_start,cpu0,531,0,177,5705,1959,0,6,9,0,0
CPUSTAT,contended_start,cpu1,333,0,219,5752,2075,0,0,8,0,0
CPUSTAT,contended_start,cpu2,436,0,178,5757,1991,0,0,1,0,0
CPUSTAT,contended_start,cpu3,375,0,176,5240,2586,0,0,6,0,0
CLOCK,contended,n=100000,min_positive_ns=24,p50_ns=37,p99_ns=40,max_ns=3024514,zeros=0
DEADLINE,contended,period_ns=10,n=100000,miss=100000,p50_ns=6082481,p99_ns=15105215,p999_ns=15158641,max_ns=15164425
DEADLINE,contended,period_ns=50,n=100000,miss=100000,p50_ns=3949906,p99_ns=7872445,p999_ns=7888572,max_ns=7890354
DEADLINE,contended,period_ns=100,n=100000,miss=89965,p50_ns=2898916,p99_ns=6315240,p999_ns=6343501,max_ns=6346626
DEADLINE,contended,period_ns=500,n=100000,miss=60209,p50_ns=525990,p99_ns=2965756,p999_ns=3008912,max_ns=3019947
DEADLINE,contended,period_ns=1000,n=100000,miss=55400,p50_ns=273794,p99_ns=2959197,p999_ns=3008091,max_ns=3016047
DEADLINE,contended,period_ns=5000,n=30000,miss=15277,p50_ns=51173,p99_ns=2952217,p999_ns=3003352,max_ns=3011951
DEADLINE,contended,period_ns=10000,n=15000,miss=7560,p50_ns=36083,p99_ns=2949870,p999_ns=3005785,max_ns=3009434
DEADLINE,contended,period_ns=100000,n=1500,miss=750,p50_ns=37166,p99_ns=3005021,p999_ns=3008708,max_ns=3010029
DEADLINE,contended,period_ns=1000000,n=150,miss=51,p50_ns=2379,p99_ns=2999524,p999_ns=2999744,max_ns=3001612
DEADLINE,contended,period_ns=2000000,n=75,miss=25,p50_ns=944740,p99_ns=2946666,p999_ns=2946666,max_ns=2946798
DEADLINE,contended,period_ns=5000000,n=30,miss=0,p50_ns=83,p99_ns=2973156,p999_ns=2973156,max_ns=2973671
DEADLINE,contended,period_ns=10000000,n=20,miss=0,p50_ns=89,p99_ns=2910482,p999_ns=2910482,max_ns=2912408
DEADLINE,contended,period_ns=20000000,n=20,miss=0,p50_ns=86,p99_ns=2836308,p999_ns=2836308,max_ns=2836849
DEADLINE,contended,period_ns=50000000,n=20,miss=0,p50_ns=976993,p99_ns=2977917,p999_ns=2977917,max_ns=2985560
LOGICAL,contended,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48830147,events_per_s=10239576,rt_factor=0.097660,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48921157,events_per_s=10220527,rt_factor=0.097842,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48743768,events_per_s=10257722,rt_factor=0.097488,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48698205,events_per_s=10267319,rt_factor=0.097396,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48718608,events_per_s=10263019,rt_factor=0.097437,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=46883495,events_per_s=10664734,rt_factor=0.093767,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48780756,events_per_s=10249944,rt_factor=0.097562,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48881722,events_per_s=10228772,rt_factor=0.097763,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=44263517,events_per_s=11295984,rt_factor=0.088527,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48876702,events_per_s=10229823,rt_factor=0.097753,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48813711,events_per_s=10243024,rt_factor=0.097627,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48709137,events_per_s=10265015,rt_factor=0.097418,digest=16560454993542630605
CPUSTAT,contended_end,cpu,2976,0,753,22456,8613,0,7,26,0,0
CPUSTAT,contended_end,cpu0,856,0,177,5705,1959,0,6,9,0,0
CPUSTAT,contended_end,cpu1,658,0,219,5752,2075,0,0,8,0,0
CPUSTAT,contended_end,cpu2,761,0,178,5757,1991,0,0,1,0,0
CPUSTAT,contended_end,cpu3,699,0,177,5240,2586,0,0,6,0,0
CPUSTAT,baseline_after_start,cpu,2976,0,753,22536,8613,0,7,26,0,0
CPUSTAT,baseline_after_start,cpu0,856,0,177,5725,1959,0,6,9,0,0
CPUSTAT,baseline_after_start,cpu1,658,0,219,5772,2075,0,0,8,0,0
CPUSTAT,baseline_after_start,cpu2,761,0,178,5777,1991,0,0,1,0,0
CPUSTAT,baseline_after_start,cpu3,699,0,177,5260,2586,0,0,6,0,0
CLOCK,baseline_after,n=100000,min_positive_ns=24,p50_ns=26,p99_ns=28,max_ns=16993,zeros=0
DEADLINE,baseline_after,period_ns=10,n=100000,miss=100000,p50_ns=2103802,p99_ns=4202266,p999_ns=4238899,max_ns=4242896
DEADLINE,baseline_after,period_ns=50,n=100000,miss=97716,p50_ns=38490,p99_ns=66376,p999_ns=68444,max_ns=68447
DEADLINE,baseline_after,period_ns=100,n=100000,miss=2570,p50_ns=40,p99_ns=3602,p999_ns=7103,max_ns=8623
DEADLINE,baseline_after,period_ns=500,n=100000,miss=1049,p50_ns=43,p99_ns=690,p999_ns=6819,max_ns=12913
DEADLINE,baseline_after,period_ns=1000,n=100000,miss=964,p50_ns=48,p99_ns=728,p999_ns=7111,max_ns=20458
DEADLINE,baseline_after,period_ns=5000,n=30000,miss=9,p50_ns=48,p99_ns=66,p999_ns=3931,max_ns=14871
DEADLINE,baseline_after,period_ns=10000,n=15000,miss=3,p50_ns=48,p99_ns=5704,p999_ns=7162,max_ns=17875
DEADLINE,baseline_after,period_ns=100000,n=1500,miss=0,p50_ns=49,p99_ns=71,p999_ns=82,max_ns=3656
DEADLINE,baseline_after,period_ns=1000000,n=150,miss=0,p50_ns=54,p99_ns=74,p999_ns=74,max_ns=75
DEADLINE,baseline_after,period_ns=2000000,n=75,miss=0,p50_ns=56,p99_ns=72,p999_ns=72,max_ns=74
DEADLINE,baseline_after,period_ns=5000000,n=30,miss=0,p50_ns=61,p99_ns=77,p999_ns=77,max_ns=489
DEADLINE,baseline_after,period_ns=10000000,n=20,miss=0,p50_ns=67,p99_ns=77,p999_ns=77,max_ns=77
DEADLINE,baseline_after,period_ns=20000000,n=20,miss=0,p50_ns=49,p99_ns=74,p999_ns=74,max_ns=74
DEADLINE,baseline_after,period_ns=50000000,n=20,miss=0,p50_ns=61,p99_ns=80,p999_ns=80,max_ns=83
LOGICAL,baseline_after,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14427630,events_per_s=34655727,rt_factor=0.028855,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14769218,events_per_s=33854196,rt_factor=0.029538,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14469222,events_per_s=34556108,rt_factor=0.028938,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14435903,events_per_s=34635866,rt_factor=0.028872,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14521811,events_per_s=34430967,rt_factor=0.029044,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14574836,events_per_s=34305703,rt_factor=0.029150,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14443048,events_per_s=34618731,rt_factor=0.028886,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14498330,events_per_s=34486731,rt_factor=0.028997,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14488872,events_per_s=34509243,rt_factor=0.028978,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14507934,events_per_s=34463901,rt_factor=0.029016,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14705893,events_per_s=33999975,rt_factor=0.029412,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14462522,events_per_s=34572117,rt_factor=0.028925,digest=16560454993542630605
CPUSTAT,baseline_after_end,cpu,3267,0,754,23354,8613,0,7,26,0,0
CPUSTAT,baseline_after_end,cpu0,1134,0,177,5726,1959,0,6,9,0,0
CPUSTAT,baseline_after_end,cpu1,669,0,220,6038,2075,0,0,8,0,0
CPUSTAT,baseline_after_end,cpu2,762,0,178,6053,1991,0,0,1,0,0
CPUSTAT,baseline_after_end,cpu3,701,0,177,5536,2586,0,0,6,0,0
```

### Réplica 2 — job 151753488798

```text
Version: 20261111.635
Image: ubuntu-24.04
Version: 20261129.29.1
RUNNER_OS=Linux RUNNER_ARCH=X64
CPU(s):                                  4
Model name:                              Intel(R) Xeon(R) 6975P-C
NUMA node0 CPU(s):                       0-3
Mem:           15701        1093       13480          43        1454       14607
rustc 1.100.1 (20ddd0171 2026-11-25)
release: 1.100.1
META,cpus=[0, 1, 2, 3],benchmark_cpu=0
META,/proc/sys/kernel/sched_rt_runtime_us=950000
CPUSTAT,baseline_before_start,cpu,1269,1,649,19926,8164,0,7,24,0,0
CPUSTAT,baseline_before_start,cpu0,381,0,151,5438,1528,0,5,15,0,0
CPUSTAT,baseline_before_start,cpu1,421,0,140,4214,2745,0,0,0,0,0
CPUSTAT,baseline_before_start,cpu2,284,0,175,5199,1821,0,0,7,0,0
CPUSTAT,baseline_before_start,cpu3,181,0,182,5074,2069,0,0,1,0,0
CLOCK,baseline_before,n=100000,min_positive_ns=24,p50_ns=26,p99_ns=28,max_ns=16128,zeros=0
DEADLINE,baseline_before,period_ns=10,n=100000,miss=100000,p50_ns=2128413,p99_ns=4205295,p999_ns=4242208,max_ns=4246206
DEADLINE,baseline_before,period_ns=50,n=100000,miss=100000,p50_ns=72296,p99_ns=117707,p999_ns=117954,max_ns=117978
DEADLINE,baseline_before,period_ns=100,n=100000,miss=2312,p50_ns=42,p99_ns=4122,p999_ns=8558,max_ns=9474
DEADLINE,baseline_before,period_ns=500,n=100000,miss=1239,p50_ns=43,p99_ns=1839,p999_ns=42208,max_ns=86102
DEADLINE,baseline_before,period_ns=1000,n=100000,miss=901,p50_ns=48,p99_ns=352,p999_ns=7169,max_ns=23613
DEADLINE,baseline_before,period_ns=5000,n=30000,miss=264,p50_ns=51,p99_ns=2728,p999_ns=17032,max_ns=24169
DEADLINE,baseline_before,period_ns=10000,n=15000,miss=1,p50_ns=48,p99_ns=69,p999_ns=1632,max_ns=13094
DEADLINE,baseline_before,period_ns=100000,n=1500,miss=0,p50_ns=49,p99_ns=72,p999_ns=82,max_ns=3192
DEADLINE,baseline_before,period_ns=1000000,n=150,miss=0,p50_ns=54,p99_ns=73,p999_ns=74,max_ns=75
DEADLINE,baseline_before,period_ns=2000000,n=75,miss=0,p50_ns=57,p99_ns=78,p999_ns=78,max_ns=83
DEADLINE,baseline_before,period_ns=5000000,n=30,miss=0,p50_ns=57,p99_ns=74,p999_ns=74,max_ns=77
DEADLINE,baseline_before,period_ns=10000000,n=20,miss=0,p50_ns=56,p99_ns=79,p999_ns=79,max_ns=83
DEADLINE,baseline_before,period_ns=20000000,n=20,miss=0,p50_ns=59,p99_ns=68,p999_ns=68,max_ns=74
DEADLINE,baseline_before,period_ns=50000000,n=20,miss=0,p50_ns=54,p99_ns=70,p999_ns=70,max_ns=71
LOGICAL,baseline_before,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14343384,events_per_s=34859277,rt_factor=0.028687,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14417621,events_per_s=34679785,rt_factor=0.028835,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14384527,events_per_s=34759572,rt_factor=0.028769,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14312489,events_per_s=34934525,rt_factor=0.028625,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14352351,events_per_s=34837498,rt_factor=0.028705,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14316607,events_per_s=34924476,rt_factor=0.028633,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14298443,events_per_s=34968842,rt_factor=0.028597,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14322612,events_per_s=34909833,rt_factor=0.028645,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14312051,events_per_s=34935594,rt_factor=0.028624,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14325761,events_per_s=34902160,rt_factor=0.028652,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14312512,events_per_s=34934469,rt_factor=0.028625,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14326283,events_per_s=34900888,rt_factor=0.028653,digest=16560454993542630605
CPUSTAT,baseline_before_end,cpu,1560,1,650,20743,8164,0,7,24,0,0
CPUSTAT,baseline_before_end,cpu0,658,0,151,5438,1528,0,5,15,0,0
CPUSTAT,baseline_before_end,cpu1,423,0,140,4489,2745,0,0,0,0,0
CPUSTAT,baseline_before_end,cpu2,290,0,175,5470,1821,0,0,7,0,0
CPUSTAT,baseline_before_end,cpu3,187,0,182,5345,2069,0,0,1,0,0
META,load_workers=4
CPUSTAT,contended_start,cpu,1639,1,650,20743,8164,0,7,24,0,0
CPUSTAT,contended_start,cpu0,678,0,152,5438,1528,0,5,15,0,0
CPUSTAT,contended_start,cpu1,443,0,140,4489,2745,0,0,0,0,0
CPUSTAT,contended_start,cpu2,310,0,175,5470,1821,0,0,7,0,0
CPUSTAT,contended_start,cpu3,207,0,182,5345,2069,0,0,1,0,0
CLOCK,contended,n=100000,min_positive_ns=24,p50_ns=37,p99_ns=40,max_ns=3011658,zeros=0
DEADLINE,contended,period_ns=10,n=100000,miss=100000,p50_ns=6052156,p99_ns=15054543,p999_ns=15107905,max_ns=15113698
DEADLINE,contended,period_ns=50,n=100000,miss=100000,p50_ns=3951269,p99_ns=7882673,p999_ns=7898962,max_ns=7900777
DEADLINE,contended,period_ns=100,n=100000,miss=87457,p50_ns=2800174,p99_ns=4611897,p999_ns=4640790,max_ns=6299939
DEADLINE,contended,period_ns=500,n=100000,miss=59854,p50_ns=511220,p99_ns=2975126,p999_ns=3071836,max_ns=3114987
DEADLINE,contended,period_ns=1000,n=100000,miss=55227,p50_ns=270377,p99_ns=2956377,p999_ns=3005758,max_ns=3015605
DEADLINE,contended,period_ns=5000,n=30000,miss=15290,p50_ns=51679,p99_ns=2950994,p999_ns=3004143,max_ns=3010128
DEADLINE,contended,period_ns=10000,n=15000,miss=7567,p50_ns=30771,p99_ns=2951009,p999_ns=3009549,max_ns=3010583
DEADLINE,contended,period_ns=100000,n=1500,miss=725,p50_ns=94,p99_ns=2953368,p999_ns=2954587,max_ns=2955514
DEADLINE,contended,period_ns=1000000,n=150,miss=50,p50_ns=91,p99_ns=2528942,p999_ns=2529159,max_ns=2529465
DEADLINE,contended,period_ns=2000000,n=75,miss=25,p50_ns=999654,p99_ns=2999901,p999_ns=2999901,max_ns=3000225
DEADLINE,contended,period_ns=5000000,n=30,miss=0,p50_ns=85,p99_ns=2972417,p999_ns=2972417,max_ns=2973324
DEADLINE,contended,period_ns=10000000,n=20,miss=0,p50_ns=89,p99_ns=2000281,p999_ns=2000281,max_ns=2000354
DEADLINE,contended,period_ns=20000000,n=20,miss=0,p50_ns=74,p99_ns=1993033,p999_ns=1993033,max_ns=1993631
DEADLINE,contended,period_ns=50000000,n=20,miss=0,p50_ns=105,p99_ns=2000466,p999_ns=2000466,max_ns=2002144
LOGICAL,contended,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=45523875,events_per_s=10983248,rt_factor=0.091048,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48498992,events_per_s=10309493,rt_factor=0.096998,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48503227,events_per_s=10308592,rt_factor=0.097006,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48516984,events_per_s=10305669,rt_factor=0.097034,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48493933,events_per_s=10310568,rt_factor=0.096988,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48508154,events_per_s=10307545,rt_factor=0.097016,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48482447,events_per_s=10313011,rt_factor=0.096965,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48520604,events_per_s=10304901,rt_factor=0.097041,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=45528400,events_per_s=10982156,rt_factor=0.091057,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48522624,events_per_s=10304472,rt_factor=0.097045,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48554497,events_per_s=10297707,rt_factor=0.097109,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=45517335,events_per_s=10984826,rt_factor=0.091035,digest=16560454993542630605
CPUSTAT,contended_end,cpu,2938,1,651,20743,8164,0,7,24,0,0
CPUSTAT,contended_end,cpu0,1003,0,152,5438,1528,0,5,15,0,0
CPUSTAT,contended_end,cpu1,767,0,140,4489,2745,0,0,0,0,0
CPUSTAT,contended_end,cpu2,635,0,175,5470,1821,0,0,7,0,0
CPUSTAT,contended_end,cpu3,531,0,183,5345,2069,0,0,1,0,0
CPUSTAT,baseline_after_start,cpu,2938,1,651,20823,8164,0,7,24,0,0
CPUSTAT,baseline_after_start,cpu0,1003,0,152,5458,1528,0,5,15,0,0
CPUSTAT,baseline_after_start,cpu1,767,0,140,4509,2745,0,0,0,0,0
CPUSTAT,baseline_after_start,cpu2,635,0,175,5490,1821,0,0,7,0,0
CPUSTAT,baseline_after_start,cpu3,532,0,183,5365,2069,0,0,1,0,0
CLOCK,baseline_after,n=100000,min_positive_ns=23,p50_ns=26,p99_ns=29,max_ns=10613,zeros=0
DEADLINE,baseline_after,period_ns=10,n=100000,miss=100000,p50_ns=2107035,p99_ns=4179873,p999_ns=4216546,max_ns=4220570
DEADLINE,baseline_after,period_ns=50,n=100000,miss=99893,p50_ns=32648,p99_ns=51357,p999_ns=51605,max_ns=51633
DEADLINE,baseline_after,period_ns=100,n=100000,miss=2377,p50_ns=40,p99_ns=4221,p999_ns=10742,max_ns=14536
DEADLINE,baseline_after,period_ns=500,n=100000,miss=841,p50_ns=43,p99_ns=57,p999_ns=6426,max_ns=10680
DEADLINE,baseline_after,period_ns=1000,n=100000,miss=684,p50_ns=47,p99_ns=65,p999_ns=5850,max_ns=8875
DEADLINE,baseline_after,period_ns=5000,n=30000,miss=47,p50_ns=47,p99_ns=70,p999_ns=5165,max_ns=30650
DEADLINE,baseline_after,period_ns=10000,n=15000,miss=0,p50_ns=47,p99_ns=65,p999_ns=74,max_ns=4649
DEADLINE,baseline_after,period_ns=100000,n=1500,miss=0,p50_ns=49,p99_ns=71,p999_ns=181,max_ns=5135
DEADLINE,baseline_after,period_ns=1000000,n=150,miss=0,p50_ns=57,p99_ns=73,p999_ns=74,max_ns=76
DEADLINE,baseline_after,period_ns=2000000,n=75,miss=0,p50_ns=58,p99_ns=71,p999_ns=71,max_ns=72
DEADLINE,baseline_after,period_ns=5000000,n=30,miss=0,p50_ns=54,p99_ns=76,p999_ns=76,max_ns=82
DEADLINE,baseline_after,period_ns=10000000,n=20,miss=0,p50_ns=52,p99_ns=70,p999_ns=70,max_ns=71
DEADLINE,baseline_after,period_ns=20000000,n=20,miss=0,p50_ns=55,p99_ns=72,p999_ns=72,max_ns=75
DEADLINE,baseline_after,period_ns=50000000,n=20,miss=0,p50_ns=58,p99_ns=81,p999_ns=81,max_ns=81
LOGICAL,baseline_after,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14275672,events_per_s=35024621,rt_factor=0.028551,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14334359,events_per_s=34881225,rt_factor=0.028669,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14299818,events_per_s=34965480,rt_factor=0.028600,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14381948,events_per_s=34765805,rt_factor=0.028764,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14305442,events_per_s=34951734,rt_factor=0.028611,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14290886,events_per_s=34987334,rt_factor=0.028582,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14293166,events_per_s=34981753,rt_factor=0.028586,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14579100,events_per_s=34295670,rt_factor=0.029158,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14324462,events_per_s=34905325,rt_factor=0.028649,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14348608,events_per_s=34846586,rt_factor=0.028697,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14331248,events_per_s=34888797,rt_factor=0.028662,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14307836,events_per_s=34945886,rt_factor=0.028616,digest=16560454993542630605
CPUSTAT,baseline_after_end,cpu,3218,1,653,21652,8164,0,7,24,0,0
CPUSTAT,baseline_after_end,cpu0,1280,0,152,5458,1528,0,5,15,0,0
CPUSTAT,baseline_after_end,cpu1,768,0,141,4785,2745,0,0,0,0,0
CPUSTAT,baseline_after_end,cpu2,636,0,176,5766,1821,0,0,7,0,0
CPUSTAT,baseline_after_end,cpu3,532,0,183,5641,2069,0,0,1,0,0
```

### Réplica 3 — job 151753488596

```text
Version: 20261111.635
Image: ubuntu-24.04
Version: 20261129.29.1
RUNNER_OS=Linux RUNNER_ARCH=X64
CPU(s):                                  4
Model name:                              Intel(R) Xeon(R) 6975P-C
NUMA node0 CPU(s):                       0-3
Mem:           15701        1182       13392          43        1454       14519
rustc 1.100.1 (20ddd0171 2026-11-25)
release: 1.100.1
META,cpus=[0, 1, 2, 3],benchmark_cpu=0
META,/proc/sys/kernel/sched_rt_runtime_us=950000
CPUSTAT,baseline_before_start,cpu,1307,0,755,20043,7506,0,11,20,0,0
CPUSTAT,baseline_before_start,cpu0,306,0,187,5373,1539,0,9,13,0,0
CPUSTAT,baseline_before_start,cpu1,234,0,198,4056,2915,0,0,0,0,0
CPUSTAT,baseline_before_start,cpu2,558,0,198,5229,1403,0,0,6,0,0
CPUSTAT,baseline_before_start,cpu3,208,0,170,5385,1648,0,0,0,0,0
CLOCK,baseline_before,n=100000,min_positive_ns=24,p50_ns=26,p99_ns=28,max_ns=14665,zeros=0
DEADLINE,baseline_before,period_ns=10,n=100000,miss=100000,p50_ns=2166350,p99_ns=4272712,p999_ns=4309324,max_ns=4313321
DEADLINE,baseline_before,period_ns=50,n=100000,miss=95833,p50_ns=29901,p99_ns=71063,p999_ns=71212,max_ns=71213
DEADLINE,baseline_before,period_ns=100,n=100000,miss=1955,p50_ns=40,p99_ns=2998,p999_ns=7197,max_ns=8065
DEADLINE,baseline_before,period_ns=500,n=100000,miss=1022,p50_ns=43,p99_ns=652,p999_ns=7288,max_ns=16497
DEADLINE,baseline_before,period_ns=1000,n=100000,miss=1064,p50_ns=48,p99_ns=1253,p999_ns=10023,max_ns=92069
DEADLINE,baseline_before,period_ns=5000,n=30000,miss=31,p50_ns=48,p99_ns=73,p999_ns=5682,max_ns=15607
DEADLINE,baseline_before,period_ns=10000,n=15000,miss=0,p50_ns=49,p99_ns=4342,p999_ns=5194,max_ns=9723
DEADLINE,baseline_before,period_ns=100000,n=1500,miss=0,p50_ns=54,p99_ns=74,p999_ns=4241,max_ns=11218
DEADLINE,baseline_before,period_ns=1000000,n=150,miss=0,p50_ns=57,p99_ns=74,p999_ns=74,max_ns=75
DEADLINE,baseline_before,period_ns=2000000,n=75,miss=0,p50_ns=54,p99_ns=70,p999_ns=70,max_ns=73
DEADLINE,baseline_before,period_ns=5000000,n=30,miss=0,p50_ns=57,p99_ns=73,p999_ns=73,max_ns=73
DEADLINE,baseline_before,period_ns=10000000,n=20,miss=0,p50_ns=59,p99_ns=73,p999_ns=73,max_ns=74
DEADLINE,baseline_before,period_ns=20000000,n=20,miss=0,p50_ns=61,p99_ns=70,p999_ns=70,max_ns=74
DEADLINE,baseline_before,period_ns=50000000,n=20,miss=0,p50_ns=52,p99_ns=64,p999_ns=64,max_ns=65
LOGICAL,baseline_before,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14851846,events_per_s=33665849,rt_factor=0.029704,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14428661,events_per_s=34653250,rt_factor=0.028857,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14443751,events_per_s=34617046,rt_factor=0.028888,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=14430280,events_per_s=34649362,rt_factor=0.028861,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14553587,events_per_s=34355791,rt_factor=0.029107,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14401073,events_per_s=34719635,rt_factor=0.028802,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14470529,events_per_s=34552987,rt_factor=0.028941,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14454753,events_per_s=34590698,rt_factor=0.028910,digest=16560454993542630605
LOGICAL,baseline_before,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14473219,events_per_s=34546565,rt_factor=0.028946,digest=16560454993542630605
LOGICAL,baseline_before,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14434473,events_per_s=34639297,rt_factor=0.028869,digest=16560454993542630605
LOGICAL,baseline_before,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14421082,events_per_s=34671462,rt_factor=0.028842,digest=16560454993542630605
LOGICAL,baseline_before,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14428976,events_per_s=34652494,rt_factor=0.028858,digest=16560454993542630605
CPUSTAT,baseline_before_end,cpu,1607,0,756,20853,7506,0,11,20,0,0
CPUSTAT,baseline_before_end,cpu0,583,0,187,5373,1539,0,9,13,0,0
CPUSTAT,baseline_before_end,cpu1,253,0,198,4314,2915,0,0,0,0,0
CPUSTAT,baseline_before_end,cpu2,560,0,200,5504,1403,0,0,6,0,0
CPUSTAT,baseline_before_end,cpu3,209,0,171,5660,1648,0,0,0,0,0
META,load_workers=4
CPUSTAT,contended_start,cpu,1688,0,757,20853,7506,0,11,20,0,0
CPUSTAT,contended_start,cpu0,604,0,187,5373,1539,0,9,13,0,0
CPUSTAT,contended_start,cpu1,273,0,198,4314,2915,0,0,0,0,0
CPUSTAT,contended_start,cpu2,580,0,200,5504,1403,0,0,6,0,0
CPUSTAT,contended_start,cpu3,229,0,171,5660,1648,0,0,0,0,0
CLOCK,contended,n=100000,min_positive_ns=29,p50_ns=37,p99_ns=40,max_ns=3014517,zeros=0
DEADLINE,contended,period_ns=10,n=100000,miss=100000,p50_ns=6107103,p99_ns=15131173,p999_ns=15186006,max_ns=15191993
DEADLINE,contended,period_ns=50,n=100000,miss=99999,p50_ns=3963664,p99_ns=7967168,p999_ns=7983101,max_ns=7984893
DEADLINE,contended,period_ns=100,n=100000,miss=80640,p50_ns=2610683,p99_ns=4650596,p999_ns=4677086,max_ns=4679891
DEADLINE,contended,period_ns=500,n=100000,miss=56404,p50_ns=319848,p99_ns=2959851,p999_ns=3008359,max_ns=3014184
DEADLINE,contended,period_ns=1000,n=100000,miss=54768,p50_ns=250839,p99_ns=2959928,p999_ns=3009313,max_ns=3016291
DEADLINE,contended,period_ns=5000,n=30000,miss=15295,p50_ns=52854,p99_ns=2952893,p999_ns=3005055,max_ns=3016589
DEADLINE,contended,period_ns=10000,n=15000,miss=7559,p50_ns=33563,p99_ns=2953741,p999_ns=3008873,max_ns=3013345
DEADLINE,contended,period_ns=100000,n=1500,miss=750,p50_ns=3445,p99_ns=2999013,p999_ns=3000798,max_ns=3001040
DEADLINE,contended,period_ns=1000000,n=150,miss=53,p50_ns=6953,p99_ns=2999883,p999_ns=2999914,max_ns=3001124
DEADLINE,contended,period_ns=2000000,n=75,miss=25,p50_ns=986822,p99_ns=2991115,p999_ns=2991115,max_ns=2993053
DEADLINE,contended,period_ns=5000000,n=30,miss=0,p50_ns=81,p99_ns=2971186,p999_ns=2971186,max_ns=2971329
DEADLINE,contended,period_ns=10000000,n=20,miss=0,p50_ns=2540,p99_ns=2999585,p999_ns=2999585,max_ns=3001589
DEADLINE,contended,period_ns=20000000,n=20,miss=0,p50_ns=960492,p99_ns=2960398,p999_ns=2960398,max_ns=2962069
DEADLINE,contended,period_ns=50000000,n=20,miss=0,p50_ns=943069,p99_ns=2943349,p999_ns=2943349,max_ns=2944546
LOGICAL,contended,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48597995,events_per_s=10288490,rt_factor=0.097196,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48780764,events_per_s=10249942,rt_factor=0.097562,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=54028564,events_per_s=9254364,rt_factor=0.108057,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=48639520,events_per_s=10279707,rt_factor=0.097279,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48581093,events_per_s=10292070,rt_factor=0.097162,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48570947,events_per_s=10294220,rt_factor=0.097142,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48634331,events_per_s=10280803,rt_factor=0.097269,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=48712480,events_per_s=10264310,rt_factor=0.097425,digest=16560454993542630605
LOGICAL,contended,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48567760,events_per_s=10294895,rt_factor=0.097136,digest=16560454993542630605
LOGICAL,contended,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48647346,events_per_s=10278053,rt_factor=0.097295,digest=16560454993542630605
LOGICAL,contended,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48827040,events_per_s=10240228,rt_factor=0.097654,digest=16560454993542630605
LOGICAL,contended,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=48713636,events_per_s=10264067,rt_factor=0.097427,digest=16560454993542630605
CPUSTAT,contended_end,cpu,2993,0,758,20853,7506,0,11,20,0,0
CPUSTAT,contended_end,cpu0,930,0,187,5373,1539,0,9,13,0,0
CPUSTAT,contended_end,cpu1,600,0,198,4314,2915,0,0,0,0,0
CPUSTAT,contended_end,cpu2,906,0,200,5504,1403,0,0,6,0,0
CPUSTAT,contended_end,cpu3,556,0,171,5660,1648,0,0,0,0,0
CPUSTAT,baseline_after_start,cpu,2994,0,758,20933,7506,0,11,20,0,0
CPUSTAT,baseline_after_start,cpu0,930,0,187,5393,1539,0,9,13,0,0
CPUSTAT,baseline_after_start,cpu1,600,0,198,4334,2915,0,0,0,0,0
CPUSTAT,baseline_after_start,cpu2,906,0,200,5524,1403,0,0,6,0,0
CPUSTAT,baseline_after_start,cpu3,556,0,171,5680,1648,0,0,0,0,0
CLOCK,baseline_after,n=100000,min_positive_ns=24,p50_ns=27,p99_ns=29,max_ns=15276,zeros=0
DEADLINE,baseline_after,period_ns=10,n=100000,miss=100000,p50_ns=2336732,p99_ns=4456488,p999_ns=4494647,max_ns=4498803
DEADLINE,baseline_after,period_ns=50,n=100000,miss=99999,p50_ns=53702,p99_ns=96119,p999_ns=96142,max_ns=96160
DEADLINE,baseline_after,period_ns=100,n=100000,miss=2154,p50_ns=40,p99_ns=3473,p999_ns=8357,max_ns=12860
DEADLINE,baseline_after,period_ns=500,n=100000,miss=949,p50_ns=43,p99_ns=257,p999_ns=6753,max_ns=10710
DEADLINE,baseline_after,period_ns=1000,n=100000,miss=836,p50_ns=48,p99_ns=264,p999_ns=6786,max_ns=15384
DEADLINE,baseline_after,period_ns=5000,n=30000,miss=155,p50_ns=48,p99_ns=1025,p999_ns=6586,max_ns=17060
DEADLINE,baseline_after,period_ns=10000,n=15000,miss=0,p50_ns=48,p99_ns=2644,p999_ns=3754,max_ns=6782
DEADLINE,baseline_after,period_ns=100000,n=1500,miss=0,p50_ns=50,p99_ns=70,p999_ns=74,max_ns=1411
DEADLINE,baseline_after,period_ns=1000000,n=150,miss=0,p50_ns=54,p99_ns=74,p999_ns=75,max_ns=2428
DEADLINE,baseline_after,period_ns=2000000,n=75,miss=0,p50_ns=57,p99_ns=74,p999_ns=74,max_ns=75
DEADLINE,baseline_after,period_ns=5000000,n=30,miss=0,p50_ns=57,p99_ns=71,p999_ns=71,max_ns=72
DEADLINE,baseline_after,period_ns=10000000,n=20,miss=0,p50_ns=57,p99_ns=77,p999_ns=77,max_ns=1875
DEADLINE,baseline_after,period_ns=20000000,n=20,miss=0,p50_ns=51,p99_ns=62,p999_ns=62,max_ns=63
DEADLINE,baseline_after,period_ns=50000000,n=20,miss=0,p50_ns=57,p99_ns=69,p999_ns=69,max_ns=70
LOGICAL,baseline_after,unit=ns,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=15076292,events_per_s=33164653,rt_factor=0.030153,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=15131587,events_per_s=33043461,rt_factor=0.030263,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=15060053,events_per_s=33200414,rt_factor=0.030120,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=0,count=500000,physical_span_ns=500000000,elapsed_ns=15053292,events_per_s=33215326,rt_factor=0.030107,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=15184477,events_per_s=32928365,rt_factor=0.030369,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=15258736,events_per_s=32768114,rt_factor=0.030517,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=15245737,events_per_s=32796053,rt_factor=0.030491,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=1,count=500000,physical_span_ns=500000000,elapsed_ns=14971052,events_per_s=33397787,rt_factor=0.029942,digest=16560454993542630605
LOGICAL,baseline_after,unit=fs,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14972984,events_per_s=33393477,rt_factor=0.029946,digest=16560454993542630605
LOGICAL,baseline_after,unit=as,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=15042269,events_per_s=33239666,rt_factor=0.030085,digest=16560454993542630605
LOGICAL,baseline_after,unit=ns,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14984372,events_per_s=33368098,rt_factor=0.029969,digest=16560454993542630605
LOGICAL,baseline_after,unit=ps,repetition=2,count=500000,physical_span_ns=500000000,elapsed_ns=14986483,events_per_s=33363398,rt_factor=0.029973,digest=16560454993542630605
CPUSTAT,baseline_after_end,cpu,3274,0,759,21763,7506,0,11,20,0,0
CPUSTAT,baseline_after_end,cpu0,1208,0,187,5393,1539,0,9,13,0,0
CPUSTAT,baseline_after_end,cpu1,600,0,198,4611,2915,0,0,0,0,0
CPUSTAT,baseline_after_end,cpu2,907,0,201,5800,1403,0,0,6,0,0
CPUSTAT,baseline_after_end,cpu3,556,0,171,5958,1648,0,0,0,0,0
```
