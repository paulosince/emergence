# S94 — Subdivisão direcional: uma Ustr intermediária

> **Correção de 30/12 — S-96:** Paulo identificou um cenário causal inválido: a existência de uma ligação A–B não justifica o nascimento de C entre elas. A interposição imposta nesta bancada (e ilustrada no vídeo) é apenas uma construção geométrica condicional, não uma regra de expansão da rede. Os resultados numéricos são preservados para auditoria; não validam nascimento, substituição de contatos ou necessidade operacional dos comprimentos. Uma expansão legítima deve decorrer de necessidade funcional independente (S-59), não do contato existente. Ver [log experimental](LOG-EXPERIMENTAL.md).


[Run 52635189571](https://github.com/paulosince/emergence/actions/runs/52635189571), revisão 78f816035ca3134f3e1baa020e2b89b805b195da; ensaio em branch de auditoria. 13.638 candidatos independentes, não uma expansão cumulativa.

## Método
Para cada face de área positiva entre A e B, com os somas A e B fixos, retire de A o frusto entre t×F e F (t=1/4,1/2,3/4; F é a face de contato). Posicione C dentro do frusto, em coordenadas inteiras pm. C ocupa exatamente o volume retirado de A; o resto de A e todo B permanecem. A fronteira A–B é substituída por A–C e C–B. As outras faces exteriores só podem tocar C em arestas ou vértices, não se tornam novas vizinhanças de face. Dessa forma A/B preservam seu grau e C recebe duas vizinhas. A pode ficar não convexa, porém o corte radial preserva a continuidade ao soma. Confirmadas duas formas de calcular o volume: diferença de pirâmides e triangulação direta do frusto. A relação de adjacência é geométrica, não prova manutenção/constituição de ligação física. C foi posicionado experimentalmente, não emergiu da PCRT.

## Resultados

| Passo µm | Jitter µm | Semente | Casos | Cobertura exata | Grau ≤14 | Alcance ≤25 | Critérios geométricos juntos* | Quatro spikes 10–25µm | Grau inicial máx. | Alcance inicial máx. µm | Menor eixo µm |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|50.890706|0|1701|2268|2268|2268|0|0|0|14|28.44877|2.754541|
|42|0.5|1701|2268|2268|2268|2268|2268|0|14|23.82974|2.196313|
|40|1|1701|2268|2268|2268|2268|2268|0|14|23.079093|2.011284|
|38|2|1701|2268|2268|2268|2268|2268|0|14|22.748834|1.750263|
|38|2|1702|2268|2268|2268|2268|2268|0|14|22.875213|1.781495|
|29|5|1701|2298|2298|0|2298|0|0|16|20.769435|0.973312|

\* Cobertura exata, grau ≤14, alcance radial ≤25 µm de todos os centros para seu território, distância centro-centro dos somas ≥8 µm e eixos A–C e C–B interceptando o interior das respectivas faces. Não inclui volume ou suporte de Uints/Upros já existentes nem diâmetros reais das protuberâncias.

- 13.638/13.638 casos preservaram a cobertura geométrica exata; 9.072 cumpriram simultaneamente os critérios geométricos explicitados (quatro configurações com passo 38–42µm e jitter 0,5–2µm).
- Referência 50,890706µm mantém 14, porém falha alcance de 25µm mesmo antes do nascimento. Passo29µm com jitter5µm: grau inicial16; 72 eixos não interceptam interior da face e em 270 dos 2.226 eixos válidos a distância entre somas é inferior a8µm. Não significa que reduzir passo de forma indiscriminada resolva tudo.
- 0/13.638 casos satisfizeram todos os quatro comprimentos radiais de protuberância antigos (10–25µm). O menor eixo nos quatro grupos geometricamente promissores foi 1,750263µm. Alguns ficam abaixo inclusive do raio nominal de soma4µm: não podem ser interpretados como protuberâncias físicas válidas. Exige novo teste incluindo distância da face ao contorno do soma e espessura, não simplesmente diminuir o limite para 1,75µm.
- Tetos, alcance e dimensões são condições distintas. Não congelar esses valores de passo como parâmetros NB. A troca de uma face A–B por duas pode alterar atraso/propagação: testar a constituição e conservar eventos em trânsito; não assumir equivalência A→B e A→C→B.
- Próximo: verificar um exemplo com faces afastadas dos somas e geometria física válida; demonstrar animação geométrica baseada no ensaio. 

Dados brutos: JSON nos artifacts e logs da execução.
