# T19 — Conversão dimensional de percurso e velocidade em atraso

## Proveniência e fronteira

Paulo: toda influência, pedido e resposta distantes percorrem espaço e tempo; não há comunicação instantânea ou consulta etérea. O atraso deve decorrer do percurso efetivo e velocidade pertinente, e não da ordem de execução de threads ou do tempo gasto pelo hardware. A resolução final continua pendente de T23 e critérios de hardware/tempo real T58a/b. **Não introduzir uma velocidade universal, modelo NB novo, nem alterar o percurso, crescimento ou o núcleo Uint vigente.** Os números da bancada são instrumentais.

Minha proposta de engenharia em ensaio (não decisão científica): conversão dimensional verificável a partir de comprimento inteiro explicitamente dimensionado (m, mm, µm, nm, pm), velocidade positiva racional em m/s (numerador/denominador inteiros) e ticks/s declarado (ns, ps, fs, as). Para um trecho de velocidade constante:

`ticks_exatos = comprimento × denominador_velocidade × ticks_por_segundo / (unidades_comprimento_por_metro × numerador_velocidade)`.

- Usar u128 instrumental, intermediários em operações checadas; tentativa direta e redução de fatores por MDC antes de multiplicar se necessário. Recusar quando nem a redução permite calcular no intervalo; uma recusa pode ocorrer até para quociente representável. Não saturar, wrap ou transformar erro em zero. Distância zero permite resultado matemático zero, mas não autoriza transporte sem percurso; entrega experimental exige atraso positivo e timestamp futuro representável.
- Comparar piso, mais próximo com empates para par e teto exato. Teto é candidato conservador que evita antecipar um evento isolado, **não política oficial**: pode atrasar e acumular viés por trecho. O teto cumulativo preserva tempo total aproximado mas pode colapsar eventos distintos; se o ponto intermediário é constitutivo, não pode ser removido ou tornado instantâneo para ganhar eficiência.
- Distâncias representadas por inteiros são inputs exatos desta bancada. Geometria e incerteza/quantização espacial serão T21 e T23. Não calcular distância euclidiana aqui, nem inferir velocidade de condução física real das Upros.
- Controlar `Float64` com teto, divisão e multiplicação dimensionais na mesma sequência explícita; não chamar isso de motor histórico: comparador instrumental para identificar erro de representação. Cast inteiro somente após conferir finitude e faixa válida. Comparar com oráculo independente Python `Fraction` executado no Actions, verificar igualdade dos resultados, perdas/antecipações, erros e casos intermediários extremos.

## Método e desempenho

- Casos de fronteira 0, sub-tick, empates, múltiplos de unidade, acima de 2^53, limites, velocidade zero, denom/unidade/escala inválidos, negativo no parsing; chegada em MAX u64/u128 e overflow. 4.096 casos determinísticos adicionais (seed 190019).
- Comparar divisão e arredondamento de atrasos de trechos independentes e de seu somatório exato (partições com três e mil trechos, alinhadas e heterogêneas). Contar quantos hops positivos teriam mesmo timestamp se teto cumulativo for aplicado. Não equiparar um segmento de cálculo não constitutivo a um evento físico autônomo.
- 2 VMs ubuntu-24.04 com ordem invertida, opt-level2, um núcleo lógico, 11 lotes em 3 perfis de 16.384 entradas; custo por conversão isolada, não tempo de propagação ou operação total do Sdom. Float64, exato dinâmico, exato com fator `(v_den × ticks/s)/(unit × v_num)` precomputado. Preparação excluída do cronômetro e inclui um fator por input variável no perfil; não presumir cache grátis, fator inválido após alteração de unidade/velocidade/quantum. A igualdade dos checksums é exigida entre os dois exatos, não é presumida para Float64. Comparar custo sem tomar velocidade como prova de correção.
- Código [bancada](benchmarks/t19-conversao.rs), [workflow](../.github/workflows/testes-t19-conversao.yml), commit `7b50c6d4110e36c8b8cc2e392c4aa2db2cab38e9`. Nenhuma mudança no núcleo, versões publicadas ou parâmetros neurobiológicos.

**Status:** rodada pareada, controle de preparação e preservação concluídos. 19/70; resolução/política de discretização não escolhidas.


## Rodada pareada observada

[Run 49677281506](https://github.com/paulosince/emergence/actions/runs/49677281506) dois jobs concluídos com sucesso, 153016914948 (reverse) e 153016915388 (forward). [Estatísticas, partições, digests e resultados](benchmarks/t19-resultados.json). Ambos obtiveram as mesmas contagens, sem divergência em nenhum resultado exato retornado. 
- 4.193 entradas, 4 inválidas rejeitadas (zero no numerador/denominador, unidade/ticks inválidos); 4.189 válidas. Duas têm resultado matemático fora de u128, recusadas; das 4.187 com resultado representável, 4.186 conversões exatas coincidiram em piso, mais próximo, teto; uma (`ext_den`) não pôde ser calculada pelo intermediário u128 mesmo após reduzir fatores, apesar de teto matemático 1, e retornou erro explícito `Intermediate`. A variante preparada também a recusou. Não alegar que algoritmo dá conta de todos os valores representáveis.
- Nos casos representáveis, piso produziu zero em 13 atrasos positivos, mais próximo em 12, teto em nenhum. Piso anteciparia 4.135 e mais próximo 2.054 (vs tempo racional). Teto satisfaz causalidade de cada trecho se representável, mas introduz atraso.
- Comparador Float64 (sequência específica, teto posterior) teve 1.868 divergências do teto matemático nas 4.187 entradas representáveis, 982 abaixo (antes do instante racional), 886 acima, e uma rejeição de faixa (a conversão float de uma borda larga perde representação). As contagens não são uma frequência esperada no mundo nem em Sdom: fixtures adversariais e ampla faixa de unidades/velocidades. O fato de arredondar para cima após uma conversão já inexata NÃO garante causalidade. Um cálculo Float64 conservador com erro delimitado poderia ter outras propriedades; não testado.
- Testes de timestamp futuro u64/u128, atraso zero, negativo na fronteira e overflow passaram. Comprimento zero só representa zero matemático; não autoriza comunicação instantânea.

### Efeito de partição de percurso

Três trechos com atraso físico 1/3 ns cada: tempo exato 1 ns. Em resolução ns, teto por trecho soma 3 ns; teto do acumulado soma 1 ns, mas dois hops positivos colapsam no mesmo tick. 1.000 trechos: tempo exato 1000/3 ns; teto individual 1.000 ns, teto cumulativo 334 ns (666 ns a menos, 666 hops colapsados). Em ps: 334.000 ticks vs 333.334, 666 ps extras, nenhum hop colapsado nesse caso; em fs e as também nenhum colapso, erro absoluto menor. Não concluir que uma resolução qualquer é universalmente suficiente. Trechos alinhados ao quantum não tiveram erro nem colapso, controle. Em perfil heterogêneo a ns há 542 ticks extras e 354 hops colapsados. Ver todos os cenários no JSON. A implementação candidata de entrega exige atraso positivo; não selecionar teto local, resíduo acumulado ou outra política sem definir os limites constitutivos e T23. 

### Custo por conversão (ns, medianas)

Ordem de cada célula: Float64 / exato dinâmico / fator exato pronto. Mesmo lote e mesma VM, 11 amostras. Preparação excluída da medida nesta rodada.

| Perfil | VM forward | VM reverse | Divergências Float64 em 16.384 |
|---|---:|---:|---:|
| fixed | 30.44 / 9.64 / 4.98 | 28.69 / 12.30 / 6.88 | 244 (0 antecipações, 244 atrasos) |
| variable | 28.17 / 10.37 / 5.07 | 30.84 / 12.76 / 6.94 | 480 (27 antecipações, 453 atrasos) |
| fast | 25.79 / 10.78 / 4.98 | 31.15 / 12.64 / 6.79 | 0 (0 antecipações, 0 atrasos) |

O inteiro dinâmico vence esta implementação de Float64 (aprox. 2,3–3,2×); não afirmar que aritmética de inteiros em geral é mais rápida do que ponto flutuante. Há custo de cast inteiro→f64→u128, validações e divisões no comparador. Os dois exatos deram o mesmo teto e checksum em todas as entradas dos benchmarks. Float64 tem resultados diferentes em parte da carga, por isso o quociente representa custo dessas implementações, não equivalência aprovada. 
Fator pronto é promissor se velocidade, escala espacial e temporal não variam entre usos (não precisa da distância, que pode mudar), mas preparação com MDC tem custo, armazenamento, invalidação após alteração e efeitos de cache. Submetido controle de 1/4/16/64/256/1024 usos sequenciais do fator, medindo preparação dentro do cronômetro e verificando identidade das conversões; commit `d080e5d5b5f16c2e603873d38eab80b17c7167f0`. Preservação simultânea dos ZIPs da rodada. Não afirmar cruzamento até resultado.


## Controle de reuso e preservação concluídos

[Run 49677565472](https://github.com/paulosince/emergence/actions/runs/49677565472), job 153017920743 aprovado. Uma VM, mesmos 16.384 comprimentos por perfil, velocidade racional compartilhada dentro de cada grupo, variantes alternadas, 11 lotes, igualdade de cada conversão e checksums demonstrados. O fator é preparado uma vez por grupo **dentro** do tempo medido. Medianas ns/conversão:

| Usos de cada fator | Exato dinâmico | Exato preparado com custo de preparação | Aceleração dinâmica/preparada |
|---:|---:|---:|---:|
| 1 | 13.29 | 76.79 | 0.17× |
| 4 | 12.93 | 23.86 | 0.54× |
| 16 | 12.97 | 9.57 | 1.36× |
| 64 | 12.99 | 6.26 | 2.08× |
| 256 | 12.94 | 5.02 | 2.58× |
| 1024 | 12.95 | 4.75 | 2.72× |

Cruzamento observado entre 4 e 16 usos (não limiar oficial; custos de memória, cache e invalidação real ainda não testados). Fator recalculado para cada conversão foi ~5,78× mais lento. Com 1024 reusos, ~2,72× mais rápido. O fator é propriedade da parametrização (velocidade, unidade espacial, resolução temporal), não depende do comprimento; guardá-lo no proprietário local pode ser candidato de engenharia quando os parâmetros são estáveis. Não inventar cache global, heurística de troca ou política física. Não houve implantação. O comentário "ps de comprimento" no código da bancada variável é lapso de unidade na anotação: a constante 1e12 unidades/m representa **pm (picômetros)**; fórmulas, fixture e oráculo usaram 1e12, portanto o cálculo não foi afetado.

[ZIPs, dados brutos, manifest e controle de reuso](evidencias/2026-12-15-t19), commit `20acd4b538cfb5c3a02b27f3f6d0a734898f2106`, manifest SHA-256 `840fc31521d1ebd8efe79b2d4e90a7cccb838e7a55e96defc1fe3d782b994ebc`; digests e arquivos verificados após push. 
**T19 concluído no escopo dimensional e comparativo, 19/70**. Caso intermediário não atendido declarado; resolução e discretização não selecionadas. Próximo T20 — erro acumulado e limiar; não modificar representação de magnitudes nem regra da Uint antes de explicar comparação.
