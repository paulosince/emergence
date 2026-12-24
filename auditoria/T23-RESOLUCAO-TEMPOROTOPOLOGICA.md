# T23 · Resolução temporotopológica efetiva

**Data:** 16/12/2026 · **Execução:** Claude (Claudinha), conforme `PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md` (branch `auditoria/arquitetura-v20`). Decisão vigente de Paulo: **E2**.
**Estado:** **concluído como caracterização** (aprovado por Paulo em 19/12/2026: "Aprovo o T23, pode iniciar a T24"); nenhuma escala ou política foi demonstrada suficiente. Antes: executado; aguardava apreciação de Paulo. Revisado em 16/12 para retirar sugestões de aceitar perda e de escolher entre suprimir e fabricar disparos (§6.1). **Placar após a aprovação: 23/70** (era 22/70 após o fechamento do T22 em 16/12). Os subensaios T23-A a T23-E não são novos T.
**Branch:** `claude/t23-resolucao`, criada a partir de `9f9885d` (topo do PR #30, `claude/geometria-certificada`). O PR #30 está empilhado sobre o PR #29 (`claude/festive-fermat-iee0r9`, T22).
**Bancada:** [oráculo e gerador](benchmarks/t23-oraculo.py), [bancada Rust](benchmarks/t23.rs) e [workflow](../.github/workflows/t23-resolucao.yml). A bancada usa o contrato `uint.rs` sem alteração, o predicado E2 de `cg-geometria.rs` e as constantes fixadas por hash.
**Evidências:** [evidencias/2026-12-16-t23](evidencias/2026-12-16-t23): 10 ZIPs (duas tentativas da mesma run), `manifest.tsv`, `SHA256SUMS`, [agregados e scripts](evidencias/2026-12-16-t23/analise) e [figuras](evidencias/2026-12-16-t23/figuras).

Na execução de 16/12, nenhuma política entrou no motor, não houve simulação de GPU e o Sdom canônico permaneceu intacto. [Em 19/12, Paulo autorizou a preparação do T24](../docs/checklist-contato-aceite-2026-12-19.md).

Legenda:
- **[resultado]**: medido nesta run.
- **[prova]**: argumento matemático.
- **[derivação nossa]**: conta própria, não tirada da literatura e não revisada por terceiros.
- **[hipótese]**: explicação não demonstrada.
- **[limite]**: o que não foi coberto.
- **[limite]** também marca limitações de representação que a implementação ainda não registra.

---

## 1. Resumo executivo

> **Revisão de 16/12/2026, após os imperativos de Paulo** (§6.1). A primeira versão deste relatório sugeria aceitar perdas por discretização e oferecia a escolha entre suprimir e fabricar disparos. Essas sugestões foram **retiradas**: ambas violam a autonomia representacional do Sdom, que é a propriedade investigada. Os resultados medidos não mudaram. Mudou a leitura deles: nenhuma escala testada está demonstrada suficiente.

| Pergunta | O que os testes mostram | Leitura à luz dos imperativos |
|---|---|---|
| **Escala de tempo** | **[resultado]** Com 1 ns e `ne-fim`, os cenários com divergência na sequência de conjuntos consumidos vieram de eventos construídos abaixo de 1 ns ou a meio quantum. Nenhum dos cenários aleatórios divergiu nesse critério em 1 ns. O erro de instante medido no prefixo pareado foi ≤ 3,3 ns. Com `ne-fim`, houve 17 cenários com divergência em 1 ns, 11 em 1 ps e 1 em 1 fs. Este último é um caso de meio quantum construído na própria grade de 1 fs. Com `u64`, o tick não muda o custo, só o horizonte: 1 ns cobre 584 anos, 1 ps cobre 213 dias e 1 fs cobre 5,1 h. Um cenário de 1 ano já estoura a capacidade em 1 ps. | **Nenhum tick testado está demonstrado suficiente.** Em todos eles, quando a diferença física é menor que o tick, a grade decide o disparo sem registrar que não podia decidir (traço a). Com espaço a 100 pm, o erro espacial de atraso (q_s/v = 100 ps a 1 m/s) domina abaixo de ~100 ps, então o tempo não pode ser estudado separado do espaço. |
| **Escala espacial** | **[resultado]** No envelope V20.4 (1000 consultas), as decisões coincidem com a referência a partir de 10 nm. Nas famílias adversariais (fronteira, crescimento, translação fora da grade) há divergências até 10 pm e só zeram em 1 pm. Essas famílias põem deliberadamente diferenças abaixo do quantum, então nenhuma grade finita as resolve todas. Custo do E2 no envelope: 100 nm em i64 custa ≈ Float64 (23–38 ns); 10 nm–100 pm em i128 custa 66–99 ns; 10 pm custa 85–139 ns; 1 pm (rota E) custa 373–569 ns. | **Nenhuma grade testada está demonstrada suficiente.** A convergência do envelope mostra só que aquele corpus finito não tem casos perto da fronteira, não que eles não ocorram na dinâmica. Em qualquer grade, uma penetração menor que o quantum vira tangência, e a ligação e a malha à frente desaparecem sem registro (traço b). 100 pm continua sendo a unidade de trabalho provisória dos ensaios; não foi validada como escala do modelo. |
| **Estratégia de atraso** | **[resultado]** Em 100 pm × 1 ns, a política `teto` (teto por segmento) nunca antecipa em relação à geometria quantizada, mas acumula até **+950 ticks** em caminhos de 1000 segmentos e depende da partição em **48/48** caminhos. A política `teto-sub` (resíduo em subticks ao longo do caminho) fica em **[−0,52; +1,86] ticks**, com dispersão por partição ≤ 1 tick (15/48). Ela também nunca antecipa a geometria quantizada, mas antecipa o físico em 185/13.350 chegadas (`teto`: 82). Custo por salto: 13,9 vs 23–25 ns. `piso` e `arred` antecipam muito. | **Nenhuma política testada preserva o instante físico de chegada.** `teto` erra cada vez mais com o número de segmentos e depende de como o caminho é partido, o que é uma relação causal alterada pela implementação. `teto-sub` limita o erro, mas ainda antecipa o físico por causa da quantização espacial. `piso` e `arred` antecipam por construção. Nenhuma é adotada. |
| **Escala de magnitude** | **[resultado]** Com entradas exatamente representáveis, a decisão é exata em qualquer escala. Em ×10⁶ e ×10⁹ só divergem entradas com resolução abaixo da escala (ε = 10⁻⁹, 10⁻¹², 1/(3·10⁹) e o caso de 1000 × 10⁻³ + 10⁻¹²). `teto` na magnitude **fabrica disparos** (3 × 1/3 dispara; o limiar estrito não dispara). Arredondar ao mais próximo ou para baixo **suprime disparos**. Em ×10⁹, um caso (2·10¹⁹) estoura o `u64`. | **Fabricar e suprimir são igualmente inadmissíveis.** Uma escala só serve se representar exatamente as magnitudes que a dinâmica gera. Quando uma entrada não é representável (1/3 em escala decimal), a implementação não pode decidir o disparo: o caso tem de ser registrado como incapacidade da implementação. Que magnitudes a dinâmica gera é pergunta do modelo, não da engenharia. |

**O que está demonstrado:**
- **Correção (eixo A):** zero divergências do oráculo no mesmo quantum, política e entrada. Foram 140.525 consultas geométricas, 4.820 cenários temporais, 6.384 instâncias de atraso, 1.207 traços integrados e 1.020 cenários de magnitude.
- **Reprodutibilidade:** traços idênticos em release e com overflow-checks, entre x86 e ARM, e nas duas tentativas.
- **Caracterização:** onde e quanto cada grade e política muda decisões e erros (eixo B).

**O que é hipótese:**
- que o corpus represente a dinâmica real (o perfil V20.4 é analítico; ver §3.4);
- que as divergências abaixo do quantum sejam irrelevantes para o conteúdo;
- que o custo do bench integrado represente o motor (o escalonador é instrumental).

---

## 0. Runs e réplicas

| Run | Tentativa | Commit | Jobs | CPU |
|---|---|---|---|---|
| [49844833162](https://github.com/paulosince/emergence/actions/runs/49844833162) | 1 | `3385eae` | falhou (SyntaxError no verificador A) | — |
| [49845858866](https://github.com/paulosince/emergence/actions/runs/49845858866) | 1 | `20199bb` | 4 + comparação, verdes | x86: EPYC 9V74 e EPYC 7763; ARM: Neoverse-N2 ×2 |
| 49845858866 | 2 (rerun) | `20199bb` | 4 + comparação, verdes | x86: Xeon 6973P-C e Xeon Platinum 8573C; ARM: Neoverse-N2 ×2 |

A falha da primeira run foi um parêntese trocado no verificador. Foi corrigido sem mudar fórmula nem dado, junto com o refinamento de 1024 bits no verificador C. A falha não foi promovida a resultado.

**Réplicas.**
- **x86:** o GitHub nunca repetiu o modelo nos 4 jobs x86, então cada modelo x86 tem uma réplica só e os modelos não são combinados entre si. O orçamento (1 run + 1 tentativa extra) acabou e não houve nova insistência.
- **ARM:** 4 réplicas de Neoverse-N2.

**Correção (as duas tentativas).** Os 31 arquivos de correção têm hash idêntico nos 8 jobs: fontes, fixtures, traços com e sem overflow-checks, `atraso504` e verificações A–E. O `atraso504` é idêntico ao [`atraso-cr.csv`](evidencias/2026-12-16-cg) preservado (regressão).

---

## 2. Eixo A — correção (obrigatória)

| Subensaio | Instâncias | Violações | Builds release × overflow-checks |
|---|---|---|---|
| T23-A espaço | 140.525 consultas (7 grades × famílias) + 16 trajetórias subcélula | **0** | idênticos |
| T23-B tempo | 4.820 cenários (241 × 5 grades × 4 políticas) | **0** | idênticos |
| T23-C atraso | 6.384 instâncias (133 caminhos × 3 velocidades × 16 combinações) | **0** | idênticos |
| T23-D integrado | 1.207 traços (71 redes × 17 combinações) | **0** | idênticos |
| T23-E magnitude | 1.020 cenários (85 × 4 escalas × 3 políticas) | **0** | idênticos |

Os oráculos em Python são independentes:
- espelho do contrato Uint;
- espelho exato das políticas de atraso;
- somas de raízes certificadas por limites `isqrt` de 64 bits, refinados a 1024 bits; o que não fecha fica "inconclusivo" e não é contado como acerto.

Em todas as grades e famílias:
- capacidade excedida apareceu como registro explícito (`CAP`, `FALHA:Kind`), nunca como estouro silencioso;
- a AABB teve **zero falsos negativos**.

---

## 3. Eixo B — fidelidade (convergência e divergências)

Divergência de disparo ou de topologia é **resultado crítico**, mesmo quando explicada pela discretização. Não foi criada nenhuma tolerância percentual. Quando não há base para tolerância, o resultado fica como caracterização.

### 3.1 T23-A · espaço

![Decisões que mudam com a grade](evidencias/2026-12-16-t23/figuras/t23a-convergencia-espacial.svg)

**Decisões binárias diferentes da referência racional** (política: mais próximo; formato `n` ou `omitidas/indevidas`):

| Grade | Envelope V20.4 (1000) | Fronteira (228) | Crescimento: consultas (504) | Crescimento: escolha muda (84 grupos) | Translação fora da grade (736) | Regular (1400) | Erro espacial máx. |
|---|---|---|---|---|---|---|---|
| 1 µm | 131 (99 omitidas / 32 indevidas) | 105 | 131 | 60 | 65 | 606 | 500 nm |
| 100 nm | 10 (6/4) | 102 | 116 | 55 | 99 | 467 | 50 nm |
| 10 nm | **0** | 87 | 46 | 34 | 51 | 345 | 5 nm |
| 1 nm | **0** | 67 | 31 | 23 | 62 | 202 | 500 pm |
| 100 pm | **0** | 53 | 16 | 12 | 32 | 68 | 50 pm |
| 10 pm | **0** | 31 | 16 | 12 | 27 | 8 | 5 pm |
| 1 pm | **0** | 18 | 0 | 0 | 0 | 1 | 0,5 pm |

- **[resultado] Fronteira por δ.** Em 100 pm diferem:
  - 135/138 casos abaixo do quantum;
  - 1/39 casos com δ = 0;
  - 1/114 casos acima de meio quantum.

  Em 1 pm: 51/51 abaixo do quantum e 0 nos demais.
- **[derivação nossa]** Com quantização ao mais próximo, a distância muda no máximo √3·q (argumento de Hausdorff sobre os extremos), e o raio muda no máximo q/2. Logo, uma margem física acima de ≈ **2,23 q** (223 pm em 100 pm) não muda de sinal. Isso é compatível com o único caso acima de meio quantum que mudou. Confiança média: a conta não está formalizada no CG-PROVA e não foi revisada.
- **[resultado] Convergência (primeira grade que deixa de divergir).**
  - Envelope: 861/1000 nunca divergem; 129 só divergem em 1 µm; 10 divergem até 100 nm.
  - Degenerado e fronteira: há casos que ainda divergem em 1 pm.
  - Conclusão: nenhuma grade finita fecha as famílias que põem δ abaixo do quantum. Isso é esperado, não falha.
- **[resultado] Movimento subcélula** (16 trajetórias × 7 grades × 2 políticas):
  - a política incremental, que soma o passo já quantizado, **perde o movimento inteiro** quando o passo é menor que meio quantum ("nunca toca"), em todas as grades até 1 pm, para d = 300 fm;
  - a política absoluta, que quantiza a posição acumulada, atrasa o contato por poucos passos (em 100 pm, até 147 passos com d = 300 fm) e nunca perde o contato em 100 pm;
  - **[limite]** as duas políticas deixam a grade decidir o contato: a incremental o suprime, a absoluta o atrasa. Nenhuma é adotada.
- **[resultado] AABB.** Zero falsos negativos. Os falsos positivos crescem com o refinamento, de 1235 em 1 µm a 2000 em 1 pm, porque a grade fina distingue mais casos próximos.
- **[resultado] Rotas E2 no envelope.** D vai de 2 a 30,9 µm.
  - 1 µm e 100 nm: tudo em i64.
  - 10 nm: 281 i64 e 719 i128.
  - 1 nm e 100 pm: tudo em i128 provado.
  - 10 pm: 633 i128 e 367 na rota E.
  - 1 pm: 855 na rota E em i128 e 145 em 512 bits.
- **Limites de E2 em unidades físicas:**

| Grade | i64 (D ≤ 796) | i128 provado (D ≤ 1.295.441) |
|---|---|---|
| 1 µm | 796 µm | 1,30 m |
| 100 nm | 79,6 µm | 129,5 mm |
| 10 nm | 7,96 µm | 12,95 mm |
| 1 nm | 796 nm | 1,30 mm |
| **100 pm** | **79,6 nm** | **129,5 µm** |
| 10 pm | 7,96 nm | 12,95 µm |
| 1 pm | 796 pm | 1,30 µm |

### 3.2 T23-B · tempo

**Totais por grade e política, somando as famílias.** O [verificador de tempo](benchmarks/t23-oraculo.py#L690-L728) soma um ao contador `disparos_divergem` por cenário cuja sequência de conjuntos de incidências consumidas difere da referência. Várias emissões afetadas no mesmo cenário contam uma vez. Desvios apenas de instante ficam fora desse contador. O erro temporal cobre o prefixo pareado anterior à primeira diferença entre conjuntos. Empates e inversões contam pares de instantes. [Exemplo de leitura e conferência de 19/12/2026](https://github.com/paulosince/emergence/blob/5146c2139cba042a44509f90a79bba3f8b177c20/auditoria/revisao/conferencias.md#t23).

| Grade | Política | Cenários com sequência divergente | Empates fabricados | Inversões de ordem | Falhas Zero* | Erro máx. do instante |
|---|---|---|---|---|---|---|
| 1 ms | ne-fim | 167 | 218.984 | 0 | 164 ZeroRefractory + 32 ZeroDuration | 1 ms |
| 1 µs | ne-fim | 41 | 647 | 0 | 17 + 18 | 3,6 µs |
| 1 µs | ne-dur | 42 | 642 | **6** | 17 + 18 | 3,6 µs |
| **1 ns** | ne-fim | **17** | 101 | 0 | 12 ZeroDuration | **3,3 ns** |
| 1 ns | teto | 10 | 90 | 0 | 12 | 6,4 ns |
| 1 ns | piso | 13 | 90 | 0 | 12 | 9,3 ns |
| 1 ps | ne-fim | 11 | 56 | 0 | 6 | 3,3 ps |
| 1 fs | ne-fim | 1 | 3 | 0 | 0 | 3,3 fs |

Leitura:
- **[resultado]** Em 1 ns com `ne-fim`, os 17 cenários com sequência divergente vêm de duas famílias. `contrato-fronteira` (9) traz janelas que expiram exatamente no instante de outra chegada (por exemplo, `b:expfim:1ms:5`, referência em 13 ms). `meio-quantum` (8) traz instantes a meio tick.
- Dos 100 cenários aleatórios, nenhum apresentou essa divergência em 1 ns com `ne-fim`. Em 1 µs, nove cenários a apresentaram.
- O erro de instante ≤ 3,3 ns em 1 ns é ~3 ticks, não ≤ 1 tick. **[hipótese]** Ele vem do arredondamento do período refratário somado ao longo de ciclos. Não verificado caso a caso.
- O único caso em 1 fs é `b:meio:1fs:0`, construído a meio tick da própria grade de 1 fs.
- **[resultado]** Inversões de ordem só ocorrem com `ne-dur` (arredonda a duração em vez do fim). As políticas monótonas não invertem.
- Em 1 ms, os períodos refratários e as durações caem a zero (falhas ZeroRefractory e ZeroDuration), o que torna 1 ms inviável como grade.
- **[resultado] Horizonte.** O cenário de 1 ano estoura a capacidade de entrada em 1 ps e em 1 fs (o registro `CAP` é explícito). Um início em 1 s + 1/3 µs não fica alinhado em 1 µs, 1 ns, 1 ps e 1 fs. Capacidade do `u64` por tick: 1 µs = 584.542 anos; **1 ns = 584 anos**; 1 ps = 213,5 dias; 1 fs = 5,12 h.
- **[derivação nossa] Acoplamento tempo–espaço.** Um quantum espacial q_s produz erro de atraso ≈ q_s/v. Em 100 pm a 1 m/s isso dá 100 ps; a 20 m/s, 5 ps. Em 1 ns, o tick domina sempre que v ≥ 0,1 m/s. Em 1 ps, o espaço domina, o que o T23-C e o T23-D confirmam (abaixo).

### 3.3 T23-C · distância → atraso

**Combinação de trabalho 100 pm × 1 ns.** 13.350 chegadas (133 caminhos × 3 velocidades); partição testada em 48 caminhos. "Antecipa (geometria quantizada)" conta chegadas mais cedo do que o atraso calculado sobre a geometria já quantizada; "–" quer dizer nenhuma.

| Política | Antecipa o físico | Antecipa a geometria quantizada | Erro vs físico (ticks) mín / mediana / máx | Depende da partição | Maior dispersão | Saltos de 0 tick com comprimento > 0 | Custo por salto (EPYC 9V74 / N2) |
|---|---|---|---|---|---|---|---|
| `teto` | 82 | – | −0,05 / 17,7 / **+950** | **48/48** | 950 | 315 | 13,9 / 13,9 ns |
| `teto-sub` | 185 | – | **−0,52 / 0,50 / +1,86** | 15/48 | **1** | 875 | 23,4 / 25,3 ns |
| `duas` | 84 | 363 | −0,07 / 16 / +950 | 48/48 | 950 | 315 | 11,7 / 14,2 ns |
| `arred` | 5.202 | 5.623 | −474 / 0 / +429 | 48/48 | 500 | 778 | 11,4 / 11,1 ns |
| `piso` | 12.075 | 12.020 | −857 / −16,8 / +0,04 | 48/48 | 857 | 1.415 | 9,3 / 7,6 ns |
| `f64` (controle) | 82 | – | igual a `teto` | 48/48 | 950 | 315 | 11,1 / 8,1 ns |
| `f64-acum` (controle) | 207 | – | −0,52 / 0,48 / +1,86 | 9/48 | 1 | 876 | 11,9 / 7,9 ns |

- As antecipações de `teto` e `teto-sub` contra o físico vêm da quantização espacial (o comprimento quantizado é menor que o físico); não vêm do cálculo. Nenhuma das duas antecipa a geometria quantizada.
- Os 315 saltos de zero tick existem porque, em 100 pm, segmentos físicos muito curtos quantizam para comprimento zero.
- `teto-sub` adiciona saltos intermediários de zero tick, porque o resíduo acumulado ainda não completou um tick.
- **[limite]** Não verifiquei se algum atraso **total** de Upro chega a zero com `teto-sub`. O integrado (T23-D) usa `teto`, em que atraso zero é falha explícita.
- Os controles Float64 reproduzem as inteiras correspondentes nesta combinação, mas não são candidatos: a exatidão não é negociável.

**Outras combinações** (o erro máximo vs físico mostra quem domina):
- **1 pm × 1 ns:** `teto` vai até +950 ticks; `teto-sub` fica em [0; +1,0] ticks com 3 antecipações. O tempo domina.
- **100 pm × 1 ps:** `teto-sub` fica em [−647; +1164] ticks. A grade espacial de 100 pm vale 100 ps a 1 m/s, o que é ~650 ticks de 1 ps: **o espaço domina**. Refinar o tempo sem refinar o espaço não ajuda.
- **1 µm × 1 ns:** erros até +49.000 ticks em todas as políticas, porque 1 µm a 1 m/s equivale a 1 µs.
- **1 ms:** `arred` e `piso` antecipam quase tudo (13.342 e 13.347 chegadas).

### 3.4 T23-D · traços integrados (pequenos, não é o motor)

**Como interpretar as redes divergentes.** O [verificador de fidelidade](benchmarks/t23-oraculo.py#L951-L985) compara, por Uint, a sequência dos conjuntos de identificadores consumidos nos disparos. Uma emissão a mais ou a menos, ou uma diferença nesses conjuntos, conta para a coluna de redes divergentes. Um desvio isolado de horário não entra nessa coluna. As ligações diferentes têm contagem própria. O maior desvio em ns é truncado para inteiro e considera as emissões pareadas até a primeira diferença de cada Uint. Assim, as 61 redes restantes na grade de 100 pm e 1 ns não receberam certificado de equivalência temporal. A atribuição de causa no código é um diagnóstico por condição da grade, sem isolamento causal de todos os mecanismos.

**Redes divergentes (de 71) e disparos (referência 534)**

| Espaço × tempo | Redes divergentes | Ligações diferentes | Disparos na grade | Erro máx. do disparo |
|---|---|---|---|---|
| 1 µm × 1 fs | 16 | 16 | 530 | 3,5 µs |
| 100 nm × 1 fs | 15 | 15 | 531 | 247 ns |
| 1 nm × 1 ns | 12 | 12 | 526 | 7 ns |
| **100 pm × 1 ns** | **10** | 9 | 528 | 7 ns |
| 100 pm × 1 ps | 10 | 9 | 526 | < 1 ns |
| 10 pm × 1 ns | 8 | 6 | 530 | 7 ns |
| 1 pm × 1 fs | 3 | 3 | 531 | < 1 ns |
| 100 pm × 1 µs | 18 | 9 | 495 | 5,65 µs |
| 1 pm × 1 ms | 57 (falhas Zero) | 3 | 0 | — |

- **Divergências em 100 pm × 1 ns, por família:**
  - `contato`: 3 redes; os disparos caem de 10 para 4;
  - `seleção`: 3 redes; 6 ligações mudam e o total de disparos fica igual;
  - `duas`: 2 redes; 9 → 7 disparos;
  - `cadeia`: 1 rede; 42 → 45 disparos, ou seja, **3 disparos extras**;
  - `três caminhos`: 1 rede; 8 → 7 disparos.
> **Correção de 16/12 — regra de contato.** A regra usada no T23-D ("liga se a distância ponta–soma for estritamente menor que o raio; tangência não liga") **é uma convenção sintética escolhida por Claude**, não uma regra do modelo. Foi tirada do predicado `safe` da V20.4, que serve para **impedir interpenetração de ramos durante o crescimento** (lá, tangência significa "pode continuar crescendo"), e reaproveitada com consequência invertida. Além disso, a bancada V20.2 (`bancada-v20/rodar-v202.mjs`) já separa **contato** (a ponta atravessa a superfície da Uint) de **acoplamento** (só ocorre com aceite, por compatibilidade temporal de marcas; na recusa, a ponta se afasta), enquanto o T23-D tratou contato como ligação imediata e usou geometria estática, sem a ponta continuar crescendo. Por isso os resultados das famílias `contato` e `seleção` e o traço (b) **valem só sob essa convenção**: mostram que a grade pode mudar a classificação geométrica abaixo do quantum, não como o modelo estabelece ligações. A definição de contato e de estabelecimento de relação cabe ao modelo.

- **Contato (sob a convenção acima):** penetrações de −10 pm, −1 pm e −1 fm não são detectadas em 100 pm; −100 pm é detectada.
- Nenhuma separação virou contato, exceto em 1 µm.
- Em 1 pm × 1 fs ainda divergem `contato` (−1 fm), `seleção` e `três caminhos`. Neste último o erro espacial de atraso (1 pm a 1 m/s = 1 ps) supera o tick de 1 fs.

**[limite] Perfil V20.4.** Lendo `rodar.mjs` (commit `0e5121…`): diâmetro 2 µm e passo ≤ 20 µm, o que sustenta o envelope de D entre 2 e 30,9 µm. Não há traços de consultas preservados das cenas V19/V20.x, então o perfil medido em cena real fica **pendente** para o motor representativo. A decisão por E2 não foi reaberta. SEL não foi reconsiderada, porque não há evidência de prevalência.

### 3.5 T23-E · magnitude

O [verificador de magnitude](benchmarks/t23-oraculo.py#L739-L758) também soma uma unidade por cenário divergente. Aqui compara a lista completa de disparos. As colunas de suprimidos e extras somam as diferenças de comprimento entre as listas, separadas por sentido. Duas listas podem divergir e ter o mesmo tamanho.

| Escala | Política | Cenários com lista divergente | Disparos suprimidos | Disparos extras | Contribuições zeradas |
|---|---|---|---|---|---|
| ×10 | ne | 9 | 12 | 0 | 2.458 |
| ×10 | teto | 6 | 3 | **181** | 0 |
| ×10³ | ne | 6 | 5 | 0 | 81 |
| ×10⁶ | ne | 4 | 4 | 0 | 1 |
| ×10⁶ | teto | 1 | 0 | 1 | 0 |
| ×10⁹ | ne | 3 | 3 | 0 | 1 |
| ×10⁹ | teto | 1 | 0 | 1 | 0 |

- **[resultado]** Em ×10⁶, as divergências são todas de entradas mais finas que 10⁻⁶:
  - `perto-limiar` com ε = 10⁻⁹, 10⁻¹² e 1/(3·10⁹);
  - `longa:1`, em que 1000 × 10⁻³ fica exatamente no limiar e um 10⁻¹² o ultrapassaria.
- Em ×10⁹ só sobram ε = 10⁻¹² e 1/(3·10⁹), além de `longa:1`.
- O caso de 2·10¹⁹ estoura a capacidade de entrada em ×10⁹, com registro explícito.
- **[resultado]** `teto` faz 3 × 1/3 disparar em todas as escalas, contra o limiar estrito; em ×10 cria 180 disparos extras na família `longa`.

---

## 4. Custo e capacidade

Mediana em ns por operação, 15 lotes (7 no integrado), após aquecimento, com `taskset`. Zero alocações em `geo` e `atraso`. RSS máximo do processo de bench: 110,9–111,4 MB em todos os jobs. **Cada modelo x86 tem uma só réplica.**

![Custo E2](evidencias/2026-12-16-t23/figuras/t23a-custo-e2.svg)

**Geometria no envelope V20.4, mesma sequência de consultas:**

| Grade | Rota E2 | EPYC 9V74 | EPYC 7763 | Xeon 6973P-C | Xeon 8573C | Neoverse-N2 (4 réplicas) | Float64 (controle, mesmas CPUs) |
|---|---|---|---|---|---|---|---|
| 1 µm | i64 | 23,4 | 27,6 | 29,4 | 32,3 | 26,6–27,5 | 27,5–39,4 |
| 100 nm | i64 | 23,1 | 28,1 | 25,6 | 37,6 | 25,8–26,2 | 26,7–38,9 |
| 10 nm | i64/i128 | 65,6 | 79,8 | 66,3 | 76,8 | 71,4–71,9 | 27,0–38,1 |
| 1 nm | i128 | 81,2 | 98,9 | 77,2 | 92,5 | 84,0–85,7 | 29,4–36,9 |
| **100 pm** | i128 | **79,1** | 96,6 | 72,3 | 93,8 | 84,7–86,2 | 26,8–37,0 |
| 10 pm | i128/E | 113,9 | 138,8 | 104,6 | 139,2 | 85,2–85,7 | 26,9–36,1 |
| 1 pm | E/512 | 457,9 | 569,1 | 373,1 | 516,9 | 390,4–394,0 | 28,9–44,3 |

- O predicado E (i128 com checagem, sem prova de faixa) custa ~128–179 ns no x86 e ~66–72 ns no ARM, em todas as grades. **No ARM, E é mais rápido que E2-i128.** É a anomalia i128 do ARM: fica registrada e não foi investigada, conforme o protocolo.
- AABB custa 5,7–9,3 ns em todas as grades. O laço vazio custa 1,0–2,9 ns.
- **[resultado]** Em 1 µm e 100 nm, o exato i64 empata ou vence o controle Float64. Em 100 pm, custa ~2,3–2,9× o controle.

**Atraso por salto** (EPYC 9V74 / Neoverse-N2):
- 100 pm × 1 ns: `teto` 13,9 / 13,9; `teto-sub` 23,4 / 25,3; `f64` 11,1 / 8,1; `piso` 9,3 / 7,6.
- 1 pm × 1 fs: `teto` 19,5 / 20,2; `teto-sub` 29,5 / 33,5.
- O custo cresce pouco com o refinamento e não depende do tick além da largura dos números.

**Integrado (rede densa de 1300 Upros, ~10.035 passos):**
- ~6,1–6,4 µs por passo no x86 e ~8,4 µs no ARM, igual em todas as grades espaciais e em 1 fs, 1 ps e 1 ns;
- em 1 µs, cai para ~0,9–1,35 µs por passo (9.655 passos);
- **[hipótese]** a queda vem de os instantes se fundirem no escalonador; a causa não foi medida;
- a avaliação de ligação (geometria + atraso) custa 68–155 ns;
- **[limite]** o custo por passo é dominado pelo **escalonador instrumental** (`BTreeMap`, ~29,7 mil alocações por lote) e **não representa o motor**. Comparar com T57/T58 seria indevido.

---

## 5. Traços ilustrativos

Formato `passo`: Uint, instante (ticks), integrado, remanescente, disparou, liberou, próximo despertar, ids expirados, ids consumidos.

**(a) Sobreposição de 1 fs decide o disparo** (`d1b:7`). Limiar 1; duas chegadas de magnitude 1 com janela de 10 µs; a segunda chega 10 µs − 1 fs depois.

```
1 pm × 1 fs:   passo,1,1039999999999,2,0,1,0,…   → integra 2 > 1: DISPARA
100 pm × 1 ns: passo,1,1040000,1,1,0,0,…        → a 2ª cai exatamente na expiração da 1ª: integra 1, NÃO dispara
```

Isso é empate fabricado pela grade. A sobreposição de 1 fs não existe a 1 ns.

**(b) Penetração de −10 pm decide a ligação, sob a convenção sintética de contato do T23-D** (`d4a:2`; ver a correção em §3.4). Contato com soma de raio 2 µm.

```
1 pm × 1 fs:   lig,10000,-,-1,1,40000000000,1   → colisão (−1), liga (rota E); Uint 1 e Uint 2 disparam
100 pm × 1 ns: lig,10000,-,0,0,40000,4          → tangência (0) é segura: NÃO liga (rota i128); nenhuma Uint a jusante dispara
```

Sob essa convenção, a classificação abaixo do quantum decide a ligação e a malha à frente. Com outra convenção (tangência liga), a mesma grade criaria ligações a partir de afastamentos menores que o quantum. O traço não descreve como o modelo estabelece ligações. Pela [regra posterior S-66](../docs/settings-fontes.md#territórios-e-contato), a tangência Upro–Uint permite avaliar o aceite. A sobreposição estrita de S-65 trata de Ustr–Ustr. Os traços deste ensaio conservam a regra sintética original.

**(c) Chegada 1 fs antes da liberação do refratário** (`d3:1:r0`). Limiar 3; período refratário de 50 µs; a 8ª chegada vem em 150 µs − 1 fs.

```
1 pm × 1 fs:   …,149999999999,4,4,0,0,…  (integra, ainda refratária)  → 150000000000,4,0,1,1  dispara na liberação
100 pm × 1 ns: (a chegada é quantizada para 150000 e entra no mesmo lote da liberação) → 150000,4,0,1,1  dispara na liberação
```

O resultado é o mesmo, mas a distinção "antes da liberação" deixa de ser representável.

**(d) Magnitude** (`e:dec:3x1/3`, limiar 1 estrito). Referência: não dispara. Com `teto`, dispara em todas as escalas. Com mais próximo ou piso, não dispara.

Entradas, referências e saídas completas estão nos ZIPs: `w/fonte/*.json`, `w/fx/*.csv` e `tracos/*.csv`.

---

## 6. Conclusões e questões em aberto

### 6.1 Imperativos que orientam esta leitura (Paulo, 16/12/2026)

O EMERGENCE é uma investigação científica que se vale da engenharia, e serve ao programa CLEAR. Um disparo de Uint é, no modelo investigado, um acontecimento constitutivo: fabricá-lo introduz um desvelamento que não decorreu da dinâmica do Sdom, e suprimi-lo impede um que decorreria. Daí:
- nenhum erro aritmético pode determinar um disparo ou sua supressão;
- nenhuma otimização pode alterar silenciosamente relações causais constitutivas;
- nenhuma meta de atividade pode ser imposta;
- nenhuma equivalência entre implementações pode ser presumida sem demonstração;
- limitações de representação devem ser explicitadas, medidas e investigadas, nunca disfarçadas de decisões do Sdom;
- quando a implementação não puder determinar um resultado com segurança, isso é registrado como incapacidade da implementação, não convertido em decisão da unidade.

### 6.2 O que o T23 permite concluir

1. **A aritmética está correta.** No domínio representado, nenhuma decisão divergiu do oráculo, e os traços são idênticos entre builds, arquiteturas e tentativas.
2. **A discretização decide disparos e topologia quando a diferença física é menor que o quantum, em todas as escalas testadas, e hoje faz isso sem registro.** Isso viola o último imperativo. É a limitação central identificada pelo T23.
3. **Nenhuma escala de tempo, espaço ou magnitude e nenhuma política de atraso foi demonstrada suficiente.** As tabelas medem quanto cada uma erra e quanto custa; não autorizam escolher a que erra menos.
4. **O tempo e o espaço não podem ser decididos separadamente:** o erro espacial de atraso (q_s/v) domina abaixo de ~100 ps com 100 pm.
5. **A posição incremental suprime contatos** (movimento menor que meio quantum se perde por completo); a absoluta os atrasa por um número limitado de passos. As duas são limitações registradas; nenhuma é adotada.

### 6.3 Questões que ficam em aberto

Estas são perguntas, não opções de política:
1. Quais distinções temporais e espaciais o modelo exige como constitutivas? Isso vem do modelo (CLEAR e referência neurobiológica), não do custo.
2. Como a implementação pode **detectar** que uma decisão está dentro da incerteza de representação e registrá-la como incapacidade, em vez de decidir? Isso ainda não foi especificado nem medido.
3. Com que frequência a dinâmica representativa cai nessa incerteza? Os corpora do T23 são construídos; o perfil de cena real segue pendente (§3.4).
4. Que magnitudes e instantes as fontes do modelo realmente geram, e com que resolução?

**Separação pedida:**
- **T22 CPU:** concluído (aceite de Paulo, 16/12; PR #29).
- **T22 GPU:** bloqueado por hardware ([pendências](T21-T22-PENDENCIAS-GPU.md)); nada simulado.
- **T23:** este relatório. Caracterização feita; nenhuma escala ou política demonstrada suficiente.
- **T58 (a/b):** depende do motor representativo. Os custos de §4 não o aprovam nem o antecipam.

---

## 7. Checklist dos 70 testes (estado real)

| Teste | Estado |
|---|---|
| T01–T06 (A) | Concluídos no escopo registrado |
| T07–T17 (B) | Concluídos no componente local e na escala instrumental |
| T18–T21 | Concluídos no escopo de caracterização |
| T22 | Concluído no escopo CPU (aceite de Paulo, 16/12); GPU pendente por hardware |
| **T23** | **Concluído como caracterização (aprovado por Paulo em 19/12/2026)**; pendência herdada: detectar e registrar a incapacidade da implementação (§6.3, questão 2) |
| T24 | Em preparação (protocolo proposto em 19/12/2026) |
| T25–T36 (topologia, causalidade, paralelismo) | Não iniciados |
| T37–T51 (estado canônico, preparação, persistência) | Não iniciados |
| T52–T56 (regulação) | Não iniciados |
| T57–T62 (desempenho do motor; T58a/T58b) | Não iniciados; dependem do motor representativo |
| T63–T70 (interface, cache, publicação) | Não iniciados |

**Placar: 23/70** (T22 fechado em 16/12; T23 aprovado em 19/12). T23-A … T23-E são subensaios do T23, não testes novos.

---

## 8. Reprodução e integridade

- O gerador usa a semente `0xC0DE2316` e o manifesto ancorado em `9f9885d02c9f07397fae53ab99254fcce7a4b9f5`.
- Hashes fixados:
  - `h2const.rs`: `efd9832e…595a61`;
  - `limites.json`: `36f827a9…7c7a`;
  - controle 504: `5e006b97…5e48`.
- Hashes cruzados (iguais nos 8 jobs):

| Arquivo | SHA-256 |
|---|---|
| `fontes.sha256` | `1f4b4ca1e03775eca4013ae45071d3f0c9e7aafcb40aa8be340899c1c9d4431d` |
| `verifica-a.jsonl` | `4b71ca5b7b7884dadcb523f8c2a7e5f5731987de220881f4df0e1c7f41ab74df` |
| `verifica-b.jsonl` | `7511c0cbcaf05ad73142e85dfe44d0d3ee3fcf570bb3f69d0bbecd965c966876` |
| `verifica-c.jsonl` | `a2af71a230215f4e4e70827316245fdb3acc4b95d04c7db07d6db988fde36906` |
| `verifica-d.jsonl` | `fe4d561637dcbc413b77e73c96ce65eb8cca9d6d39ee8ecef4c58f2ff5ec2a23` |
| `verifica-e.jsonl` | `c975ee635e66b5ee4f0b6334b8b9b2ea90c1dc186b636fec86ef9b1a1f87dc26` |
| `tracos/d.csv` | `a7d5948fe603c4caac81b95683af498a772c4b6f3863a7853e7c80f1bbb9022d` |

- **Digests dos ZIPs:** os da tentativa 2 conferem com os digests do serviço (`manifest.tsv`). Os da tentativa 1 foram baixados antes do rerun, que substituiu esses artefatos no serviço; ficam só com o SHA-256 local.
- **Agregados:** as tabelas deste relatório saem de `analise/agg.py` e `analise/perf.py`, aplicados aos ZIPs extraídos. Esses scripts só leem resultados e não executam a bancada.

**Confiança nos números:**
- **alta:** contagens e hashes (lidos dos arquivos);
- **média:** medianas de tempo (uma réplica por modelo x86; ±10–20% entre modelos);
- **baixa:** explicações marcadas como hipótese.
