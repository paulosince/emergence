# Transdução integral para observar o minuto de Mozart

O WAV da sala, inclusive o fade, é o mesmo da V20.3: SHA-256
`44ffb7671784ac6286ac0dddbece3e49594565dd4f379c1765bae1c78541f7a6`.
A borda V18 processou todas as 64 faixas e 21.731 posições possíveis por
cóclea, com estado contínuo por ponto. A divisão de trabalho foi por ouvido
e faixa, nunca por segmentos independentes no tempo. Os seis pontos
usados pelo ensaio original coincidiram exatamente em tempo, ponto e
magnitude durante os 60,1 segundos, comparando as duas execuções.

| | Esquerda | Direita |
|---|---:|---:|
| Faixas com incidência positiva | 62 | 63 |
| Posições transdutivas com incidência positiva | 18.663 | 18.320 |
| Incidências positivas | 157.344.041 | 150.055.828 |

O asset `bancada-v20/v203-transducao-todas.json.gz` grava, a 60 quadros/s,
a soma das magnitudes por faixa dividida pela capacidade daquela faixa,
com referência visual global p99 e curva fixa. O espectro acústico e a
luz verde têm semânticas distintas. Não há compensação com o tempo para
forçar o brilho a ficar constante. Nos seis pontos do ensaio anterior, a
magnitude média caiu de 0,699 no primeiro segundo para cerca de 0,198
entre os segundos 4 e 8, enquanto a contagem por segundo subiu. A V18
começa com reserva máxima e tem regras de consumo e recuperação; os
dados não implicam que a música perdeu volume nesse intervalo.

Em Ajustes, o acompanhamento de Upro focaliza a trajetória registrada:
na Cpro a ¼×, ou perto da entrada do núcleo no relógio de replay. O halo
na saída usa as posições das mesmas incidências em trânsito; é um realce
visual, não uma fonte nova, e não acende canais vazios. A atividade verde
integral **não altera** a simulação de crescimento do piloto de 12 Upros
nem os resultados de nascimento, contato, aceite ou transmissão.
