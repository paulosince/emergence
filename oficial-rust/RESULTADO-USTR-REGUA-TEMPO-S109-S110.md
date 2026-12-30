# S109–S110 — Régua e relógio de propagação da Ustr

S109: [run 52747334147](https://github.com/paulosince/emergence/actions/runs/52747334147), 1.006 casos de atraso; regressão [52747440753](https://github.com/paulosince/emergence/actions/runs/52747440753). A primeira execução 52747018123 passou Rust, mas o oráculo falhou na contagem de casos: 1.005 em vez de 1.000 + 6. A correção alterou somente essa asserção, sem alterar cálculos.

S110: [run 52747477090](https://github.com/paulosince/emergence/actions/runs/52747477090), revisão b64a80560cc05c72ed8710b0ba8be24edbe94ffd. [Régua](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/medidas.rs) e [contrato temporal](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_tempo.rs). Regressão do classificador geométrico após centralizar raiz inteira: [52747370590](https://github.com/paulosince/emergence/actions/runs/52747370590), aprovada.

## Atraso por unidade e por percurso
S36: 60 µm/s = 3 pm/50.000.000 fs. S37: teto por unidade. Tradução aos quanta atuais: 16.666.667 fs por pm. Em 3 pm, a soma é 50.000.001 fs; um teto racional ao final do percurso dá 50.000.000 fs. Em 1 mm, diferença de 333.333.333 fs (cerca de 0,333 µs). Ambos foram comparados com frações racionais, overflow explícito e segmentação do mesmo percurso sem custo artificial de blocos. Não presumir equivalência entre V20 e V21.

## Régua de distâncias reais
A régua mantém distância geométrica ao quadrado, seus limites inteiros em pm e distância ortogonal separadamente. Para um segmento candidato, compara os tempos: teto direto da distância algébrica, teto de leitura em pm seguido de S37, contagem de passos ortogonais seguida de S37. O oráculo independente verificou a menor duração inteira que não excede a velocidade e a correção de todas as leituras.

3.495 segmentos candidatos, derivados dos centros e voxels testemunhados em 1.165 pares iniciais sob a regra S108, foram confirmados em debug/release, com traços idênticos. Entre os segmentos da bancada, a maior razão de tempo ortogonal/geométrico direto foi 521885627104379/301310925527836 (aprox. 1,73205). Igualdade de origem/destino e contato face-a-face não garantem igualdade de tempo ou caminho.

A decisão da métrica de percurso foi encaminhada a Paulo. Nenhuma das métricas foi transformada em regra automática de transporte. O trajeto material integral, o revezamento, a liberação química e a interação com o relógio oficial ainda requerem constituição e verificação.
