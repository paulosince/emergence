# Core oficial · módulos

- `espaco`: índices de voxels inteiros de 1 pm; limite de representação atual `i64`, endereçamento global por decidir.
- `tempo`: instantes e durações inteiras de 1 fs, em `u128`.
- `medidas`: conversões de unidades; quociente e resto explícitos.
- `universo`: relógio compartilhado, cadastro instrumental localizado de Uints e bloqueio de avanço além de prazo local pendente.
- `sdom/integracao`: adaptação da Uint isolada de `auditoria/nucleo-local/uint.rs`, com `Tick = u128` e entrada em fs. Magnitudes e consumo seguem o contrato instrumental; comparação pareada de um traço com a referência em ns; isso não estabelece equivalência completa.
- `sdom/parametros`: valores físicos escolhidos convertidos para pm/fs; não implementa sozinho os mecanismos.

O chamador cadastra Uints e fornece lotes completos. Isso é um ensaio instrumental, não criação autônoma; sua localização não define volume nem contato. O relógio impede ultrapassar prazos internos conhecidos, mas não é agenda geral, não detecta entradas externas futuras e não resolve simultaneidade entre unidades.

Utrd, Upro, Ustr, geometria de ocupação e contato, corpo, ambiente, transdução, crescimento e propagação não estão conectados. Não há motor integrado nem campanha científica oficial. Regras e conversões antigas em 100 pm/1 ns não são importadas como se tivessem os mesmos números.

Testes na nuvem: [core-oficial-rust](../../../.github/workflows/core-oficial-rust.yml).
