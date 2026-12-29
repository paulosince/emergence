# S-89 — Estresse de expansão de territórios BCC

Ensaio geométrico de pré-V21, não uma execução do motor. Paulo aprovou em 29/12/2026 a BCC levemente perturbada como candidata inicial e até 14 protuberâncias. Pergunta: inserir uma Ustr localmente preserva esse teto, as vizinhanças e a cobertura?

- Fonte: [run 52632586925](https://github.com/paulosince/emergence/actions/runs/52632586925), commit `7fb59989ef1b8019c5c65861a0cf9cb16e6f8411`.
- Método: Voronoi periódico em pm, cálculos racionais exatos, 54 centros BCC em caixa 3³, passo convencional 50,890706 µm. Três posições propostas para inserção por condição, independentes (não sucessivas), seis configurações. Compara adjacência por face de área positiva, não contato material. A soma exata dos volumes e a reciprocidade das faces foram verificadas em todas as configurações, antes e depois.
- `ideal_void` e `second_void`: vértices ideais de Voronoi; `edge_mid`: ponto médio entre centros axiais de corpo. As posições de ensaio não constituem regra de nascimento.

| Perturbação por eixo (µm) | Semente | Inserção | Grau máximo inicial | Grau nova Ustr | Grau máximo após | Ustrs >14 após | Faces antigas perdidas | Maior alcance (µm) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | 1701 | ideal_void | 14 | 8 | 15 | 4 | 2 | 28.448770 |
| 0 | 1701 | edge_mid | 14 | 8 | 15 | 6 | 1 | 28.448770 |
| 0 | 1701 | second_void | 14 | 8 | 15 | 4 | 2 | 28.448770 |
| 2 | 1701 | ideal_void | 14 | 8 | 15 | 4 | 2 | 29.921457 |
| 2 | 1701 | edge_mid | 14 | 8 | 15 | 6 | 1 | 29.921457 |
| 2 | 1701 | second_void | 14 | 8 | 15 | 4 | 2 | 29.921457 |
| 5 | 1701 | ideal_void | 14 | 10 | 15 | 6 | 2 | 32.905334 |
| 5 | 1701 | edge_mid | 14 | 9 | 15 | 7 | 1 | 32.905334 |
| 5 | 1701 | second_void | 14 | 12 | 15 | 10 | 1 | 32.905334 |
| 5 | 1702 | ideal_void | 14 | 10 | 15 | 6 | 2 | 31.929934 |
| 5 | 1702 | edge_mid | 14 | 10 | 15 | 6 | 3 | 31.929934 |
| 5 | 1702 | second_void | 14 | 10 | 15 | 8 | 1 | 31.929934 |
| 8 | 1701 | ideal_void | 15 | 10 | 16 | 16 | 1 | 35.512131 |
| 8 | 1701 | edge_mid | 15 | 11 | 16 | 14 | 3 | 35.512131 |
| 8 | 1701 | second_void | 15 | 12 | 16 | 16 | 2 | 35.512131 |
| 10 | 1701 | ideal_void | 16 | 12 | 16 | 18 | 4 | 37.622486 |
| 10 | 1701 | edge_mid | 16 | 13 | 17 | 17 | 3 | 37.622486 |
| 10 | 1701 | second_void | 16 | 14 | 17 | 18 | 3 | 37.622486 |

## Conclusões

- 18/18 inserções violaram o teto de 14 quando cada face exige conexão. Mesmo BCC ideal: grau máximo 15, quatro a seis Ustrs ultrapassam o limite; perdem-se uma ou duas faces antigas. Com ±8 µm já havia grau 15 na malha inicial; com ±10 µm, grau 16. Após inserção, até 17.
- A partição continua integral, mas não implica suporte funcional. Todas as 54 células iniciais e 55 células após cada inserção têm pelo menos um vértice a mais de 25 µm do centro. Isso não diz que todos os pontos ou células estão desassistidos; demonstra que a cobertura geométrica não garante que todos os pontos estejam dentro do alcance S-75.
- Perda de face antiga é perda de adjacência no modelo geométrico, não medição de ruptura real. Apagar Ustr-conexões com base só nisso infringiria S-85/S-87 e pode alterar constituição.
- BCC funciona como candidata inicial com pequenas perturbações; tesselação Voronoi livre por inserção não serve como mecanismo garantido de expansão com teto 14. Precisamos tratar alcance, capacidade de protuberâncias e expansão que preserve conexões como requisitos separados. Não alterar settings ou motor nesta bancada.

Dados brutos: JSON do artifact da execução e logs de cada linha INSERT.