# Memória de cálculo das configurações

[Decisões e fontes](settings-fontes.md) · [Constantes em Rust](../auditoria/nucleo-local/settings.rs) · [Verificador](../auditoria/nucleo-local/conferir_settings.rs) · [GitHub Actions](../.github/workflows/conferir-settings.yml)

**Revisão de 19/12/2026.** Paulo Rogério da Silva definiu os extremos da estabilidade, a janela, o parâmetro exponencial e as escalas de calibração. A normalização abaixo é uma correção matemática proposta pelo assistente de IA a pedido de Paulo para satisfazer essas condições em conjunto. A revisão não cria um parâmetro biológico nem incorpora uma política de quantização ao motor. Consulte a [expressão anterior](https://github.com/paulosince/emergence/blob/3a1034b5d1513680212d716322e002520c2965b3/auditoria/nucleo-local/settings.rs#L85-L89).

## Aceite

**S-03, S-27, S-43 a S-49.** O contato permite avaliar o aceite. A decisão de formar a ligação é binária. A curva especifica a estabilidade inicial **de uma ligação aceita**. A primeira emissão fixa a marca de origem. Antes do aceite, repetições não aumentam a estabilidade nem renovam a marca.

Seja $d$ a diferença absoluta entre os instantes comparados, nas mesmas unidades de $W$ e $\tau$. A janela é $W=100$ ms, com $\tau=33$ ms. O máximo é $b=0{,}5$ em $d=0$ e o mínimo é $a=0{,}1$ em $d=W$. Para $d>W$ a condição temporal falha e não há estabilidade inicial. Não se deve prolongar o piso além da janela.

A expressão antiga $a+(b-a)e^{-d/\tau}$ produzia aproximadamente 0,1193204 na borda. A fração remanescente da exponencial bruta é 4,8301%. Para preservar os dois extremos e o mesmo expoente, reescalamos a parte variável no intervalo fechado.

$$
S(d)=a+(b-a)\frac{e^{-d/\tau}-e^{-W/\tau}}{1-e^{-W/\tau}},\qquad 0\le d\le W
$$

Em zero, numerador e denominador coincidem. Na borda, o numerador zera. Como $\tau>0$ e $b>a$, a curva é estritamente decrescente antes de quantizar. A correção muda também o interior da curva.

| Diferença | Expressão antiga | Referência corrigida |
|---|---:|---:|
| 0 ms | 0,500000 | 0,500000 |
| 33 ms | 0,247152 | 0,234319 |
| 50 ms | 0,187910 | 0,172071 |
| 100 ms | 0,119320 | 0,100000 |
| Acima de 100 ms | Fora do domínio | Sem ligação por esse aceite |

A tabela arredonda só para leitura. A conferência usa a razão equivalente `expm1((W-d)/τ) / expm1(W/τ)` em ponto flutuante **somente como referência de teste**. A grade de estabilidade tem um milhão de partes por unidade. Há 100.000.001 diferenças temporais inteiras admissíveis e apenas 400.001 valores inteiros entre o piso e o máximo. Portanto, a conversão para essa grade não pode preservar todas as diferenças como valores distintos. A política de arredondamento e seus efeitos exigem estudo próprio.

## Propagação

**S-01, S-02, S-11, S-36 e S-37.** Cada unidade de espaço mede 100 pm. Há 10.000 unidades em 1 µm. Com 1 ns por tick, o tempo nominal por unidade é $10^9/(60\times10^4)=5000/3$ ticks. O teto inteiro de 1.667 ticks mantém a velocidade efetiva em cerca de 59,9880024 µm/s.

O tempo cresce **0,02%**. O erro é de **1/3 ns por unidade percorrida**, supondo a multiplicação do tempo unitário inteiro pelo número de unidades. O erro relativo da velocidade é de aproximadamente −0,019996%.

| Percurso total | Tempo nominal | Tempo na grade | Acréscimo |
|---|---:|---:|---:|
| 1 mm | 16,666666… s | 16,670 s | 10/3 ms |
| 2 mm, com 1 mm na ida e 1 mm na volta | 33,333333… s | 33,340 s | 20/3 ms |

A estimativa anterior de aproximadamente 20 µs para a ida e a volta estava errada. Esses valores consideram a propagação sem outros atrasos. O efeito sobre o guiamento, a seleção de contatos ou os disparos permanece por medir. [Levantamento da rede de Ustr](literatura-rede-ustr-2026-12-19.md).

## Classes

**S-29 a S-31, S-44, S-45 e S-47.** Use $M=10^6$ para representar uma unidade. Compare o produto das duas entradas inteiras em `u64` com a fronteira multiplicada por $M$. Dividir o produto antes da comparação perde informação.

| Consolidação $c$ | Classe | Menor fator inteiro quando os dois são iguais |
|---|---|---:|
| $c<0{,}1$ | Efêmera | 0 |
| $0{,}1\le c<0{,}64$ | Estável | 316.228 |
| $c\ge0{,}64$ | Consolidada | 800.000 |

A igualdade em 0,1 já corresponde à classe estável. A igualdade em 0,64 já corresponde à consolidada. Com confiança inicial 0,1 e estabilidade inicial entre 0,1 e 0,5, a consolidação ao nascer pertence a [0,01, 0,05]. Toda ligação aceita nasce efêmera.

## Prazos

**S-04 a S-16.** O teto de 58 µm/h implica pelo menos 6.206.897 ticks por unidade. A basal de 0,8 µm/min implica no máximo 7.500.000 ticks por unidade durante o avanço. Para uma distância positiva de $D$ unidades e orçamento útil de $B$ ticks, chegar a tempo exige $D\times6\,206\,897\le B$. O orçamento útil desconta o tempo já decorrido e as reservas de exploração, contato e processamento.

Se o quociente inteiro de $B/D$ ficar abaixo do mínimo, não há velocidade que satisfaça simultaneamente o prazo e o teto. Elevar a velocidade ou prolongar a vida da marca nessas condições violaria uma decisão vigente. A resposta do modelo a essa inviabilidade permanece aberta. O limite estrito de S-12 também exclui tratar um vencimento simultâneo como anterior.

## Conferências

O [teste isolado](../auditoria/nucleo-local/conferir_settings.rs) verifica os extremos da curva, dois pontos interiores, monotonicidade amostrada, o primeiro tick externo, as fronteiras de classe, as conversões de velocidade e as quatro meias-vidas de S-34. Para estas últimas, dois limites racionais para $\ln 2$ dão o mesmo inteiro arredondado. O ensaio não valida o decaimento em uma simulação nem a suficiência da resolução escolhida.

[Execução de conferência em 19/12](https://github.com/paulosince/emergence/actions/runs/50498775938) · 15 testes da Uint e 4 de consistência. Nenhum critério adicional do plano de pesquisa foi encerrado.
