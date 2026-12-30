# S106 — Registro explícito de enlace no modelo material candidato

[Run 52746216294](https://github.com/paulosince/emergence/actions/runs/52746216294), revisão 8cd7e4f164962e9ab37ed52f9b8c308866cb54d6.

O [módulo](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_enlaces_candidatos.rs) implementa a operação separada de constituição no modelo material candidato S104: nenhuma consulta de geometria ou ocupação constitui enlace por si só. A operação confirma testemunho de contato face-a-face de dois voxels, identidades dos prolongamentos e exclusividade. Guarda par explícito, instante, testemunho e adjacência simétrica; duplicata não recria nem modifica instante. Ausência, falta de contato e tempo anterior à última operação não criam registro. A própria linguagem Rust impede alterar o mapa material emprestado enquanto os registros estáticos o referenciam.

54 unidades interiores, 1.431 pares tentados por política de fronteira. Cada uma das três políticas confirmou 233 enlaces e recusou 1.198 pares; a referência BCC independente confirmou 233 pares geométricos. Debug/release idênticos. 63 testes por perfil.

Registro funcional na bancada estática candidata, **não enlace do motor oficial**. Não confirma igualdade das localizações entre políticas, não determina formação temporal ou taxa de crescimento, não transporta sinal, não implementa S63 (plasticidade). O mapa de material de Ustr ainda não é o mapa de ocupação de todo Sdom. V21 não iniciada.
