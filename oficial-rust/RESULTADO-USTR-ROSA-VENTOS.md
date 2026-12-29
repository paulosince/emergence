# Rosa dos ventos tridimensional — FCC × BCC

Paulo propôs territórios que se deformam como bolhas, e observou que 14 direções poderiam fechar a rosa tridimensional. Hipótese registrada no [log](LOG-EXPERIMENTAL.md), [literatura](../docs/literatura-territorios-ustr-2026-12-29.md).

## Ensaio
[Execução 52628697228](https://github.com/paulosince/emergence/actions/runs/52628697228), revisão 1da7c9eff4272cb386e1db98b4aaf6033b9d96cb. Caixa periódica instrumental de 3³ células cúbicas convencionais. FCC 4 pontos/célula (108 Ustrs), BCC 2 (54). Volume-alvo por Ustr 65.900 µm³, conforme referência NB de domínio fora do núcleo coclear. Passos em pm pares: FCC 64.118.270; BCC 50.890.706; volume médio exatamente a³/4 e a³/2 respectivamente, arredondados ao passo de 1 pm; diferenças em relação ao alvo abaixo de 0,01%. Quatro perturbações independentes por eixo (0, ±0,5, ±2, ±5 µm), três sementes em níveis não nulos. Centros sorteados em torno das sementes regulares, não pontos independentes em todo o volume.

Voronoi recalculado para cada novo conjunto de centros, não física de espuma. Cada célula foi recortada em semiespaços por Fraction, todos os vértices em coordenadas racionais. Vizinhos por faces de área positiva, excluindo contato unicamente por aresta ou vértice. Enumeração de imagens periódicas limitada por raio conservador de cobertura. Verificado: soma exata dos volumes = volume da caixa em cada caso, simetria das adjacências e inexistência de faces artificiais externas. A distância máxima ao centro é o maior raio entre todos os vértices (ceil em pm). Não afirma capacidade de Uints, extensão de protuberâncias, alcance químico ou reconhecimento. Motor inalterado.

| Malha | Jitter µm/eixo | Semente | Células | Faces mín–máx | >14 | Alcance máximo ceil pm |
|---|---:|---:|---:|---:|---:|---:|
| FCC | 0 | 1701 | 108 | 12–12 | 0 | 32059135 |
| FCC | 0.5 | 1701 | 108 | 12–16 | 35 | 32270535 |
| FCC | 0.5 | 1702 | 108 | 12–17 | 39 | 32171924 |
| FCC | 0.5 | 1703 | 108 | 12–16 | 31 | 32229510 |
| FCC | 2 | 1701 | 108 | 12–17 | 35 | 32955210 |
| FCC | 2 | 1702 | 108 | 12–17 | 41 | 32553025 |
| FCC | 2 | 1703 | 108 | 12–16 | 35 | 32783515 |
| FCC | 5 | 1701 | 108 | 12–16 | 42 | 35122903 |
| FCC | 5 | 1702 | 108 | 12–17 | 34 | 34874579 |
| FCC | 5 | 1703 | 108 | 12–17 | 34 | 33798672 |
| BCC | 0 | 1701 | 54 | 14–14 | 0 | 28448770 |
| BCC | 0.5 | 1701 | 54 | 14–14 | 0 | 28798500 |
| BCC | 0.5 | 1702 | 54 | 14–14 | 0 | 28851521 |
| BCC | 0.5 | 1703 | 54 | 14–14 | 0 | 28784257 |
| BCC | 2 | 1701 | 54 | 14–14 | 0 | 29921457 |
| BCC | 2 | 1702 | 54 | 14–14 | 0 | 30074893 |
| BCC | 2 | 1703 | 54 | 14–14 | 0 | 29863506 |
| BCC | 5 | 1701 | 54 | 14–14 | 0 | 32905334 |
| BCC | 5 | 1702 | 54 | 14–14 | 0 | 31929934 |
| BCC | 5 | 1703 | 54 | 14–14 | 0 | 32531462 |

## Resultados e limites

- FCC ideal: 108/108 células com exatamente 12 faces. Após jitter de ±0,5 µm, já aparecem células com 17 faces; nos nove conjuntos perturbados houve 12–17 faces.
- BCC ideal: 54/54 com 14 faces, seis direções axiais e oito diagonais. Nos nove conjuntos perturbados, 486/486 com 14 faces; total 540/540. O teto de 14 foi preservado em todos os valores testados, não prova garantia para jitter maior, sementes independentes ou inserção/eliminação dinâmica.
- Ambas cobriram a caixa em 20/20 casos, 1.620 células avaliadas. BCC ideal alcance máximo 28,448770 µm, FCC 32,059135 µm. Com ±5 µm, BCC pior alcance 32,905334 µm, FCC 35,122903 µm. São extensões de domínio, não alcances funcionais automaticamente autorizados.
- Rosa BCC é candidata preferencial para **malha inicial estratificada, perturbada**; ainda exige autorização para 14 protuberâncias em unidades completamente conectadas, e regra de tamanho e posição compatível com a nova geometria. Não basta representar o domínio como esfera de 25 µm; separar alcance e território de cobertura.
- Deformação contínua bijetiva dos próprios territórios preserva a topologia matematicamente, mas tal construção também predefine a topologia inicial, e não equivale a Voronoi recalculado depois de sorteio. Expansão autônoma precisa avaliação independente.
