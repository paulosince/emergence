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
| S-10 | `MIN_TICKS_PER_UNIT` | Teto de 58 µm/h = 6.206.897 ticks por unidade (exato 6.206.896,55…, arredondado para cima para nunca passar da literatura) | Responsável, 18/12/2026: "nunca acima do encontrado na literatura" e escolha de 58 µm/h | Mason e Wang 1997 (tabela): maior média regional em avanço, 58 µm/h; Skaliora et al. 2000 (tabela): 42–55 µm/h. Descartado como teto: 200 µm/h, surto breve in vitro (Argiro, Bunge e Johnson 1984, só resumo) | Média; médias regionais, não máximo individual |
| S-06 | `EXPLORATION_TIME` | 60 min | Responsável, 18/12/2026 (aprovou proposta do assistente, commit 0b7b6a2) | Meyer e Smith 2006 (integral): ponto sináptico em ≤ 30–40 min; quase nenhum ramo sem ponto passa de 1 h; Özel et al. 2015 (cerca de metade integral); Lohmann e Bonhoeffer 2008 (integral) | Média; preparações diferentes; nenhuma mede busca numa região delimitada |
| S-07 | `CONTACT_TIME` | 1 min | Responsável, 18/12/2026 (commit 0b7b6a2) | Lohmann e Bonhoeffer 2008 (integral): distinção do parceiro em segundos; sinalização em 10–40 s; contatos recusados duram em mediana 73 s | Média |
| S-16 | `MARK_LIFETIME` | 24 h = 86.400.000.000.000 ticks | Responsável, 18/12/2026: fixar agora um valor generoso; aprovou 24 h proposto pelo assistente | Critério: sobrar em relação à procura mais longa (S-14). Com 24 h, o percurso pode chegar a ~1,3 mm a 58 µm/h, cerca de 10× as maiores distâncias de procura local encontradas no NB: 1–150 µm (De Paola et al. 2006, resumo) e 126 µm (Hung e Colicos 2008, integral) | Valor por critério de folga, não medido; custo de representação nulo em `u64`. Diferença declarada: no NB um episódio orienta por ~5 min |

## Regras decididas (sem valor numérico próprio)

| Id | Regra | Decisão |
|---|---|---|
| S-05 | Ajuste de velocidade: ticks por unidade de espaço, inteiro, **arredondado para baixo**; a Upro chega no prazo ou antes, nunca depois | Responsável, 18/12/2026 (commit 41512ed) |
| S-08 | Prazo de chegada: a Upro chega à região de contato deixando tempo de vida da marca para exploração (S-06), contato (S-07) e processamento do aceite | Responsável, 18/12/2026 (commit 10a59d4) |
| S-09 | Aceite: sem duração própria; só tempo de processamento, se houver | Responsável, 18/12/2026 (commit 899a9a2) |
| S-11 | Distância chega à Upro pelo tempo de ida e volta na rede de Ustr, sem valor de distância no sinal | Responsável, 18/12/2026 (commit 6c2c5e6) |
| S-12 | Tempo de vida da marca maior que o tempo de regressão sem contato | Responsável, 18/12/2026 (commit f5c1a15) |
| S-13 | Piso de velocidade: nunca abaixo da basal (S-04). Se a região está perto, a Upro chega antes do prazo; a exploração (S-06) começa na chegada. Base pelo método: no NB a velocidade ativa é parecida ao longo da via e a média cai por pausas, concentradas nas regiões de decisão, onde o cone explora (Mason e Wang 1997, tabela e resumo); a função da pausa já corresponde à fase de exploração. **Perda declarada:** a Upro viaja na velocidade ativa (48–58 µm/h) sem pausas nem recuos; o avanço líquido no NB é 8–17 µm/h (Skaliora et al. 2000) | Responsável, 18/12/2026, aprovando proposta do assistente |

| S-14 | **Duas contagens por ramo.** (1) **Marca** (sinal de plasticidade de propagação): fixada na emissão, decai no ritmo padrão, **nunca é aumentada**; guarda o tempo de origem e serve ao aceite pela janela; dura mais que qualquer procura possível. (2) **Relógio de procura**: contagem separada, no ramo; começa na emissão; é ajustado quando a resposta chega pela rede de Ustr (percurso + S-06 + S-07); ao acabar sem contato, o ramo regride; nunca passa da vida restante da marca (garante S-12). Base NB: o rastro de coincidência (NMDAR, dezenas de ms; Feldman 2012, integral) e a vida de procura do ramo (Meyer e Smith 2006, integral) são processos distintos. **Diferença declarada:** no NB um episódio orienta por ~5 min (Hung e Colicos 2008, integral); aqui a marca dura mais, como marcador de tempo de origem, não como concentração | Responsável, 18/12/2026, aprovando proposta do assistente |
| S-15 | **Sem soma de vida na repetição.** O disparo repetido do mesmo conjunto não estende marca nem relógio de procura; passa a alterar só uma propriedade da ligação (qual: em decisão). Substitui a decisão anterior de 18/12/2026 de somar vidas úteis | Responsável, 18/12/2026 |
| S-17 | **Repetição antes do contato altera só a estabilidade.** O disparo repetido do mesmo conjunto enquanto o ramo procura não tem expectativa a confirmar; é só coincidência, e altera a estabilidade. A **confiança** só muda depois do aceite, por confirmação (chegada esperada ocorreu) e contradição (não ocorreu), sem decaimento por inatividade. Base: conceito do programa, consolidação = confiança × estabilidade ([V0.4](../toy-experiments/v04/toy_constituicao_v04.py); V0.7; auditoria da CLEAR, item 8: "confiança revisável"); NB: coativação sincronizada estabiliza ramos e contatos e reduz a exploração (Munz et al. 2014, integral) | Responsável, 18/12/2026 |
| S-18 | **Nível inicial de estabilidade.** A estabilidade acumulada por repetições antes do contato vira o nível inicial da ligação quando ela nasce no aceite | Responsável, 18/12/2026 |

## Em aberto (sem número no módulo)

- Quanto cada repetição antes do contato acrescenta à estabilidade, e como isso se encaixa nos níveis da estabilidade em cascata.
- τ da exponencial e força mínima do aceite gradual.
- Velocidade de propagação na rede de Ustr (necessária para S-11).
- Geometria do "meio do caminho" da região de conexão.
- Levantamento dos valores decididos antes desta discussão (por exemplo, limiar e refratariedade da Uint) para trazer ao módulo, com aprovação do responsável.
