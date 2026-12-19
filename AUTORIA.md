[EMERGENCE](README.md) / Autoria

# Quem decidiu o quê

**Paulo Rogério da Silva** conduz o EMERGENCE. É responsável pela concepção da investigação, pelas decisões científicas e arquiteturais e pela avaliação dos resultados. O projeto utiliza assistentes de IA em levantamentos, propostas, programação, execução de ensaios e redação técnica.

Uma forma de avaliar a contribuição de Paulo é acompanhar uma decisão desde a pergunta até o comportamento que o código precisa produzir.

## Quando uma unidade deve voltar a disparar?

Depois de disparar, a unidade passa por um período em que não pode emitir de novo. Paulo especificou que as entradas continuam contando nesse intervalo. Se o período terminar com a soma acima do limiar, a unidade deve disparar **mesmo sem chegada nova**.

Essa escolha muda a arquitetura. Um sistema que só acorda quando recebe um sinal perderia o disparo. A unidade mantém o instante em que precisa voltar a ser avaliada. O teste entrega um lote vazio no fim do intervalo e exige a emissão. Um controle verifica o que acontece com soma insuficiente.

[Regra atribuída a Paulo](auditoria/UINT-CONTRATO-DE-FRONTEIRA.md) · [Implementação em Rust](auditoria/nucleo-local/uint.rs#L73-L139) · [Teste e controle](auditoria/nucleo-local/uint_tests.rs#L149-L181)

## Decisões com consequências verificáveis

| Decisão de Paulo | Consequência e registro |
|---|---|
| Uma contribuição dura um intervalo e perde exatamente sua magnitude ao vencer. Só ultrapassar o limiar produz disparo. | A soma igual ao limiar não dispara. Uma contribuição consumida não volta a ser descontada. [Contrato e convenções](auditoria/UINT-CONTRATO-DE-FRONTEIRA.md) · [Testes](auditoria/nucleo-local/uint_tests.rs#L99-L128) |
| Demonstrar o que uma nova implementação preserva e medir cada mudança algorítmica separadamente. | O ensaio primeiro compara efeitos e identidades. Só depois mede custo com as mesmas entradas. [Critério de engenharia](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/BENCHMARK-UINT-INCREMENTAL.md) · [Verificação campo a campo](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/uint-incremental.rs#L135-L158) |
| Uma limitação de resolução não pode virar silenciosamente uma decisão da unidade. | Paulo contestou a escolha entre omitir ou fabricar disparos. A interpretação do T23 foi revista e as medições foram mantidas. [Revisão registrada](https://github.com/paulosince/emergence/commit/ebe551f5cdecd8f92defee18b5bbcac5dae9967f) · [Resultado e limites](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) |
| Separar contato de estabelecimento da relação. Uma tangência pode iniciar a avaliação do aceite de uma ligação. | O protocolo precisa distinguir o contato entre uma ponta e a unidade do registro entre territórios de suporte. [Matriz de conexões](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/matriz-conexoes-2026-12-19.md) · [Decisões S-61 a S-66](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-fontes.md#territórios-e-contato) |

## Como a IA participou

Os assistentes contribuíram com alternativas, código, verificadores, automação no GitHub Actions, pesquisa bibliográfica e análise de falhas. Os relatórios de [compilador e CPU](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T22-COMPILADOR-SUBSTRATOS.md) e [resolução](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) identificam a execução assistida por Claude. A distinção entre autoria de uma regra e autoria de sua tradução em código importa em cada etapa.

Dois casos permitem examinar essa distinção.

- **Convenção experimental.** A bancada integrada usou uma regra sintética de contato escolhida pelo assistente. A [correção do relatório](https://github.com/paulosince/emergence/commit/736b712c2b023f25d60280b66f57aba06a6c2751) delimitou o que aqueles dados permitem concluir.
- **Correção matemática.** Paulo definiu os extremos de estabilidade, a janela de 100 ms e o parâmetro de 33 ms. Na revisão assistida, a exponencial foi normalizada para satisfazer os dois extremos. A [memória de cálculo](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-calculos.md) separa essa derivação da decisão de pesquisa e da futura aritmética do motor.

A organização destas páginas, a demonstração reduzida e a conferência matemática de 19/12/2026 também tiveram assistência de IA. O histórico do Git indica quem registrou cada mudança. Para atribuir uma hipótese, uma proposta ou uma decisão, consulte o documento que registra sua origem.

[Engenharia de IA aplicada](docs/engenharia.md) · [Pesquisa e formalização](docs/pesquisa.md) · [Código e reprodução](auditoria/README.md)
