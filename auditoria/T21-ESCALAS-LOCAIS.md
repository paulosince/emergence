# T21 — complemento: resolução espacial e largura local comprovada

## Questão e método
Paulo questionou se espaço deveria compartilhar o prefixo nano escolhido provisoriamente para tempo e solicitou comparar escalas/inteiros/Float64. **Não existe exigência dimensional de usar o mesmo prefixo em tempo e espaço.** Decisões físicas de propagação dependem da coerência entre as duas discretizações; a convergência temporotopológica ainda pertence a T23. Este teste não escolhe escala, não altera o runtime, não modifica o contato nem estabelece que qualquer variante é biologicamente adequada.

[Kernel](benchmarks/t21-escalas-locais.rs) e [oráculo](benchmarks/t21-escalas-oraculo.py) reutilizam a formulação algébrica independente de raiz do T21, sem alterar suas fontes. O corpus fixa os mesmos 828 cenários físicos em décimos de nm (entrada racional), com raio de teste 2 µm proveniente da V20.4, posições negativas e tradução ilustrativa de 200 mm que **não** é medida atribuída ao robô, 294 casos adversariais de limiar, 5 perfis sintéticos de 96 casos locais cada (pontos, paralelos, cruzamentos, aleatórios e extensão superior), e 54 alternativas em 18 grupos de escolha local de crescimento. A escala alterna 1/10/100/1000/10000 ticks por µm (1µm,100nm,10nm,1nm,0,1nm). Conversão por mais próximo com empate par é convenção explícita experimental, não política aprovada. O oráculo usa aritmética Fraction e compara: (1) geometria física de entrada (2) geometria depois de quantizada (3) decisões do inteiro e Float64 na mesma geometria representada. Float64 testado tanto em coordenadas de ticks quanto convertidas a µm. A saída de comparação é menor/igual/maior da distância² em relação ao raio²; decisão de penetração é menor estrito. A escolha de proposta é primeiro caminho que não penetra, entre candidatos fixos; não constitui uma trajetória dinâmica completa.

## Limite de largura local
D = máximo entre a amplitude de cada eixo dos quatro pontos e o raio, em ticks. Após determinar min/max em i128 (diferenças de i64 representáveis), desloca-se a origem local para os mínimos dos eixos. Cada diferença tem módulo <=D. Bounds conservadores: módulo de produto escalar <=3D², componente de produto vetorial <=2D², norma quadrática deste <=12D⁴, numeradores de parâmetros <=18D⁴, produto misto <=6D³, quadrado <=36D⁶, raio² vezes determinante <=12D⁶. Em D<=512, 36D⁶<=648518346341351424<2^63-1; em D<=1.000.000, 36D⁶<=3,6e37<2^127-1. São limites suficientes conservadores para este predicado, não máximos possíveis nem garantia para outra geometria. D>limite aciona exatamente o predicado checked anterior, sem Float64 silencioso. Zero unsafe e nenhuma desabilitação de verificação de entradas; o build de desempenho usa overflow-checks=no **somente no ambiente de bancada**, cada entrada do predicado ilimitado é previamente validada pela prova; build overflow-checks=yes executado sobre as mesmas entradas e traços idênticos. Não autorizar compilação desprotegida do motor, nem reuso de prova se coordenadas/raios mudarem.

A diferença entre medir `bounded` (preparação/validação da faixa efetuada por chamada) e `prepared` (preparação fora do cronômetro) é intencional; a segunda só seria aplicável operacionalmente com uma invariância local demonstrada e custo de preparação amortizado, que não foi demonstrado neste ensaio.

## Exatidão observada
[Run 49686881043](https://github.com/paulosince/emergence/actions/runs/49686881043), commit `fa42c90357ed4f261b602ad0bf38dcca0cc0bae7`, jobs 153050362714/153050363125. 4140 casos por VM, traços idênticos overflow-checks=yes/no; ZERO rejeições e ZERO decisões incorretas de ambos inteiros (além de zero divergências Float64 ticks/µm e AABB individualizadas contra a **referência quantizada**, em ambas as VMs). O Float64 na escala fonte de 0,1 nm também coincide com a referência física destes fixtures, o que não revoga as contraprovas adversariais anteriores.

| Escala | Casos i64 | Casos i128 | Decisões ternárias mudadas pela quantização | Colisões mudadas (omitidas / indevidas) | AABB mudadas vs. fonte | Escolhas de crescimento mudadas |
|---|---:|---:|---:|---:|---:|---:|
| 1 µm | 828 | 0 | 374 | 185 (184 / 1) | 208 | 17/18 |
| 100 nm | 737 | 91 | 206 | 103 (101 / 2) | 105 | 11/18 |
| 10 nm | 194 | 634 | 118 | 59 (59 / 0) | 59 | 5/18 |
| 1 nm | 0 | 828 | 40 | 20 (20 / 0) | 20 | 2/18 |
| 0,1 nm | 0 | 828 | 0 | 0 | 0 | 0/18 |

Conjuntos de 480 casos dos perfis sintéticos (fora dos 294 adversariais e 54 propostas de crescimento): 36, 2, 0, 0 e 0 mudanças de decisão de colisão nas escalas 1µm, 100nm, 10nm, 1nm e 0,1nm. Em 10nm os 59 casos alterados estão todos nos controles deliberadamente próximos ao contato (54 fronteiras e 5 propostas); em 1nm são 18+2. Não estimar frequências reais; 0,1nm reproduz a entrada **por construção**, não prova suficiência científica. Para este raio de teste, o caminho i64 D<=512 permite amplitude/raio de até 512µm, 51,2µm, 5,12µm ou 0,512µm nas quatro escalas; nesta última, o raio instrumental 2µm já excede o bound, o que não prova impossibilidade de outro predicado i64.

## Desempenho pareado
Entradas pré-convertidas, 96 casos por perfil em todas as 4 escalas cronometradas, confirmação de relação ternária idêntica e checksum da decisão binária. 9 lotes por perfil/escala/variante, 1000 repetições por lote, ordem alternada nas duas VMs, uma CPU; comparar dentro de cada VM. `checked` é o predicado inteiro T21 anterior, `bounded` contém a prova por chamada, `prepared` exclui preparação/validação do cronômetro, Float64 usa a formulação algébrica correspondente em ticks (conversão fora do cronômetro). Medianas ns forward/reverse, razão é mediana pareada. O layout da variante preparada também difere; não é isolamento puro do tipo aritmético. Não mede GPU, RSS, persistência, taxa de eventos inteira nem custo de preparação ao longo de crescimento dinâmico. 

| Escala (ticks/µm) | Perfil | i64/96 | checked ns | limite+predicado ns | preparado ns | Float64 ns | preparado/Float |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | points | 96 | 136.07 / 132.37 | 34.59 / 34.19 | 22.28 / 17.75 | 24.65 / 23.75 | 0.91 / 0.75 |
| 1 | parallel | 96 | 109.29 / 107.87 | 33.26 / 33.06 | 21.71 / 16.68 | 23.35 / 22.92 | 0.95 / 0.73 |
| 1 | cross | 96 | 292.87 / 284.40 | 52.38 / 50.91 | 31.14 / 27.48 | 34.71 / 33.80 | 0.90 / 0.81 |
| 1 | random | 96 | 250.86 / 246.53 | 47.55 / 46.97 | 28.40 / 24.62 | 32.29 / 31.49 | 0.88 / 0.78 |
| 1 | large | 96 | 253.46 / 248.24 | 47.26 / 46.76 | 28.47 / 24.45 | 32.41 / 31.86 | 0.87 / 0.77 |
| 10 | points | 96 | 129.35 / 127.08 | 33.86 / 33.48 | 21.56 / 17.16 | 22.98 / 22.85 | 0.95 / 0.75 |
| 10 | parallel | 96 | 93.43 / 90.75 | 31.14 / 30.61 | 20.98 / 14.84 | 21.11 / 20.30 | 0.99 / 0.73 |
| 10 | cross | 96 | 291.02 / 284.35 | 51.52 / 51.04 | 31.56 / 27.54 | 34.03 / 33.55 | 0.92 / 0.82 |
| 10 | random | 96 | 253.03 / 246.69 | 48.27 / 46.83 | 28.57 / 23.71 | 32.46 / 31.59 | 0.88 / 0.75 |
| 10 | large | 5 | 252.54 / 248.96 | 123.46 / 122.53 | 113.20 / 104.14 | 32.25 / 31.67 | 3.50 / 3.28 |
| 100 | points | 96 | 132.14 / 129.33 | 33.98 / 33.68 | 22.07 / 17.22 | 24.01 / 23.46 | 0.92 / 0.74 |
| 100 | parallel | 0 | 94.00 / 91.00 | 75.75 / 74.38 | 62.46 / 54.51 | 20.92 / 20.38 | 2.95 / 2.68 |
| 100 | cross | 0 | 290.91 / 285.12 | 138.50 / 134.97 | 127.17 / 116.92 | 34.63 / 33.51 | 3.68 / 3.49 |
| 100 | random | 0 | 252.03 / 247.01 | 127.34 / 125.08 | 115.95 / 107.39 | 32.31 / 31.45 | 3.61 / 3.41 |
| 100 | large | 0 | 255.25 / 249.31 | 128.49 / 125.83 | 117.87 / 107.73 | 32.50 / 31.74 | 3.62 / 3.39 |
| 1000 | points | 0 | 133.15 / 129.26 | 90.72 / 88.99 | 78.23 / 69.09 | 23.44 / 23.33 | 3.30 / 2.96 |
| 1000 | parallel | 0 | 92.80 / 90.73 | 76.59 / 74.45 | 62.40 / 54.31 | 20.68 / 20.22 | 3.02 / 2.69 |
| 1000 | cross | 0 | 290.00 / 284.72 | 137.45 / 135.40 | 125.94 / 116.99 | 34.16 / 33.63 | 3.67 / 3.48 |
| 1000 | random | 0 | 250.08 / 248.01 | 127.08 / 125.08 | 116.06 / 106.88 | 32.28 / 31.43 | 3.57 / 3.39 |
| 1000 | large | 0 | 254.71 / 248.22 | 129.43 / 126.00 | 116.63 / 107.62 | 32.67 / 31.70 | 3.61 / 3.40 |

Com prova por chamada, nenhum perfil superou Float64; casos i64 ~1,42–1,52× mais lentos; casos i128 ~3,6–4,04×. Quando preparados, perfis i64 tiveram razões ~0,73–0,995, ganho pequeno a moderado; 100nm perfil large (5/96 i64) continua ~3,28–3,50× mais lento; 10nm só pontos se beneficiaram de i64. 1nm permanece i128 nesta formulação (~2,68–3,67× mais lento preparado). O contraste original de 5–11× do T21 não é diretamente pareado a este novo conjunto, mas `checked` vs `bounded` aqui permite comparação no mesmo trabalho. A escala 100nm não deve ser adotada só para obter i64: modifica 103 decisões e 11/18 escolhas nos casos de fronteira. 10nm é candidato investigativo intermediário; 1nm mais fino preserva mais casos, sem resolver todos. Float64 foi competitivo e correto neste recorte, não prova de segurança universal. Recomenda-se investigar limites/provas reutilizáveis sem descartar informação constitutiva para economizar bits, testar o modelo representativo e convergência T23; sem escolher estratégia definitiva neste complemento.

## Preservação
[Run 49687056992](https://github.com/paulosince/emergence/actions/runs/49687056992), job 153050987008. [ZIPs com fontes, fixtures, resultados e manifest](evidencias/2026-12-15-t21-escalas), commit `e4c40bc23518bd5b13d5b67a211d2ab13b93714e`, SHA-256 do manifest `1c56c98454af42a96d0e37858bb5fc70c0e16defc4dfd9293dc3ce8599e6bb3b`. Digests/arquivos internos e checksums após push verificados. **21/70 permanece**: complemento T21, T22 ainda não iniciado.
