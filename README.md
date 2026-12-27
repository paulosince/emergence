# EMERGENCE

**Como um sistema pode formar unidades e relações a partir de sinais sensoriais, sem receber de antemão as distinções que deve descobrir?**

Projeto de pesquisa de **Paulo Rogério da Silva** no programa CLEAR. Paulo formulou a pergunta, definiu regras do modelo e estabeleceu o que uma implementação precisa preservar. [Decisões de Paulo e participação da IA](AUTORIA.md)

A etapa atual usa **Rust** para investigar um problema anterior à interpretação da rede. Quando dois sinais parecem simultâneos, como saber se chegaram juntos ou se o relógio do simulador apagou a diferença?

| Comece por aqui | O que você vai encontrar |
|---|---|
| **[Engenharia de IA aplicada](docs/engenharia.md)** | Quando uma otimização compensa, como detectar uma mudança de decisão e como auditar o custo. |
| **[Pesquisa e formalização da CLEAR](docs/pesquisa.md)** | Da hipótese à regra executável, com um contraexemplo, controles e limites da evidência. |
| **[Revisão dos 70 critérios em Rust](auditoria/revisao/README.md)** | O que cada teste demonstra, quais oito merecem revisão e como investigar acesso e memória. |

## Organização do repositório

O [mapa de pastas](organizacao/README.md) separa os experimentos históricos V18–V20, a base Rust em desenvolvimento, os ensaios de portagem e as evidências. Os arquivos históricos seguem nos caminhos originais.

## Um experimento em 30 segundos

Cada sinal soma 1 enquanto está ativo. A unidade dispara quando a soma **ultrapassa** 1. O sinal B chega um femtossegundo antes de A expirar. As duas execuções abaixo usam o mesmo código da unidade integradora.

![Com resolução de 1 fs, A e B se sobrepõem e a soma chega a 2. Com resolução de 1 ns, o registro de B coincide com a expiração de A e a soma fica em 1.](docs/figuras/duas-chegadas.svg)

[Ver a execução e os dois controles](https://github.com/paulosince/emergence/actions/runs/50498898606) · [Ler o exemplo em Rust](exemplos/duas-chegadas.rs) · [Abrir a unidade integradora](auditoria/nucleo-local/uint.rs#L84-L144)

A diferença foi construída para testar a fronteira temporal. Ela demonstra que a escolha da resolução pode alterar um disparo. A frequência desse efeito em sinais representativos continua em aberto.

## O que já funciona

- **Unidade integradora isolada.** O código processa chegadas, expirações, consumo e períodos refratários. [Testes do componente](auditoria/nucleo-local/uint_tests.rs)
- **Ensaios de engenharia.** Três implementações foram comparadas em 12 perfis. A vantagem da atualização incremental muda com a carga. [Resultados completos](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/auditoria/BENCHMARK-UINT-INCREMENTAL.md)
- **Pesquisa em andamento.** Em 19/12/2026, [23 dos 70 critérios do plano](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/REGISTRO-TESTES-V20.md) estavam concluídos em seus respectivos escopos. A constituição autônoma de representações continua sendo uma hipótese.

[Índice técnico e reprodução](auditoria/README.md) · [Configurações e fontes](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-fontes.md) · [Versões e interfaces](PROJECT_GENERATIONS.md) · [Procedência do TEMPO](docs/provenance.md) · [Licença MIT](LICENSE)
