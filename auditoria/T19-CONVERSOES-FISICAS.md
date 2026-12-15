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

**Status:** submetido, resultados pendentes. 18/70; resolução/política de discretização não escolhidas.
