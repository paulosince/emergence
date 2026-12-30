# S95 candidata — Comprimento de pontas após a deformação direcional

> **Correção de 30/12 — S-96:** Paulo identificou um cenário causal inválido: a existência de uma ligação A–B não justifica o nascimento de C entre elas. A interposição imposta nesta bancada (e ilustrada no vídeo) é apenas uma construção geométrica condicional, não uma regra de expansão da rede. Os resultados numéricos são preservados para auditoria; não validam nascimento, substituição de contatos ou necessidade operacional dos comprimentos. Uma expansão legítima deve decorrer de necessidade funcional independente (S-59), não do contato existente. Ver [log experimental](LOG-EXPERIMENTAL.md).


[Run 52640627594](https://github.com/paulosince/emergence/actions/runs/52640627594), revisão 1099a2df19217269fb8f16500b5b943f31038757. Referências e justificativa: [dossiê NB](../docs/literatura-comprimento-protuberancias-ustr-2026-12-29.md). Não altera S-83.

Reaplicados os 13.638 candidatos S94. Adicionadas duas exigências: esfera soma C integralmente no frusto e face interna do frusto afastada do soma A, margem lateral na face de contato para raio terminal 0,125 µm. Os eixos das protuberâncias opostas são colineares e chegam ao mesmo ponto; teste de margem usa distância exata a retas das bordas para a projeção do disco. Não é prova de ausência de colisões com demais Uints/Upros/14 outros cones, nem de suporte funcional e transmissão.

Das 9.072 configurações antes qualificadas geometricamente, **4826** atendem adicionalmente às esferas de soma e margem terminal. Aplicar limites inferiores radiais em pm e máximo fixo 25µm, nos quatro eixos, sem tolerância flutuante:

| Distância mínima ao centro µm | Extensão exposta equivalente µm | Casos restantes |
|---:|---:|---:|
|4.000001|0.000001|4826|
|4.5|0.5|2540|
|4.7|0.7|1502|
|5|1|912|
|5.25|1.25|328|
|6|2|0|
|10|6|0|

A redução não é evidência de superioridade biológica de um limite. Aten et al. 2022 mostram predomínio de contatos entre processos finos nas interfaces; Rǎdulescu et al. 2022, citando dados de Savtchenko et al. 2018, apontam escalas 0,5–1,25µm para folhas que saem de ramos, não somas. O mínimo 4,5µm radial (0,5µm exposto) é candidato explícito de calibração, não valor biológico diretamente mensurado para Ustr. Preservar a regra de extremo externo ao soma e materializar ponta-a-ponta, testar interferência física. O caso renderizado A31-C-B30 com eixos 5,19/7,79/7,79/20,76 µm passa a candidata 4,5.

Dados completos por configuração nos artifacts/logs. Aguardar decisão de Paulo antes de gravar parâmetro e modificar motor.
