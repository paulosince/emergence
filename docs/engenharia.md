[EMERGENCE](../README.md) / Engenharia de IA aplicada

# Quanto custa preservar uma decisão?

**Paulo Rogério da Silva** definiu um requisito para a migração para Rust. Uma otimização só pode ser avaliada depois de especificar quais eventos, instantes e identidades devem continuar produzindo os mesmos efeitos. [Decisões e divisão do trabalho](../AUTORIA.md)

O EMERGENCE estuda sinais sensoriais. O problema de engenharia também aparece quando um sistema de IA precisa combinar eventos recentes, expirar contribuições antigas e agir no instante em que a soma cruza um limiar.

## 1. Quando atualizar só o que mudou compensa?

A unidade integradora, chamada **Uint**, mantém uma soma e uma agenda de vencimentos. Ao receber um lote, ela remove as contribuições que venceram, acrescenta as novas e julga o conjunto. Isso evita percorrer todos os sinais ativos a cada atualização.

O teste comparou **três implementações em Rust**. Uma usa a soma incremental. Outra recalcula a soma na mesma estrutura de árvore. A terceira percorre um vetor contíguo. O verificador confere, a cada passo, o instante, as contribuições expiradas e consumidas, o disparo, o saldo e o próximo vencimento.

**153.703 ativações por máquina virtual, 253.952 incidências e 12 perfis.** As três versões coincidiram nos campos verificados. São chamadas de trajetórias determinísticas, sem independência estatística entre eventos.

### Ganho da soma incremental sobre a varredura em vetor

| Perfil | Pico de sinais ativos | VM A | VM B |
|---|---:|---:|---:|
| Fluxo contínuo sem disparos | 8 | 0,80× | 0,85× |
| Fluxo contínuo sem disparos | 32 | 1,14× | 1,06× |
| Fluxo contínuo sem disparos | 256 | 4,00× | 3,54× |
| Fluxo contínuo sem disparos | 4.096 | 40,24× | 35,55× |
| Vencimentos agrupados | 4.096 | 1,89× | 1,73× |
| Disparos frequentes | 135 | 1,06× | 1,09× |

Ganho = tempo mediano da varredura em vetor dividido pelo tempo mediano incremental. Acima de 1×, a atualização incremental vence. Cada coluna compara o mesmo trabalho, na mesma VM, em 11 lotes. A ordem de execução foi invertida na segunda VM.

**A distribuição da carga muda a escolha.** O vetor venceu com oito sinais. Com 4.096 sinais e poucas mudanças por vez, o ganho chegou a 40,24×. No mesmo pico, com vencimentos agrupados, caiu para 1,89× nessa VM. A estrutura ainda precisa retirar todas as entradas que realmente venceram.

[Algoritmo](../auditoria/nucleo-local/uint.rs#L84-L144) · [Comparação em Rust](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/uint-incremental.rs#L135-L158) · [12 perfis](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/BENCHMARK-UINT-INCREMENTAL.md) · [Dados](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/uint-incremental-resultados.json) · [Execução](https://github.com/paulosince/emergence/actions/runs/49671337963)

## 2. Paralelizar pode mudar quem cruza o limiar?

O ensaio T22 comparou sete ordens de soma de valores em ponto flutuante de 64 bits. Em **334 de 744 somas adversariais**, duas ou mais ordens discordaram em pelo menos uma decisão de limiar. Os limiares foram posicionados próximos à soma exata para expor diferenças. Esse conjunto não estima a taxa de erro de uma aplicação em produção.

Na comparação entre x86-64 e ARM64, os 32 arquivos de traços coincidiram entre os quatro trabalhos da execução corrigida. Trocar a ordem explícita da soma e trocar de CPU são intervenções diferentes. A Uint isolada usa inteiros com verificação de estouro. Ainda é preciso avaliar o que se perde ao converter os valores de entrada para essa escala.

[Variantes em Rust](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/t22-variantes.rs) · [Relatório T22](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T22-COMPILADOR-SUBSTRATOS.md) · [Execução](https://github.com/paulosince/emergence/actions/runs/49702059277)

## 3. O que levar para um sistema de IA aplicada?

Considere uma aplicação hipotética em que um modelo atribui risco a eventos e outra etapa agrega os sinais recentes para decidir se emite um alerta. Antes de substituir a agregação por uma versão mais rápida, a equipe pode usar o mesmo método de avaliação.

| Pergunta para a equipe | O que comparar |
|---|---|
| A decisão mudou? | Repetir os mesmos eventos nas duas versões e localizar o primeiro alerta criado, suprimido ou deslocado no tempo. |
| Por que mudou? | Comparar identidades, expirações, ordem de soma e precisão. Incluir empates, duplicatas e valores próximos do limiar. |
| A mudança compensa? | Medir custo por evento, memória e latência de ponta a ponta nas distribuições observadas, inclusive em rajadas. |

Essa aplicação é ilustrativa. O repositório sustenta a comparação de componentes isolados. Faltam medições de serviço integrado, dados de negócio, desempenho financeiro e qualidade preditiva. Não há resultado de produção bancária associado a esses números.

[Ver a demonstração](https://github.com/paulosince/emergence/actions/runs/50498898606) · [Como reproduzir](../auditoria/README.md) · [Leitura científica](pesquisa.md)
