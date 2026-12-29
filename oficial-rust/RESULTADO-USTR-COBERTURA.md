# Ustr — cobertura de esferas vs grau territorial, bancada observacional (29/12/2026)

Hipóteses do responsável: fechar lacunas, permitir até 12 protuberâncias se preciso; aumentar diâmetro; ou territórios elásticos (espuma). [Log](LOG-EXPERIMENTAL.md) e [pesquisa](../docs/literatura-territorios-ustr-2026-12-29.md).

## Desenho

Caixa periódica de 150 µm de lado, instrumental (não núcleo coclear). 16.000 tentativas de sorteio sequencial de centros por semente, com repulsão modelada **somente no ensaio** como distância mínima. Seis afastamentos mínimos (35–60 µm), sete diâmetros de influência (50–80 µm), quatro sementes (1701–1704), 168 casos. Cálculos geométricos nos pm inteiros e distâncias squared int64 dentro de limite demonstrado (3×(75e6)^2<2^63). 27.000 centros de voxels de 5 µm por distribuição, cobertura estimada e limite inferior/superior conservador pela distância máxima desde centro de voxel (ceil√3×2,5 µm). Igualdade de distância de fronteira conta como gatilho (S-86). Grau aqui = número de vizinhos cujos territórios se tocam/sobrepõem, não conexões físicas já constituídas. Capacidade de Uints por Ustr, ocupação de matéria e caminhos não avaliados.

[Execução GitHub 52627204011](https://github.com/paulosince/emergence/actions/runs/52627204011); revisão 8452489477320442419f62699e20e749735124bb. Resultados CSV e JSON no artefato. Nenhuma alteração oficial.

| Distância mínima µm | Diâmetro µm | Ustr média | Cobertura média % | Pior semente % | Limite inferior pior % | Grau máximo | Ustr >12 % |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 35 | 50 | 52.25 | 83.184 | 81.578 | 54.426 | 12 | 0 |
| 35 | 55 | 52.25 | 93.109 | 92.27 | 71.23 | 14 | 2.871 |
| 35 | 60 | 52.25 | 98.133 | 97.781 | 84.881 | 17 | 67.464 |
| 35 | 65 | 52.25 | 99.766 | 99.667 | 94.144 | 21 | 97.608 |
| 35 | 70 | 52.25 | 99.994 | 99.989 | 98.619 | 27 | 100 |
| 35 | 75 | 52.25 | 100 | 100 | 99.848 | 32 | 100 |
| 35 | 80 | 52.25 | 100 | 100 | 99.993 | 37 | 100 |
| 40 | 50 | 34.75 | 63.962 | 61.248 | 36.185 | 8 | 0 |
| 40 | 55 | 34.75 | 78.15 | 75.637 | 50.296 | 11 | 0 |
| 40 | 60 | 34.75 | 89 | 86.933 | 65.437 | 12 | 0 |
| 40 | 65 | 34.75 | 95.694 | 94.237 | 78.933 | 15 | 20.863 |
| 40 | 70 | 34.75 | 98.852 | 98.159 | 89.252 | 18 | 83.453 |
| 40 | 75 | 34.75 | 99.832 | 99.641 | 95.593 | 22 | 98.561 |
| 40 | 80 | 34.75 | 99.995 | 99.989 | 98.707 | 24 | 100 |
| 45 | 50 | 25 | 48.039 | 46.089 | 26.296 | 5 | 0 |
| 45 | 55 | 25 | 61.925 | 59.726 | 37.122 | 8 | 0 |
| 45 | 60 | 25 | 74.836 | 72.841 | 49.9 | 10 | 0 |
| 45 | 65 | 25 | 85.435 | 84.415 | 63.437 | 11 | 0 |
| 45 | 70 | 25 | 92.946 | 92.485 | 76.219 | 13 | 6 |
| 45 | 75 | 25 | 97.338 | 97.185 | 86.848 | 16 | 39 |
| 45 | 80 | 25 | 99.245 | 99.115 | 94.015 | 17 | 96 |
| 50 | 50 | 19 | 36.827 | 32.967 | 18.611 | 0 | 0 |
| 50 | 55 | 19 | 48.75 | 43.659 | 26.311 | 6 | 0 |
| 50 | 60 | 19 | 61.24 | 55.174 | 35.704 | 8 | 0 |
| 50 | 65 | 19 | 73.017 | 66.663 | 46.741 | 10 | 0 |
| 50 | 70 | 19 | 82.837 | 76.944 | 58.304 | 12 | 0 |
| 50 | 75 | 19 | 90.338 | 85.511 | 69.426 | 13 | 2.632 |
| 50 | 80 | 19 | 95.312 | 92.137 | 79.511 | 15 | 17.105 |
| 55 | 50 | 12.5 | 24.26 | 21.4 | 12.048 | 0 | 0 |
| 55 | 55 | 12.5 | 32.27 | 28.363 | 16.922 | 0 | 0 |
| 55 | 60 | 12.5 | 41.768 | 36.833 | 23.052 | 5 | 0 |
| 55 | 65 | 12.5 | 52.121 | 46.133 | 30.563 | 6 | 0 |
| 55 | 70 | 12.5 | 62.663 | 56.378 | 39.159 | 7 | 0 |
| 55 | 75 | 12.5 | 72.831 | 66.544 | 48.941 | 8 | 0 |
| 55 | 80 | 12.5 | 81.675 | 76.137 | 59.111 | 10 | 0 |
| 60 | 50 | 10 | 19.437 | 17.511 | 9.841 | 0 | 0 |
| 60 | 55 | 10 | 25.791 | 23.226 | 13.83 | 0 | 0 |
| 60 | 60 | 10 | 33.571 | 30.226 | 18.907 | 0 | 0 |
| 60 | 65 | 10 | 42.466 | 38.207 | 24.915 | 4 | 0 |
| 60 | 70 | 10 | 52.308 | 47.526 | 32.204 | 6 | 0 |
| 60 | 75 | 10 | 62.369 | 57.385 | 40.685 | 7 | 0 |
| 60 | 80 | 10 | 72.223 | 67.641 | 50.122 | 8 | 0 |

## Resultado

Nenhuma combinação testada atingiu cobertura amostral completa e grau máximo ≤12 simultaneamente. Melhor cobertura média com grau máximo ≤12: distância mínima 40 µm, diâmetro 60 µm, 89,0%, pior 86,933%, grau máximo 12. Fixando 40 µm e aumentando diâmetro para 70/80 µm: 98,852%/99,995%, grau máximo 18/24, respectivamente. Diâmetro maior corrobora hipótese de fechamento de lacunas para centros fixos, mas não a suficiência dessa medida para capacidade de conexão. Cobertura amostral 100% não garante cobertura contínua; limites conservadores explicitados. Não concluir impossibilidade universal, nem escolher parâmetros oficiais por esta bancada. O próximo ensaio compara partição observacional dos mesmos centros, com testemunhos de face racionais e sem afirmar ausência de faces estreitas.

## Comparação: territórios poligonais tipo espuma (Voronoi)

[Run 52627691763](https://github.com/paulosince/emergence/actions/runs/52627691763), revisão 9bb2b0e8a6b7dce70875ee613a2fed4e21bdc616. Reexecução sem NumPy reproduziu os 168 resultados agregados exatamente (42 resumos idênticos); adicionalmente, para os mesmos 24 conjuntos de centros, atribuiu pontos amostrais ao centro mais próximo por comparação inteira. Faces candidatas nas arestas entre amostras de rótulos distintos: interseção racional da aresta com a bissetriz de dois centros e confirmação de que ambos estão empatados e estritamente mais próximos que qualquer terceiro centro, com periodicidade exata. Certifica adjacência de células por uma região relativa aberta da face; não prova inexistência das faces não observadas. Grau contado por vizinhos distintos, limite inferior. Não há modelo de tensão superficial, Laguerre ponderado, fronteiras biológicas ou rede física constituída.

| Distância mínima µm | Semente | Ustrs | Faces certificadas (pares) | Grau máx. inferior | Ustrs >12 comprovadas |
|---:|---:|---:|---:|---:|---:|
| 35 | 1701 | 51 | 360 | 18 | 43 |
| 35 | 1702 | 52 | 366 | 18 | 43 |
| 35 | 1703 | 53 | 369 | 19 | 41 |
| 35 | 1704 | 53 | 375 | 19 | 43 |
| 40 | 1701 | 37 | 260 | 17 | 28 |
| 40 | 1702 | 34 | 242 | 17 | 29 |
| 40 | 1703 | 35 | 245 | 17 | 30 |
| 40 | 1704 | 33 | 228 | 20 | 24 |
| 45 | 1701 | 25 | 172 | 16 | 20 |
| 45 | 1702 | 26 | 180 | 19 | 20 |
| 45 | 1703 | 25 | 178 | 17 | 25 |
| 45 | 1704 | 24 | 168 | 17 | 20 |
| 50 | 1701 | 20 | 133 | 15 | 17 |
| 50 | 1702 | 17 | 104 | 14 | 6 |
| 50 | 1703 | 20 | 134 | 15 | 17 |
| 50 | 1704 | 19 | 126 | 16 | 13 |
| 55 | 1701 | 11 | 51 | 10 | 0 |
| 55 | 1702 | 13 | 71 | 12 | 0 |
| 55 | 1703 | 13 | 70 | 12 | 0 |
| 55 | 1704 | 13 | 70 | 12 | 0 |
| 60 | 1701 | 9 | 36 | 8 | 0 |
| 60 | 1702 | 11 | 53 | 10 | 0 |
| 60 | 1703 | 9 | 36 | 8 | 0 |
| 60 | 1704 | 11 | 53 | 10 | 0 |

Para separações 35–50 µm, 419 de 524 Ustrs tinham comprovadamente mais de 12 vizinhas por faces (79,96%); uma atingiu pelo menos 20. As separações 55–60 µm têm apenas 9–13 centros na caixa periódica, o que limita artificialmente o número de vizinhos distintos; ausência de saturação nessas amostras não é demonstração de capacidade numa malha extensa. Geometria de Voronoi preenche o espaço por definição, mas não encurta a distância para um centro de Ustr ou prova alcance de sinal, capacidade de suporte ou possibilidade geométrica de conectar todas as faces. Esta comparação não é uma espuma física relaxada, apenas aproximação poligonal. Recomendação: distinguir cobertura e conectividade material, ou reconsiderar a cardinalidade/ramificação das protuberâncias antes de congelar V21. Nenhuma decisão oficial tomada.
