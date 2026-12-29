# E26 — Limiar constitutivo: bancada de sensibilidade, 29/12/2026
## Proveniência
[Protocolo congelado](https://github.com/paulosince/emergence/blob/e997ee05f920e58b7d7452b43bf385c1290f11db/oficial-rust/ensaios/calibracao-limiar/README.md), [execução GitHub Actions 52583326793](https://github.com/paulosince/emergence/actions/runs/52583326793), [artefatos](https://github.com/paulosince/emergence/actions/runs/52583326793/artifacts/18172090215), [resumo JSON](resultados/E26-limiar-resumo.json). Job concluído com sucesso. 2.268 casos em cada modo; todos os traços de instantes e IDs consumidos iguais ao oráculo independente de lista viva e à permutação; CSV debug/release byte a byte igual (SHA-256 29d6b473b96c18a883d1eaca24a78c01f683bb26fbce11d90fd5d9de5044fa8a). Asserções de overflow ativas. Controles de origem única, separação e ausência de conexão: 324/324 sem disparo na cópia guardada. O core original isolado disparou no caso de uma única origem, contra a decisão de 06/12: correção a implementar na etapa adequada; não foi modificado nesta rodada.
## Resultados
| Duração µs | Limiar | Algum disparo com espalhamento 0,2–8 ms | Todas origens em um disparo | Mais de um disparo | Parcial (um ou mais ausentes) | Magnitude 25%/50%, simultânea |
|---:|---:|---:|---:|---:|---:|---:|
| 400 | 10% | 60/120 | 0/120 | 28/120 | 36/36 | 12/12 · 12/12 |
| 400 | 30% | 52/120 | 0/120 | 4/120 | 33/36 | 0/12 · 12/12 |
| 400 | 50% | 42/120 | 5/120 | 0/120 | 24/36 | 0/12 · 0/12 |
| 1400 | 10% | 102/120 | 0/120 | 82/120 | 36/36 | 12/12 · 12/12 |
| 1400 | 30% | 98/120 | 0/120 | 54/120 | 33/36 | 0/12 · 12/12 |
| 1400 | 50% | 88/120 | 10/120 | 0/120 | 24/36 | 0/12 · 0/12 |
| 5300 | 10% | 120/120 | 0/120 | 90/120 | 36/36 | 12/12 · 12/12 |
| 5300 | 30% | 120/120 | 0/120 | 70/120 | 33/36 | 0/12 · 12/12 |
| 5300 | 50% | 118/120 | 20/120 | 0/120 | 24/36 | 0/12 · 0/12 |

Em todos os 216 casos de grupo inteiro, magnitude de referência e chegadas simultâneas, ocorreu um acesso com todas as origens; também na amplitude duplicada (108/108). Com espalhamento de apenas 200 µs, todos os 24 casos por braço tiveram algum disparo. Para contribuição de 1,4 ms: limiar 10% → 18/24 com mais de um disparo; 30% → 14/24; 50% → 0/24. Primeiro disparo inclui respectivamente 54, 80, 113 origens somadas nos 24 casos (médias 2,25; 3,33; 4,71 de média disponível 7,75); todas as origens em um mesmo disparo em 0, 0, 5 casos. A fragmentação não é necessariamente erro, pois acessos distintos podem ser legítimos; mas demonstra que igualdade de entrada observada não garante igualdade de realização temporotopológica.
## Interpretação
10% preserva disparos em menor magnitude e favorece cruzamento precoce, muitas vezes com subconjunto e novos disparos no mesmo recorte. 50% torna as respostas mais seletivas e elimina múltiplos disparos nos recortes testados, mas perde todos os casos simultâneos com 50% da magnitude total (igualdade estrita) e com 25%. 30% intermediário preserva resposta à metade da magnitude, perde a 25% e ainda pode fragmentar. Não há evidência de um ótimo universal. Aumentar duração aumenta a chance de disparos por incidências defasadas e/ou múltiplos disparos; escolha precisa refletir propriedades constitutivas antes de se congelar V21. Atribuir a fragmentação exclusivamente ao limiar seria erro: consumo integral e refratariedade de 0,7 ms interagem com contribuição retangular e distribuição temporal. 
**Limite:** valores e estímulos sintéticos pós-Upro; não deriva magnitudes de referenciais observados na Ustr, não modela constituição real, adaptação, modulação, inibição nem reconhecimento de sons. Não foi efetuada uma auditoria de equivalência do motor inteiro. Proposta de 30% como hipótese inicial intermediária, mas aguardar decisão sobre tempo de contribuição e eventual teste específico antes de congelar. Nenhum novo setting aprovado pelo resultado.

## Emenda de interpretação — 29/12/2026 15h50 BRT
Evidência NB posterior de disparo por uma única origem levou Paulo a aprovar S-78 (sem guarda). O comportamento do core original em origem única não é defeito por si. Os resultados E26 acima estão preservados como braço contrafactual **E26-A com guarda**, não como avaliação do contrato aprovado. A comparação E26-B usa os mesmos casos no core oficial sem guarda. Não reinterpretar automaticamente disparos esparsos de origens únicas como falhas de reconhecimento; são efeitos possíveis da regra e precisam ser observados quanto a conteúdo e tempo.
