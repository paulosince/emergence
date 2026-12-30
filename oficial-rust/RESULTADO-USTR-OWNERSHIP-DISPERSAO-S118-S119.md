# S118–S119 — Ownership candidato e interface de dispersão

## S118
[Run 52750734438](https://github.com/paulosince/emergence/actions/runs/52750734438). Registro explícito de ownership de identidades de Uint fornecidas pelo chamador. Critérios de centro ou soma integral são parâmetros explícitos, não uma escolha induzida pelo ensaio. O limite inicial de oito Uints por Ustr (S76) é independente de matéria e volume: a nona atribuição não cria Ustr; retirada explicitamente indicada libera a vaga; duplicata preserva identidade/instante, tempo fora de ordem e posição incompatível são rejeitados. 87 testes por perfil. Fixtures de contabilidade não são Uints fisicamente constituídas.

## S119
[Run 52751178436](https://github.com/paulosince/emergence/actions/runs/52751178436), revisão 3db90536096a699b0a88f73d770a1012a6c1102c. A chegada do sinal a um terminal disponibiliza uma requisição para o componente separado de dispersão: fonte (Ustr/prolongamento), identidade do sinal, instante, forma terminal e voxel de referência do trilho. Não tem Uint-destino, quantidade de partículas, concentração, velocidade exterior ou raio territorial. Não cria requisição em passagem pelo soma nem na chegada de entrada da ponta. Se a agenda falhar, nenhuma emissão parcial é publicada.

Regressão S117: 28 pedidos por modalidade, identidades/posições/instantes verificados, traços debug/release de transporte preservados. A consulta local de uma célula terminal confirma 1 face sem material Ustr na ponta livre de teste e **0 faces sem material Ustr no voxel testemunhado da junção**. O centro da junção não é automaticamente uma fonte de partículas no ambiente. A superfície terminal acessível deve ser localizada, e o mapa completo precisa considerar Uints/Upros e demais corpos. Uma face sem Ustr não equivale a espaço extracelular efetivamente livre, nem emissão.

Pesquisa separada: [NB da dispersão](../docs/literatura-dispersao-ustr-2026-12-30.md). Difusão não é velocidade de trilho, e não se deve igualar alcance químico ao campo de influência.

Nenhum destes componentes constitui Uint, transmite partículas reais ou se encontra no motor oficial.
