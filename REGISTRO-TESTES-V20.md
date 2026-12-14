# EMERGENCE — execução pré-revisão

**Progresso: 0/70 aprovados. T01 em validação.** Referência científica: [plano vigente](https://github.com/paulosince/emergence/blob/auditoria/arquitetura-v20/PLANO-TESTES-REFATORACAO.md).

| Critério | Situação | Evidência e próximo passo |
|---|---|---|
| T01 | Em validação | [Job 49383957543](https://github.com/paulosince/emergence/actions/runs/49383957543) aprovado. Gerou inventário de objetos Git, diferenças, hash do plano e ambiente no artefato `t01-referencia-publicada` (ID 16805233807). Código e dados comparados sem diferenças nos diretórios científicos e arquivos de entrada enumerados no workflow. Referência publicada: `1ba53730352ce0616e1cc01c3b0adc17068fe99e`. Ainda faltam inventário validado de fixtures, parâmetros, sementes, schemas e capturas de referência; não dar check. |
| T02–T06 | Pendentes | Fixar proveniência, referência pequena observável e critérios de comparação antes de aprovar equivalência. Em T03, guardar o traço causal, não apenas máximos ou contagens. |
| T07–T17 | Pendentes | Primeiro núcleo Uint em Rust após os requisitos de passagem do plano; registrar a convenção de fronteira antes de codificar. |
| T58a/T58b | Dependência | O motor representativo e a comparação pareada ainda não existem. O benchmark de hardware anterior não aprova nenhum dos dois subtestes. |

Produção, dados históricos e campanha completa permanecem intocados.

## 14/12 — complementação da referência

- T01: o commit `3902d665a4a0111f1adc42713f1403114199e71a` dispara a coleta de SHA-256 e metadados dos fixtures V20 e as capturas do frontend V18, V19, V20 e V20.1–V20.5 a partir do código intacto da publicação. A semente 4100 consta no fixture de disputa V20.1. Campo de semente ausente nos demais é uma lacuna de procedência, não uma semente implícita. A saída do job fica pendente de conferência.
- T02: trilha inicial. **Decisões de Paulo:** limiar estrito e disparo ao término da refratariedade quando o acumulado ainda excede o limiar; ver contrato T10/T14. **Contrato antes de codificar:** consumo integral no exemplo discutido e regra das alterações simultâneas de T16 precisam ficar explícitos, sem inventar ordem causal. **Engenharia, não neurobiologia:** propriedade exclusiva do estado e acumulação por instantes simulados são contratos de implementação. **Sem equivalência presumida:** nenhum destes comportamentos foi demonstrado na referência antiga por este levantamento.
- T03: preparar caso pequeno que exponha chegadas e expirações em sequência, preservando o carimbo temporal, identidade e topologia. Arquivos de replay descrevem a execução observável, não substituem uma execução controlada da referência.

- 17h58: [job de fixtures e capturas](https://github.com/paulosince/emergence/actions/runs/49390669902) validou o inventário e salvou artefato parcial (16809021478). V20 e V20.1–V20.5 abriram; houve timeout na captura histórica ao trocar no mesmo contexto. Reexecução pelo endereço explícito de cada versão: commit `058b6dcdf15733ad83390fdcf7d9c5b9e8fb9dbc`. T01 permanece em validação.

- 18h33: separação de trilhas. O [segundo job visual](https://github.com/paulosince/emergence/actions/runs/49391281867) abriu V18 e V19; a captura da V19 excedeu o prazo. Essa pendência de documentação não impede executar os casos pequenos da referência já fixada; não autoriza fechar T01 nem pular requisitos científicos da linha de base.
- T03 iniciado: [job 49398370657](https://github.com/paulosince/emergence/actions/runs/49398370657) executa fixtures existentes no commit original da V20.4 e grava a sequência bilateral com tempo, lado e ordinal. Escopo parcial: não testa integração da Uint nem estabelece equivalência com Rust.
