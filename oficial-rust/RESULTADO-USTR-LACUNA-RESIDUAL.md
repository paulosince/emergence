# S97/S98 — Expansão antes de nascimento: lacuna residual

[Run 52738946177](https://github.com/paulosince/emergence/actions/runs/52738946177) · revisão 66745ec809e7a684b712517dfddfd2643cf8ce51 · [código](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/ustr-rosa-ventos/lacuna_residual.py). Execução 30/12/2026 08h18 BRT, sucesso.

## Hipótese e método

S-96–98: A e B já conectadas não ensejam uma C simplesmente por sua ligação. Expandir territórios de influência primeiro; nascimento entre elas somente em lacuna que subsiste ao máximo; depois acomodação territorial sem deslocamento dos somas. Teste geométrico local, não teste de PCRT nem de crescimento temporal.

Corredor tridimensional entre centros A=(0,0,0), B=(d,0,0), largura e altura 2w. O máximo da distância ao centro mais próximo ocorre nos cantos da bissetriz; seu quadrado é (d/2)²+2w². Comparar com alcance ilustrativo inicial 15/20/25 µm e máximo aprovado 25 µm. Distâncias d de 12 a 120 µm, mais 50±1pm e 100±1pm; w em 4,6,8,10,12,15 µm. A demanda axial de teste em d/2 não autoriza C quando dentro do alcance de A ou B, mesmo se houver lacuna lateral. Se está fora dos dois alcances, C é uma candidata no ponto demandado. Repartição local nas bissetrizes A–C e C–B: o raio máximo do corredor passa a ter quadrado (d/4)²+2w². Verificações exatas de vértices, volumes, distância de somas, espaço para soma C, comprimentos mínimos e máximos das pontas axiais e margem de bases/pontas no corredor. Não há hipótese de que retângulos sejam os territórios completos das Ustrs.

## Resultados (2.034 configurações)

| Classe | Casos |
|---|---:|
| Cobertura prévia; não criar | 313 |
| Lacuna solucionável pela expansão; não criar | 215 |
| Lacuna lateral; não autoriza nascimento axial | 192 |
| Lacuna axial real; C candidata cobre o corredor | 579 |
| Lacuna axial real; C única não cobre todo o corredor | 735 |

Exemplo de alcance inicial20 µm e w=8 µm: d=32 já coberto; 42 só expansão; 48 lacuna lateral, não autoriza C no eixo; 52 e 80 permitem C; 100 e 110 não se resolvem com uma única candidata. A d=52, A e B atingem alcance axial25 e deixam lacuna de2 µm; C candidata no ponto x=26 e as faces de contato passam a x=13 e39. O corpo de C não precisa caber na lacuna original inteira, porque a área de influência é deformável e não é matéria; precisa caber em volume material livre. Os campos podem acomodar C mediante retração, não os somas. Contato material e propagação ainda não executados.

## Limite

É uma certificação de possibilidade geométrica em corredor isolado. Uma demanda não atendida por A e B pode estar coberta por outras Ustrs, portanto consultar todas as Ustrs localmente relevantes antes de nascer. C no ponto da demanda é candidata da bancada, não regra geral de localização; não garante conexões com vizinhança inteira, capacidade 8 Uints/Ustr, espaço livre entre estruturas preexistentes, dinâmica de deformação, causalidade ou todos os 14 spikes. Não representa teste oficial da V21.
