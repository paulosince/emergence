# T25 — envelope causal: recorte instrumental aprovado
29/12/2026 | [Protocolo congelado](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/t25/PROTOCOLO.md) | [Código](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/espaco/influencia.rs) | [Run 52617067587](https://github.com/paulosince/emergence/actions/runs/52617067587) | [Artefato bruto 18185632335](https://github.com/paulosince/emergence/actions/runs/52617067587/artifacts/18185632335)
 
- Revisão executada: `906e0ef183c2eb95c0845bfdb6006fde2908bf3b`.
- 35 funções de testes do core passaram em debug e release com overflow-checks, cinco específicas T25. As duas tabelas CSV são idênticas.
- 4.096 caixas/horizontes, 1.374 antes, 1.024 exatamente e 1.698 depois do atraso mínimo axial; 0 falsos negativos frente ao oráculo geométrico de distância euclidiana mínima; 2.102 candidatos extras conservadores. A caixa não constitui uma ligação nem dispara uma entrega. Esses candidatos extras são custo a medir no T26, não erro científico.
- S-36 25 µm requer no mínimo 416.666.666.666.667 fs (aprox. 416,667 ms); S-74 150 µm requer no mínimo 405.405.405.406 fs (aprox. 0,405 ms); os valores são limites derivados de distâncias, não atrasos comprovados de trajetos reais.
- Capacidade inválida retorna erro; não descarta alcance desconhecido nem emite antes da origem. O verificador usou Python Fraction independente.
- SHA256 do CSV: `71ca0e61409d66a69851f0c3f2058ba6c791fa51e13c401e5bb5382fb7256c2f`. SHA256 do ZIP: `743f0133a31afb72cf271a645d0823262538ada2c9512b6ff79b2a69212129ac`.
 
**Limite:** aprovação do componente instrumental exclusivamente. O motor ainda não transporta sinais de Ustr, dispersão de partículas ou incidências por Upro neste módulo; além disso, sem limite comprovado a busca não poda. T25 integrado permanece pendente até conectar a agenda causal e validar os mecanismos efetivamente usados, sem impor raio de dispersão. Não se altera o motor oficial, nem V21. Placar portão 0/26; T25 parcial com evidência positiva.
