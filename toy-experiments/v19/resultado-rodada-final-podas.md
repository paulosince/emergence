# V0.19 — Resultado da rodada final (podas)

**02/12/2026.** Conforme o [registro da execução](preregistro-rodada-final-podas.md) (código congelado `4571aff`). Regras em [decisoes-rodada-final-podas.md](decisoes-rodada-final-podas.md).
- Quatro braços, na nuvem, em pedaços retomados; todos terminaram com rc = 0. Tempo de máquina: tudo 263 = 10.459 s; tudo 790 = 9.643 s; ramos 263 = 11.476 s; ramos 790 = 10.767 s. O ambiente da nuvem reiniciou uma vez e a execução foi interrompida duas vezes; nada se perdeu (estado salvo a cada pedaço).
- **Números sem leitura**, como nas rodadas anteriores. Referência: [rodada 7](resultado-extensao-rodada7-tiamat.md). Mistura declarada: estabilidade, plasticidade por classe e o dia no relógio agem também sem poda, e não há braço "estabilidade sem poda".
- Dados: `motor/dados/final-{tudo,ramos}-{compacta263,compacta790}-esq.json`; `analise/dados/final-medidas-gerais.json`, `final-medidas-p1-2a-2c.json`.

## Podas por intervalo

| | Intervalo | Ramos funcionando | Ramos podados | Upros que saíram | Pares desfeitos | Uints podadas | Ustr podadas | Efêmeros · estáveis · consolidados |
|---|---|---|---|---|---|---|---|---|
| **Tudo, encurtada** | 1 | 112.322 | 0 | 0 | 0 | 0 | 0 | 44.420 · 67.902 · 0 |
| | 2 | 126.547 | 0 | 0 | 0 | 0 | 0 | 28.690 · 97.857 · 0 |
| | 3 | 132.637 | 2.253 (1,7%) | 597 | 864 | 125 | 0 | 29.192 · 86.971 · 14.221 |
| | 4 | 138.695 | 6.028 (4,3%) | 1.008 | 3.957 | 56 | 0 | 28.790 · 75.160 · 28.717 |
| **Tudo, não encurtada** | 1 | 78.061 | 0 | 0 | 0 | 0 | 0 | 45.270 · 32.791 · 0 |
| | 2 | 101.085 | 0 | 0 | 0 | 0 | 0 | 26.100 · 74.985 · 0 |
| | 3 | 107.597 | 1.344 (1,2%) | 399 | 285 | 113 | 0 | 24.677 · 76.153 · 5.423 |
| | 4 | 115.805 | 3.770 (3,3%) | 773 | 2.525 | 44 | 0 | 25.754 · 64.939 · 21.342 |

**Só Upro/ramos:** os ramos podados, as Upros que saíram, os pares desfeitos e as classes são **idênticos** aos de "tudo" nas duas configurações (Uints e Ustr não são podadas nesse braço).

Chegadas por ramo já podado: 0 nos quatro braços (nada em trânsito nos intervalos).

## Populações ao fim de cada apresentação (Uints criadas · ramos)

| | ap1 | ap2 | ap3 | ap4 | ap5 |
|---|---|---|---|---|---|
| Tudo, encurtada | 33.927 · 183.731 | 44.357 · 245.896 | 46.848 · 264.801 | 48.852 · 281.317 | 52.871 · 307.049 |
| Ramos, encurtada | igual | igual | igual | 48.741 · 281.317 | 52.726 · 307.049 |
| Tudo, não encurtada | 17.435 · 104.132 | 32.933 · 184.572 | 37.199 · 209.604 | 39.923 · 228.818 | 44.763 · 261.653 |
| Ramos, não encurtada | igual | igual | igual | igual | 44.790 · 261.843 |
| *Rodada 7, encurtada* | *33.959* | *45.581* | *49.052* | *52.267* | *56.658 · 367.465* |
| *Rodada 7, não encurtada* | *17.436* | *33.346* | *38.548* | *42.356* | *47.705 · 303.808* |

Contagens de Uints são as criadas (os índices das podadas não são reaproveitados); ramos incluem os podados.

## Medidas da rodada 7 (mesmos scripts)

| | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns × exclusivos | 2(c) virgens Chaconne × volta | Baiocchi |
|---|---|---|---|---|---|
| Tudo, encurtada | 99,5 / 97,8 | 92,6 | 91,6 × 90,3 | 41,5 × 4,1 | 98,4 |
| Ramos, encurtada | 99,5 / 97,8 | 92,6 | 91,6 × 90,3 | 41,9 × 4,2 | 98,4 |
| *Rodada 7, encurtada* | *99,0 / 98,7* | *92,9* | *99,2 × 94,9* | *36,9 × 3,1* | *98,1* |
| Tudo, não encurtada | 99,4 / 97,4 | 86,0 | 93,1 × 97,7 | 54,3 × 6,8 | 94,0 |
| Ramos, não encurtada | 99,4 / 97,4 | 86,0 | 93,1 × 97,7 | 54,0 × 6,8 | 94,0 |
| *Rodada 7, não encurtada* | *99,1 / 98,3* | *86,4* | *99,2 × 99,7* | *48,6 × 6,0* | *94,0* |

2(b): a tabela de incidências por banda (que ficou na sessão anterior) foi recalculada com `motor/contar_bandas.py`; as classes saíram **idênticas** às da rodada principal (36 bandas comuns, 1 exclusiva). Ramos formados antes da Chaconne: comuns 125.035 e exclusivos 1.004 (encurtada); 108.708 e 687 (não encurtada). Medidas completas: `motor/dados/final-{tudo,ramos}-medidas.json`.

## Controle da especificidade

| | Disparos reais (Gym×Gym − Gym×Chaconne) | Nulo por postos | Entrada aferente | Real > nulo? |
|---|---|---|---|---|
| Tudo, encurtada | 0,570 − 0,476 = **0,094** | 0,323 | 0,189 | **não** |
| Ramos, encurtada | 0,570 − 0,476 = **0,094** | 0,326 | 0,189 | **não** |
| *Rodada 7, encurtada* | *0,908 − 0,640 = 0,268* | *0,213* | *0,192* | *sim* |
| Tudo, não encurtada | 0,481 − 0,443 = **0,039** | 0,320 | 0,183 | **não** |
| Ramos, não encurtada | 0,481 − 0,443 = **0,039** | 0,320 | 0,183 | **não** |
| *Rodada 7, não encurtada* | *0,868 − 0,631 = 0,237* | *0,226* | *0,184* | *sim* |

Fato de leitura mecânica, sem interpretação: os dois braços dão o mesmo controle; a diferença em relação à rodada 7 vem do que é comum aos dois (estabilidade, plasticidade por classe, dia no relógio), não das podas.

## Observação "dispara sem eferente" (disposição, não erro)

| | ap1→ap2 | ap2→ap3 | ap3→ap4 | ap4→ap5 |
|---|---|---|---|---|
| Encurtada (os dois braços) | 254 de 10.400 | 329 de 13.151 | 188 de 7.863 | 189 de 6.949 |
| Não encurtada (os dois braços) | 92 de 4.546 | 356 de 12.117 | 198 de 7.397 | 164 de 6.294 |
