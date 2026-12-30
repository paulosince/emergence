# S102 — Testemunhos de contato em voxels de 1 pm

[Run 52744581907](https://github.com/paulosince/emergence/actions/runs/52744581907) · revisão 571eef7339827b49bee319983740c661ae36d588 · [módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_contato_voxel.rs). Debug/release, traços byte a byte, oráculo inteiro independente e artefato: sucesso.

## Método
Janela de 4³ células candidatas de lado 1 pm, com centros nos índices inteiros próximos ao disco terminal comum. Um centro pertence ao subconjunto certificado do frusto se pertence ao cilindro de raio terminal e sua projeção axial está entre a superfície do soma e o plano terminal. Classificação pelo lado do plano; nas células cujos centros recaem exatamente sobre o plano, comparar três políticas: deixar vazia, atribuir ao soma lexicograficamente menor ou ao maior. Cada testemunho é um par de células de lados opostos com distância Manhattan entre centros igual a 1 pm; não há dupla atribuição. O oráculo reconstitui os centros e faces por diferença de distâncias quadradas e produto vetorial. A janela não mede a área integral da interface.

## Resultado

| Política candidata | Contatos testemunhados nos 3.780 prolongamentos dirigidos |
|---|---:|
| Fronteira vazia | 3.780 |
| Fronteira atribuída ao menor soma | 3.780 |
| Fronteira atribuída ao maior soma | 3.780 |

453 casos tiveram pelo menos um centro na fronteira dentro da janela. Em quatro dos casos, a primeira face testemunhada diferiu entre as duas políticas de atribuição. Portanto, nenhuma equivalência de posição, campo de influência ou dinâmica pode ser inferida das contagens iguais.

**Controle negativo:** na referência axial ideal com ponto médio inteiro, a política vazia deixa uma camada de 1 pm sem ocupação e a janela não contém uma face de contato; ambas as políticas de atribuição permitem contato, com faces diferentes. No controle com ponto médio de meio pm, a política vazia também permite contato. A ordem dos centros não altera o resultado sob uma mesma política.

## Limite
Célula centrada no índice e classificada pela pertença de seu centro é uma convenção candidata de ocupação, não uma regra normativa congelada. O teste comprova testemunhos locais nessa convenção, **não ocupação efetiva** nem registro/propagação da rede. Nenhuma das políticas foi eleita pelo resultado. É necessária uma regra única, documentada e validada para fronteiras, além da classificação integral e exclusividade dos volumes com todos os corpos existentes. Não é teste oficial da V21.
