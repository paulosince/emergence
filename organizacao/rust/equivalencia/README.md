# Portagem e equivalência

A portagem compara implementações em recortes definidos, preservando entradas, revisões e traços. Equivalência em um recorte não implica equivalência do motor completo nem correção científica do modelo.

| Recorte | Referência e escopo |
|---|---|
| T04 · relógio bilateral | [Comparação Node histórico × Rust serial](https://github.com/paulosince/emergence/actions/runs/49458841508); cinco casos, 154 atendimentos. |
| T04 · crescimento V20.4 | [14 casos de crescimento](https://github.com/paulosince/emergence/actions/runs/49665189900); portagem isolada da referência, não equivalência global nem de desempenho. |
| T04 · percurso e integração V19 | [Ensaio de portagem](https://github.com/paulosince/emergence/actions/runs/49519841531); verificar no registro seu contrato e limites. |
| Uint | [Contrato](../../../auditoria/UINT-CONTRATO-DE-FRONTEIRA.md) · [testes](../../../auditoria/nucleo-local/uint_tests.rs); componente isolado. |

[Registro por critério](../../../REGISTRO-TESTES-V20.md) · [revisão dos 70 critérios](../../../auditoria/revisao/README.md)

A referência histórica não é automaticamente a especificação científica: diferenças deliberadas de regra devem ser identificadas antes de interpretar divergências. O motor integrado representativo e a equivalência global não foram demonstrados nas fontes consultadas.
