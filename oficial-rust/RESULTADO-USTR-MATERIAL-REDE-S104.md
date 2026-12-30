# S104 — Consulta integrada de material candidato das Ustrs

[Run 52745417400](https://github.com/paulosince/emergence/actions/runs/52745417400), revisão 9867567ea9e7b0423b50c2e4c79a9a80390ae64b. [Módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_material_rede.rs).

O mapa candidato recebe só as Ustrs explicitamente participantes, com identidades e posições; centros de referência externos não são materializados. Integra S101–S103 e o índice espacial T26. A consulta devolve todos os donos certos, componentes e indeterminações, sem mascarar conflitos. Um contato candidato exige duas unidades participantes, prolongamentos recíprocos, células adjacentes em face de 1 pm e identidade material exclusiva dos dois prolongamentos. Não produz enlace S64 ou transmissão.

Cinco sementes, 54 unidades interiores por semente, três políticas S102, todos os pares internos. Comparam-se índice e consulta exaustiva, duas escalas do índice e ordem reversa. A referência Python reconstrói os centros efetivos, todos os pares esperados, identidade direcional e exclusão de terceiros.

## Resultados confirmados
- 21.465 pares examinados (incluindo repetição das três políticas).
- **3.495/3.495 contatos candidatos confirmados**, 17.970 pares sem vizinhança geométrica; nenhum inconclusivo no corpus.
- **7.800 consultas** coincidiram entre índice, referência exaustiva e ordem inversa.
- Oráculo independente: 1.733.520 comparações com terceiros, sem divergência; 61 testes Rust por perfil, traços debug/release idênticos.
- Ausência de uma unidade, centro duplicado e falha de capacidade do índice são tratados sem nascimento ou enlace artificial.

As três políticas não se tornam equivalentes por terem a mesma contagem; S102 demonstrou posições diferentes e efeito de fronteira axial ideal. O mapa continua uma referência de material discretizado por centro de voxel, não ocupação oficial do Sdom. Faltam registro efetivo persistente, casos de bordas e prolongamentos livres, ocupação de outras unidades (Uint/Upro), deformação/expansão, cronologia, enlaces e transporte. Não é teste oficial V21.
