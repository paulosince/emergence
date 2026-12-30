# S101 — Geometria candidata dos 14 prolongamentos iniciais

[Run 52744071224](https://github.com/paulosince/emergence/actions/runs/52744071224) · revisão `2541dba0fcf199e0fd4ef7ae536564de9f80c410` · [módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_prolongamentos.rs). GitHub Actions: sucesso nos testes debug e release, comparação byte a byte do traço, oráculo inteiro Python e publicação de artefato.

## Contrato e limites

A partir das posições reais da semeadura S99, certificar 14 vizinhos no interior da referência BCC, não presumir contato. Modelo analítico candidato: frusto radial como casco convexo dos discos da base e da ponta; a base está contida na esfera do soma e a ponta está no plano bissetor dos dois centros. Centro e normal do disco comum especificados exatamente, armazenando o numerador do ponto médio (denominador 2) como descrição geométrica, não nova posição de matéria no Sdom. Nenhuma quantização desse numerador para declarar contato.

Verificar raios de base 0,8 µm e ponta 0,125 µm, soma de raio 4 µm, comprimento radial de 4,5–25 µm, alcance de todo o disco, ausência de colisões entre somas com o centro avaliado, margem suficiente contra centros terceiros e separação angular que prova ausência de interseção dos prolongamentos de uma mesma Ustr fora do soma. O oráculo Python emprega projeção exata das margens no plano, em vez do limite conservador Rust. Verifica reciprocidade das faces entre interiores.

## Resultado confirmado

- 5 sementes, 270 centros interiores, **3.780 prolongamentos geométricos candidatos**, exatamente 14 em cada interior.
- 937.440 comparações com terceiros no oráculo e 24.570 pares angulares; debug/release idênticos.
- A referência independente confirma as coordenadas dos discos e a reciprocidade entre centros interiores. Os testes sintéticos rejeitam casos de centro ausente/duplicado, soma sobreposto, margem não certificada, vizinhança incompatível e comprimento abaixo do mínimo. A tangência de esferas a 50 µm ainda é gatilho de busca, não prova de que um disco de raio não nulo situado no ponto médio cabe nos 25 µm.
- Cinco casos pareados confirmam cobertura radial no centro nominal presente e lacuna ao retirá-lo; um centro fora do eixo pode alcançar uma demanda que A/B isoladas não alcançam. Não é prova de mediação efetiva.

**Não concluído:** ocupação física em voxels de 1 pm e relação com a geometria analítica (incluindo paridade do ponto médio); bordas, prolongamentos livres, deformações não convexas, colisões com corpo de outras unidades e constituição temporal de contatos, capacidade e transporte. Não criar ligação lógica a partir deste certificado. O run não é teste oficial V21.
