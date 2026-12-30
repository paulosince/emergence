# S117 — Primeiro revezamento candidato pelo centro dos somas

[Run 52750262937](https://github.com/paulosince/emergence/actions/runs/52750262937) · revisão c693df60db7504afdc70237681769ebe8201846f. [Módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/ustr_transporte_candidato.rs).

## Contrato
S114 e S117: prolongamentos são trilhos materiais, somas são estações (centro), junção é contato material explicitamente registrado. A área de influência não transmite sinal. Entrada localizada em extremidade, percurso até centro do soma, revezamento local e saída pelos prolongamentos, com 60 µm/s, sem espera artificial. Emissão terminal é testemunho de chegada à ponta, não simulação de dispersão química. S84 preserva identidade do sinal e encaminhamento único por estação.

A topologia e o mapa candidato precisam ter terminais definidos; pares geometricamente possíveis sem enlace registrado não geram caminho. Cada trilho precisa de certificado de continuidade e terminal exclusivamente atribuído. O comprimento medido é geométrico, não contagem de faces. Na bancada, a junção usa o testemunho material efetivamente registrado; não se congela a convenção de selecionar um ponto entre todas as células de contato. Comparar teto direto do tempo em fs e teto por pm S37 sem trocar a regra vigente por conveniência.

Agenda do universo / lotes simultâneos: preparar encaminhamento e eventos antes de publicar; overflow interrompe explicitamente a bancada, sem emitir consequência parcial ao chamador. Não escolhe caminho por ordem de processamento. Sinal retorna à origem no ciclo físico da dupla, mas o encaminhamento duplicado é suprimido pelo estado local, não por grafo artificialmente acíclico.

## Resultado
Duas estações, 1 enlace candidato, 13 prolongamentos livres em cada Ustr. Uma entrada pelo terminal livre de A; 14 saídas terminais por estação.

| Evento | Teto direto geométrico (fs) | Teto por pm S37 (fs) |
|---|---:|---:|
| 1ª chegada à estação A | 350.000.000.000.000 | 350.000.007.000.000 |
| 1ª chegada à estação B | 1.050.000.000.000.003 | 1.050.000.054.333.334 |
| Chegada duplicada suprimida em A | 1.750.000.000.000.006 | 1.750.000.101.666.668 |

28 chegadas terminais de saída, 2 encaminhamentos novos, 1 encaminhamento duplicado suprimido em cada modalidade. A diferença na chegada B é 54.333.331 fs (54,333331 ns), efeito do arredondamento, não necessariamente equivalência causal. O oráculo racional independente reconstituiu instantes, ordem, identidade de estações, número de terminais e supressão. Debug/release produziram traços de todos os eventos idênticos. 85 testes Rust por perfil.

**Limite:** primeira bancada temporal integrada de Ustrs candidatas, não motor oficial. Sem dispersão química, ocupação de Uints/Upros, deformação dinâmica, crescimento temporal de extremidades, reinício/persistência da agenda ou execução oficial V21.
