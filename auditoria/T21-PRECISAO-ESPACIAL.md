# T21 — Precisão espacial, predicados locais e limites da aritmética inteira

## Proveniência e escopo
Paulo propôs coordenadas/raios dimensionados e AABB de presença/influência; a comparação de escalas inteiras foi autorizada como hipótese de engenharia, não regra constitutiva. Nesta caracterização **nenhuma alteração** do motor, topologia operacional, regra de crescimento, resolução espacial ou representação publicada. Referência V20.4 imutável `0e512180f461338ddb34a011b6e8dcf569d90e6e`, `toy-experiments/v20/rodada-oficial/cpros/rodar.mjs`: `nearBox` inclusiva com pad e decisão histórica de penetração `segdist < diametro²` (tangência não é penetração). O primeiro é filtro conservador; não é prova de contato. No novo mecanismo, os raios próprios de influência e presença serão definidos/testados em D, não inferidos do diâmetro desta bancada.

[Predicados](benchmarks/t21-geometria.rs), [oráculo independente](benchmarks/t21-oraculo.py). Quatro implementações: Node nativo fixado, Rust portado Float64 do T04 (corte det>1e-12), Float64 sem esse corte (diagnóstico) e predicados algébricos correspondentes Float64 / inteiros. Entradas assinadas i64, ticks por µm 1/1000/1000000 (µm/nm/pm), com coordenadas negativas, traduções, degenerações, tangências, segmentos quase paralelos, extremos e entradas sintéticas. Comparação inteira não calcula raiz nem divide um valor aproximado: testa bordas ponto-segmento (projeções fora do intervalo, ponto final, ou produto vetorial) e candidato interior (produto misto, determinante e parâmetros no intervalo); verifica cada soma, subtração e multiplicação i128. Retorna somente relação menor/igual/maior em relação ao raio, ou rejeição por capacidade. Não é distância métrica completa para conversões físicas, não é uma nova política de contato. AABB por comparações inteiras de min/max e pad alargado em i128. Oráculo Python Fraction minimiza a função quadrática em parâmetros de segmentos usando valores racionais nos 4 limites e ponto estacionário; calcula dist² exata e classificação independente. Grupo crescimento: primeira proposta local aceitável dentre três declaradas e um obstáculo fixo, não formação real de Upros.

## Resultados das duas VMs
[Run 49683405350](https://github.com/paulosince/emergence/actions/runs/49683405350), commit `e691fad69cbbe07b95aaa85a55318d3048aea7b6`, jobs 153038383285/153038383576 concluídos. Em cada VM 1321 casos, 18 grupos de propostas de crescimento, 9 controles de quantização. Resultados discretos iguais nas duas VMs; Node e Rust portado coincidem em bits em todos os 1321 casos (contador de divergências ausente = zero). Não confundir bitwise-equivalência com precisão matemática.

| Medida | Resultado por VM |
|---|---:|
| Inteiro: comparações aceitas e corretas | 1167 |
| Inteiro: rejeições explícitas de capacidade intermediária | 154 |
| Inteiro: classificações erradas entre aceitas | 0 |
| AABB inteira: divergências vs. oráculo | 0/1321 |
| AABB Float64: divergências | 3 |
| Node/Rust histórico: dist² difere da referência racional arredondada | 223 |
| Histórico: menor/igual/maior incorreto | 17 |
| Histórico: penetração incorreta | 9 |
| Sem corte: menor/igual/maior incorreto / penetração incorreta | 12 / 9 |
| Float64 algébrico: menor/igual/maior incorreto / penetração incorreta | 16 / 11 |
| Escolha histórica de proposta local diferente | 2/18 |
| Quantização nearest-even: decisão modificada perante entrada física exata | 3/9 |

154 rejeições: 146 no conjunto de escala pm (105 cross, 41 random), outras 8 em extremos de escala 1. Nenhuma resposta aproximada encobre a falha. 154/1321 não é taxa esperada na natureza, nem as 9 decisões Float64 incorretas: conjunto adversarial. Exemplo em translação de 2^53 ticks nm: distância exata 1,999 µm (d²=3,996001 µm²) e 2,001 µm (d²=4,004001 µm²) viram d²=4,0 no histórico; em um caso omite penetração, noutro perde distinção de fora/tangência. Os 5 casos em que remover det>1e-12 corrige a classificação ternária sem reduzir as 9 divergências binárias de colisão mostram um efeito da aproximação algorítmica histórica, não de Float64 isoladamente. Exemplo de cruzamento quase paralelo: d² racional zero, histórico 2e-13 µm² com pad zero. Nenhuma decisão alterada no motor. O controle Float64 algébrico também diverge em casos limítrofes; não substituir empiricamente sem autorização.

## Desempenho
2 VMs, 9 lotes alternando/ invertendo ordem, 1000 repetições por lote de casos elegíveis (mesma entrada física/ representação preconvertida, mesmas decisões binárias e mesma AABB; excluídos recusados e divergentes). Compare apenas dentro da VM; sem medição de RSS, GPU ou simulação integral. Medianas abaixo primeiro forward / depois reverse; razão é mediana pareada. O Float64 algébrico e a opção inteira usam predicado correspondente, mas checks e representação diferem; histórico calcula a distância quadrática completa, não mesma sequência aritmética.

| Perfil | Escala (ticks/µm) | Inteiro ns | Float64 algébrico ns | Float64 histórico ns | Int/histórico |
|---|---:|---:|---:|---:|---:|
| point | 1 | 99.51 / 141.48 | 16.16 / 29.91 | 10.96 / 16.17 | 9.07 / 8.75 |
| parallel | 1 | 88.12 / 122.90 | 15.37 / 27.72 | 16.38 / 22.96 | 5.39 / 5.37 |
| cross | 1 | 238.82 / 318.68 | 24.63 / 44.69 | 21.60 / 28.19 | 11.06 / 11.30 |
| random | 1 | 191.47 / 260.68 | 21.72 / 36.75 | 19.18 / 25.85 | 9.99 / 10.09 |
| point | 1000 | 100.96 / 143.20 | 16.30 / 30.70 | 11.00 / 16.19 | 9.18 / 8.87 |
| parallel | 1000 | 87.93 / 122.87 | 15.54 / 27.74 | 16.36 / 22.99 | 5.38 / 5.34 |
| cross | 1000 | 238.68 / 318.55 | 24.67 / 44.62 | 21.25 / 28.26 | 11.21 / 11.26 |
| random | 1000 | 192.49 / 260.59 | 21.60 / 36.70 | 19.24 / 25.84 | 10.00 / 10.10 |
| point | 1000000 | 100.12 / 142.06 | 16.35 / 30.59 | 11.01 / 16.18 | 9.18 / 8.78 |
| parallel | 1000000 | 88.43 / 122.43 | 15.42 / 27.74 | 16.37 / 22.92 | 5.40 / 5.32 |
| random | 1000000 | 165.00 / 227.18 | 19.80 / 34.20 | 17.68 / 23.91 | 9.31 / 9.49 |

Inteiro verificado / histórico: aproximadamente 5,32–11,30; inteiro / Float64 algébrico: 4,42–9,69. Nenhum caso cross pm elegível. Não atribuir isoladamente a i128 ou checks sem diagnóstico, nem extrapolar para todo runtime.

## Controle suplementar: resgate exato e AABB
[Run corrigida 49683676776](https://github.com/paulosince/emergence/actions/runs/49683676776), job 153039344424. Primeira submissão 49683659598 falhou na compilação (E0753, comentário interno de módulo incluído); corrigido exclusivamente comentário no arquivo derivado do controle, sem alterar nenhuma fórmula. Na terceira VM, reavaliou as 1321 fixtures, independentemente pelo mesmo oráculo. A variante desloca a origem para o primeiro ponto do candidato, divide **todos** os deslocamentos e o raio pelo MDC dos inteiros, e utiliza o predicado exato original. A transformação uniforme exata preserva a relação geométrica; não perde ticks, não converte para Float64. Não impõe escrita/reequilíbrio global, apenas cálculo local. Das 154 rejeições diretas, recuperou 140 (todas na escala pm) sem divergência nos casos aceitos; 14 continuaram rejeitadas (8 extremos e 6 pm). Não usar MDC automaticamente por proposta: seu custo não foi medido neste controle e nem toda entrada possui fator comum maior que 1. Uma implementação operacional exigirá estratégia inteira exata para lidar com casos rejeitados, ou um limite documentado e provado, além de benchmark.

AABB isolada (11 pares, mesma decisão, 1500 repetições por lote, terceira VM, entrada preconvertida):

| Escala (ticks/µm) | Casos elegíveis/total | Inteiro ns | Float64 ns | Int/Float |
|---|---:|---:|---:|---:|
| 1 | 432/432 | 9.91 | 7.57 | 1.310 |
| 1000 | 439/440 | 9.92 | 7.60 | 1.306 |
| 1000000 | 438/440 | 9.94 | 7.61 | 1.307 |

A AABB inteira preserva decisões e neste kernel custa ~2,3 ns adicionais por comparação; representação amplificada não causa custo sistemático isoladamente na bancada. Não mede índice de cubos, atualização de geometria, cálculo de raio de influência, transferência, ou custo de memória. Teste também não demonstra que deslocamento crescente não representável possa ser composto por arredondamentos sucessivos; a parametrização de crescimento, colisão/influência e constituição será retomada nos módulos D/T23. 

## Evidências
[ZIPs e controles](evidencias/2026-12-15-t21), commit `98b0aba1c1b98bea0c75d11b8b8711d2d006d9f8`, SHA-256 do manifest `79923daf96f326db55a36dcb86635a68ffe22198b3230fda059a2ad39202ad81`, arquivos íntegros e SHA256SUMS conferidos após push. T21 encerrado no escopo de caracterização dos predicados isolados, limites e custo, **não aprovação de geometria operacional ou escala espacial definitiva**. T22 próximo: compilação/substratos, ordem das reduções e equivalência; T23 convergência de resolução e T24–T29 os mecanismos locais e suas medições.
