# T22 — Compilador e substratos

**Situação: executado e verificado, aguardando revisão de Paulo. Não marcar T22 como concluído antes do aceite.** Cobertura: CPU x86-64 e ARM64. **GPU bloqueada por falta de hardware**: nem este ambiente nem os runners padrão do GitHub Actions têm GPU. A parte de GPU fica pendente, e nenhuma conclusão daqui se estende a ela.

Critério do plano: *testar operações Float64, ordem de redução, SIMD, FMA, opções de otimização e CPU/GPU; medir diferenças antes de autorizar variantes.*

## Proveniência e escopo

- Bancada proposta e executada por Claude (sessão de 16/12), com o escopo aprovado por Paulo: T19, T20 e T21 em CPU, GPU registrada como bloqueada, tolerância zero para decisões discretas. Nenhuma regra neurobiológica nova, nenhuma mudança no motor, nas fontes T19–T21, nos parâmetros, nas fixtures históricas ou nas versões publicadas.
- As fontes T19–T21 são copiadas **sem edição**. As derivações são mecânicas, as mesmas dos workflows originais: o `main` é renomeado e os heredocs `gen.py`/`check.py` (T19) e a derivação Float64 da Uint (T20) são extraídos por [t22-extrair.py](benchmarks/t22-extrair.py).
- Código novo: [t22-variantes.rs](benchmarks/t22-variantes.rs) (variantes explícitas e cronômetro), [t22-oraculo.py](benchmarks/t22-oraculo.py) (oráculo `Fraction` e reimplementação Python das ordens de soma) e o [workflow](../.github/workflows/testes-t22-compilador.yml).
- Toolchain fixada em **rustc 1.97.0** nas duas arquiteturas. As rodadas oficiais T20/T21 usaram **rustc 1.100.1**, o que dá uma terceira comparação, entre versões do compilador.

## Execuções

| Run | Commit | x86-64 | ARM64 | Observação |
|---|---|---|---|---|
| [49701582421](https://github.com/paulosince/emergence/actions/runs/49701582421) | `aed1d4d` | AMD EPYC 7763 (sem AVX-512) | Neoverse-N2 | 4 jobs aprovados. O job de comparação entre arquiteturas tinha um erro de caminho e **não comparou nada** (0 arquivos). A comparação foi refeita localmente com os artefatos baixados: 32/32 idênticos. |
| [49702059277](https://github.com/paulosince/emergence/actions/runs/49702059277) | `18043ba` | AMD EPYC 9V74 (com AVX-512) | Neoverse-N2 | Comparação corrigida: 32/32 traços idênticos nos 4 jobs. Artefatos preservados. |

Cada job: builds `o1`, `o2` (referência do projeto), `o3` e `o3n` (`opt-level=3` + `target-cpu=native`), um núcleo lógico (`taskset`), ordem forward/reverse.

## Resultado 1 — Identidade bit a bit: compilador e substrato não mudaram nenhum resultado

Traços comparados (bytes completos, inclusive os bits Float64):

- T19: conversão percurso→atraso, Float64 e exato (4.193 entradas).
- T20: Uint inteira e Float64 (56 cenários, bits de `integrated`/`remaining`).
- T21: geometria original (bits da distância histórica), T21-escalas (4.860 casos) e as variantes T22.
- Somas T22 (744 somas × 7 ordens).

| Comparação | Resultado |
|---|---|
| `o1` × `o2` × `o3` × `o3n`, em cada job | 8/8 arquivos idênticos em todos os jobs |
| x86-64 × ARM64, forward × reverse (run 2) | 32/32 idênticos |
| Run 1 (EPYC 7763) × run 2 (EPYC 9V74, AVX-512) | 32/32 idênticos |
| rustc 1.97.0 (T22) × rustc 1.100.1 (rodadas oficiais T20/T21) | traços T20, T21-geometria e T21-escalas idênticos byte a byte |

Os oráculos originais rodaram de novo no build `o2` e reproduziram os números publicados. T19: 1.868 divergências Float64 em 4.187 entradas representáveis. T20: o resumo `trace` é idêntico ao da evidência de 15/12.

**Leitura:** isso confirma empiricamente o que a semântica do Rust promete: sem `fast-math`, o compilador não funde nem reassocia operações Float64, e IEEE 754 binary64 dá o mesmo resultado em x86-64 e AArch64 para `+ − × ÷` e `mul_add`. **Não vale** para código com `fast-math`, intrínsecos, bibliotecas matemáticas transcendentais (`sin`, `exp`…, não testadas), GPU ou outros compiladores/linguagens.

## Resultado 2 — Variantes explícitas no predicado geométrico do T21

As variantes são aplicadas na mesma fórmula algébrica. `f_base` coincide bit a bit com o `algebra` do T21 (há um assert em cada caso). `f_fma` usa `mul_add` nos produtos escalares, vetoriais e nos numeradores de `s`/`t`. `f_rev` inverte a associação do produto escalar.

Decisões contra o oráculo `Fraction` (`dist2` do T21), 6.181 casos (1.321 do T21 original + 4.860 do T21-escalas/100 pm):

| Corpus | Casos | Decisões ternárias erradas (base / fma / rev) | Colisões omitidas | Colisões indevidas | Casos em que fma ou rev ≠ base |
|---|---:|---:|---:|---:|---:|
| T21 original, em ticks | 1.321 | 10 / 10 / 10 | 8 / 8 / 8 | 0 | **0** |
| T21 original, em µm | 1.321 | 16 / 16 / 16 | 9 / 9 / 9 | 2 / 2 / 2 | **0** |
| T21-escalas + 100 pm, em ticks | 4.860 | 4 / 4 / 4 (2 em 1 nm, 2 em 100 pm) | 0 | 0 | **0** |

FMA e a associação alternativa **não mudaram nenhuma decisão** neste conjunto. Os erros do Float64 são os mesmos já relatados no T21: concentram-se em casos adversariais (translação de 2^53 ticks) e não foram corrigidos nem piorados pelas variantes. No conjunto de 100 pm, as duas divergências ternárias do Float64 são casos de tangência, não colisão binária.

## Resultado 3 — Ordem de redução: aqui a ordem decide disparos

Esta parte simula a soma de contribuições numa Uint Float64, como em chegadas simultâneas (T16) ou numa redução paralela/SIMD. São 744 somas: escalas 10, 10³, 10⁶ e 10⁹; de 2 a 4.096 parcelas; distribuições uniforme, mista (até 10⁶× a escala) e decimal (múltiplos de 0,1). A conversão é a mesma do T20: inteiro→f64÷escala. O limiar estrito fica em total−1, total e total+1 tick da soma decimal exata. **O conjunto é adversarial: os limiares estão colados na soma, então as taxas não estimam frequências reais.**

Cada ordem foi reimplementada em Python (binary64) e deu **bits idênticos** aos do Rust em todas as 5.208 somas. Decisões contra a soma decimal exata:

| Ordem | Limiar = total−1 (deveria disparar): omitidos | Limiar = total (não deveria): disparos indevidos | Limiar = total+1 (não deveria): indevidos |
|---|---:|---:|---:|
| sequencial | 11 | **168** | 7 |
| inversa | 8 | 173 | 6 |
| ordenada (crescente) | 9 | 152 | 3 |
| pares (recursiva) | 9 | 108 | 2 |
| 4 faixas (forma SIMD) | 8 | 125 | 4 |
| 8 faixas | 10 | 130 | 3 |
| Kahan | 9 | 46 | 0 |

Em **334 das 744 somas (45%)**, pelo menos duas ordens discordam em alguma decisão (uniforme 119/248, decimal 120/248, mista 95/248). Ou seja: **em Float64, se a Uint dispara ou não pode depender da ordem de processamento das parcelas.** É exatamente o que o T16 proíbe ("sem disparos artificiais causados por uma ordem computacional"). A compensação de Kahan reduz, mas não elimina: sobram 46 disparos indevidos e 9 omissões, estas vindas da própria conversão das entradas. A soma inteira em escala é associativa e exata (sem overflow), então não tem esse problema por construção. Isso é uma propriedade matemática, não uma medida desta bancada.

## Resultado 4 — Custo por build e substrato

Mesma entrada, mesmas decisões verificadas antes do cronômetro, 9 lotes × 1.000 repetições por variante, 3 rodadas com rotação dos builds. Os valores são medianas em ns por decisão, forward/reverse, no conjunto local de 100 pm (480 casos elegíveis de 480). Só compare números dentro da mesma VM.

| Variante | x86 run 1 (EPYC 7763) o2 / o3 / o3n | x86 run 2 (EPYC 9V74) o2 / o3 / o3n | ARM (Neoverse-N2) o2 / o3 / o3n |
|---|---|---|---|
| inteiro `checked` | 214,7 / 213,7 / 205,6 | 186,2 / 185,4 / 188,0 | 77,3 / 75,0 / 77,1 |
| inteiro `bounded` | 123,4 / 111,4 / 117,0 | 107,7 / 106,3 / 109,2 | 92,7 / 66,0 / 66,7 |
| Float64 `f_base` | 36,4 / 33,1 / 21,3 | 30,3 / 26,3 / 26,8 | 36,2 / 24,2 / 24,1 |
| Float64 `f_rev` | 35,5 / 32,6 / 29,1 | 28,8 / 26,3 / 27,6 | 35,5 / 24,4 / 24,1 |
| Float64 `f_fma` | 124,2 / 96,9 / **17,4** | 106,4 / 84,9 / 25,4 | 30,3 / **18,7** / 18,7 |

**Melhor inteiro ÷ melhor Float64**, escolhendo o melhor build de cada um:

| Substrato | Local (≤100 µm) | Amplo (101 µm–1 mm, 128/144 elegíveis) |
|---|---:|---:|
| x86 EPYC 7763 | **6,4×** | **11,0×** |
| x86 EPYC 9V74 | **4,2–4,4×** | **6,9–7,2×** |
| ARM Neoverse-N2 | **3,5×** | **3,9×** |

- **O Float64 foi mais rápido em todos os substratos e builds**, por 3,5× a 11×. A vantagem é maior no x86 e menor no ARM, onde o caminho inteiro em `i128` custa bem menos (`checked` 77 ns contra 186–215 ns).
- **FMA depende do substrato.** No x86 sem `target-cpu=native`, `mul_add` vira chamada de biblioteca e fica **2,9–3,5× mais lento** que `f_base` no mesmo build. Com `native` no EPYC 7763 é a variante mais rápida (0,82× da base). No ARM, FMA é nativo em qualquer build (0,77–0,84×). Os resultados são iguais bit a bit em todos os casos; só o custo muda.
- **`target-cpu=native`** acelerou `f_base` no EPYC 7763 (36→21 ns), mas não no EPYC 9V74 (~26–27 ns) nem no ARM. O binário `native` não é portável entre CPUs; usá-lo exige uma decisão de implantação.
- **Somas** (vetor de 4.096 parcelas, ns por parcela): a sequencial não é vetorizada em nenhum build (0,81–0,92 ns x86; 0,59 ns ARM). As faixas explícitas ficam 4–8× mais rápidas (0,10–0,24 ns), mas **mudam o resultado** (Resultado 3). Kahan custa ~4×. A soma por pares recursiva desta bancada é ingênua (desce até 1 elemento) e ficou ~3,5× mais lenta; não representa uma soma por pares otimizada. Anomalia observada sem explicação: no ARM, `lanes4` com `o3n` ficou 2× mais lenta que com `o3` (0,30 contra 0,15 ns).

## Limites

- **GPU não testada** (bloqueada por hardware).
- Kernels isolados, um núcleo, sem cache frio, sem memória (RSS), sem motor integrado. Não extrapolar estas razões para o Sdom (T57–T62).
- Duas famílias x86 da AMD e uma ARM. Nenhum Intel, Apple Silicon ou outro fornecedor.
- Somas com limiares adversariais. Sem estimativa de frequência real.
- A primeira execução teve um erro de comparação no workflow (corrigido no `18043ba`). Os artefatos dela ficaram só com digests registrados no manifesto.

## Leitura para decisão (de Paulo)

1. **Reprodutibilidade:** neste recorte, nem opções de compilação nem CPU ameaçaram a reprodutibilidade do Float64. A variação veio só de mudanças explícitas no código (ordem de soma).
2. **Espaço:** o T22 reforça o T21: o Float64 é mais rápido em todo substrato testado, e FMA e associação não mudaram decisões geométricas. As divergências restantes são as dos casos adversariais já conhecidos.
3. **Integração (magnitude e tempo):** o ponto de risco do Float64 é a **ordem de redução**. Uma Uint Float64 com chegadas simultâneas ou redução paralela dispara ou não dependendo da ordem. A aritmética inteira evita isso por construção. É um argumento de segurança, não de desempenho, e coerente com o T20 (Float/Int ≈ 0,96–1,01).
4. **Variantes que precisariam de autorização explícita:** `target-cpu=native` (portabilidade), `mul_add` (custo depende do alvo) e reduções em faixas/SIMD em Float64 (mudam decisões). Nenhuma foi adotada.

## Evidências

[ZIPs, manifesto e SHA256SUMS](evidencias/2026-12-16-t22). Os digests dos ZIPs da run 49702059277 foram conferidos contra os digests do serviço antes da cópia. A run 49701582421 só tem os digests registrados.
