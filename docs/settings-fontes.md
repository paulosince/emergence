# Configurações e suas fontes

Este documento vincula cada valor do módulo [`auditoria/nucleo-local/settings.rs`](../auditoria/nucleo-local/settings.rs) às decisões do responsável e às fontes de pesquisa. Atende ao item 07.05 da [auditoria arquitetural](../AUDITORIA-ARQUITETURAL.md) ("vincular cada parâmetro científico ao código, à hipótese, à fonte primária"). O núcleo canônico é Rust ([plano de testes](../PLANO-TESTES-REFATORACAO.md)).

Regras: só entram no módulo valores decididos pelo responsável. Todo valor é inteiro nas unidades-base. Itens em aberto ficam listados aqui, sem número no módulo. Nenhum código lê o módulo até decisão do responsável.

## Valores no módulo

| Id | Constante | Valor | Decisão | Fontes (nível de leitura) | Confiança / perdas |
|---|---|---|---|---|---|
| S-01 | `TICK_NS` | 1 tick = 1 ns, `u64` | Engenharia, provisório ([REGISTRO-TESTES-V20.md](../REGISTRO-TESTES-V20.md)); o plano manda não fixar quantum antes da caracterização | T23: nenhum tick demonstrado suficiente | Provisório |
| S-02 | `SPACE_UNIT_PM` | 1 unidade = 100 pm | Engenharia, provisório | Testes de geometria: escalas de 1 µm a 1 nm mudaram decisões de colisão e crescimento | Provisório |
| S-03 | `HEBBIAN_WINDOW` | 100 ms = 100.000.000 ticks | Responsável, 18/12/2026 (commit 08eee48), medida no disparo das origens | Kleindienst et al. 2011 (integral): coatividade em 100 ms, perdida a 200–300 ms; Hiramoto e Cline 2014 (resumo): 15–50 ms eficaz, 100 ms não; Munz et al. 2014 (integral). [Levantamento](literatura-janela-coincidencia-2026-12-17.md) | Média; não há janela medida diretamente para formação de ligação |
| S-04 | `BASAL_TICKS_PER_UNIT` | 0,8 µm/min = 7.500.000 ticks por unidade | Responsável, 08/12/2026 (commit 987b591, `toy-experiments/v20/TEMPOS-CONSTITUTIVOS-NB.md`, no histórico); confirmado como velocidade basal em 18/12/2026 | Mason e Wang 1997 (tabela): 50–58 µm/h em avanço; Skaliora et al. 2000 (tabela): 42–55 µm/h em avanço, 8–17 µm/h líquidos | Média; proxy de camundongo, não velocidade auditiva medida |
| S-06 | `EXPLORATION_TIME` | 60 min | Responsável, 18/12/2026 (aprovou proposta do assistente, commit 0b7b6a2) | Meyer e Smith 2006 (integral): ponto sináptico em ≤ 30–40 min; quase nenhum ramo sem ponto passa de 1 h; Özel et al. 2015 (cerca de metade integral); Lohmann e Bonhoeffer 2008 (integral) | Média; preparações diferentes; nenhuma mede busca numa região delimitada |
| S-07 | `CONTACT_TIME` | 1 min | Responsável, 18/12/2026 (commit 0b7b6a2) | Lohmann e Bonhoeffer 2008 (integral): distinção do parceiro em segundos; sinalização em 10–40 s; contatos recusados duram em mediana 73 s | Média |

## Regras decididas (sem valor numérico próprio)

| Id | Regra | Decisão |
|---|---|---|
| S-05 | Ajuste de velocidade: ticks por unidade de espaço, inteiro, **arredondado para baixo**; a Upro chega no prazo ou antes, nunca depois | Responsável, 18/12/2026 (commit 41512ed) |
| S-08 | Prazo de chegada: a Upro chega à região de contato deixando tempo de vida da marca para exploração (S-06), contato (S-07) e processamento do aceite | Responsável, 18/12/2026 (commit 10a59d4) |
| S-09 | Aceite: sem duração própria; só tempo de processamento, se houver | Responsável, 18/12/2026 (commit 899a9a2) |
| S-10 | Teto de velocidade: nunca acima do encontrado na literatura | Responsável, 18/12/2026 (commit 11e7cb9) |
| S-11 | Distância chega à Upro pelo tempo de ida e volta na rede de Ustr, sem valor de distância no sinal | Responsável, 18/12/2026 (commit 6c2c5e6) |
| S-12 | Tempo de vida da marca maior que o tempo de regressão sem contato | Responsável, 18/12/2026 (commit f5c1a15) |

## Em aberto (sem número no módulo)

- Valor do teto de velocidade: 58 µm/h (avanço sustentado in vivo) ou 200 µm/h (surto breve in vitro, só resumo, limite inferior).
- Velocidade abaixo da basal.
- Tempo de vida da marca.
- τ da exponencial e força mínima do aceite gradual.
- Velocidade de propagação na rede de Ustr (necessária para S-11).
- Geometria do "meio do caminho" da região de conexão.
- Levantamento dos valores decididos antes desta discussão (por exemplo, limiar e refratariedade da Uint) para trazer ao módulo, com aprovação do responsável.
