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

## 8. Sondagem da Chaconne [M] (28/11, 21:04: "Rode a sondagem")
- **Como rodou:** os 60 s iniciais da Chaconne, retomando do estado final do teste de duas gravações (Alciatore, Baiocchi), com 1 min de silêncio antes.
  - Modo contínuo, pedaços de 5 s, limites propostos (disparos 32 milhões em float32, passos 12 milhões).
  - Compacta 263 e faixa 263 **em paralelo**; faixa 790 depois, sozinha.
- **Não olhei as medidas da previsão** (reuso, onde nasce o novo) para não espiar o resultado antes do pré-registro congelado. Os arquivos estão em `dados/sonda-*`.
- **Custo da Chaconne:**

| Braço | Máquina para 60 s | s de máquina por s de som | Rodou |
|---|---|---|---|
| Compacta 263 | 735 s | **12,3** | em paralelo |
| Faixa 263 | 835 s | **13,9** | em paralelo |
| Faixa 790 | 532 s | **8,9** | sozinha |

  O custo da Chaconne é cerca de **2× o da Gymnopédie** (5–7 s/s). Os pedaços de 5 s levaram de 11 a 18 s cada, sem tendência clara de subir.
- **Memória:** dois processos juntos chegaram a **5,0 GB** no total (2,3 + 2,6 GB), com 3 min de som.
- **Crescimento na Chaconne (60 s):** de 5 a 11 mil disparos por segundo de som; 6 a 17 mil Uints novas. Tudo dentro dos limites calculados.

## 9. Tempo revisto [E]
- **Braço de 263:** Gymnopédie ×4 (798 s × 6–7 s/s ≈ 1,3–1,6 h) + Chaconne (750 s × 12–16 s/s ≈ 2,5–3,3 h) ≈ **4–5 h**.
- **Faixa 790:** ≈ 1,2 h + 1,9–2,3 h ≈ **3–3,5 h**.
- **Plano A:** compacta e faixa 263 em paralelo; quando a primeira terminar, entra a faixa 790. **Total ≈ 7–8,5 h.**
- **Plano B, tudo em sequência:** ≈ **11–13,5 h**.
- **Risco de memória do plano A:** no fim, cada processo deve chegar a ~3–3,5 GB, ou seja, ~6,5–7 GB juntos numa máquina de 8 GB. É apertado, mas, se um processo cair, a retomada continua do último estado salvo (a cada 5 min), e ela foi conferida.
- **Antes de rodar:** calcular a entrada contínua de todas as gravações (a Chaconne inteira tem pico de ~4 GB), para que esse pico não aconteça com os motores rodando.
- **Confiança:** média para a ordem de grandeza (4–5 h por braço). Baixa para o fim da Chaconne, se o custo subir com a malha.
