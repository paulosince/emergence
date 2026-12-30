# S103 — Classificação de material candidato, sem floats

[Run 52745040261](https://github.com/paulosince/emergence/actions/runs/52745040261), revisão 609396b9f4645248167bb39f69d36e0bc05f05b6. [Módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_ocupacao.rs).

Ocupação candidata por centro de voxel: esfera do soma, frusto radial integral S101, base de raio 0,8 µm contida no soma, disco final de raio 0,125 µm, alcance máximo 25 µm e dimensões previamente documentadas. A projeção axial e as distâncias são calculadas por produtos inteiros. A classificação da seção intermediária reduz-se a desigualdade algébrica com raízes; os limites são refinados por restos inteiros (0, 8, 16 e 24 bits de precisão fracionária). Nenhum arredondamento ou overflow vira uma decisão; se não houver certificado, o retorno é indeterminado. O caso de fronteira terminal recebe a política explicitamente, sem valor padrão.

Oráculo independente Python: interpolação direta do raio da seção usando intervalos racionais e raízes limitadas com 80 bits a partir de isqrt arbitrário. Cinco orientações, amostras dentro e fora, vizinhanças da superfície, fronteiras e testes de extremos. Debug/release produziram traços idênticos.

| Classificação | Casos |
|---|---:|
| Fora | 3.830 |
| Dentro | 2.590 |
| Indeterminado | 0 |

**6.420/6.420 classificações coincidiram com o oráculo.** Total de 59 testes Rust aprovados em cada perfil. Isso não demonstra que a representação por centro de voxel preserve a forma contínua em toda situação, nem que toda consulta futura seja decidível com a precisão escolhida. Não é ocupação autoritativa, nem teste oficial V21. Próximo: consulta de material por unidade, com exclusividade, identidade, tratamento explícito de indeterminação, conflito e contatos de Ustrs presentes, sem enumerar o volume total.
