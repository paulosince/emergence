# T21 — medição específica de 100 pm antes de avançar

Paulo solicitou medir o candidato 100 pm antes de T22. Este complemento não altera algoritmo, runtime, parâmetros nem dados históricos. [Complemento anterior](T21-ESCALAS-LOCAIS.md) fixou a representação de entrada dos fixtures em 0,1nm; 100pm é candidato de referência de trabalho, não quantum científico definitivo. [Oráculo e seleção comum](benchmarks/t21-100pm-oraculo.py) reutilizam Fraction e acrescentam 144 cenários às 828 entradas físicas: seis amplitudes locais (50,100,101,200,500,1000 µm), 24 casos por amplitude, controles oblíquos/cruzados/paralelos/variados. Amplitudes deliberadas para testar limites, não frequências, diâmetros ou limites anatômicos do Sdom. Derivação da bancada anterior altera exclusivamente as escalas/perfis cronometrados; diff de fonte preservado. Predicados e prova de faixa D<=512 em i64 e D<=1e6 em i128 inalterados. Para 100pm, D<=1e6 corresponde a 100µm; se ultrapassado, retorna ao predicado i128 verificado por operação, que pode recusar overflow em vez de arredondar ou produzir uma falsa decisão. Em 1nm o bound corresponde a 1mm.

## Precisão e capacidade
[Run 49691577131](https://github.com/paulosince/emergence/actions/runs/49691577131), commit `85d3982c60307474ee8563918556b5e2d8cdf4d3`, jobs 153066358249/153066358297. 972 cenários físicos × 5 escalas para traços (4860 por VM), 18 grupos fixos de alternativas de crescimento. Builds com overflow-checks=yes/no coincidem em traços em cada VM; mesmos resultados discretos nas duas VMs. Três escalas de interesse:

| Escala | Ternárias mudadas por quantização | Colisões mudadas | Escolhas de crescimento mudadas | Rejeições inteiras | Erro de decisão inteira aceita |
|---|---:|---:|---:|---:|---:|
| 10 nm | 184 | 77 | 5/18 | 0 | 0 |
| 1 nm | 58 | 26 | 2/18 | 0 | 0 |
| 100 pm | 0 | 0 | 0/18 | 14 | 0 |

100pm preserva a entrada por construção. Float64 em ticks: duas divergências ternárias (não binárias) nas escalas 1nm e 100pm; Float64 em µm nenhuma divergência ternária neste conjunto; não revogar contraprovas do T21 original. Nenhuma divergência de AABB aritmética contra representação quantizada. Em 100pm: 876 casos entram na faixa provada i128, 96 retornam ao checked, 14 recusados: 3/24 no grupo 500µm, 11/24 no grupo 1mm, zero até 200µm nestes fixtures. Não confundir voltar ao checked com erro/rejeição nem estimar frequência real.

## Desempenho
Perfis elegíveis somente quando mesma entrada física conduz à mesma relação ternária antes/depois da quantização nas três escalas e todos os quatro predicados retornam essa relação. Não medir rejeições como cálculos bem-sucedidos. 541 casos comuns dentre 624 candidatos de desempenho (480 perfis básicos e 144 wide), demais excluídos por política explícita, não escolhidos a posteriori por velocidade. Cobertura ampla:

| Perfil | Casos comuns/total | 100pm, fallback checked | 100pm, rejeitados |
|---|---:|---:|---:|
| points | 96/96 | 0 | 0 |
| parallel | 96/96 | 0 | 0 |
| cross | 96/96 | 0 | 0 |
| random | 96/96 | 0 | 0 |
| large | 96/96 | 0 | 0 |
| wide_50 | 13/24 | 0 | 0 |
| wide_100 | 13/24 | 0 | 0 |
| wide_101 | 12/24 | 24 | 0 |
| wide_200 | 13/24 | 24 | 0 |
| wide_500 | 9/24 | 24 | 3 |
| wide_1000 | 1/24 | 24 | 11 |

Mesmas entradas físicas e decisões ternárias, representações pré-convertidas; 9 lotes por escala/variante/perfil, 1000 repetições por lote; duas VMs, ordem invertida de variantes. Escalas em ordem fixa; não é medição de motor completo ou latência individual. Checked explicita verificações por operação; bounded inclui faixa local por chamada; prepared exclui preparação; Float64 usa algoritmo algébrico em ticks. Medianas por decisão (forward/reverse), mesmas condições dentro de cada VM:

| Escala (ticks/µm) | Perfil | N comum | Checked ns | Limite+predicado ns | Preparado ns | Float64 ns |
|---:|---|---:|---:|---:|---:|---:|
| 100 | points | 96 | 82.10 / 103.95 | 25.43 / 28.80 | 17.48 / 22.61 | 15.98 / 16.80 |
| 100 | parallel | 96 | 58.26 / 70.13 | 51.79 / 61.68 | 40.62 / 49.43 | 13.40 / 14.81 |
| 100 | cross | 96 | 166.79 / 239.86 | 83.87 / 112.52 | 73.03 / 100.96 | 23.93 / 25.28 |
| 100 | random | 96 | 147.90 / 205.70 | 78.85 / 104.64 | 67.65 / 93.36 | 21.90 / 23.05 |
| 100 | large | 96 | 148.54 / 208.20 | 79.41 / 105.50 | 68.18 / 94.19 | 22.09 / 23.17 |
| 100 | wide_50 | 13 | 160.82 / 230.96 | 82.50 / 111.84 | 71.26 / 99.79 | 23.01 / 24.97 |
| 100 | wide_100 | 13 | 159.30 / 226.72 | 82.21 / 110.47 | 70.89 / 98.91 | 22.96 / 24.23 |
| 100 | wide_101 | 12 | 163.33 / 233.94 | 82.77 / 112.15 | 71.86 / 100.18 | 23.32 / 24.80 |
| 100 | wide_200 | 13 | 162.85 / 233.52 | 83.12 / 112.05 | 71.89 / 100.58 | 23.49 / 25.01 |
| 100 | wide_500 | 9 | 163.72 / 234.29 | 83.26 / 112.98 | 72.05 / 101.75 | 23.19 / 24.69 |
| 100 | wide_1000 | 1 | 139.55 / 190.19 | 76.94 / 103.38 | 66.86 / 91.30 | 21.06 / 23.03 |
| 1000 | points | 96 | 81.97 / 101.50 | 59.51 / 72.85 | 48.49 / 60.24 | 16.03 / 16.77 |
| 1000 | parallel | 96 | 58.42 / 70.22 | 51.89 / 62.20 | 40.65 / 49.46 | 13.45 / 14.87 |
| 1000 | cross | 96 | 166.92 / 239.62 | 83.81 / 112.72 | 72.87 / 101.09 | 23.87 / 25.26 |
| 1000 | random | 96 | 147.39 / 207.01 | 78.70 / 105.15 | 67.48 / 94.06 | 21.91 / 23.01 |
| 1000 | large | 96 | 148.48 / 207.71 | 79.27 / 105.80 | 68.05 / 94.23 | 22.08 / 23.19 |
| 1000 | wide_50 | 13 | 161.28 / 230.42 | 82.53 / 110.60 | 71.28 / 100.28 | 23.01 / 24.71 |
| 1000 | wide_100 | 13 | 159.60 / 227.71 | 82.21 / 110.93 | 70.99 / 99.48 | 22.96 / 24.78 |
| 1000 | wide_101 | 12 | 163.35 / 232.49 | 82.80 / 113.17 | 71.95 / 101.38 | 23.33 / 25.34 |
| 1000 | wide_200 | 13 | 163.06 / 233.66 | 83.12 / 112.69 | 71.84 / 100.84 | 23.28 / 25.22 |
| 1000 | wide_500 | 9 | 163.52 / 236.73 | 83.30 / 112.70 | 72.16 / 101.66 | 23.19 / 25.22 |
| 1000 | wide_1000 | 1 | 139.31 / 185.80 | 76.86 / 102.71 | 66.90 / 90.90 | 21.05 / 23.04 |
| 10000 | points | 96 | 81.96 / 102.70 | 59.58 / 72.82 | 48.53 / 60.13 | 15.95 / 16.72 |
| 10000 | parallel | 96 | 58.26 / 70.14 | 51.84 / 62.35 | 40.46 / 49.37 | 13.41 / 14.96 |
| 10000 | cross | 96 | 166.72 / 241.05 | 83.71 / 114.08 | 72.82 / 101.35 | 23.92 / 25.74 |
| 10000 | random | 96 | 150.01 / 208.44 | 80.30 / 105.61 | 67.68 / 94.28 | 22.18 / 23.52 |
| 10000 | large | 96 | 148.66 / 209.79 | 79.24 / 105.95 | 68.17 / 94.28 | 22.20 / 23.23 |
| 10000 | wide_50 | 13 | 160.89 / 230.21 | 82.61 / 111.38 | 71.53 / 99.91 | 23.13 / 24.92 |
| 10000 | wide_100 | 13 | 159.45 / 229.15 | 82.23 / 111.56 | 70.95 / 99.28 | 22.94 / 24.77 |
| 10000 | wide_101 | 12 | 163.36 / 234.58 | 174.70 / 248.44 | 168.09 / 240.40 | 23.34 / 25.39 |
| 10000 | wide_200 | 13 | 162.97 / 233.57 | 174.79 / 247.82 | 168.20 / 238.05 | 23.23 / 25.17 |
| 10000 | wide_500 | 9 | 163.70 / 236.87 | 174.80 / 248.57 | 168.71 / 242.45 | 23.23 / 25.45 |
| 10000 | wide_1000 | 1 | 139.42 / 181.55 | 151.45 / 200.44 | 144.35 / 187.79 | 21.04 / 23.03 |

Razões pareadas de custo 100pm / 1nm (forward/reverse), mediana dos pares serialmente medidos na mesma VM:

| Perfil | Checked | Limite+predicado | Preparado | Float64 |
|---|---:|---:|---:|---:|
| points | 1.000 / 1.007 | 1.000 / 1.000 | 1.001 / 1.001 | 0.997 / 1.000 |
| parallel | 0.998 / 0.999 | 0.999 / 0.999 | 0.997 / 1.002 | 0.999 / 1.001 |
| cross | 1.000 / 1.006 | 1.000 / 1.011 | 1.000 / 1.003 | 1.003 / 1.017 |
| random | 1.019 / 1.007 | 1.018 / 1.009 | 1.001 / 1.000 | 1.011 / 1.019 |
| large | 1.000 / 1.010 | 1.000 / 1.000 | 1.000 / 1.003 | 1.003 / 1.001 |
| wide_50 | 0.998 / 1.000 | 1.001 / 1.004 | 1.002 / 0.991 | 1.000 / 1.003 |
| wide_100 | 1.000 / 1.003 | 1.000 / 0.999 | 0.999 / 0.995 | 0.999 / 1.000 |
| wide_101 | 1.000 / 1.010 | 2.109 / 2.200 | 2.336 / 2.387 | 1.001 / 1.016 |
| wide_200 | 0.999 / 0.999 | 2.102 / 2.201 | 2.343 / 2.361 | 1.000 / 1.000 |
| wide_500 | 1.000 / 0.999 | 2.100 / 2.186 | 2.338 / 2.384 | 1.002 / 0.998 |
| wide_1000 | 1.001 / 0.999 | 1.970 / 1.965 | 2.157 / 2.078 | 1.000 / 1.000 |

Até 100µm no predicado bounded, razão 0,9986–1,0182 (~sem diferença sistemática relevante observada); entre 101 e 500µm retorna ao checked, razão bounded ~2,10–2,20; 1mm ~1,97, **apenas um caso comum** (11 dos 24 rejeitados em 100pm; não generalizar tempo). O checked sem faixa validada permanece aproximadamente estável entre escalas nos casos comuns; Float64 também. Em 100pm, bounded/Float64 ~3,50–4,55 nos perfis até 100µm, e ~7,19–9,80 além (conjunto comum). Prepared não remove a diferença; não pressupor que custos de preparação sejam gratuitos. Sem diagnóstico de frequência das extensões reais, não estimar ganho/perda global.

## Decisão e limite
100pm tem evidência para manter-se como unidade de trabalho **conservadora e não definitiva**: em faixa local provada o custo não se diferencia materialmente de 1nm neste kernel e preserva mais fronteiras, mas em extensões maiores há cost jump e overflow em i128. Não se autoriza adotar o predicado inteiro único indiscriminadamente nem escolher a representação final sem demonstrar estratégia para os casos recusados e coerência temporotopológica. Float64 teve desempenho superior e nenhuma decisão binária errada aqui, mas não constitui certificação universal (T21 original e ternárias acima). Para coordenadas/contato, manter alternativas explícitas e validar em dinâmica representativa; nunca substituir tipos silenciosamente. O usuário solicitou medir antes de avançar; **T22 não iniciado, 21/70 inalterado**.

## Evidências
[Preservação 49691762170](https://github.com/paulosince/emergence/actions/runs/49691762170), job 153066988640. [ZIPs, fontes, diff, entradas, saídas, compilação, ambiente e amostras](evidencias/2026-12-15-t21-100pm), commit `0bd95ee68ab60a03842942cee24871a8e3ddde6f`, SHA-256 manifest `dcafe39c7c1f7aa74104b31f7286c9541d6f6af2950a3cda2ec8bb18e0606aa4`. Digests do serviço, conteúdos e hashes após push conferidos.
