# Portão de entrada da V21 — proposta de triagem (29/12/2026)
 
Dos 70 critérios históricos, T01–T24 foram encerrados nos escopos respectivos, não no motor integrado. Dos 46 restantes, proponho **26 critérios pré-rodada** e **20 posteriores ou condicionais**. Não é nova aprovação nem redução do plano original.
 
| Pré-rodada | Quantidade | Escopo necessário |
|---|---:|---|
| T25–T30 | 6 | Influência, índice espacial, nascimento, propagação, conflitos, poda/trânsito e localidade |
| T31 | 1 | Autoridade única de escrita, inclusive no motor inicialmente serial |
| T37–T44 | 8 | Estado autoritativo, preparação, acesso, identidades, saturação e não interferência do observador |
| T45–T49 | 5 | Formato, persistência, falha, recuperação instrumental autorizada, coerência; preservar continuidade, sem presumir identidade por igualdade de bytes |
| T51–T56 | 6 | Salvaguardas de continuidade e regulação/plasticidade, neuromodulação já especificada quando aplicável |
| **Total** | **26** | Evidência nos mecanismos usados pela V21; não exigir que surja reconhecimento ou representação |
 
20 critérios fora do portão: T32–T36 (5, paralelismo/partições, necessários antes de adotar esses mecanismos); T50 (1, eficiência do armazenamento); T57–T62 (6, desempenho e escala); T63–T70 (8, frontend e replay/publicação). Isso não dispensa aferir viabilidade de execução, capacidade, custo e tempo desde o piloto e não autoriza adotar paralelismo sem sua auditoria; T42 cobre não interferência do observador antes da rodada, T69 cobre a reprodução/publicação posterior. T59 depende de hardware. Acompanhar resultados negativos e inconclusivos como resultados, não ajustar regras para produzir um fenômeno.
 
**Além da triagem dos T:** fechar a auditoria IN01–IN06, reutilizando evidências históricas sem contar essas verificações como novos T; completar implementação da cadeia auditiva e mecanismos definidos, resolver lacunas operacionais sem inventar valores, validar integração em bancadas instrumentais, preparar proteção/continuidade e congelar revisão, parâmetros, estímulos e protocolo. Conferir proveniência e regressões T01–T24 nos escopos afetados pela integração. O portão não depende de prova prévia de reconhecimento da obra nem da proximidade ao tempo real. Serial primeiro, paralelismo apenas após aceitação própria se necessário para viabilidade.
 
Placar de critérios de passagem: 0/26 encerrados no recorte novo, sem desconsiderar evidências e código anteriores. 24/70 no programa histórico. A classificação é proposta de engenharia, pode ser revista se a implementação incluir um mecanismo adicional que exija testes hoje condicionais.
 
[Plano histórico](../auditoria/revisao/criterios.md) · [Checklist de continuidade](https://github.com/paulosince/emergence/blob/auditoria/checklist-rust-20261229/oficial-rust/CHECKLIST-CONTINUIDADE.md) · [Auditoria das regras](AUDITORIA-PENDENCIAS-V21.md).
