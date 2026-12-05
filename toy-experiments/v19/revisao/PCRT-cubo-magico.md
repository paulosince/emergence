# Cubo mágico acionado por Hebb para transdução representacional

**Decisão de Paulo, 5/12/2026.** Especificação conceitual de trabalho da V19 revisada. Não implementada nem validada como resultado científico.

## PCRT-CONVERGENCIA-001

A busca é local: a Ustr considera a configuração conjunta das incidências que alcançam seu território durante uma janela de análise hebbiana. A configuração preserva as relações do conjunto. Não é uma coleção de fichas de pares, não reduz cada origem à última incidência por definição e não exige enumerar todos os subconjuntos.

Na primeira ancoragem auditiva, a transdução oferece três dimensões discriminantes:

- **Origem:** o ponto ou grupo de fibras da Utrd que respondeu, preservando a organização por faixa coclear. A origem fornece a indicação de faixa; não pressupõe que a primeira Uint tenha de reestimar a frequência por periodicidade.
- **Defasagem:** a relação temporal entre incidências na janela. Ocorrer juntas na mesma janela não significa ter o mesmo instante de chegada.
- **Magnitude:** representação da intensidade sonora pela resposta do grupo de fibras de cada faixa. A magnitude é distinta da frequência. O recrutamento fornece uma pista para essa representação; a métrica exata de agregação ainda não foi escolhida.

As entradas Utrd → primeira Uint são excitatórias. Esse efeito uniforme não distingue as configurações. ID de emissão serve para rastrear uma ocorrência, inclusive quando ela percorre múltiplos ramos; não é uma dimensão do padrão representado.

Um mesmo conjunto pode oferecer relações diferentes: quais grupos respondem juntos; como suas magnitudes se relacionam; como suas chegadas se defasam. Isso não determina automaticamente uma Uint por dimensão. **Quando uma relação exige acesso e não há Uint acessível para ela, a PCRT inicia a constituição.** Não integrar uma ocorrência numa Uint que já existe não equivale automaticamente a não haver acesso. Recorrências de uma relação cuja ligação está em formação não devem duplicá-la.

A recorrência ou a periodicidade de configurações já representadas é uma questão de nível seguinte (Uint → Uint). A distinção de nível é feita pela natureza da entrada, não apenas pela duração da janela.

## Em aberto

- Duração da janela, tolerâncias e critério de que a configuração voltou a ocorrer. Os 200 ms mencionados na conversa eram apenas um exemplo.
- Métrica de magnitude por grupo e como lidar com ocorrências repetidas da mesma fibra sem confundi-las com fibras adicionais.
- Critério operacional de equivalência entre relações e de acesso a uma Uint.
- Gatilhos precisos de constituição e crescimento ainda não recebem novos valores numéricos por esta ficha. Em particular, os 12 por cubo da V19 são referência histórica, não calibração biológica da revisão.

## Rastreabilidade

A busca local foi aprovada em 23/11; a formulação conjunta, sem decomposição por pares, foi explicitada em 5/12. “Hebb” identifica a regra de seleção por atividade relacionada, não uma justificativa neurobiológica para qualquer janela específica. Esta ficha não reivindica evidência de que o mecanismo completo ocorra em tecido auditivo. Fonte histórica: [decisão do cubo mágico local](https://github.com/paulosince/emergence/blob/532889fef12262e23e4e1b55baadae4b00fc5b14/toy-experiments/v19/decisoes-em-construcao.md#L55-L59). Contraste: [a V19 consultava o último registro por emissor e indexava pares por território](https://github.com/paulosince/emergence/blob/532889fef12262e23e4e1b55baadae4b00fc5b14/toy-experiments/v19/motor/sdom_c.py#L454-L491).

Quando implementada, a função deve apontar para `PCRT-CONVERGENCIA-001` conforme o [guia de rastreabilidade](RASTREABILIDADE-CIENTIFICA.md).
