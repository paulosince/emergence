# Calibração observacional auditiva e Ustr

29/12/2026 · 54 condições · 20 tripletas · 3 resoluções.

[Aquisição V18 intacta](https://github.com/paulosince/emergence/actions/runs/52545490774) · [Análise pré-especificada](https://github.com/paulosince/emergence/actions/runs/52545859953) · [Revisão racional e estrutural](https://github.com/paulosince/emergence/actions/runs/52546621569). [Resumo revisto](resultado-revisao/resumo.json) · [ranking visual](resultado-revisao/ranking-eixos.png) · [cobertura e ocupação](resultado-revisao/ustr-pareto.png).

## Métrica e alcance
Obtiveram-se 49.142.479 incidências, 38.711.941 incidências-âncora elegíveis e 62.110.828 relações candidatas. V18 em duas orelhas, fonte única próxima, com níveis físicos prescritos 65/75/85 dB SPL, não normalização indiscriminada de todos os sons a 85 dB. O protocolo está no código e no [diário experimental](https://github.com/paulosince/emergence/blob/main/oficial-rust/LOG-EXPERIMENTAL.md).

O observador mede semelhança de Hellinger entre distribuições de origens nos voxels e faz classificação por similaridade média, excluindo da comparação os valores das propriedades não-alvo da condição de teste. Isso testa oportunidade de generalização em contexto diferente, não acesso ou reconhecimento do Sdom. F0 físico não equivale à demonstração de uma percepção subjetiva de altura; frequência pura foi avaliada nas senoides.

## Intensidade e duração
Na janela fixa 20–120 ms após o onset, a fração/família de origens recrutadas e a contagem de incidências aumentaram estritamente nos 18/18 grupos de comparação ao elevar SPL. Medianas por nível:
| dB SPL | Origens distintas | Incidências/100 ms |
|---:|---:|---:|
| 65 | 10.780 | 193.496 |
| 75 | 16.457 | 299.519 |
| 85 | 20.273 | 372.767 |

Na mesma janela, a magnitude média da incidência diminuiu estritamente com intensidade em 16/18 contextos; na janela subsequente 10/18. Magnitude repassada é sensível à reserva e ao histórico, não demonstrada como intensidade física direta. A duração observada da atividade aumentou em 27/27 pares de duração do estímulo. Isso não equivale à percepção de duração.

## Ranking de 20 tripletas (R região, I intervalo, L defasagem, M magnitude, N recrutamento, P persistência)
Protocolo primário: maximizar o pior desempenho ajustado à chance entre os cinco contrastes e três resoluções. A primeira análise teve empate real entre RLP, RLM, RMN (1/12 no pior caso), inicialmente ordenado por erro de arredondamento de float. A revisão calcula frações exatas para classificação e ranking; desempate pela média exata. Primeiros: RLP, RLM, RMN.

Comparação de sensibilidade coerente com a distinção original de Paulo entre discriminantes e propriedades: maximizar o pior desempenho de F0, timbre e frequência, exigindo que nível e duração permaneçam acima do acaso em todas as resoluções. Os três primeiros são RIM, RIP, RMP.
| Tripla | F0 | Timbre | Frequência pura | Nível | Duração |
|---|---:|---:|---:|---:|---:|
| RIM | 74,1% | 55,6% | 100% | 37,0% | 100% |
| RIP | 74,1% | 55,6% | 100% | 37,0% | 100% |
| RMP | 55,6% | 64,8% | 100% | 37,0% | 98,1% |
| RIN (comparador de interesse) | 57,4% | 59,3% | 100% | 57,4% | 55,6% |
| RLP (geral #1) | 55,6% | 63,0% | 100% | 40,7% | 98,1% |
| RLM (geral #2) | 55,6% | 63,0% | 100% | 38,9% | 98,1% |
| RMN (geral #3) | 38,9% | 51,9% | 88,9% | 53,7% | 90,7% |

Valores a 32 bins, ranqueamento robusto considerando todas as resoluções. Acaso: 33,3% para testes de três classes; 50% para duração. Nenhum espaço resolveu todos os aspectos com alta acurácia. **Recomendação provisória da Clara:** RIP como primeiro candidato para próxima bancada (espaço semanticamente mais interpretável, não confundir magnitude/reserva com nível), RIN como comparação para recrutamento e RIM como controle empírico do ranking. Não é decisão final de arquitetura nem teste de reconhecimento autônomo.

## Distribuição estrutural
Sorteio uniforme e aleatório estratificado, independentes de estímulos. Na primeira varredura, nenhum cenário cumpriu ao mesmo tempo cobertura mínima de 95% dos centros e ocupação máxima proxy de 5%. Revisão acrescentou densidades intermediárias, raio de 7% e cobertura do domínio todo, além dos dois raios de núcleo hipotéticos de ocupação.

| Ustr iniciais | Distribuição | Raio suporte | Menor cobertura do domínio | Maior ocupação proxy r_core=1,5% | Menor cobertura dos centros |
|---:|---|---:|---:|---:|---:|
| 1.728 | estratificada aleatória | 8% | 99,44% | 2,48% | 80% (média 98%, até 1 Ustr nova por cenário) |
| 2.197 | estratificada aleatória | 8% | 99,92% | 3,16% | 100% |

A primeira é a solução condicional de menor N para cobertura de domínio ≥95% e ocupação ≤5%; a segunda é a menor N atendendo também a cobertura ≥95% de todos os centros testados. Em ambos os casos, o raio de suporte foi 8% do cubo normalizado. Se o núcleo hipotético tem raio de 3% (em vez de 1,5%), não há solução que satisfaça os dois limites. Esses percentuais são geométricos e observacionais, não medidas físicas/anatômicas. A quantidade absoluta não pode ser transposta para o Sdom sem definir volume, raio funcional, tamanho físico e custo de crescimento. Preferência provisória: distribuição aleatória estratificada mais econômica (1.728 na escala observacional) com nascimentos adaptativos, ou 2.197 se exigirmos cobertura inicial dos centros conhecidos. Não impor o número 1.728/2.197 no modelo.

## Restrições e próximos passos
A matriz é limitada a três F0, três famílias espectrais, duas durações, três níveis, uma posição de fonte e arranjos iniciais resetados, com candidata de pareamento observacional. Não afere interpretação musical, posição variável, reconhecimento de fala ou constituição da malha. Ampliar para outras fontes, durações e contextos independentes; avaliar disponibilidade estrutural com distâncias e volumes físicos, recursos de crescimento e dispersão. Preservar os resultados originais e a revisão, sem reclassificar o experimento como oficial V21.
