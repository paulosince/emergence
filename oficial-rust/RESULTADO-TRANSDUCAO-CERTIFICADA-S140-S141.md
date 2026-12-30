# S136–S141 — Transdução auditiva certificada até a agenda do universo

**30/12/2026.** Implementação candidata no ramo `auditoria/v21-t25-influencia`. Não é experimento oficial V21, não demonstra constituição/representação, nem atende a tempo real.

## Regra física aprovada

Paulo aprovou: emissão no **primeiro quantum de 1 fs não anterior ao cruzamento**. Se houver incerteza, refinar o cálculo desde a fonte até provar um único quantum; se o orçamento terminar, retornar erro explícito sem lançar lote parcial. Sem tolerância escolhida após resultado.

`t=(i−1+fração)/48000` segundos, onde i é o índice global da amostra e fração é o cruzamento obtido a partir do acumulador, incremento e limiar. Os extremos do intervalo são convertidos em racionais exatos; ambos devem dar o mesmo teto para a grade temporal. A ausência de cruzamento deve ser igualmente provada.

## Implementação

- FIR em diádicos exatos: acumulação inteira dos produtos das mantissas, sem dependência de FFT ou ordem de lote.
- Reflexo bilateral e SOS por intervalos MPFR dirigidos; SOS usa forma linear exatamente rearranjada e propagação estável por potências de matriz, não o erro envolvente de realimentação ingênua.
- Reserva e emissão Utrd pré-porta com intervalos; sem Upro virtual. Reexecução por faixa quando indeterminada. Preservação explícita do atalho histórico de repouso 1e−9, cuja validade de modelo ainda merece auditoria própria.
- Lote tipado de ouvido, faixa, ponto e instante, magnitude bruta 1. Agenda comum recebe lote certificado atomicamente; impede duplicação da sessão e não fabrica Upro, ligação ou chegada Uint.
- [Dados congelados](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/ensaios/transducao-v18-rust/hardware/manifesto.json) do primeiro exportador corrigido, incluindo as 43.462 posições potenciais (21.731 por ouvido) em tabelas de calibração, parâmetros e estímulo binário. **Índice de ponto ordenado por limiar não é coordenada espacial.** Preservação selecionada por cronologia do exportador corrigido, não pelo resultado.
- [Dependências fixadas](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/Cargo.lock) via checksums do run de validação; Rug 1.27.0, GMP/MPFR na borda de referência.

## Resultados

| Run | Amostras por ouvido | Emissões certificadas | Origem ausente / contagem por origem diferente do legado Rust | Instantes divergentes do legado | Máximo | Tempo do teste |
|---|---:|---:|---:|---:|---:|---:|
| [S140](https://github.com/paulosince/emergence/actions/runs/52767774214), inicial 96 bits | 1.920 | 94.224 | 0 / 0 | 102 | 1 fs | 76,59 s |
| S140, inicial 192 bits | 1.920 | 94.224 | 0 / 0 | 102 | 1 fs | 61,91 s |
| S140 integral | 7.680 | 349.424 | 0 / 0 | 1.501 | 1 fs | 861,88 s |
| [S140 redundante](https://github.com/paulosince/emergence/actions/runs/52768010077) integral | 7.680 | 349.424 | 0 / 0 | 1.492 | 1 fs | 897,88 s |
| [S141](https://github.com/paulosince/emergence/actions/runs/52768179364) integral + agenda | 7.680 | 349.424 | 0 / 0 | 1.492 | 1 fs | 898,05 s |

- Traços curtos de 94.224 eventos, precisão inicial 96 vs 192 bits: idênticos byte a byte dentro de cada run. O run S140 integral inicia com 96 bits e refina localmente a 192, 384 ou 768 bits. Não é uma comparação independente 96 vs 192 de todo o traço.
- Nenhuma mudança de origem ou contagem por origem em relação ao candidato Rust legado para estes estímulos; a diferença temporal foi registrada. A própria V18 Python apresentou 94 diferenças de 1 fs ao alterar a partição, ver [S134](RESULTADO-TRANSDUCAO-PORTAGEM-S134.md). Não se declara equivalência bitwise.
- Entre runs com fixtures regenerados em Python, contagens iguais não provam entrada ou traços idênticos byte a byte. Usar hardware/estímulo arquivados para os próximos replays.
- 640.824 cruzamentos bloqueados pela reserva Utrd em cada sessão integral. Não são repasses de Upro virtual bloqueados.
- A agenda S141 recebeu cada emissão certificada em seu quantum, preservando o multiconjunto de identidades e instantes e rejeitando sessão duplicada. Sdom vazio não produziu Uint ou Upro. S136–139 passaram seis testes unitários por perfil debug/release, incluindo verificações racionais independentes FIR/SOS.
- 7.680 amostras a 48 kHz correspondem a 160 ms de som. Cerca de 15 min no runner para cálculo completo: aproximadamente 5.600 vezes o tempo real. Trata-se de uma **referência de correção numérica**, não motor de tempo real.

## Next steps

1. Fix physical mapping from sensory origin to Upro root, preserving origin identity and the approved physical volume. Do not use historical threshold sort index as a physical coordinate.
2. Integrate Upro formation/growth/contact/acceptance with PCRT and four overlapping cubo mágico maps. Apply S-60: Utrd connects only to Upro. The Ustr area of influence is only for network/Uint ownership, not an automatic material contact. No observer-defined Uints or targets.
3. Integrate actual material conduction with the same clock and observe whether constitution/activation of Uints occurs. Keep constitution and access distinct.
4. Optimize using the certified reference as an oracle, avoiding assumptions of equivalence. Measure speed, identity, order, quantum and causal outcomes on archived inputs. Resolve historical approximations and all remaining numerical contracts; freeze before beginning official V21 experiments.

Consultar o [diário experimental](LOG-EXPERIMENTAL.md) para perguntas originais, decisões, falhas e revisões.
