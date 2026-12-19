[EMERGENCE](../README.md) / Código e evidências

# Como conferir o núcleo em Rust

**Sem instalar nada.** Abra o [resumo da demonstração no GitHub Actions](https://github.com/paulosince/emergence/actions/runs/50498898606). Ele registra os instantes da segunda chegada e da expiração da primeira, a soma e a decisão. O [código do exemplo](../exemplos/duas-chegadas.rs) usa diretamente [Uint::step](nucleo-local/uint.rs#L87-L143).

O núcleo na página principal corresponde ao [componente de 15/12](https://github.com/paulosince/emergence/commit/143d97d97ab842480c756b74822c65d2b7464a30) e à [suíte original](https://github.com/paulosince/emergence/commit/7500fcacdff47ba7edccd74b7edd7f15802bab84). O exemplo acrescenta dois controles. O histórico das bancadas completas fica no ramo de pesquisa. Os links abaixo fixam as revisões consultadas, para que uma mudança posterior não altere o material associado aos resultados.

## Como avaliar os testes

A [revisão dos 70 critérios](revisao/README.md) separa o estado das execuções da força de cada conclusão. Consulte a [matriz por teste](revisao/criterios.md), a [unidade de contagem do T23](revisao/conferencias.md#t23) e os [doze casos propostos para a T24](revisao/t24.md).

## Um caminho curto pelo código

1. [Contrato](UINT-CONTRATO-DE-FRONTEIRA.md). Identifique o que Paulo definiu e quais convenções valem apenas para a bancada. O documento arquiva as expectativas anteriores aos testes.
2. [Transformação de estado](nucleo-local/uint.rs#L84-L144). A unidade rejeita lotes repetidos, vencimentos ignorados, duplicação de incidências ainda ativas e estouros aritméticos. O chamador precisa entregar o lote completo do instante.
3. [Trajetória de controle](nucleo-local/uint_tests.rs#L184-L228). Uma implementação simples por varredura acompanha 20.000 instantes e verifica conservação, expirações, identidades, consumo e disparos.
4. [Conferência das configurações](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-calculos.md). A verificação é independente do uso dos parâmetros no motor.

## Execução na nuvem

Abra o [fluxo da demonstração](https://github.com/paulosince/emergence/actions/workflows/nucleo-rust.yml). Quem tem permissão de execução pode selecionar **Run workflow** na `main`. As duas etapas verificam a Uint e executam o exemplo. O arquivo [nucleo-rust.yml](../.github/workflows/nucleo-rust.yml) contém os comandos de compilação com `rustc`, sem dependências externas do projeto.

| Evidência | Código e relatório | Registro da execução |
|---|---|---|
| Componente e testes de fronteira | [Testes](nucleo-local/uint_tests.rs) · [Proveniência](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T02-PROVENIENCIA-CONSTITUTIVA.md) | [T05 e T07 a T17](https://github.com/paulosince/emergence/actions/runs/49666828543) |
| Custo da soma incremental | [Código](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/uint-incremental.rs) · [12 perfis](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/BENCHMARK-UINT-INCREMENTAL.md) | [Duas VMs](https://github.com/paulosince/emergence/actions/runs/49671337963) |
| Ordem de soma e CPU | [Variantes](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/t22-variantes.rs) · [T22](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T22-COMPILADOR-SUBSTRATOS.md) | [Execução corrigida](https://github.com/paulosince/emergence/actions/runs/49702059277) |
| Geometria inteira | [Predicado](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/benchmarks/cg-geometria.rs#L174-L187) · [Resultados e limites](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T21-T22-GEOMETRIA-CERTIFICADA.md) | [Geometria](https://github.com/paulosince/emergence/actions/runs/49795111634) |
| Resolução temporal e espacial | [Relatório T23](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md) · [Arquivos e hashes](https://github.com/paulosince/emergence/tree/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/evidencias/2026-12-16-t23) | [Cinco subensaios](https://github.com/paulosince/emergence/actions/runs/49845858866) |
| Aritmética das configurações | [Constantes](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/nucleo-local/settings.rs) · [Conferências](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/nucleo-local/conferir_settings.rs) | [15 testes e 4 conferências](https://github.com/paulosince/emergence/actions/runs/50499265235) |

## Como interpretar as versões

- **Publicação** · A [página principal](https://github.com/paulosince/emergence) reúne o componente isolado, seus testes e uma demonstração legível. A [visualização da V20](https://paulosince.github.io/emergence/) apresenta replays. O navegador não executa o motor integrado em Rust.
- **Referência de 19/12/2026** · [Registro dos critérios](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/REGISTRO-TESTES-V20.md) e [árvore de auditoria](https://github.com/paulosince/emergence/tree/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria). O [plano de 70 critérios](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md) descreve o escopo. O registro datado informa o que foi efetivamente concluído.
- **Trabalho em curso** · [Ramo de pesquisa](https://github.com/paulosince/emergence/tree/claude/t23-resolucao/auditoria) e [discussão do T23](https://github.com/paulosince/emergence/pull/31). Os documentos evoluem. Para citar um resultado, use a revisão fixa e o identificador da execução.

A demonstração curta não reproduz as campanhas completas. Para auditar uma medição, confira o commit da execução, as entradas, o ambiente e os parâmetros de compilação. Para o T23, a seção 8 do relatório identifica a semente, os hashes e o material de reprodução.

[Engenharia](../docs/engenharia.md) · [Pesquisa](../docs/pesquisa.md) · [Autoria](../AUTORIA.md)
