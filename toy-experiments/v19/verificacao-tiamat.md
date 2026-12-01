# V0.19 — Correção Tiamat: verificação antes da rodada

**01/12/2026 · Claudia.** Responde à [orientação sobre Upro única e Tiamat](orientacao-tiamat-upro-unica.md).

**Decisões de Paulo em 01/12 [R]:**
- **Força:** "Manter a soma e documentar". E: "não pode ter mais de uma UPRO de A para B. Pode esta UPRO ter ramos".
- **Dispersão:** "Sim, na criação".
- **Recepções:** "O atraso dos ramos não pode ser tal que não se somem. Assim eles se somam em magnitude, mas como estão na mesma janela de integração, não afetam a frequência". E também: "Se a unidade integradora de origem disparou 2 vezes, a unidade integradora de destino tem que entender 2 recepções".
- **Escopo:** "Sim, só a Tiamat". A habilitação das variantes depois do teto e da supressão fica parada.

**Código:** bit 64 de `corr` (`V19_CORR=…,tiamat`), em `motor/sdom_c.py` e `motor/teste_c.py`.

## 1. O que a correção faz

1. **Unicidade.** Antes de criar um ramo de A para B, o motor percorre a família A → B inteira, de todos os pares. Se o percurso (mesmo comprimento) já existe, ele é **reencontrado** e nada nasce.
2. **Garantia temporal.** Um ramo só nasce se a família inteira (ramo-base e cabeças) continuar com dispersão de atraso **estritamente abaixo de 0,2 ms**. Pela conta do motor, 2 cubos passam e 3 não.
3. **Força:** sem mudança. Cada ramo tem a sua força, e as cabeças da mesma emissão somam magnitude dentro da janela.
4. **Registros:**
   - contadores de tentativas de ramo que reencontraram a família;
   - contadores de tentativas barradas pela garantia;
   - integrações com cabeças da mesma emissão;
   - integrações de uma origem só (a lacuna do nervo, seção 5);
   - registro amostral das participações (as primeiras 2 milhões): instante do episódio, Uint, ramo, emissão, magnitude e instante da chegada.

## 2. Demonstrado por inspeção [C]

- **Ramo-base:** já era único antes desta correção. Quando outro par pede a mesma ligação, ele é reaproveitado (busca por ramo sem alongamento entre os ramos do emissor).
- **Regra B:** a integração exige pelo menos duas emissões distintas na janela. Cabeças da mesma emissão carregam a mesma identidade. Logo, a ramificação, por si só, nunca faz A disparar B.
- **Ciclo da Uint:**
  - integração em t, disparo em t + 0,6 ms, refratariedade até t + 1,1 ms;
  - a janela de B vai 0,9 ms para trás e não é limpa depois do disparo;
  - com Δ < 0,2 ms, a cabeça mais tardia de uma emissão que participou chega antes de t + 0,2 ms. Por isso ela já está fora da janela quando B pode integrar de novo, como calcula a orientação.
- **Origem Uint:** I_A = 1,1 ms. Então I_A − Δ > 0,9 ms vale para Δ < 0,2 ms.

## 3. Testes dos casos mínimos [T]

Rodados no motor de verdade (`analise/teste_tiamat.py`; saída em `analise/dados/teste-tiamat.json`). O mundo é pequeno e montado à mão: Uints de origem A, C e D emitem para B por ramos fixos. Correções ligadas: as da rodada 5 mais a Tiamat.

| Caso da orientação | Montagem | Resultado | Veredito |
|---|---|---|---|
| Só A emite, uma vez, cabeças com soma acima do limiar | 2 cabeças; 3 cabeças | 2 e 3 chegadas; **0 disparos** (recusas da regra B) | **Passou** |
| A emite duas vezes no intervalo mínimo (1,1 ms); ramo longo do 1º disparo, curto do 2º | dispersão de 2 cubos | **0 disparos** | **Passou** |
| | 3 cubos (fronteira) | 0 disparos | (fora da garantia; a criação já barra) |
| | 4 cubos (como hoje) | **1 disparo indevido** | mostra a falha que a garantia evita |
| Cabeça curta de A + C iniciam um episódio; D chega quando B se recupera | 2 cubos | **1 disparo** (só o 1º episódio) | **Passou** |
| | 3 cubos (fronteira) | 1 disparo | (fora da garantia) |
| | 4 cubos (como hoje) | **2 disparos**: a cabeça longa entrou no 2º episódio | mostra a falha |
| B recebe A e C independentes, na janela e com força | | **1 disparo** | **Passou** (o disparo legítimo continua possível) |
| Dispersão abaixo, na fronteira e acima (critério de criação) | 2 · 3 · 4 cubos | admitido · barrado · barrado | **Passou** |

O caso "dois processos de formação pedem A → B" e o "reencontro de caminho" dependem da formação de pares. Eles foram verificados na execução (seção 4).

## 4. Ocorrido em execução [M]

Fumaça de 45 s (Volumétrica encurtada, Alciatore), com a Tiamat, comparada com a mesma fumaça sem ela (idêntica à configuração da rodada 5, conferido):

| | Com a Tiamat | Sem a Tiamat |
|---|---|---|
| Ramos | 52.191 | 84.422 |
| **Ramos duplicados** (mesma origem, destino e comprimento) | **0** | 2.533 |
| **Dispersão máxima de uma família** | **0,133 ms** | 0,267 ms |
| Famílias com Δ ≥ 0,2 ms | **0** | 15.315 |
| Tentativas que reencontraram a família · barradas pela garantia | 846.417 · 14.011.492 | — |
| Uints | 7.717 | 8.004 |
| Disparos | **881** | 3.340 |
| Integrações com cabeças da mesma emissão | 881 (todas) | não medido |
| Integrações de uma origem só | 0 | não medido |
| Emissões que participaram de mais de um episódio da mesma Uint (registro amostral, 881 episódios) | **0** | — |

As tentativas contam cada coincidência do par em que o motor tentou criar o ramo; não são ramos distintos.

**Sem o bit:** a fumaça de 45 s dá resultado idêntico ao da configuração da rodada 5 (todos os dados e contadores).

## 5. Lacuna registrada: origens do nervo

- O ponto transdutivo tem refratariedade de 0,39 ms ± 50% (V0.18). Duas emissões seguidas da mesma fibra podem vir a ~0,2 ms. A condição I_A − Δ > W (0,9 ms) **não se cumpre nem com um ramo só**.
- Duas emissões da mesma fibra são duas recepções, como Paulo decidiu. A regra B as conta como emissões distintas.
- Por isso, uma fibra sozinha pode, em princípio, fazer uma Uint integrar. O contador "integrações de uma origem só" mede quantas vezes isso acontece. Na fumaça: 0.
- Nada mudou na regra B nesta correção.
