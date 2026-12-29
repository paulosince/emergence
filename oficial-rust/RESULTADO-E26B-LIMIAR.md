# E26-B — Limiar sem guarda de origem, 29/12/2026 15h52 BRT
S-78 aprovada. Mesmo protocolo instrumental de E26-A, mesmos 2.268 casos e condições, sem impor cardinalidade, usando core oficial inalterado; oráculo independente adaptado à regra aprovada. [Código da bancada](https://github.com/paulosince/emergence/tree/e8b3752620dcd89a709a0388fc7f7d851d9294f4/oficial-rust/ensaios/calibracao-limiar), [workflow 52590069912](https://github.com/paulosince/emergence/actions/runs/52590069912), [artefato 18172619474](https://github.com/paulosince/emergence/actions/runs/52590069912/artifacts/18172619474), [resumo durável](resultados/E26B-limiar-sem-guarda-resumo.json). Sucesso; CSV debug e release byte a byte iguais, SHA-256 4629b0e3002432ef985a5483b2154a193fd764e95cba7c94832154a403789cf8. Todos os traços coincidem com o oráculo e com ordem reversa de entradas; números, identidades, tempos inteiros. [Braço A guardado](RESULTADO-E26-LIMIAR.md) preservado.

| Duração µs | Limiar | Algum disparo com espalhamento 0,2–8 ms | Todas origens em um disparo | Mais de um disparo | Parcial | Magnitude 25/50% simultânea | Separadas por 6 ms |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 400 | 10% | 118/120 | 0/120 | 86/120 | 36/36 | 12/12 · 12/12 | 11/12 |
| 400 | 30% | 94/120 | 0/120 | 20/120 | 33/36 | 0/12 · 12/12 | 7/12 |
| 400 | 50% | 62/120 | 5/120 | 0/120 | 24/36 | 0/12 · 0/12 | 4/12 |
| 1400 | 10% | 120/120 | 0/120 | 118/120 | 36/36 | 12/12 · 12/12 | 11/12 |
| 1400 | 30% | 114/120 | 0/120 | 94/120 | 33/36 | 0/12 · 12/12 | 7/12 |
| 1400 | 50% | 94/120 | 10/120 | 0/120 | 24/36 | 0/12 · 0/12 | 4/12 |
| 5300 | 10% | 120/120 | 0/120 | 120/120 | 36/36 | 12/12 · 12/12 | 11/12 |
| 5300 | 30% | 120/120 | 0/120 | 118/120 | 33/36 | 0/12 · 12/12 | 7/12 |
| 5300 | 50% | 118/120 | 20/120 | 0/120 | 24/36 | 0/12 · 0/12 | 4/12 |

Todos os 108 casos sem conexão permaneceram sem disparos. Todos os 108 casos de rajada de origem única acima do limiar dispararam (não é erro). Casos de entradas separadas por 6 ms: 66/108 tiveram algum disparo, pois algumas entradas unitárias ultrapassam o próprio limiar; não representam integração de um conjunto, e não foram classificados como falsos positivos. 

No braço de 1,4 ms com defasagem total de 200 µs, 10% e 30% produziram mais de um disparo em 24/24, contra 18/24 e 14/24 no braço E26-A; 50% em 0/24 em ambos. Todas as origens formativas no mesmo disparo: 0/24, 0/24 e 5/24. Média de quantidade de origens no primeiro acesso: 37/24, 72/24 e 109/24 respectivamente. Com 0,4 ms, os três limiares não produziram disparos múltiplos nesses casos; isso não significa integração completa: 0, 0 e 5 casos com todas as origens em um disparo, respectivamente. Ausência de fragmentação pode resultar de expiração durante refratariedade, não de um acesso conjunto melhor.

## Conclusão
Sem guarda, uma origem de grande magnitude ou somações de uma só origem podem disparar. A duração da contribuição é constitutivamente relevante: não é mero parâmetro de desempenho. A comparação não demonstra ótimo único. 30% proposto como hipótese inicial intermediária por tolerar metade da magnitude de referência, ainda com sensibilidade temporal limitada nos casos instrumentais. Aguardar aprovação explícita da calibração; a referência de magnitude do grupo real deve ser obtida localmente e não retrospectivamente por rótulo do observador. Não se trata de reconhecimento de obra ou representação demonstrada. Nenhum código oficial alterado.

**15h53 BRT — decisão de Paulo:** aprovado (“Sim”) limiar inicial 30% como calibração, S-79. Razão 3/10 exata; não pressupõe ótimo nem legitima determinação observacional da referência local. Duração permanece por decidir.
