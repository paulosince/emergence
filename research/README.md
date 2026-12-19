# Pesquisa da terceira geração

[Apresentação](../README.md) · [Pergunta e resultados](../docs/pesquisa.md) · [Código em Rust](../auditoria/README.md) · [Decisões científicas](../AUTORIA.md)

Esta pasta reúne os documentos de concepção da reescrita. Para acompanhar a implementação e os critérios já avaliados, consulte o [registro de 19/12/2026](https://github.com/paulosince/emergence/blob/4eb711bf164b730bac436d0fc9c9394e7f14a34c/REGISTRO-TESTES-V20.md). Os motores V1 e V2 mantêm seu escopo histórico.

## Documentos de origem

- [Regras científicas e continuidade](../docs/regras-cientificas-e-continuidade-2026-11-11.md)
- [Guia de continuidade](../CONTINUITY.md)
- [Método](../docs/program-methodology.md)
- [Decisões históricas](../docs/decisions-log.md)

## Pergunta de partida

Como a Pcrt, a partir de incidências transduzidas pelas Utrd, constitui as primeiras Upro e Uint sem pressupor o domínio já formado?

**Não importar automaticamente** ganhos, limiares, mecanismos ou resultados dos motores v1/v2 para a reescrita. Atribuir a cada regra: origem, aprovação, estado de implementação, contraexemplo e teste.

## Artefatos desta geração

**Não haverá migração.** Os arquivos antigos permanecem nos caminhos originais e são consultados como fontes históricas. Os novos contratos estão nesta pasta:

- [Unidades, propriedades, neuromoduladores e questões abertas](ARQUITETURA-UNIDADES.md)
- [Interface e observatório](INTERFACE-OBSERVATORIO.md)
- [Experimentos, robô, sistema e continuidade](EXPERIMENTOS-ROBO-SISTEMA.md)
- [PPC/ADCIF — segurança e proteção](PPC-ADCIF.md)

A criação destes arquivos não afirma que a terceira geração esteja implementada.

## Regra de continuidade

Cada componente tem seu próprio contrato, testes, protocolos e resultados. Nunca substituir resultados de campanhas antigas nem editar seus arquivos históricos para fazê-los parecer atuais.
