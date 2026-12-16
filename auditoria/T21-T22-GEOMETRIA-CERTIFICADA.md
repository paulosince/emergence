# T21/T22 · geometria certificada, inteiro otimizado, redução inteira e comprimento→atraso

**Data:** 16/12/2026 · **Execução:** Claude (Claudinha), seguindo o protocolo `PROTOCOLO-T21-T22-GEOMETRIA-CERTIFICADA.md` e a continuidade `CONTINUIDADE-T21-T22-H2-E2.md` da Clarinha (branch `auditoria/arquitetura-v20`, commit `6ce4652`).
**Estado:** executado e aguardando revisão de Paulo. **Não cria novo T; placar 21/70 inalterado.** Nenhum merge, nenhuma mudança de runtime, T23 não iniciado.
**Branch:** `claude/geometria-certificada`, empilhado sobre o PR #29 (`claude/festive-fermat-iee0r9`).
**Prova:** [CG-PROVA.md](CG-PROVA.md).
**Evidências:** [evidencias/2026-12-16-cg](evidencias/2026-12-16-cg) — 24 ZIPs com os digests conferidos contra o serviço.

Legenda usada abaixo:
- **[prova]** argumento matemático;
- **[resultado]** observação medida;
- **[hipótese]** explicação não demonstrada;
- **[limite]** o que não foi coberto;
- **[decisão]** pertence a Paulo.

## 0. Runs

| Run | Commit | O quê | Jobs |
|---|---|---|---|
| 49787707899 | `aa7afe5` | A/B iniciais (F, E, H) | 4 + comparação, verdes |
| 49793735798 | `26d9edd` | continuidade: E2, H2, H2-E2, verificador reforçado, controles 512 bits | 6 + comparação, verdes |
| 49795111634 | `fbf8f9b` | igual ao anterior, mais a variante SEL | 6 + comparação, verdes |
| 49794876348 | `bdfae8d` | Ensaio C e comprimento→atraso | 4 + comparação, verdes |

Tudo foi executado só no GitHub Actions (rustc 1.97.0, `-C opt-level=2`), em `ubuntu-24.04` e `ubuntu-24.04-arm`. Nada foi compilado ou testado localmente.

**Réplicas.** O orçamento foi fixado antes de medir: 4 jobs x86 + 2 ARM por run, e no máximo 1 run extra. O GitHub escolheu os modelos de CPU.
- **Xeon 6975P-C:** 5 jobs no total — 4 na run `49795111634` e 1 na run `49793735798`.
- **EPYC 7763:** 2 jobs, ambos na run `49793735798`.
- **Neoverse-N2:** 4 jobs, 2 em cada run.
- **EPYC 9V45:** 1 job, sem réplica. Fica registrado à parte.

Os custos de modelos diferentes nunca são combinados. A run `49793735798` não tem SEL, que entrou só no commit seguinte.

## 1. Prova e domínio

Resumo de [CG-PROVA.md](CG-PROVA.md).

- **E** **[prova]** — i128 verificado, com recurso a 512 bits. Para entradas `i64`, todo intermediário tem cota `< 2³⁹⁰`, incluindo as subtrações das comparações; a margem até 2⁵¹¹ é grande. É **total** no domínio `i64`: toda entrada válida é decidida. `pad < 0` é rejeição explícita de entrada (8 casos), e não incapacidade.
- **H** **[prova]** — filtro dinâmico. Cada operação carrega `(v, e)`. O erro é zero enquanto os valores forem inteiros abaixo de 2⁵³. Usa arredondamento para cima com `next_up`. Igualdade só com `e = 0`.
- **E2** **[prova]** — núcleos i64 e i128 sem verificação, usados só quando `D ≤ 796` (i64) ou `D ≤ 1.295.441` (i128). Os limites foram derivados em aritmética racional, cobrindo todos os nós. Fora disso, usa E.
- **H2** **[prova]** — filtro estático. O limiar `e_C·D^k` é calculado uma vez por consulta e arredondado para cima. As constantes `e_C` são racionais exatos, gerados no CI por `cg-limites.py`. Considera-se o cálculo exato quando `mm_C·D^k ≤ 2⁵³`.
- **H2-E2** — H2 com recurso a E2.
- **SEL** — seleção pelo `D` exato. Todos os ramos são exatos.
- **[limite]**
  - O modelo de arredondamento é citado de memória (Higham), assim como o precedente de filtros (Shewchuk/CGAL). Não reli nenhum dos dois.
  - A correção do compilador e do hardware é pressuposta.
  - A prova cobre entradas já representadas, não a suficiência física de 100 pm.

## 2. Ensaio A — correção (run final `49795111634`, idêntico nos 6 jobs)

**[resultado]** 34.277 linhas:
- **Corpus original:** 20.501 linhas, com hash fixado e reproduzido byte a byte. Por conjunto: adv 4.252, esc 4.860, inv 10.068, t21 1.321.
- **Suplemento:** 13.776 controles pré-especificados do limite estático. São amplitudes `2^k−1`, `2^k`, `2^k+1` com `k = 0..55`, em 9 famílias de fronteira (contato, tangente, parâmetros na fronteira, quase paralelo, colinear etc.), com 3 bases.

Resultados:
- **0 violações.** E, H, E2, H2, H2-E2 e SEL coincidem com o oráculo racional independente (Python, `Fraction`) em todos os 34.269 casos válidos.
- 8 entradas inválidas, rejeitadas explicitamente.
- Nenhuma saída ou caminho desconhecido.
- **Unicidade e cobertura.** IDs únicos. 108/108 grupos de crescimento do [manifesto fixado](benchmarks/cg-crescimento-manifesto.json), sem membro ausente. Escolhas de crescimento corretas em todos os caminhos exatos; F mudou 2.
- **Invariância.** 10.061 variantes iguais à base, conferidas para cada caminho.
- **AABB inteira.** Contrato de candidatos com colisão **e tangência**: 0 omissões e 6.942 falsos positivos (diagnóstico). A AABB em f64 omitiria 146 candidatos.
- **F (Float64 bruto, contraprova diagnóstica).**
  - 4.196 divergências ternárias;
  - 986 colisões omitidas e 1.916 colisões indevidas.

  Esses números **não** são prevalência no Sdom: o corpus é adversarial de propósito.
- **Build com `overflow-checks=on`:** traço idêntico ao do release nos 6 jobs.
- **512 bits contra Python:** 26.013 operações no domínio da prova, 0 divergências.
- **Entre jobs:** 11 arquivos idênticos nos 6 jobs. São os traços, o aceite, os fixtures, as constantes e limites gerados, e as entradas e saídas dos 512 bits.

**Verificador reforçado** (continuidade §2), aplicado antes da nova rodada:
- hashes do corpus fixados;
- IDs únicos;
- manifesto dos 108 grupos;
- tangência como candidata obrigatória;
- saídas desconhecidas reprovam;
- comparação estrita entre jobs com conjunto fixo de arquivos.

O resultado A da run `49787707899` não foi reclassificado.

## 3. Ensaio B — custo do caminho completo

Medianas de 9 lotes, em ns por consulta. Com mais de um job do mesmo modelo, o número é a mediana das medianas.

Todas as variantes foram medidas pareadas no mesmo job, com ordem dos modos rotacionada, ordem invertida no job `reverse` e aquecimento descartado.
- **F** = Float64 com coordenadas pré-convertidas.
- **Fc** = F com a conversão incluída.
- **nada** = custo do instrumento, 1–2 ns.

A dispersão entre réplicas do mesmo modelo ficou abaixo de 4% em todas as células, com uma exceção: AABB, que mede ~6 ns, teve ±15%.

### 3.1 Por grupo (mesmos casos para todos os caminhos)

Esta é a comparação válida contra F, porque todas as variantes rodam exatamente sobre os mesmos casos.

| Grupo | CPU | F | Fc | E | H | E2 | H2 | SEL |
|---|---|---|---|---|---|---|---|---|
| `esc/regular@1` (D local) | Xeon 6975P-C | 19 | 24 | 168 | 347 | **22** | 98 | 27 |
| | EPYC 7763 | 33 | 37 | 222 | 505 | **32** | 161 | — |
| | Neoverse-N2 | 31 | 36 | 79 | 406 | **25** | 124 | 31 |
| `t21/point@1` | Xeon 6975P-C | 15 | 18 | 102 | 153 | **16** | 84 | 21 |
| | Neoverse-N2 | 19 | 24 | 52 | 180 | **19** | 99 | 24 |
| `t21/random@10⁶` (E precisa de 512 bits) | Xeon 6975P-C | 20 | 25 | 874 | 469 | 885 | **101** | 106 |
| | EPYC 7763 | 35 | 39 | 1398 | 662 | 1408 | **162** | — |
| | Neoverse-N2 | 33 | 38 | 1046 | 517 | 1063 | **131** | 139 |
| `adv/fuzz@2⁴⁰` | Xeon 6975P-C | 19 | 24 | 1346 | 606 | 1353 | **411** | 422 |
| | Neoverse-N2 | 31 | 36 | 1827 | 654 | 1846 | **533** | 540 |
| `t21/cross@10⁶` | Xeon 6975P-C | 24 | 29 | 1333 | 924 | 1349 | **491** | 501 |
| `adv/fuzz@2⁶⁰` (filtro quase nunca certifica) | Xeon 6975P-C | 19 | 24 | **1302** | 1300 | 1306 | 1309 | 1323 |
| `t21/overflow@1` | Xeon 6975P-C | 22 | 27 | 1040 | **964** | 1057 | 1133 | 1145 |

As tabelas dos 88 grupos por job estão nos artefatos (`desempenho-B.jsonl` e `perf-*.csv`).

### 3.2 Por rota (corpus original, 20.493 válidas)

Atenção: estratos diferentes têm casos diferentes. Compare só dentro da mesma linha.

| Estrato (n) | Xeon 6975P-C E / E2 / H2 / SEL | EPYC 7763 E / E2 / H2 | Neoverse-N2 E / E2 / H2 / SEL |
|---|---|---|---|
| E2 i64 provado, D ≤ 796 (5.561) | 140 / **21** / — / 26 | 188 / **30** / — | 68 / **23** / — / 29 |
| E2 i128 provado, D ≤ 1,3·10⁶ (4.947) | 150 / **76** / — / 81 | 201 / **105** / — | **72** / 87 / — / 93 |
| E resolve em i128 checked (16.545) | 130 / **71** | 176 / **98** | 64 / **58** |
| E2 recorre a E (9.985) | 592 / 602 / **568** / 576 | 922 / 932 / — | 720 / 731 / **685** / 692 |
| E com 512 bits (3.948) | **1324** / 1336 | **2111** / 2123 | **1727** / 1744 |
| H2 certifica (11.912) | 207 / 128 / **100** | 290 / 184 / **163** | 153 / 141 / **121** |
| H2 inconclusivo (8.581) | **583** / 586 / 644 | **909** / 912 / 1010 | **710** / 722 / 780 |
| H e H2 certificam: só o filtro, Hfiltro / H2filtro (11.912) | 318 / **100** | 474 / **163** | 364 / **121** |
| Corpus inteiro (20.493): F / E / H / E2 / H2 / SEL | 24 / 365 / 479 / 321 / 332 / **310** | 37 / 551 / 718 / **491** / 521 / — | 30 / 387 / 553 / 385 / 399 / **369** |
| 10⁶ consultas sorteadas (104 MB): F / E / H / E2 / H2 / SEL | 38 / 388 / 529 / 356 / 369 / **349** | 58 / 570 / 768 / **519** / 561 / — | 40 / 399 / 573 / 398 / 411 / **384** |

O EPYC 9V45 (1 job) segue o mesmo padrão. Os números estão nos artefatos.

**[resultado]**
- **Regime local, D ≤ 796.** O E2 i64 **exato** custa o mesmo que o Float64, nos mesmos casos:
  - Xeon: 16–22 ns contra F 15–19 e Fc 18–24;
  - EPYC 7763: 32 contra 33/37;
  - ARM: 19–25 contra 19–31 / 24–36.

  Em relação a E, é 5,9–6,7× mais rápido no x86 (estrato i64) e 3,0× no ARM. Em relação a H2 nos mesmos grupos, é 4–6× mais rápido.
- **Faixa i128, D ≤ 1,3·10⁶.**
  - x86: E2 é 1,9–2,0× mais rápido que E.
  - **ARM: o E2 i128 provado sem verificação foi 1,2× mais lento que o i128 checked de E** (87 contra 72 ns, nas duas runs). Não explicado (§3.4).
- **D grande, onde E precisa de 512 bits.** H2 é 2,7–9,5× mais rápido que E nesses grupos, conforme o grupo e a CPU. Exemplos:
  - `random@10⁶`: 8,0–9,5×;
  - `fuzz@2⁴⁰` e `wide@10000`: 2,7–3,5×;
  - `cross@10⁶`: 2,7–2,8×.

  Quando H2 **não** certifica, custa 10–11% mais que E (estrato inconclusivo, todas as CPUs); o filtro inútil custa 46–86 ns. Em `fuzz@2⁶⁰` e `overflow@1`, H2 empata com E ou fica até 10% atrás.
- **H (dinâmico).**
  - É o pior caminho no agregado: 1,3–1,4× o custo de E.
  - Nos mesmos casos em que os dois certificam, o filtro de H custa 2,9–3,2× o de H2.
  - Contudo, certifica mais que H2 (69% contra 53% das válidas), porque o filtro estático é mais folgado.
  - Por isso H vence E em alguns grupos de 512 bits (`random@10⁶`: 469 contra 874) e em `overflow@1`, mas perde para H2 em todos eles, exceto `overflow@1` (H 964 contra H2 1133) e `fuzz@2⁶⁰` (empate, 1300 contra 1309).
- **Agregado do corpus congelado.** As diferenças entre os caminhos exatos encolhem: SEL/E = 0,85 no x86 e 0,95 no ARM. **E2 sozinho fica só 2–4% acima de SEL** (Xeon 321 contra 310; ARM 385 contra 369; conjunto grande 356 contra 349 e 398 contra 384). O agregado é dominado pelos casos adversariais caros. **Não representa a prevalência no Sdom.**

**Taxas de rota por conjunto** (todas as linhas válidas; por grupo, em `aceite-A.jsonl`):

| Conjunto (n) | H2 certifica | H certifica | E2 i64 | E2 i128 | E precisa de 512 bits |
|---|---|---|---|---|---|
| esc (4.860) | 96% | 97% | 40% | 58% | 0,3% |
| t21 (1.321) | 91% | 93% | 34% | 33% | 12% |
| inv (10.068) | 42% | 54% | 24% | 15% | 17% |
| adv (4.252) | 42% | 51% | 18% | 4% | 50% |
| sup (13.776) | 45% | 72% | 15% | 20% | 23% |
| **Total (34.269)** | **53%** | **69%** | **22%** | **23%** | **21%** |

**[limite] Break-even da taxa de fallback: não calculado.** As rotas certifica e inconclusivo envolvem casos diferentes. Uma fórmula a partir delas combinaria custos de conjuntos incompatíveis, o que a continuidade §4 proíbe.

### 3.3 Hipótese sobre o custo do H dinâmico

**[resultado de código gerado]**

| Função | Conversões i128→f64 em software | Chamadas não inlinadas de aritmética T |
|---|---|---|
| `filtro` (H), x86 | 9 (`__floattidf`) | `tdot` ×13, `tmul` ×7, `tsub` ×5, `tcross` ×2 |
| `filtro` (H), ARM | 15 | mesmas |
| `h2_filtro` (H2), x86 | 1 | nenhuma |
| `h2_filtro` (H2), ARM | 12 + 1 (`__floatuntidf`) | nenhuma |

**[hipótese]** No ARM as conversões são quase iguais nos dois filtros (15 contra 13), e a razão de custo é a mesma do x86 (~3×). Isso **enfraquece** a hipótese das conversões como causa principal. A diferença que sobra é a aritmética T fora de linha, com `next_up` e propagação de erro por operação. **Não está isolado causalmente**: os dois filtros também têm estruturas de ramos diferentes.

### 3.4 Diferença entre x86 e ARM

**[resultado]**
- No estrato i128 checked, E custa 64 ns no ARM, contra 130 ns no Xeon e 176 ns no EPYC 7763.
- O assembly de `cg_exact` tem 596 instruções de multiplicação no ARM (`mul` + `umulh`/`smulh` por produto de 128 bits) contra 287 no x86.

**[limite]** Mais instruções e menos tempo: a explicação não é a contagem de instruções. Nenhuma causa foi medida. A lentidão do E2 i128 no ARM também não foi explicada.

### 3.5 Memória

**[resultado]**
- 0 alocações dentro dos laços cronometrados, em todos os modos e estratos (alocador contador).
- Tamanhos: consulta 104 B, `W` 64 B, `T` 16 B.
- RSS:
  - 16 MB no início;
  - 30 MB antes do conjunto grande;
  - 132 MB com 10⁶ consultas inteiras;
  - 233 MB com a cópia f64.
- No conjunto grande, em relação ao corpus aquecido (Xeon), E2 fica +11% e F +58%.

**[limite]** É memória do processo de bancada, não requisito do Sdom. Não extrapolei.

## 4. Ensaio C — redução inteira e traço Uint (run `49794876348`)

**[resultado] Aceite C.** Zero divergências; build release e build com `overflow-checks=on` deram saídas idênticas; as 10 saídas foram idênticas nos 4 jobs.

**C1 — somas com limiar estrito.**
- Corpus: 1.054 somas, que são as 744 do T22 (inteiras), 10 extremos (zero, `u64::MAX`, capacidade, limite de `split32`) e 300 somas perto de `2⁶⁴`.
- Métodos (8): `seq_checked` (o de uint.rs), `seq_u128`, faixas 4 e 8, árvore, `split32` e threads 2/4.
- 22.624 decisões, todas iguais ao oráculo.
- 872 situações de **capacidade insuficiente explícita**. Nenhuma foi convertida em "não disparo".
- Ao contrário do Float64 no T22, nenhum método ou ordem muda qualquer decisão.

**C2 — traço Uint.**
- Corpus: 184 casos e 35.543 instantes:
  - 56 casos do T20;
  - 5 casos do [contrato de fronteira](UINT-CONTRATO-DE-FRONTEIRA.md), incluindo o controle 0,75;
  - 40 cenários aleatórios, cada um em 3 ordens das chegadas simultâneas;
  - 3 casos de capacidade.
- `uint.rs`, sem modificação (blob registrado), e `UintR` com cada um dos 8 métodos (9 implementações no total) são **idênticos** à simulação independente do contrato em Python. A comparação cobre integração, restante, disparo, liberação, próximo despertar, expiradas e consumidas.
- 4.412 disparos.
- O caso `capacidade:intermediario` (`2⁶⁴−2`, expira 2, chega 3) termina em `2⁶⁴−1` **sem falha indevida**, porque uint.rs subtrai as expirações antes de somar as chegadas.
- Os 2 casos de capacidade real dão `Fault::Overflow` explícito.

**SIMD.** **[resultado de código gerado]**
- `cr_split32` é vetorizado no x86-64 padrão (`paddq` SSE2) e no ARM (`add`/`usra` NEON).
- Faixas u128, árvore e `seq_checked` não são vetorizados.

**[prova]** `split32` é exato. As metades alta e baixa de 32 bits somam ≤ n·(2³²−1) < 2⁶⁴ para n ≤ 2³². Acima disso, o resultado é capacidade explícita.

**Desempenho.** Medianas em ns por parcela, n = 1.024–65.536.

| | Xeon 6975P-C | EPYC 9V74 | Neoverse-N2 |
|---|---|---|---|
| `seq_checked` | 0,27–0,29 | 0,35–0,37 | 0,49–0,55 |
| melhor exato | `lanes4` 0,16–0,20, `split32` 0,17–0,18 | `lanes4` 0,23–0,24 | `lanes8` 0,22–0,27, `split32` 0,28–0,32 |
| ganho | 1,4–1,8× | 1,5× | 1,9–2,2× |

O ganho de 4–8× que o Float64 em faixas teve no T22 **não se reproduz** com inteiros exatos.

**Threads.** Criar e juntar threads custa ~50–150 µs por redução, conforme o número de threads.
- Só compensa a partir de ~10⁶ parcelas numa única redução: Xeon 0,21 contra 0,33 ns por parcela; com 1,6·10⁷ parcelas, 0,14–0,19 ns contra 0,36–0,58.
- Com muitas unidades independentes (100–10.000, lotes de 1–1.024, threads criadas a cada rodada), as threads foram **piores em todos os casos**, de 1,2× a 7× mais lentas que uma thread só.
- **[limite]** Não testei pool persistente nem escalonamento causal multicore (T31–T36).

**uint.rs completo.** 35–156 ns por incidência, conforme lote e CPU. **[hipótese]** O custo vem da agenda (BTreeMap/HashSet), não da soma. Não medi isso separadamente.

**Réplicas.**
- ARM: forward e reverse com razão de 0,92 a 1,08 entre os jobs.
- x86: os dois jobs caíram em Xeon 6975P-C e EPYC 9V74, sem réplica homogênea.

## 5. Comprimento→atraso (continuidade §7: viabilidade, não regra)

**[prova]** A política candidata de teto é: n é o menor inteiro ≥ 0 com `(n·p)² ≥ Q·q²`.
- Ela equivale a `n = ⌈⌈√(Q q²)⌉ / p⌉`, com raiz inteira exata (`u128::isqrt`) e sem arredondar o comprimento.
- `Q > 0` implica `n ≥ 1`.
- Capacidade explícita quando `Q q²` não cabe em u128 ou `n > u64::MAX`; `t0 + n` é verificado.

**[resultado]** 504 casos: fronteiras de igualdade com `±1`, pequenos, aleatórios e de capacidade, com 10 velocidades `p/q` de 1/1 a (2³²−1)/1 e 1/(2³²−1).
- Zero divergências do exato contra o oráculo, que confere também a minimalidade de n.
- 0 violações de monotonia.
- 8 capacidades explícitas.

Controles, dentro de 496 casos:

| Controle | Diverge | Adiantado | Atrasado |
|---|---|---|---|
| Duas quantizações (comprimento arredondado, depois teto) | 142 | 121 | 21 |
| Float64 direto | 41 | 26 | 15 |

Nenhum controle produziu atraso zero com `Q > 0`, e nenhum violou a monotonia neste conjunto. Erro de cálculo e discretização ficam separados assim:
- o exato só tem a discretização do teto;
- o erro de duas quantizações é o arredondamento do comprimento;
- o erro do Float64 é o arredondamento da raiz e da divisão.

Custo por conversão (Q < 2⁴⁰ … Q < 2¹⁰⁰):

| | exato | duas quantizações | Float64 |
|---|---|---|---|
| Xeon 6975P-C | 23–31 ns | 21–30 ns | 11–12 ns |
| EPYC 9V74 | 28–40 ns | 26–39 ns | 16 ns |
| Neoverse-N2 | 23–42 ns | 23–41 ns | 11 ns |

**[limite]** Segmento retilíneo e velocidade constante representada por razão. Não cobre soma de comprimentos, percursos poligonais ou curvos, nem velocidade variável.

**[decisão de Paulo]** Política de teto ou outra, quantum, acumulação e origem: tudo fica para o T23.

## 6. Pergunta decisória e recomendação para CPU (decisão de Paulo)

> A arquitetura híbrida preserva as decisões constitutivas no domínio demonstrado e conserva vantagem de desempenho sobre o caminho inteiramente exato, considerando todo o custo?

**Preservação.** Sim, para todas as variantes testadas (E, H, E2, H2, H2-E2, SEL) **[prova + resultado]**. F não preserva.

**Vantagem do híbrido.**
- **H dinâmico:** **não**. É o mais caro no agregado e perde para H2 nos grupos de 512 bits, exceto `overflow@1` e `fuzz@2⁶⁰`.
- **H2 estático:** depende da faixa.
  - Nas faixas locais e médias, **não** tem vantagem: E2 é 4–6× mais barato.
  - Tem vantagem **apenas** onde o exato precisaria de 512 bits: 2,7–9,5× mais rápido quando certifica.
  - Custa 10–11% a mais quando não certifica.

**Achado principal (resultado, não decisão):** com a faixa provada, o inteiro exato (E2 i64) custa o mesmo que o Float64 bruto no regime local. Nesse regime, **segurança e eficiência deixaram de competir**.

**Recomendação técnica** (proposta, não adoção) para o núcleo CPU, em ordem de simplicidade:
1. **E2** (inteiro por faixa provada, com recurso a E).
   - É o mais simples: uma única prova (faixas inteiras mais E).
   - Fica só 2–4% acima de SEL no agregado congelado.
   - **No ARM, na faixa i128**, vale considerar o checked de E em vez do i128 provado, ou investigar antes.
2. **SEL** (E2 até `D ≤ 1,3·10⁶`, que são 130 µm em 100 pm; acima disso, H2 e depois E).
   - Vale a pena só se cenas reais tiverem muita geometria extensa e quase degenerada.
   - Acrescenta a prova de H2 e mais código para auditar.

O critério da continuidade prefere simplicidade quando o desempenho é indistinguível. A escolha entre 1 e 2 depende da prevalência real de `D > 1,3·10⁶` e de casos quase degenerados no Sdom, que **não foi medida**.

## 7. Pendências

- **GPU:** ver [T21-T22-PENDENCIAS-GPU.md](T21-T22-PENDENCIAS-GPU.md). Nada foi medido nem aprovado.
- **T23:** comprimento→atraso (§5), quantum espacial e temporal, acumulação. Não iniciado.
- **Bibliografia:** verificar Higham (modelo de arredondamento) e Shewchuk/CGAL (precedente de filtros) em fase autorizada. Nenhuma alegação de originalidade.
- **ARM:** explicar o i128 provado mais lento que o checked; isolar o custo do filtro dinâmico (§3.3).
- **Prevalência:** medir a distribuição de `D` e de casos quase degenerados em cenas reais, para escolher entre E2 e SEL.
- **Réplicas x86 homogêneas do Ensaio C:** pendentes. O GitHub atribuiu modelos diferentes aos dois jobs.

## 8. Checklist dos 70 testes

**21/70, sem alteração.** Este complemento não cria novo T nem fecha nenhum T por si:
- T21 já estava concluído no escopo comparativo;
- T22 continua "executado, aguardando revisão" (CPU) com a pendência de GPU.

## 9. Rastreabilidade

- **Fontes:**
  - `auditoria/benchmarks/cg-geometria.rs`, `cg-oraculo.py`, `cg-limites.py`, `cg-crescimento-manifesto.json`;
  - `cr-reducao.rs`, `cr-oraculo.py`;
  - workflows `.github/workflows/cg-geometria.yml` e `cr-reducao.yml`.
- **Commits:**
  - `aa7afe5` A/B v1;
  - `26d9edd` continuidade;
  - `bdfae8d` Ensaio C;
  - `fbf8f9b` SEL.
- **Evidências:** [evidencias/2026-12-16-cg](evidencias/2026-12-16-cg).
  - 24 ZIPs (4 runs), cada um conferido contra o digest SHA-256 do serviço (`manifest.tsv`, coluna `conferido = ok`) e com `SHA256SUMS`.
  - SHA-256 do `manifest.tsv`: `0190d16228ff0f500ddc3092e55274cba8b520be1e925b819f07cfe753b22671`.
- **Hashes fixados do corpus original:**
  - `cg-fixtures.csv`: `55951952f2a02a6fde5c08c00f0ab8f8ffafff4a5bce00e6aefeb0ae46d7830e`;
  - `cg-meta.json`: `6bc0d18b8df6f32503363648e95d176fbb0528fc2d5cfd2e2f7d507c802f1329`.
- **Constantes geradas:**
  - `h2const.rs`: `efd9832eb05dd1755298d5efffaa4e1bda1d68effcc9fa379ef2a2fa90595a61`;
  - `limites.json`: `36f827a96582291983e478698c121580f5544169259fa0376682b04b44c07c7a`.
