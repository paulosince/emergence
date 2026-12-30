# S131 — Portagem diferencial do motor da borda V18

[Run 52761522329](https://github.com/paulosince/emergence/actions/runs/52761522329), revisão bdc5440bc997c4ce3623ec6f1827dce7f2466c5a.

Fonte: V18 histórica `toy-experiments/v18/borda/{motor,pontos,coclea,cena}.py` e `calibracao.json`. Python original é referência independente; uma cópia instrumentada registra emissões Utrd antes da refratariedade hipotética da Upro, sem alterar cálculos ou estados. Repasses pós-reserva e contadores da cópia comparados bit a bit ao original.

O [módulo Rust](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/transducao/motor_v18.rs) reproduz as operações de excesso, acumulação, reservas, carregamento dependente do uso, refratariedade e magnitude da borda no mesmo ordenamento da referência. Comandos cocleares e limiares binários foram fornecidos pelo original; nenhum código Python executa o motor Rust. Dois ouvidos completos, 64 faixas e 21.731 pontos cada, sinais acústicos elementares graves/agudos com pausa, processados em três trechos contínuos.

| Comparação | Resultado |
|---|---:|
| Emissões pré-porta | 349.424 |
| Repasses pós-porta virtual | 315.405 |
| Bloqueados pela refratariedade virtual | 34.019 |
| Divergências de ponto, instante binário64, aprovação/bloqueio, magnitude binária32 | 0 |
| Divergências de contagem, ordem e comprimento | 0 |
| Debug × release | traços idênticos |

**Escopo:** equivalência efetivamente demonstrada do motor de emissão/repasse nas entradas comparadas. Ainda não é equivalência da cóclea/filtros (comando gerado da pressão), da passagem para o tempo/efetividade do Sdom inteiro ou do motor V21. Os repasses da V18 eram hipotéticos (não Upros materiais constituídas). Não duplicar a reserva/refratariedade no Sdom ao reproduzir um traço pós-porta; distinguir as duas fronteiras.
