# Casca geométrica de Adam

Modelo estático em Rust, adaptado da geometria histórica [robot-model.js](../../../../../../src/robot/body/robot-model.js). É uma implementação nova, sem alegação de equivalência com MuJoCo.

A origem é o centro do tronco; x é frente, y esquerda e z para cima. A pose inicial usa deslocamentos relativos em picômetros; para colocar as rodas a 75 mm do chão, posicionar o centro do tronco a 150 mm de altura. A cabeça fica com o topo a 400 mm, como na referência. Cada parte expõe forma, posição em pose neutra, pai e metadados de articulação.

Inclui tronco, pescoço, cabeça, dois olhos físicos, marcos de orelhas, duas rodas, duas rodinhas de treino e seus suportes, braços, antebraços, mãos e três dedos com duas falanges por mão. Os marcos de orelha são pontos de referência, não sensores. Os eixos e limites são informações estáticas; rotações, tendões, colisões, massas, cinemática e física **não estão implementados**. A pose neutra histórica tem braços pendentes e pontas abaixo do plano do chão quando o tronco está a 150 mm; isso não demonstra uma pose física válida. Os suportes são representados geometricamente, sem atribuir interações de colisão.

O valor de altura das rodinhas é o arredondado para 0,01 mm pelo gerador histórico. A conversão para picômetros é exata após esse arredondamento histórico. O alcance de autotoque e a função das rodinhas requerem testes físicos futuros. A equivalência com o modelo anterior não foi demonstrada.
