[EMERGENCE](../../README.md) / [Revisão dos testes](README.md)

# O que foi contado e como conferir as configurações

**19/12/2026 · Revisão dos cálculos e da interpretação dos registros.** Os valores abaixo distinguem resultados arquivados, cálculos de referência e testes que ainda faltam no motor.

## T23

O termo “disparos divergentes” usado nas tabelas B e E da [versão examinada](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) pode levar a uma leitura errada da quantidade de emissões afetadas. Os números podem ser preservados com a unidade correta.

### T23-B  /  Cenários com divergência na sequência

Em cada combinação de cenário, grade e política, o verificador compara a sequência dos conjuntos de incidências consumidas nas emissões. Se as listas diferem, incrementa `disparos_divergem` uma única vez. Uma diferença apenas de instante é medida em outra parte.

| Exemplo didático | O que o contador acrescenta |
| --- | --- |
| Duas emissões extras em uma história. | 1 cenário com divergência. |
| Mesmos conjuntos na mesma ordem, todos os horários deslocados. | 0 cenários nesse contador. Os erros de tempo continuam relevantes. |
| Apenas o segundo conjunto consumido muda. | 1 cenário com divergência. O pareamento dos horários para ali. |

> **Leitura do agregado arquivado**
>
> Em 1 ns, sob a política `ne-fim`, 17 cenários apresentaram divergência na sequência dos conjuntos consumidos. O relatório atribui nove à família contrato-fronteira e oito à família meio-quantum. A quantidade de emissões individualmente afetadas exige uma definição de pareamento.

### T23-E e T23-D  /  Outras unidades

No eixo E, o mesmo contador também conta cenários. Ali a comparação usa a lista completa de disparos. As colunas de suprimidos e extras somam diferenças de comprimento por cenário. Uma substituição pode preservar o comprimento.

Em T23-D, dez das 71 redes diferem no critério documentado em 100 pm × 1 ns. As demais podem conter diferenças de horário. A comparação do instante fica limitada ao prefixo pareado e o máximo em ns é truncado no verificador.

Recomendação para os próximos relatórios. Definir numerador, denominador, critério de divergência, cobertura temporal e perdas de capacidade na própria tabela.

[Relatório T23](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) · [Código B](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/benchmarks/t23-oraculo.py#L690-L728) · [Código E](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/auditoria/benchmarks/t23-oraculo.py#L739-L758) · [Código D](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/benchmarks/t23-oraculo.py#L951-L985) · [Agregado](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/evidencias/2026-12-16-t23/analise/agregado-fidelidade.txt)

## Configurações

A [memória de cálculo](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-calculos.md) e o [verificador de referência em Rust](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/conferir_settings.rs) permitem conferir as três correções. Permanecem os parâmetros definidos por Paulo, inclusive a janela de 100 ms, τ de 33 ms e a velocidade nominal de 60 µm/s.

### Estabilidade inicial de uma ligação aceita

Seja d a diferença temporal absoluta em milissegundos. Para 0 ≤ d ≤ 100, defina E(d) = exp(−d/33). A normalização satisfaz os dois extremos e modifica o interior da curva.

`S(d) = 0,1 + 0,4 × [E(d) − E(100)] / [1 − E(100)]`

| Diferença | Expressão anterior | Normalizada | Condição temporal |
| --- | --- | --- | --- |
| 0 ms | 0,500000 | 0,500000 | Dentro da janela |
| 10 ms | 0,395431 | 0,390124 | Dentro da janela |
| 25 ms | 0,287521 | 0,276737 | Dentro da janela |
| 50 ms | 0,187910 | 0,172071 | Dentro da janela |
| 100 ms | 0,119320 | 0,100000 | Borda incluída |
| 100,1 ms | Fora do domínio | Fora do domínio | Não há aceite |

### Sinal entre Ustrs e fronteiras de classe

O tempo nominal por 100 pm é 5.000/3 ns. Arredondar para 1.667 ns acrescenta 1/3 ns por unidade. Um milímetro contém 10 milhões de unidades. O acréscimo é 3,333… ms por milímetro, ou 6,666… ms para 1 mm em cada sentido. A duração cresce 0,02%. O efeito sobre disparos segue sem medição.

Para confiança e estabilidade iguais, 316.227² fica abaixo de 100.000.000.000 e 316.228² o supera. Em 800.000² o produto atinge exatamente 640.000.000.000. Com os dois fatores iguais a 0,8, a ligação já está consolidada. Com fatores diferentes, vale o produto.

Os 58 µm/h entram como teto escolhido para o modelo a partir de uma média regional. Essa origem não estabelece um máximo biológico. O artigo de origem não foi reavaliado nesta etapa.

> **Limite da conferência**
>
> O verificador usa uma referência contínua isolada. Com 100.000.001 diferenças temporais possíveis e 400.001 valores de saída, muitas entradas terão o mesmo valor inteiro. Testar como esses empates afetam reforço e poda compete a T54 e T55.

**Controles para a implementação.** Verificar um passo antes, no limite e um passo depois da janela e das fronteiras de classe. Para S-37, comparar com o percurso nominal e registrar a primeira alteração de ordem, de sobreposição ou de emissão, se houver. Aumentar o tempo de percurso em 0,02% pode mudar uma decisão próxima da fronteira.

[Decisões S](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-fontes.md) · [Memória de cálculo](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-calculos.md) · [Verificador em Rust](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/conferir_settings.rs) · [Execução prévia](https://github.com/paulosince/emergence/actions/runs/50499265235) · [Critérios T18 a T23](criterios.md#t18-a-t23)
