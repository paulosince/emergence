# S105 — Registro versionado da geometria material candidata

[Run 52745869171](https://github.com/paulosince/emergence/actions/runs/52745869171), revisão b0542f7d97a64e5ffabf0dd6e2c4bd450776af2b; [regressão integral S104](https://github.com/paulosince/emergence/actions/runs/52745803446), revisão df9b52b53a9d466522ecd09ecfef5b8181d888a7.

O schema inicial `USTR_REDE_MATERIAL/1` registra explicitamente a política de fronteira candidata, parâmetros geométricos, centros de referência e unidades participantes com identidade, centros efetivos e os 14 prolongamentos: identidade inicial, vizinho geométrico, numerador do centro terminal e normal. Ordem canônica independente da ordem de registro e da granularidade do índice. Números inteiros escritos integralmente, sem exigir precisão JavaScript Number. A recuperação usa os centros registrados, nunca a semente; recertifica a geometria inicial para verificar integralmente o conteúdo, rejeitando inconsistência, alteração de schema e dados não canônicos. Não restaura uma conexão a partir de uma direção ou testemunho.

**Resultado:** 9 registros, 486 unidades e 6.804 prolongamentos confirmados pelo oráculo independente, incluindo identidades e coordenadas acima de 2⁵³. Debug/release idênticos, consulta e testemunhos preservados na restauração sob a mesma política e geometria. A regressão integral S104 também passou.

Este schema não é uma representação de geometria deformada ou de estado dinâmico: alterações de material, identidades de prolongamentos ao longo da plasticidade, contatos constituídos, sinais e relógio exigem registro próprio. Nenhuma mudança oficial no motor, nenhuma escolha definitiva de política e nenhum teste V21.
