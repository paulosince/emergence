[EMERGENCE](README.md) / Versões

# Qual parte do repositório abrir?

**Para conhecer o trabalho em Rust**, comece pelo [exemplo das duas chegadas](exemplos/duas-chegadas.rs) ou pelo [índice de código e evidências](auditoria/README.md). O histórico das tentativas e das interfaces permanece disponível nos endereços originais.

## Três gerações de pesquisa

| Geração | Evidência e escopo |
|---|---|
| [1 · Motor V1](archive/attempt-1-v1/README.md) | A primeira campanha teve [resultado negativo](docs/campaign-motor-phase-report-1.md). [Pré-registro](docs/preregistration-v1.md) e [reconferência da implementação](docs/clear-v43-reconciliation-v0.1.md). |
| [2 · Motor V2](archive/attempt-2-v2/README.md) | Revisão exploratória. [Desenho](docs/engine-v2-design-proposal.md) e [controles](docs/v2-controls-exploratory-report.md). |
| [3 · Reescrita](research/README.md) | Formalização, bancadas e componentes em Rust. [Execuções e limites](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/REGISTRO-TESTES-V20.md). |

Uma geração identifica uma tentativa de implementação. V18, V19 e V20 identificam versões das bancadas. T01 a T70 identificam critérios do plano de testes. Os números S identificam [decisões de configuração](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/docs/settings-fontes.md).

## Interfaces e material histórico

- [Bancada visual V20](https://paulosince.github.io/emergence/) · [Como interpretar o desenho da V20.5](bancada-v20/v205-render.md). A superfície exibe trajetórias registradas.
- [Laboratório da sala experimental](https://paulosince.github.io/emergence/sala-experimental.html) · [Sala em planta](https://paulosince.github.io/emergence/room.html) · [Corpo de um eixo](https://paulosince.github.io/emergence/body.html). A [página histórica](https://github.com/paulosince/emergence/blob/aeaff0f9d30c4e0e398e954d3934c84f53eb91f5/index.html) voltou a ter entrada própria.
- [Motores V1 e V2 no navegador](https://paulosince.github.io/emergence/constitutive.html) · [Série de experimentos auxiliares](toy-experiments/README.md).
- [Orientações e comandos anteriores](https://github.com/paulosince/emergence/blob/1ba53730352ce0616e1cc01c3b0adc17068fe99e/README.md) · [Índice histórico](archive/README.md) · [Procedência da referência TEMPO](docs/provenance.md).

Por decisão de 11/11/2026, `archive/` serve como índice e os arquivos históricos permanecem nos seus caminhos. As instruções em Node.js pertencem aos experimentos anteriores e à aplicação web. A [suíte web](.github/workflows/tests.yml) instala as dependências do arquivo de trava antes dos testes. A [suíte da Uint](.github/workflows/nucleo-rust.yml) usa Rust diretamente.

[Autoria](AUTORIA.md) · [Método](docs/program-methodology.md) · [Voltar à apresentação](README.md)
