[EMERGENCE](../README.md) / Pesquisa computacional

# A ordem que o simulador consegue preservar

**Pergunta de Paulo Rogério da Silva, no programa CLEAR.** Em que condições um sistema pode constituir unidades e relações a partir de incidências sensoriais sem receber previamente as distinções resultantes?

O EMERGENCE traduz partes dessa pergunta em regras que podem ser executadas e contestadas. Se a ordem e a duração dos acontecimentos participam da formação de relações, a simulação precisa distinguir uma sobreposição física de uma simultaneidade produzida pelo arredondamento.

## Do modelo à operação observável

| Elemento | Papel no modelo | Escopo da evidência |
|---|---|---|
| Utrd | Converte variação sensorial em incidências. | Os ensaios isolados abaixo recebem entradas preparadas. A transdução autônoma não é uma conclusão desses testes. |
| Upro | Propaga uma incidência por um percurso que leva tempo. | Há ensaios de geometria e conversão de comprimento em atraso. |
| Uint | Integra contribuições temporárias e pode emitir uma nova incidência. | [Componente em Rust](../auditoria/nucleo-local/uint.rs) com contrato explícito e testes de fronteira. |
| Ustr | Unidade de suporte que, na hipótese em estudo, participa do guiamento e da criação de outras unidades. | [Regras de contato e criação](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/matriz-conexoes-2026-12-19.md) em diferentes estágios de formalização. |

A rede inicial de suporte é parcialmente fornecida pelo desenho experimental. A investigação distingue essa estrutura inicial das relações cuja formação se quer explicar. [Decisões de configuração e origem de cada regra](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-fontes.md)

## Uma previsão que o código pode contrariar

No contrato local, uma entrada de magnitude $m_i$ contribui desde a chegada $a_i$ até a expiração $e_i$, excluído o instante final. Para contribuições ainda não consumidas, a soma no instante $t$ é

$$
I(t)=\sum_{i\,:\,a_i\le t<e_i}m_i
$$

A unidade emite se estiver fora do período refratário e $I(t)>\theta$. Durante o período refratário, as chegadas continuam somando. Ao terminar o bloqueio, a unidade volta a avaliar a soma mesmo sem nova entrada. O consumo integral é uma convenção desta bancada. [Regra e convenções](../auditoria/UINT-CONTRATO-DE-FRONTEIRA.md) · [Testes em Rust](../auditoria/nucleo-local/uint_tests.rs#L130-L181)

**Duas chegadas.** Cada sinal soma 1 por 10 microssegundos e o limiar é 1. Se B chegar antes de A vencer, a soma atingirá 2. Se B chegar exatamente no vencimento, a soma será 1.

![O relógio de 1 fs preserva a sobreposição. O de 1 ns registra a chegada de B exatamente no fim de A.](figuras/duas-chegadas.svg)

| Chegada de B em relação à expiração de A | Relógio de 1 fs | Relógio de 1 ns |
|---|---|---|
| 1 ns antes, controle | Dispara | Dispara |
| 1 fs antes, caso crítico | Dispara | Não dispara |
| No mesmo instante, controle | Não dispara | Não dispara |

[Exemplo executável](../exemplos/duas-chegadas.rs) · [Saída observada](https://github.com/paulosince/emergence/actions/runs/50498898606)

O exemplo começa nas chegadas e isola a precisão temporal. É uma redução didática do caso `d1b:7` da bancada T23-D. A demonstração não reproduz o transporte ou a formação da rede. O intervalo de 1 fs foi construído para tensionar a grade. Sua relevância biológica não foi estabelecida.

## O que o T23 mediu

**Correção na grade.** Nos 1.207 traços integrados, correspondentes a 71 redes sintéticas em 17 combinações de escalas, o Rust concordou com o verificador em Python para as entradas representadas em cada grade.

**Fidelidade à referência.** Na grade de 100 pm e 1 ns, 10 das 71 redes mudaram a sequência de disparos por unidade ou a identidade das contribuições consumidas. Um desvio apenas no horário não aumenta essa contagem. Os dados das outras 61 redes não bastam para afirmar equivalência temporotopológica.

**Contato.** O teste integrado usou uma convenção sintética de contato estrito e ligação imediata. A regra posterior de Paulo distingue tangência, avaliação do aceite e formação da ligação. Os números desse teste pertencem à convenção executada.

[Relatório e traços ilustrativos](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) · [Código Rust](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/t23.rs#L213-L293) · [Critério de divergência](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/t23-oraculo.py#L951-L985) · [Dados preservados](https://github.com/paulosince/emergence/tree/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/evidencias/2026-12-16-t23) · [Execução](https://github.com/paulosince/emergence/actions/runs/49845858866)

## O que continua em aberto

Paulo aprovou o T23 como **caracterização das limitações de representação**. Nenhuma escala foi demonstrada suficiente. Faltam critérios operacionais para registrar quando a grade é incapaz de decidir e observações sobre a frequência dessas situações em trajetórias representativas.

Para testar a hipótese mais ampla, o [método da pesquisa](program-methodology.md) exige rastrear a origem de cada criação, controlar ligações pré-programadas, permutar identificadores e variar a história temporal. Se o observador ou a preparação do experimento já escolherem as relações finais, aquela execução não sustenta a alegação de determinação autônoma. Demonstrar que uma unidade foi criada ainda deixa em aberto o que ela representa.

## Como testar a hipótese seguinte

O [programa experimental](../auditoria/revisao/experimentos.md) propõe comparar a mesma sonda acústica após histórias diferentes. A [minuta de acesso e dinâmica endógena](../auditoria/revisao/acesso-e-dinamica.md) especifica controles, medidas e decisões que faltam antes da confirmação. A [matriz dos 70 critérios](../auditoria/revisao/criterios.md) mostra quais propriedades do motor precisam ser preservadas para interpretar essas provas.

[Autoria e decisões](../AUTORIA.md) · [Cálculos dos parâmetros](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-calculos.md) · [Versões anteriores e resultado negativo](../PROJECT_GENERATIONS.md) · [Índice técnico](../auditoria/README.md)
