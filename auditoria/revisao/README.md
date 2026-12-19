[EMERGENCE](../../README.md) / [Núcleo em Rust](../README.md)

# O que os 70 critérios do EMERGENCE permitem concluir?

**19/12/2026 · Revisão do plano em Rust.** O plano testa se a implementação conserva as relações, os tempos e as causas que podem mudar uma decisão. A questão científica seguinte é se essas operações permitem ao sistema formar e acessar uma representação determinada pela própria história.

Um exemplo mostra a diferença. No [T10](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/auditoria/nucleo-local/uint_tests.rs#L25-L167), uma chegada de magnitude 13 ultrapassa sozinha o limiar 12. O resultado confirma a regra de disparo. Para atribuir acesso segundo a CLEAR, ainda é preciso demonstrar o que foi representado e rastrear a contribuição efetiva de pelo menos duas Upros distintas na integração que culmina na emissão.

**Estado do projeto na revisão** — [23 de 70 critérios concluídos](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md) em seus respectivos escopos. Paulo aprovou a caracterização do T23 e autorizou a preparação do T24. A suficiência da resolução permanece em aberto. A conclusão dos 70 testes, isoladamente, ainda deixaria em aberto a demonstração de acesso.

| Onde começar | O que verificar |
| --- | --- |
| [Matriz dos 70 critérios](criterios.md) | Finalidade de cada teste, controle que pode revelar falha, limite da interpretação e link ao enunciado. |
| [Conferência das contas e do T23](conferencias.md) | Como interpretar os 17 cenários divergentes, a janela de aceite, as classes e o atraso entre Ustrs. |
| [T24 · Doze casos de teste](t24.md) | Como uma aproximação espacial pode perder um encontro antes mesmo de a caixa ser calculada. |
| [Programa experimental](experimentos.md) | Do primeiro vínculo à memória episódica, com hipóteses concorrentes e testes de modalidades, ANCHOR e VALORE. |
| [Protocolo de acesso e dinâmica](acesso-e-dinamica.md) | Previsões, grupos, medidas, controles de ruído e decisões pendentes antes de uma prova confirmatória. |

## Prioridades

A avaliação do desenho identifica **27 critérios adequados ao objetivo local, 25 com cobertura parcial, 10 a especificar e 8 a revisar**. As categorias indicam a força da inferência permitida pelo teste. O andamento oficial continua no registro de ensaios.

| Critério a revisar | Risco | O que exigir |
| --- | --- | --- |
| [T24](t24.md) | Perder um encontro na conversão das coordenadas. | Separar contenção na grade, seleção de candidatos e fidelidade à geometria de referência. |
| [T27](criterios.md#t24-a-t30) | Pressupor a existência ou o disparo da primeira Uint para explicar seu nascimento. | Traçar a origem da marca, a criação provisória, o contato e a confirmação, inclusive se falharem. |
| [T36](criterios.md#t31-a-t36) | Confundir a ordem de execução das tarefas com a ordem causal. | Comparar dependências, identidades, tempos e efeitos dos eventos simultâneos. |
| [T39](criterios.md#t37-a-t44) | Inferir acesso a uma representação pelo carregamento ou preparação de estado. | Identificar preparação, chegada, integração e emissão separadamente. |
| [T51](criterios.md#t45-a-t51) | Inferir continuidade do indivíduo a partir de uma restauração de arquivo. | Distinguir persistência, recuperação computacional e continuidade. Aplicar as salvaguardas do projeto. |
| [T54](criterios.md#t52-a-t56) | Tomar mudança de peso por aprendizagem. | Comparar histórias pareadas e demonstrar revisão seletiva e retenção. |
| [T55](criterios.md#t52-a-t56) | Perder uma mudança de classe ou poda entre duas consultas. | Comparar a trajetória por eventos e definir a condição de extinção. |
| [T69](criterios.md#t63-a-t70) | Atribuir ao motor um evento criado pela interface. | Verificar a observação desde as primeiras bancadas, medir interferência e separar gravação de interpolação. |

## Base da revisão

O [plano da arquitetura](https://github.com/paulosince/emergence/blob/60d818b355933b7d04ae0fe4b372c298218abaa3/PLANO-TESTES-REFATORACAO.md) fixa os enunciados T01–T70. A contagem inicial de 0/70 pertence ao planejamento. O [registro de progresso](https://github.com/paulosince/emergence/blob/4c4eb2240042696999b1f6c165dee7cbdce5c36d/REGISTRO-TESTES-V20.md) documenta a execução posterior. Esta revisão examinou os enunciados, as decisões e trechos do código e dos resultados arquivados. As contas foram conferidas separadamente. Nenhuma nova campanha experimental foi executada para produzir o parecer.

[Paulo Rogério da Silva](../../AUTORIA.md) formulou o programa de pesquisa e definiu as decisões atribuídas a ele no histórico. A classificação dos critérios, as extensões propostas e os exemplos de controle foram elaborados com assistência de IA. Publicar uma proposta documenta o método para discussão. A aprovação de mecanismos, a execução e a interpretação de resultados são etapas distintas.

[Método e limites de equivalência](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/program-methodology.md) · [Decisões e parâmetros](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/docs/settings-fontes.md) · [Protocolo de proteção](https://github.com/paulosince/emergence/blob/6ea72ed68db2c87b094ff2b3359ce292992f70f1/research/PPC-ADCIF.md)
