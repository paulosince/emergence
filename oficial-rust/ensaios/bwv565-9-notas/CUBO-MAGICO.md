# Cubo mágico — mudanças de eixo na mesma amostra

29/12/2026 — continuação do [ensaio BWV565 V18](RESULTADOS-V18.md).
Paulo identificou o procedimento como a ideia original do “cubo mágico”:
observar conjuntos de incidências sob diferentes combinações de propriedades,
sem pré-determinar seu conteúdo representacional.

[Execução em GitHub Actions](https://github.com/paulosince/emergence/actions/runs/52527460531) ·
[Código](comparar_eixos_v4.py) · [Resultados completos](analise-v4/comparacao-eixos.json) ·
[Gráfico](analise-v4/comparacao-eixos.png).

## Controle
Nenhuma nova transdução. Mesmas 7.216.490 incidências, 3.631.494 pares
mútuos segundo critério analítico ±1 ms. A execução reproduziu numericamente
a matriz de sobreposição anterior antes de testar novas combinações.

R: faixa ERB; I: intervalo entre incidências do mesmo ponto;
L: atraso entre ouvidos; M: magnitude repassada (reserva da V18, **não**
intensidade sonora). Faixa, I e L usam a voxelização original.
M foi voxelizada em passos 0,01, 0,025 e 0,05.

## Resultados (passo M=0,025)
| Tripla | Sobreposição normalizada, mesma altura | Alturas diferentes | Diferença |
|---|---:|---:|---:|
| RIL | 25,29% | 17,25% | +8,04 p.p. |
| RIM | 7,07% | 10,54% | −3,46 p.p. |
| RLM | 9,94% | 17,07% | −7,13 p.p. |
| ILM | 8,98% | 14,10% | −5,12 p.p. |

A inversão permaneceu em todos os três passos de magnitude. Para a dupla de
Lás, RIL produziu 25,30%, RIM somente 0,13%. Para a dupla de Rés, RLM
produziu 25,23%, evidenciando que o efeito não é idêntico em todos os pares.

## Interpretação
A utilidade de uma propriedade é relativa à distinção investigada. Magnitude
nesta transdução reflete reserva e histórico de atividade: pode ser relevante
para diferenciar situações, mesmo quando sua inclusão desfavorece a
convergência entre ocorrências de mesma altura. Não se depreende que o
motor deva descartar magnitude, nem instalar a combinação RIL como regra.

Este ensaio sugere que a seletividade das relações pode favorecer
abstração de algumas propriedades e preservação de outras, mas não demonstra
generalização ou abstração pelo Sdom. As janelas são rótulos do observador,
a amostra é apenas uma interpretação e os pares de mesma altura variam em
duração, contexto e estado da reserva. Para testar essas possibilidades é
necessário observar constituição e utilização autônomas em estímulos
controlados e novos, sem escolher eixos para satisfazer um resultado.
