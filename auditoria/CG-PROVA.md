# CG-PROVA — prova dos caminhos E, H, E2, H2 e SEL do predicado geométrico local

**Data:** 16/12/2026 · **Autoria:** Claude (Claudinha), sob o [protocolo](https://github.com/paulosince/emergence/blob/auditoria/arquitetura-v20/PROTOCOLO-T21-T22-GEOMETRIA-CERTIFICADA.md) e a [continuidade](https://github.com/paulosince/emergence/blob/auditoria/arquitetura-v20/CONTINUIDADE-T21-T22-H2-E2.md) de 16/12.
**Estado:** prova proposta para revisão de Paulo e Clarinha. Não é decisão de arquitetura. Nada do motor foi alterado.
**Código a que corresponde:**
- `auditoria/benchmarks/cg-geometria.rs`, commit `fbf8f9b6567ec43b629201c8a344d40c6202b49e`; SHA-256 da cópia no job: `448819d3…9e1e`.
- `cg-limites.py`, SHA-256 `45ca6b32…5504`.
- Gerados no job e idênticos nos 6 jobs das [runs 49793735798](https://github.com/paulosince/emergence/actions/runs/49793735798) e [49795111634](https://github.com/paulosince/emergence/actions/runs/49795111634):
  - `h2const.rs`, SHA-256 `efd9832eb05dd1755298d5efffaa4e1bda1d68effcc9fa379ef2a2fa90595a61`;
  - `limites.json`, SHA-256 `36f827a96582291983e478698c121580f5544169259fa0376682b04b44c07c7a`.
- O núcleo `exact`/`algebra`/`point_segment` vem sem edição do T21: `t21-geometria.rs` e `t21-escalas-locais.rs`.

O que é prova e o que não é, nesta nota:
- **Prova:** os argumentos abaixo. Cada um está ligado a uma função do código.
- **Verificação mecânica:** a derivação racional exata em `cg-limites.py` e os controles executados nos jobs. Eles **confirmam** a prova no corpus; não a substituem.
- **Hipótese:** as suposições sobre o ambiente de compilação e execução (§8).
- **Limite:** o que fica fora da prova (§10).

## 1. Objeto, domínio e semântica

**Entradas.** Quatro extremidades `a, b, c, d ∈ ℤ³`, coordenadas `i64` (unidade provisória de 100 pm), e o raio `pad ∈ i64`.

**Validade.** `pad ≥ 0`. Com `pad < 0` a entrada é **inválida**: todos os caminhos devolvem o código 9. Isso é rejeição de entrada, não incapacidade de cálculo. Toda entrada válida é decidida (§3.3).

**Saída.** A relação ternária `sign(dist²(ab, cd) − pad²) ∈ {−1, 0, +1}`.
- `dist²` é a menor distância ao quadrado entre os segmentos fechados.
- `−1` é colisão estrita, `0` é tangência, `+1` é separação.
- A semântica é a do T21, sem alteração. Os ramos e a saída antecipada em `Less` são os mesmos.

**Avaliação de referência (T21, `exact`).** Avaliamos quatro predicados ponto–segmento: `(a; c,d)`, `(b; c,d)`, `(c; a,b)`, `(d; a,b)`. Depois, se os segmentos não forem paralelos (`n = v×w ≠ 0`) e os parâmetros do par mais próximo estiverem em `[0,1]`, avaliamos o termo interior `h² vs pad²·det`. O resultado é o mínimo das relações. Para cada predicado ponto–segmento:
- se `q·v ≤ 0` ou `v·v = 0`, comparamos `|q|²` com `pad²`;
- se `q·v ≥ v·v`, comparamos `|p−b|²` com `pad²`;
- caso contrário, comparamos `|q×v|²` com `pad²·|v|²`.

Nenhuma etapa divide ou extrai raiz. Toda grandeza é um polinômio inteiro das coordenadas.

**Amplitude local `D`.** É o máximo, entre as amplitudes por eixo das quatro extremidades, e `pad`. A diferença é feita em `i128`, portanto é exata para extremidades `i64`. Toda componente de diferença entre extremidades satisfaz `|d_i| ≤ D`, e vale `pad ≤ D`.

**Invariância por translação.** O predicado depende só de diferenças. Transladar por `−lo` (o menor canto da caixa) não altera nenhuma grandeza. As coordenadas locais ficam em `[0, D]`.

## 2. H — filtro Float64 dinâmico (`filtro`)

Cada valor carrega um par `T{v,e}`: o valor Float64 calculado `v` e uma cota `e`. **Invariante:** `|v − X| ≤ e`, onde `X` é o valor exato.

### 2.1 Modelo de arredondamento

Hipóteses: IEEE 754 binary64, arredondamento ao mais próximo, sem overflow (valores não finitos são rejeitados por `tsign`).
- Para `z = x ∘ y` com `∘ ∈ {+, −, ×}`, vale `fl(z) = z/(1+δ)`, `|δ| ≤ u = 2⁻⁵³`. Daí `|fl(z) − z| ≤ u·|fl(z)|`. Este é o modelo padrão da análise de erro de ponto flutuante; a forma com `1/(1+δ)` está, de memória, em Higham, *Accuracy and Stability of Numerical Algorithms*, §2.2. **Não reli o livro nesta rodada.**
- **Underflow é impossível.** Todo valor calculado é inteiro (§2.2): ou é zero exato, ou tem módulo ≥ 1. Toda cota `e` é zero ou ≥ 1, porque `rnd` só gera `u·|v|` com `|v| ≥ 2⁵³`.

### 2.2 Erro zero abaixo de 2⁵³ (`rnd`)

Por indução, todos os valores calculados são inteiros. As folhas são diferenças inteiras exatas, com `|d| ≤ 2⁵³`, convertidas sem perda. Se `x` e `y` são inteiros, `z = x∘y` também é inteiro e:
- se `|z| ≤ 2⁵³`, `z` é representável e `fl(z) = z`;
- se `|z| > 2⁵³`, `fl(z)` é inteiro, porque o espaçamento binary64 nessa faixa é ≥ 1.

O arredondamento ao mais próximo é monótono. Logo `|fl(z)| < 2⁵³` implica `|z| ≤ 2⁵³`, e o erro da operação é 0. Por isso `rnd(v) = 0` se `|v| < 2⁵³`; caso contrário, `rnd(v) = |v|·2⁻⁵³`. Essa multiplicação por potência de 2 é exata.

### 2.3 Propagação com arredondamento para cima (`up_add`, `up_mul`)

Para `x, y ≥ 0` finitos, `next_up(fl(x∘y)) ≥ x∘y`. O motivo: o valor exato fica a no máximo meia unidade de `fl`, e `next_up` soma uma unidade inteira. Quando um dos operandos é 0, o resultado é exato.

As regras de propagação são:
- **Soma/diferença:** `e = ↑(e_a + e_b + rnd(v))`.
- **Produto:** `e = ↑(|v_a|·e_b + |v_b|·e_a + e_a·e_b + rnd(v))`.

A regra do produto vem de `AB − v_a v_b = v_a β + v_b α + αβ`, com `|α| ≤ e_a` e `|β| ≤ e_b`.

**Decisão (`tsign`).**
- `v > e` ⇒ `X > 0`.
- `v < −e` ⇒ `X < 0`.
- Igualdade só com `e = 0` e `v = 0`.
- Qualquer outro caso, ou valor não finito, devolve `None`: H abandona o filtro **inteiro** e recorre a E. Nunca se usa uma decisão parcial.

O zero com sinal (`−0.0`) compara igual a `+0.0` e corresponde ao exato 0.

**Ramos.** Cada `if` do T21 é decidido por `tsign`/`tcmp`.
- O teste `v·v = 0` é feito como `v = 0` sobre as diferenças exatas.
- O teste `det ≠ 0` é feito como `n ≠ 0`, componente a componente: basta uma componente certificada não nula; se todas forem certificadamente nulas, o termo interior é pulado; senão, recorre a E.
- A conjunção `s ≥ 0 ∧ s ≤ det ∧ …` é avaliada em curto-circuito, como no T21. Uma subexpressão incerta só é consultada se a conjunção ainda depender dela.

## 3. E — inteiro exato (`cg_exact`)

### 3.1 Caminho i128 verificado

`exact` do T21: cada `+`, `−`, `×` é `checked`. Sem `Err`, toda operação foi exata em ℤ e o resultado é exato. Com `Err` (transbordo), recorre a 512 bits. Não há aritmética silenciosa.

### 3.2 Caminho de 512 bits (`exact512`, tipo `W`)

`exact512` é espelho literal de `exact`. `W` é complemento de dois com 8 limbs `u64`.
- **Homomorfismo.** Com `add` (soma com carry), `neg` (`!x + 1`), `sub = add∘neg` e `mul` (produto escolar truncado em 8 limbs), `W` implementa o anel `ℤ/2⁵¹²`. A redução módulo 2⁵¹² comuta com `+`, `−` e `×`.
- **Carry de `mul`.** Em cada passo, `r + a·b + carry ≤ (2⁶⁴−1) + (2⁶⁴−1)² + (2⁶⁴−1) = 2¹²⁸ − 1`, que cabe em `u128`. Descartar os limbs acima de 7 é exatamente a redução módulo 2⁵¹².
- **Leitura de sinal.** Se `|x| < 2⁵¹¹`, o resíduo lido como inteiro assinado é `x`. Então `sign` (bit 511 e teste de zero) e `cmpw` (`sign(a − b)`) são corretos.
- **Cota de domínio.** Para extremidades `i64`, `|d| ≤ 2⁶⁴ − 1 < 2⁶⁴ =: D` e `pad ≤ 2⁶³ − 1 < D`. O §5 dá `|X| ≤ m_X·D^k` para todo nó, inclusive as subtrações feitas por `cmpw`. A derivação mecânica dá `max m·D^k = 48·2³⁸⁴`, ou seja, `log₂ < 390` (`E512_max_log2 = 390` em `limites.json`; a cota alegada antes era `< 2³⁹³`). Como `2³⁹⁰ < 2⁵¹¹`, toda grandeza intermediária é lida sem ambiguidade. **Não há wrap no domínio.**

### 3.3 Totalidade

Toda entrada válida (`pad ≥ 0`, coordenadas `i64`) é decidida por E, pelo i128 ou pelos 512 bits. "Incapacidade de processamento" não existe no domínio `i64`.

### 3.4 Controles independentes

- 26.013 operações de 512 bits (`add`, `sub`, `mul`, `neg`, `sign`, `cmp`, `from_i128`), sorteadas com semente fixa e com casos‑limite **dentro** do domínio da prova, conferidas contra inteiros Python. Nenhuma divergência em 6/6 jobs.
- O controle Rust interno (`controls`) é só fumaça; não conta como prova independente.

## 4. E2 — inteiro por faixa provada (`cg_e2`)

**Núcleo.** `k64::pred` / `k128::pred` (T21-escalas, sem edição) usam aritmética **sem verificação**. As comparações finais são feitas por `cmp`/`<=`, sem subtração.

**Faixas.** Pelo §5, toda grandeza de valor do núcleo satisfaz `|X| ≤ m_X D^k`. `cg-limites.py` calcula, em inteiros exatos, o maior `D` com `max_X m_X D^{k_X} ≤ 2⁶³ − 1` (e `2¹²⁷ − 1`), excluindo os nós de comparação (que não existem no núcleo).

| Faixa | Condição | Pior nó (grau 6, `h·h`, m = 36) |
|---|---|---|
| i64 | `D ≤ E2_D64 = 796` | 36·796⁶ ≈ 9,157·10¹⁸ ≤ 2⁶³−1 ≈ 9,223·10¹⁸ |
| i128 | `D ≤ E2_D128 = 1.295.441` | análogo, com 2¹²⁷−1 |
| fora | `D > E2_D128` | recorre a E (§3) |

Esses limites são **maiores** que os do T21 (512 e 10⁶), que usavam a cota simplificada `36D⁶`. Não houve aumento de risco: a derivação nova considera todos os nós, e `controls2` confere `E2_D64 ≥ 512` e `E2_D128 ≥ 10⁶`.

**Entrada do núcleo.** As coordenadas locais `p − lo` são calculadas em `i128` e ficam em `[0, D]`. Convertidas para `i64` quando `D ≤ 796`, sem perda. `pad ≤ D`, portanto `pad²` também é coberto.

**Controle (não é prova).**
- O build com `-C overflow-checks=on` (que entra em pânico em qualquer transbordo) produziu traço idêntico byte a byte ao de release, nos 6 jobs.
- `controls2` avalia as 8⁴ × 4 configurações de cantos `{0,D}³` nas duas fronteiras de faixa, contra `exact512`.

## 5. Modelo estático de magnitude e erro (`cg-limites.py`)

A árvore de expressões espelha literalmente a ordem de avaliação de `algebra`/`point_segment`/`exact` e de `h2_*`:
- `dot = (a₀b₀ + a₁b₁) + a₂b₂`;
- `cross_i = a_j b_k − a_k b_j`;
- `s = bb·ee − cc·dd`;
- comparações como `A − B`.

Cada nó tem grau `k` em `D` e três coeficientes racionais:
- `m`: `|X| ≤ m·D^k`;
- `e`: `|X̂ − X| ≤ e·D^k`;
- `mm`: o maior `m` da subárvore.

As regras (folha `m = 1`, `e = 0`) são:
- **Produto:** `m = m_X m_Y`; `e = m_X e_Y + m_Y e_X + e_X e_Y + u(m_X + e_X)(m_Y + e_Y)`.
- **Soma/diferença de mesmo grau:** `m = m_X + m_Y`; `e = e_X + e_Y + u(m_X + e_X + m_Y + e_Y)`.

### 5.1 Correção das regras

- O termo de arredondamento é `u·|X̂ ∘ Ŷ|`, pelo §2.1. Esse módulo é limitado por `(m_X + e_X)(m_Y + e_Y)D^k` (produto) ou por `(m_X + e_X + m_Y + e_Y)D^k` (soma).
- A propagação do erro dos operandos é a mesma do §2.3.
- **Homogeneidade.** Todos os termos têm o mesmo grau em `D`. Portanto a cota vale para todo `D ≥ 0`, sem restrição adicional.
- **Finitude.** Para `D ≤ 2⁵³`, o maior valor é ≤ 49·2³¹⁸ ≪ 2¹⁰²⁴. Não há overflow.
- **Underflow.** Não há: os valores são inteiros, e os limiares (§6) são ≥ e·D^k ≥ 2⁻⁵¹ quando `D ≥ 1`.

### 5.2 Constantes geradas

São geradas por `up()`, que devolve o menor double ≥ o racional exato. A tabela mostra `e` arredondado para cima e `mm`. O racional completo está em `limites.json`.

| Comparação | grau | e (double ↑) | mm |
|---|---|---|---|
| QV `q·v` | 2 | 0x1.0000000000001p-50 | 3 |
| QQ / ZZ `|q|² − pad²` | 2 | 0x1.a000000000002p-50 | 4 |
| QVVV `q·v − v·v` | 2 | 0x1.6000000000001p-49 | 6 |
| CC `|q×v|² − pad²|v|²` | 4 | 0x1.b400000000003p-47 | 15 |
| N `n_i` | 2 | 0x1.0000000000001p-51 | 2 |
| S, T | 4 | 0x1.0800000000002p-46 | 18 |
| SD, TD `s − det` | 4 | 0x1.e400000000004p-46 | 30 |
| H `h² − pad²·det` | 6 | 0x1.0600000000003p-44 | 48 |

## 6. H2 — filtro estático (`h2_filtro`)

1. **Pré-condições.** `pad ≥ 0` e `D ≤ 2⁵³`; senão devolve `None` e recorre a E. As coordenadas locais `p − lo ∈ [0, D]` são calculadas em `i128` e convertidas para f64 sem perda (inteiros ≤ 2⁵³). As diferenças entre elas, em f64, são exatas, porque o resultado é inteiro com módulo ≤ 2⁵³. Portanto as folhas têm `e = 0` e `|d| ≤ D`, como no §5.
2. **Potências.** `D^k` com `k = 1..6` é calculado uma vez por consulta, com `upm` (multiplicação seguida de `next_up`). Isso dá `dk[k] ≥ D^k`. `D` é exato em f64.
3. **Limiar de cada comparação C (`limiar`).**
   - Se `↑(mm_C · D^k) ≤ 2⁵³`, o limiar é **0**. Justificativa: com `D ≥ 1`, todo nó da subárvore tem `|X| ≤ m·D^{k_nó} ≤ mm_C·D^k ≤ 2⁵³`. Por indução (§2.2), o cálculo é exato. Com `D = 0`, tudo é zero exato.
   - Caso contrário, o limiar é `↑(e_C · D^k) ≥ e_C · D^k ≥ |Ẑ − Z|`.
4. **Certificação (`cert`).**
   - `ẑ > T` ⇒ `Z > 0`;
   - `ẑ < −T` ⇒ `Z < 0`;
   - `Equal` só se `T = 0` e `ẑ = 0` (então `ẑ = Z` exatamente);
   - nos demais casos, `None`.
   - Uma incerteza nunca vira igualdade.
5. **Ramos.** Idênticos ao §2.3:
   - `v = 0` é testado exatamente sobre as diferenças;
   - `det ≠ 0` é testado por componente de `n`, cada uma com seu próprio limiar;
   - a conjunção `s, t` é avaliada em curto-circuito;
   - a saída antecipada em `Less` é a mesma;
   - qualquer `None` abandona o filtro inteiro.
6. **Sem FMA nem reassociação.** As expressões `dotf(c,c) − r2*vv` e `h*h − r2*det` são compiladas como produto e depois diferença. Rust não funde `a*b − c` sem `mul_add` explícito.

**H2‑E2** é igual a H2, mas recorre a E2 (§4) em vez de E. A composição de procedimentos exatos é exata.

## 7. SEL — seleção por faixa provada (variante explícita, não adotada)

`cg_sel` calcula `D` (§1, exato). As faixas são:
- `D ≤ E2_D128`: E2 (i64 ou i128 provado, §4);
- caso contrário: H2 (§6), recorrendo a E (§3).

O seletor usa apenas `D`, calculado exatamente. Cada ramo é exato. Logo, **as respostas não dependem do ramo escolhido**: só o custo depende. O custo do seletor (uma caixa a mais quando `D > E2_D128`) está incluído na medição.

## 8. Hipóteses de compilação e ambiente

São hipóteses verificadas por inspeção e testes, não provas formais da toolchain.
- **Toolchain e flags.** rustc 1.97.0, `--edition=2021`, `-C opt-level=2`, sem `target-cpu=native`, sem fast-math (Rust estável não tem). Sem `mul_add` no código de H/H2.
- **Ponto flutuante.**
  - x86‑64 usa SSE2 para f64 (sem precisão estendida x87). Não há FMA implícita sem `target-feature`.
  - ARM64 tem FMA nativa, mas o compilador não contrai `a*b + c` sem pedido explícito. O T22 confirmou 32/32 traços idênticos entre opt-levels e arquiteturas para os predicados T21.
  - O arredondamento é o padrão (ao mais próximo); o código não o altera.
- **Bancada.**
  - `#[global_allocator]` contador só incrementa um atômico.
  - `#[no_mangle] #[inline(never)]` nas funções de bancada (para extração de assembly) não altera a aritmética.
- **Inteiros.** A aritmética sem verificação só ocorre em E2, sob as faixas do §4. O build de controle com `overflow-checks=on` deu traço idêntico.

## 9. Correspondência código ↔ prova

| Função | Seção |
|---|---|
| `T`, `rnd`, `up_add`, `up_mul`, `tadd`/`tsub`/`tmul`, `tsign`, `tcmp`, `tps`, `tdiff`, `filtro`, `cg_hybrid` | §2 |
| `exact` (T21), `W` (`from_i128`, `add`, `neg`, `sub`, `mul`, `sign`, `cmpw`), `wps`, `exact512`, `cg_exact` | §3 |
| `caixa`, `cg_e2`, `k64::pred`/`k128::pred` (T21-escalas), `E2_D64`/`E2_D128` | §4 |
| `cg-limites.py` (`N`, `mul`, `add`, `dot`, `cross`, `maxD`, `up`) | §5 |
| `upm`, `limiar`, `cert`, `h2_ps`, `h2_filtro`, `cg_h2`, `cg_h2e2`, `C_*` | §6 |
| `cg_sel` | §7 |

Verificador independente: `cg-oraculo.py verify`. Usa o oráculo racional do T21 (`dist2` em `Fraction`), sem importar Rust.

## 10. Fora da prova e limitações

- A prova cobre o **predicado sobre entradas representadas**. Não demonstra que 100 pm seja suficiente fisicamente, nem decide contato/tangência no modelo. A semântica de colisão estrita do T21 foi mantida.
- AABB inteira (`aabb` do T21) é fechada (`≤`). Com 34.277 casos, não omitiu nenhuma colisão nem tangência. Isso é **verificação**, não prova formal neste documento. A prova é direta: se a distância é ≤ `pad`, em cada eixo os intervalos distam ≤ `pad`. Fica registrada aqui como argumento, a revisar.
- O modelo de arredondamento do §2.1 é citado de memória (Higham). O precedente dos predicados filtrados (Shewchuk 1997, CGAL) também é lembrado de memória. Ambos devem ser verificados em fase bibliográfica autorizada. **Nenhuma alegação de originalidade.**
- A correção de rustc/LLVM e do hardware é pressuposta (§8).
- GPU: nada aqui se aplica sem nova prova (largura, FMA, ordem, subnormais). Ver [pendências GPU](T21-T22-PENDENCIAS-GPU.md).
