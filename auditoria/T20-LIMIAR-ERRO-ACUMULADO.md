# T20 — Limiar, representação escalada e erro acumulado

## Proveniência e escopo
Paulo propôs preservar representações inteiras de grandezas pequenas mediante escalas explícitas, com ns como candidato temporal; T20 caracteriza **magnitude**, não fixa uma unidade de magnitude, tempo, eficiência ou confiança. O contrato da Uint continua: toda incidência integra sua magnitude não negativa durante a janela; expira retirando o mesmo montante; dispara somente se ultrapassar o limiar e não estiver refratária. Após o disparo, o consumo integral instrumental do componente permanece. Nenhum motor histórico ou candidato operacional alterado.

O [candidato u64](nucleo-local/uint.rs) é copiado sem edição. O comparador Float64 é derivado por substituições registradas: tipo Magnitude, literais e operação finita de soma/subtração; mantém agenda, validações de identidade e relógio, limiar estrito, consumo e refratariedade. Entradas são não negativas, e resíduos negativos finitos são observados sem clamp para diagnóstico; não é um novo runtime autorizado. Conversão de magnitude e limiar na entrada: inteiro convertido a f64 e dividido pela escala convertida a f64. O [oráculo Python](benchmarks/t20-oraculo.py) usa somas de inteiros arbitrários e Fraction, com varredura independente da agenda do candidato. Compara os efeitos discretos integralmente, inclusive IDs expirados/consumidos, próximo wake, liberação, disparo e saldo. Para Float64 compara também com as somas racionais exatas dos números binários efetivamente representados, condicionando a avaliação ao estoque da própria trajetória Float64; contadores de entrada e aritmética não são mutuamente exclusivos. A divergência de trajetória é identidade/estado discreto, não mera diferença de bits.

## Execuções observadas
[Dois jobs](https://github.com/paulosince/emergence/actions/runs/49680952140), commit `1f320681867e18619eb028ce54f4d21e151329d2`, jobs 153029797325/153029797644. Mesmos resultados discretos em ambas VMs. 56 cenários, 15.932 instantes e 15.283 incidências em cada VM; escalas decimais ×10, ×1000, ×10^6, ×10^9 e escala 1 em fronteira de 2^53 e u64 MAX. Casos abaixo/igual/acima, permutações, expiração, consumo, fim refratário, mistura de magnitudes grandes/pequenas, acúmulo e cancelamento. Overflow int MAX+1 recusado antes de mutação e estoque MAX expirado exatamente.

| Medida por VM | Inteiro | Float64 |
|---|---:|---:|
| Instantes com soma divergente da referência da própria trajetória | 0 | 10905 |
| Soma binária de entradas diferente da racional | não aplicável | 10876 |
| Erro aritmético relativo à soma binária exata | 0 | 6890 |
| Decisão binária exata diferente da racional | 0 | 33 |
| Decisão feita no Float64 diferente da binária exata | 0 | 17 |
| Disparos indevidos em relação à referência racional do próprio estoque | 0 | 20 |
| Disparos omitidos nas mesmas condições | 0 | 4 |
| Resíduos na soma racional zero | 0 | 25 |
| Somas negativas espúrias | 0 | 21 |
| Trajetórias discretas que divergem da referência inteira | 0 | 22/56 |
| Instantes com trajetória discreta divergente | 0 | 4080 |

Exemplo confirmado nos logs: 0,1 + 0,2 = 0,3 no racional, sem ultrapassar; Float64 = 0,30000000000000004, dispara. A diferença neste caso já está presente ao somar exatamente os números binários codificados. Não atribuir tudo ao acumulador. Os casos são adversariais, não uma amostra representativa do Sdom.

Controle independente de quantização, via Fraction, sobre 36 combinações de quatro escalas, valores meio tick abaixo/igual/acima de 0,3 e três políticas (piso, mais próximo empate par, teto): 7 modificações da decisão estrita. É cálculo do oráculo, não execução da Uint com valores não representáveis. Nenhuma escala/política de arredondamento é selecionada. Aritmética inteira exata vale para entradas representáveis e sem overflow.

## Desempenho: medidas pareadas
Em ambos os primeiros jobs: quatro perfis × três escalas (1000, 10^6, 10^9), 32.768 ativações por lote, 9 pares alternados; magnitudes 1/4 exatamente representáveis nos dois tipos, mesmos efeitos discretos e estoques verificados antes do cronômetro. Preconversão fora do cronômetro; este mede a ativação (inclui estruturas, checks, consumo e observação). A primeira medição deu razão mediana Float/Int de 1,0135–1,0475. Porém o checksum temporizado normalizava os saldos a cada ativação com uma divisão inteira vs multiplicação/conversão de Float64. **Não atribuir a diferença à representação.**

Controle [49681123329](https://github.com/paulosince/emergence/actions/runs/49681123329), job 153030398466: variante derivada exclusivamente removendo a normalização do checksum temporizado e usando os mesmos contadores discretos, preservando as verificações de saldo e efeitos antes do cronômetro. Uma terceira VM, dois rodízios (forward / reverse), mesmos perfis, 9 pares por perfil/escala/rodízio. Medianas por ativação; razão é a mediana das razões pareadas, não quociente de medianas.

| Perfil | Escala | Inteiro ns/ativação | Float64 ns/ativação | Razão Float/Int (mediana pareada) |
|---|---:|---:|---:|---:|
| tiny | 1000 | 88.77 / 88.74 | 87.58 / 88.02 | 0.9902 / 0.9931 |
| medium | 1000 | 102.24 / 103.19 | 100.55 / 100.93 | 0.9854 / 0.9833 |
| dense | 1000 | 119.30 / 118.79 | 116.27 / 117.06 | 0.9835 / 0.9888 |
| fire | 1000 | 74.39 / 75.70 | 74.52 / 75.76 | 0.9996 / 0.9923 |
| tiny | 1000000 | 88.43 / 88.54 | 87.07 / 87.46 | 0.9844 / 0.9869 |
| medium | 1000000 | 104.05 / 103.10 | 100.98 / 102.93 | 0.9653 / 0.9985 |
| dense | 1000000 | 124.01 / 118.02 | 117.58 / 120.16 | 0.9558 / 1.0052 |
| fire | 1000000 | 75.32 / 75.11 | 74.66 / 74.34 | 0.9841 / 0.9921 |
| tiny | 1000000000 | 88.64 / 88.11 | 87.41 / 87.58 | 0.9827 / 0.9887 |
| medium | 1000000000 | 105.26 / 103.43 | 101.38 / 101.49 | 0.9683 / 0.9801 |
| dense | 1000000000 | 118.41 / 118.79 | 118.55 / 118.63 | 1.0067 / 1.0094 |
| fire | 1000000000 | 73.80 / 75.55 | 73.97 / 75.55 | 0.9932 / 1.0000 |

Razão Float/Int 0,9558–1,0094; neste recorte o Float64 frequentemente tem pequena vantagem, mas não há vantagem ampla e universal. A inversão após controle demonstra por que não atribuímos a primeira diferença à aritmética (também se trata de VM diferente, não isolamento causal da instrumentação em máquina idêntica). O custo de uma mudança de escala quando o trabalho se mantém igual é pequeno, sem inferência para resolução que altere a quantidade de eventos, transdução, conversões ou motor completo. Ambos os tipos escalares são 64 bits; não houve medida independente de RSS nem ensaio GPU; não extrapolar igualdade de memória total/tempo real.

## Preservação e próximos passos
[ZIPs, fontes, diffs, inputs, traços, dados, ambiente, controles e SHA256SUMS](evidencias/2026-12-15-t20), commit `292cc6516b80ab68aef082c68877e858246ca55b`; SHA-256 do manifest `055155b052be52730f220441fc2dec4d4a08a83f8b1e0cf5ec58088241e77d94`. Digests do serviço e ZIPs verificados, SHA256SUMS conferido após push. T20 encerrado **no escopo da caracterização de erros, decisão, custo e limites**, não escolha definitiva de escala/largura nem equivalência geral. T21 é geometria: testar coordenadas dimensionadas e decisões geométricas contra referência independente. T23 inclui ms como controle grosso, ns como candidato inicial; T58 ainda pendente. 
