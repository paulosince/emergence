# V0.19 — Rodada principal: engenharia, capacidades e tempo (antes do sinal de Paulo)

Decisões de Paulo em 28/11 (20:08):
- "Continua com retomada implementada";
- "Aumente os limites, mas antes calcule e preveja";
- "Pode fazer a parte da engenharia, mas espere eu olhar a interface antes de rodar o pra valer";
- "Espere eu dar o sinal pra rodar. Antes me traga os números de tempo";
- braços: "Os três".

**Nada da rodada principal foi iniciado.**

Marcas: [M] medido · [E] estimativa (com a confiança) · [R] decisão.

## 1. Sequência
- Alciatore (183,6 s), Baiocchi (191,3 s), Kolodin (228,0 s), Coleman (195,6 s), Chaconne (750,3 s).
- 1 min de silêncio entre elas, no mesmo Sdom, ouvido E.
- Som: **1.548,8 s (25,8 min)** + 4 min de silêncio.

## 2. Engenharia feita [M]
- **Retomada no modo contínuo:** o estado salvo agora guarda a cóclea contínua (histórico e estado dos filtros). Também guarda os registros de passos, disparos, ramos e pares, que antes não iam e ficariam incompletos numa retomada.
  - Conferido: uma execução de 25 s pausada duas vezes no meio (aos 10 s e aos 20 s) e retomada deu **resultado idêntico** à execução sem pausa, nas 45 saídas.
- **Entrada contínua calculada à parte:** para a Chaconne, a leitura do som inteiro chega a **~4 GB de pico** [M]. Agora ela roda num processo separado, grava em disco (float64, idêntica ao cálculo em memória [M]) e o motor lê por mapeamento.
- **Memória do motor:** faixa 263, 60 s, modo contínuo com pedaços de 5 s: **pico de 1,94 GB** [M]. Antes eram ~4,3 GB com pedaços de 20 s. O tempo não piorou: 258 s × 300 s.
- **Capacidades configuráveis**, com aviso no registro se algum registro encher.

## 3. Capacidades: cálculo e previsão
| Item | Limite atual | Cálculo / previsão | Proposta |
|---|---|---|---|
| Uints | 200.000 | **Teto por construção:** cada território comporta 32 membros (pontos + Uints). Faixa: 32 × 5.552 − 21.731 = **155.933**; compacta: 32 × 6.739 − 21.731 = **193.917**. Não passa de 200 mil | manter |
| Ramos | 6.000.000 | Observado: 7–10 ramos por Uint. No pior caso (todos os territórios cheios), ≤ ~2 milhões | manter |
| Pares | 2.000.000 | Observado: ~1,7 par por Uint. Pior caso ≤ ~0,4 milhão | manter |
| Passos de crescimento | 8.000.000 | Observado: ~3 por ramo. Previsão de 2–4 milhões; pior caso ~6 milhões | **12 milhões** (+96 MB) |
| Disparos | 4.000.000 | Não tem teto: depois que a malha se forma, 7–14 mil por segundo de som (faixa 263 e compacta, Baiocchi) [M]. Nos ~1.370 s restantes: **10–20 milhões** [E, confiança baixa]; pior caso ~30 milhões | **32 milhões**, em float32 (256 MB; precisão de 0,1 ms aos 1.500 s) |
| Marcas do nervo | 600.000 | ≤ 21.731 × 11 ≈ 240 mil | manter |

## 4. Tempo [E]
- **Custo medido:** 5–8 s de máquina por s de som depois que a malha se forma (faixa 263 e compacta, 2 min). O ensaio de 4 gravações (planar) deu ~7 s/s.
  - A Chaconne é a maior incerteza: obra nova, que deve criar mais.
- **Por braço:** 1.549 s × 6–9 s/s ≈ **2,6–3,9 h**. Alargando pela incerteza da Chaconne: **2,5–4,5 h**. A faixa 790 deve ser um pouco mais barata no começo.
- **Três braços um depois do outro:** **8–13 h**.
- **Dois em paralelo e depois o terceiro:** **5–9 h**. Possível agora que a memória caiu; ainda precisa ser conferido com dois processos ao mesmo tempo.
- **Confiança:** baixa a média. Uma sondagem de 60 s da Chaconne sobre o estado do teste de duas gravações daria o custo real dela (~7–10 min de máquina). Só com autorização.

## 5. Por que os braços rodavam um depois do outro
- **Memória:** cada execução chegava a ~4 GB (pedaços de 20 s e leitura do som dentro do processo) numa máquina de 8 GB. Duas juntas já derrubaram uma execução (a faixa 790 do teste de duas gravações).
- A máquina tem 2 núcleos; um processo usa um.
- Com as mudanças acima (~2 GB por execução), dois em paralelo devem caber.

## 6. O que se perderia rodando um braço só
- **Faixa 790 × faixa 263:** o efeito de encurtar o nervo. Com 790 cubos, as Upros levam ~54 s para ficar prontas e a primeira gravação passa quase toda sem malha. Sem esse par, perde-se a ligação com os resultados anteriores da V0.19.
- **Faixa 263 × compacta 263:** o efeito de reorganizar as chegadas. Na faixa, 98% dos pares possíveis são da mesma banda; na compacta, 3/4 são entre bandas diferentes.
  - Isso importa para a previsão da Chaconne, porque (b) e (c) falam de onde há reuso e onde nasce o novo.
  - Sem o par, um resultado na compacta não poderia ser atribuído à organização da entrada.
- **Se fosse um só:** a compacta 263, que é a proposta. As faixas são os controles.

## 7. Ainda falta antes do sinal
- As medidas (b) e (c) da Chaconne: ocupação de bandas de cada obra pelo áudio, reuso por banda, Uints novas em pares sem Uint anterior.
- Paulo olhar a interface.
- Pré-registro congelado e PDF.
