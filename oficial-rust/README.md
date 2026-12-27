# EMERGENCE · implementação oficial em Rust

Esta árvore separa a nova implementação das bancadas e interfaces históricas.

- [Arquitetura e padrões](ARQUITETURA-E-PADROES.md)
- [Core](backend/core/README.md)
- [Jarbas · primeiro robô](backend/core/src/jarbas/README.md)
- [Página da nova interface](interface/index.html)
- [Decisão sobre espaço e tempo](DECISAO-UNIVERSO.md)
- [Tamanhos, réguas e relógios do universo](TAMANHOS-REGUAS-RELOGIOS.md)

A bancada do Sdom de Jarbas conecta uma Uint instrumental localizada ao relógio do universo, com prazos locais verificados. Ela não implementa constituição autônoma, Upro, Ustr, Utrd, transdução, crescimento, ocupação, agenda geral, persistência ou comunicação entre interface e backend. Não há experimento oficial integrado nesta estrutura.
