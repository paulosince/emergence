# V0.19 — Investigação dos 100 itens do parecer da Clara (versão da Claudia), 29/11/2026

Resposta item a item ao plano da seção 4 do [parecer da Clara](parecer-cientifico-e-plano-de-encerramento-2026-11-29.md), para Paulo comparar com a investigação dela.

## Como foi feito

- **Só leitura.** Os scripts em `analise/` leem os arquivos gravados pela rodada (`motor/dados/principal-*`: npz, estado final em pkl, logs) e o código congelado. Nenhum script importa ou roda o motor.
- **Entrada recalculada.** Para os itens B, `analise/entrada.py` recalcula a entrada do motor: a borda da V0.18 com a cóclea contínua, pedaços de 5 s, os mesmos arquivos de som. A soma confere exatamente com a contagem usada na rodada (Alciatore: 210.082.437 incidências nas duas).
- **Nenhuma execução nova do motor.** Nada foi alterado no motor nem nos dados.
- **As medidas pré-registradas ficam como estão.** O que aparece aqui como alternativa é exploratório e está marcado.
- **Scripts:**
  - `analise/retro.py`: itens A, C, D, E, F, G, I por braço;
  - `analise/retro2.py`: medidas exploratórias G09, G10, I02, I04;
  - `analise/entrada.py` e `analise/entrada_resumo.py`: itens B e I03;
  - `analise/fora_de_mem.py`: Uints fora do território.
- **Resultados:** `analise/dados/*.json`, fora do Git, como os dados brutos.
- **Estatutos:** **respondido**, **parcial**, **indisponível** (não foi registrado) e **requer nova execução**.
- **Ordem nas tabelas e listas:** faixa 790 · faixa 263 · compacta 263.
- **Ressalva:** confiança média em tudo que depende de reconstrução a partir dos anéis finais (A11). Alta nos contadores e registros completos.

## Achados principais (antes da lista)

1. **Território cheio nas duas faixas (bug confirmado, item 2 da auditoria da Clara).**
   - Território cheio quer dizer 32 membros (pontos e Uints). Na faixa 790, 9.285 Uints foram criadas em territórios cheios; na faixa 263, 10.553. Elas não entram na lista de membros. Na compacta, zero.
   - Essas Uints dispararam 77.621 e 49.786 vezes, sempre sem ramo adiante. Cada disparo vira um fracasso comparado no território como se fosse o membro 0, e as coincidências vão para pares errados.
   - Limite superior do efeito: 2.759 e 3.362 pares (2,7% e 2,8% do total) envolvem o membro 0 de um território afetado e nasceram depois que ele encheu. Nem todos são indevidos.
   - Acontece a partir de 91 s e 50 s da Alciatore.
2. **Uma Uint pode disparar com uma só emissão.** O ramo-base e as variantes do mesmo emissor para a mesma Uint somam a mesma incidência. Isso é coerente com a regra B aprovada em 15/11 ("a mesma emissão soma"), mas significa que a "coincidência" pode ser de uma entrada consigo mesma.
   - Nos anéis finais, das janelas que passam do limiar, uma só emissão bastou em 24% (faixa 790), 23% (faixa 263) e 7% (compacta).
   - Pares origem→Uint com mais de um ramo habilitado: 49.896, 53.852 e 31.139.
3. **A variação de chegada que gera variantes é a própria largura da janela.** A faixa observada de diferenças tem mediana de 8–9 cubos, perto do máximo de 9 (2 × 0,3 ms ÷ 66,7 µs).
   - 35–64% dos pares com variantes chegam ao teto de 8.
   - Mais da metade dos ramos são variantes (54–61%). Variantes habilitadas participam mais que ramos-base (92–95% × 27–28%).
4. **O reuso por passagens espelha a entrada.**
   - Semelhança das passagens por ramo (cosseno): Kolodin × Coleman 0,98; Kolodin × Chaconne 0,76–0,80.
   - Semelhança da entrada por banda: 0,988 e 0,757.
   - Os **disparos** das Uints separam mais as obras: 0,75–0,78 dentro da obra, 0,38–0,41 entre obras.
   - Isso pesa sobre a ressalva já declarada ("acenderam as mesmas bandas").
5. **Coincidências muito mais cedo do que o acaso independente.** Descontado o tempo de condução, o primeiro par entre chegadas coincide em mediana de 11–40 ms depois de as duas Upros ficarem prontas. Um processo de Poisson independente, com as mesmas taxas médias, daria 144–276 ms. A entrada é muito correlacionada (I03).
6. **Integridade do resto:** nenhum outro invariante quebrado, nenhum registro cheio, nenhuma entrada truncada, heap vazio no fim.

---

## A — Integridade (P0a)

**A01 · Código, commit, versões — respondido.**
- Código congelado: `965cb88` (28/11 21:02 UTC). `sdom_c.py`, `teste_c.py` e a V0.18 não mudaram até `5fe2b9a`.
- Python 3.13.18, numpy 2.5.3, numba 0.68.1, scipy 1.18.1, ffmpeg 6.1.1.
- Limitação: as versões foram lidas hoje no mesmo ambiente; não ficaram gravadas junto com a rodada.

**A02 · Parâmetros e ambiente — respondido.**
- O script `motor/dados/rodar-principal.sh` fixa: `V19_BORDA=continua`, `V19_BLOCO=5`, `V19_MAXDUR=184`, `V19_PREFIXO=principal`, `V19_LOGF=32000000`, `V19_LOGF32=1`, `V19_LOGS=12000000`, `V19_SALVAR=300`.
- Ficaram no padrão: `V19_FORCA0` (1,5/4,6), `V19_CAP` (3.000.000), MAXU, MAXP e MAXR.
- O npz guarda nervo, modo, regra (cond = 2) e plano de referência. **Limitação:** as variáveis de ambiente não estão no npz, só no script.

**A03 · Instante zero — respondido.**
- 21.731 pontos transdutivos e uma Upro do nervo por ponto, crescendo.
- Ustr: 5.552 nas faixas (2 a 4 pontos cada, média 3,91); 6.739 na compacta (0 a 12, 396 sem ponto, média 3,22).
- Uints, ramos e pares começam em zero; tabela de pares vazia; anel de integração zerado.
- **Correção ao item da Clara:** a Cpro não existe no motor; ela só aparece no desenho da página.

**A04 · Hashes e proveniência — parcial.**
- SHA-256 (primeiros 16 caracteres):
  - npz: 5937cfa8 · 66ed0bb5 · 769cb358;
  - pkl: 90ff4c72 · f1335411 · 42de3f97;
  - medidas: e0228a78; bandas: 0f9b8f64;
  - estímulos: Alciatore 419e3765, Baiocchi 2cf45ff1, Kolodin fc88ee63, Coleman f6d3eb76, Chaconne 339769c2.
- **Licenças** (pelo `estimulos/README.md`):
  - Alciatore, domínio público;
  - Baiocchi, CC0;
  - Kolodin, CC BY-SA 4.0;
  - **Coleman, "a conferir"**;
  - Chaconne, CC BY-SA 3.0.
- Pendente: guardar os hashes num manifesto versionado e confirmar a licença da Coleman antes de publicar dados.

**A05 · Desvios e cronologia — respondido.**
- Código congelado em `965cb88` (21:02 UTC), pré-registro em `6072d3a` (21:08) e início às 21:09:03.
- O código das medidas (`6620625`, 21:10:58) foi escrito depois do início e antes de qualquer resultado; foi testado só em dados antigos.
- Fim às 01:22 UTC; medidas calculadas às 01:28.
- **Desvios operacionais, sem efeito no resultado** (o motor é determinístico):
  - o script ficou esperando o monitor de memória e foi encerrado à mão;
  - a contagem de bandas e o som da página rodaram ao mesmo tempo que a rodada (3 processos em 2 núcleos), o que só afetou o tempo.
- Nenhuma retomada: cada braço rodou numa tentativa só.

**A06 · Capacidades, entrada, heap, precisão — respondido.**
- Nenhum registro cheio (passos, disparos, ramos habilitados e marcas do nervo, todos completos).
- Uints, pares e ramos bem abaixo dos limites. Heap cheio: 0. Heap no fim: vazio.
- Entrada: a banda mais carregada teve em média 300 mil incidências por pedaço de 5 s, contra um limite de 3 milhões. Se estourasse, a borda pararia com erro, então não há truncamento.
- **Precisão:** os tempos de disparo estão em float32, com resolução de 0,12 ms no fim da rodada (1.160 s). Análises submilissegundo dos disparos não são confiáveis. Os demais tempos estão em float64.

**A07 · Territórios cheios — respondido.**
- Ver o achado 1. Territórios cheios: 501 · 576 · 0, de 5.552 · 5.552 · 6.739. Os 9.285 · 10.553 · 0 casos "sem lugar" são todos de território cheio, nenhum de capacidade.
- Ocupação final na compacta: mediana de 9 membros, máximo de 26.

**A08 · Invariantes — respondido.**
- Sem falha:
  - toda chegada está no seu território;
  - toda Uint tem Ustr;
  - as 71.733 a 119.304 entradas da tabela de pares conferem com a lista de membros;
  - "habilitado" e "instante de habilitação" são coerentes;
  - todo ramo habilitado está na lista do emissor e nenhum fora dela.
- Nenhum autolaço; nenhum par com a própria Uint.
- **Falha:** Uints fora da lista de membros (achado 1).
- **Contagem de reuso:** "pares − Uints" difere da contagem de reuso exportada em 172 · 173 · 38. São pares criados no mesmo instante que a Uint por outro par, que escolheu o mesmo cubo. A contagem exportada (tempo do par maior que o da Uint) os deixa de fora.

**A09 · Colisões de identificador — parcial (estimativa).**
- As incidências da borda ocupam 0,07% a 0,6% do anel de 2²⁴ identificadores no tempo de vida de uma incidência.
- Limite superior de incidências de Uint que dividem o resíduo com uma incidência da borda viva, por apresentação:
  - faixa 790: 1,0–4,4 mil;
  - faixa 263: 1,3–1,9 mil;
  - compacta: 0,3–0,6 mil.
  - Ou seja, 0,1–0,4% das incidências de Uint.
- Não ficou registrado se a colisão chegou a mudar alguma integração.
- Requer instrumentação para medir diretamente.

**A10 · Rastro das factories — respondido (leitura do código).**
- Estímulo → `cena.microfones` → `CocleaContinua` → `Borda.rodar` (eventos: tempo, ponto, magnitude) → motor.
- No motor: a Upro do nervo cresce com os reacessos e, pronta, entrega a incidência após o tempo de condução. Na ponta, sem ramo, a incidência fracassa.
- O fracasso é comparado com os membros do território na janela de 0,3 ms. A coincidência cria a Uint no cubo admissível de melhor pontuação, junto com os ramos-base. Os ramos crescem a cada 12 coincidências e habilitam; depois surgem as variantes.
- Chegadas acima do limiar levam a integração, promoção dos ramos que participaram e disparo 0,6 ms depois. Chegadas até 34 ms depois do disparo são punidas.
- O que é dado e o que se constitui:
  - **dados:** posições, territórios, a regra de escolha do cubo e as constantes;
  - **constituídos:** quais Uints, ramos e pares existem, e onde.

**A11 · Regra de integração vigente — respondido.**
- O código soma todas as chegadas na janela, sem separar origem nem emissão.
- Isso coincide com a regra B registrada em `docs/innovation-tracking.md` §11 (15/11): "a mesma emissão soma, emissões diferentes da mesma Upro contam como distintas". Também coincide com a decisão de 09/11: "fontes distintas são Upros diferentes".
- Não há contradição com a regra vigente, mas há uma consequência: o achado 2.
- **Relógio e silêncio:** o motor processa o heap até 0,2 s depois do fim de cada apresentação. O que fica é processado na ordem certa na chamada seguinte, e nada se perde. No silêncio não há atividade espontânea; só as reservas se recuperam (fórmula fechada).
- Para conciliar com a consolidação de 13/11 é preciso uma decisão de Paulo.

**A12 · Simplificações e mecanismos diferidos — respondido (inventário).**
- Sem poda: a eliminação depois de 1.000 disparos sem participar só é contada.
- Sem Utad. Ustr sem comunicação entre si (rede glial na V0.20).
- Um ouvido só. Determinístico. Sem atividade endógena.
- Nervo sem trajeto: só comprimento de condução.
- Uint única por cubo, reutilizada se o cubo já estiver ocupado [A].
- Variantes: no máximo 8 [A]. Território: no máximo 32 membros.
- Parâmetros provisórios [A] do motor: janela de 0,3 ms, forma da janela, ganho de 0,0065, punição de 1/60.
- Cóclea e borda da V0.18 sem alteração.

## B — Entrada (P0b)

**B01 · Incidências por banda e sessão — respondido.**
- Total e taxa: Alciatore 210,1 M (1,14 M/s); Baiocchi 200,5 M (1,09); Kolodin 120,8 M (0,66); Coleman 158,6 M (0,86); Chaconne 365,0 M (1,98).
- As proporções das 64 bandas estão em `analise/dados/entrada-resumo.json`. Na Gymnopédie, o pico fica nas bandas 15–24 (~300–700 Hz).

**B02 · Por ponto transdutivo — respondido.**
- Pontos que nunca emitiram: Alciatore 3.065, Baiocchi 5.973, Kolodin 6.262, Coleman 5.011, Chaconne 3.866.
- Taxa mediana por ponto, na Alciatore: 35,6 Hz (máxima 179).
- Desigualdade entre pontos (Gini): 0,56–0,72 na Gymnopédie, 0,43 na Chaconne.

**B03 · Magnitudes — respondido.**
- Mediana de 0,21–0,27; 95% abaixo de 0,59–0,63.
- Fração acima de 1: menos de 0,01%.
- Com a força inicial do ramo (0,33), uma chegada típica vale ~0,08. Integrar (limiar 1,5) exige muitas chegadas somadas.

**B04 · Recrutamento por sensibilidade — respondido.**
- O limiar cresce com o índice do ponto (Spearman = 1).
- O quarto mais sensível de cada banda emite 36–57% das incidências; o menos sensível, 2,4–8,1%.
- A Chaconne recruta de forma mais distribuída entre os pontos.

**B05 · Taxas e intervalos — respondido.**
- Intervalo mediano no mesmo ponto: ~5,3 ms em todas as obras (perto da recuperação da reserva da V0.18). 28% dos intervalos ficam abaixo de 5 ms.
- Variação do total em janelas de 10 ms (coeficiente de variação): 0,45–0,64 na Gymnopédie, 0,27 na Chaconne.

**B06 · Correlação dentro da banda — parcial.**
- Amostra de 4 pontos por banda. Correlação mediana entre pontos da mesma banda: 0,04–0,06 a 1 ms; 0,16–0,26 a 10 ms.
- Não medi vias do mesmo estímulo além disso.

**B07 · Correlação entre bandas — parcial.**
- Bandas vizinhas, a 10 ms: mediana de 0,88–0,90. Bandas a 12 ou mais de distância: mediana de 0,15–0,22.
- O pico de defasagem entre vizinhas fica em zero a esta resolução.
- **Não mede atrasos submilissegundo:** requer outra análise.

**B08 · Saturação e discriminação — parcial.**
- Nenhum ponto passa de 183 Hz, contra o teto teórico de 212 Hz.
- Pontos acima de 50% do teto: 2,2–4,4 mil na Gymnopédie; 11,0 mil na Chaconne.
- A discriminação preservada e o confronto com a V0.18 não foram medidos aqui.

**B09 · Semelhança entre gravações — respondido.**
- Por ponto (cosseno): dentro da Gymnopédie, 0,93–0,99; Gymnopédie × Chaconne, 0,69–0,82.
- Por banda: 0,95–0,99 contra 0,76–0,87.
- Por tempo: não fiz (as obras têm andamentos diferentes).

**B10 · Confusões — respondido (descrição).**
- Todas as gravações foram calibradas pelo trecho mais forte = 85 dB SPL, mas os ganhos variam de 0,41 a 1,45 Pa por unidade.
- Instrumento, intérprete, tomada, sala e trecho (3:04) variam juntos. A Chaconne tem 1,7–3× mais incidências por segundo.
- Nenhuma diferença pode ser rotulada como "identidade musical".

## C — Desenvolvimento do nervo (P0b)

**C01 · Iniciadas e concluídas — respondido.**
- Upros que ficaram prontas até o fim de cada apresentação:
  - faixa 790: 8.971 → 11.246 → 11.511 → 12.057 → 15.130;
  - braços de 263: 13.362 → 13.962 → 14.008 → 14.363 → 16.235.
- 2.764 pontos nunca receberam incidência.

**C02 · Por banda e espaço — respondido.**
- Ficam prontas sobretudo as bandas 10–52 (mais de 80%). As bandas 0–1 e 62–63 nunca ficam prontas; nas bandas 4–8 e 55–60, menos de 50%.

**C03 · Tempo até pronta — respondido.** Mediana de 147 s na faixa 790 e de 59 s nos braços de 263 (a primeira, aos 19,4 s).

**C04 · Frequência e sensibilidade — respondido.**
- O tempo até pronta cresce com a banda (Spearman 0,59–0,63) e com o índice de sensibilidade (0,64).
- Fração pronta por quarto de sensibilidade: 90% / 85% / 80% / 44% (263).

**C05 · Incidências perdidas antes do núcleo — respondido.**
- Paradas no próprio ponto (a fibra ainda crescendo), na Alciatore: 116,9 M de 210,1 M (56%) na faixa 790; 46,9 M (22%) nos braços de 263.
- Na Chaconne: 5,5% e 1,2%.

**C06 · Pares possíveis ao longo do tempo — respondido.**
- Pares de chegadas que dividem território: 31.988 nas faixas, 33.794 na compacta.
- Com as duas Upros prontas, no fim de cada apresentação:
  - faixa 790: 12.626 → 21.770;
  - faixa 263: 18.949 → 23.397;
  - compacta: 20.189 → 24.486.
- Territórios com ao menos um par pronto também estão registrados.

**C07 · Custo, atraso e disponibilidade — parcial.**
- 790 × 263 mudam juntos o custo de crescimento (9.480 × 3.156 reacessos) e o atraso comum (52,7 × 17,5 ms). Os dados não separam os dois efeitos.
- **Requer nova execução:** um braço com custo de 263 e atraso de 790, ou o contrário.

## D — Constituição (P0b)

**D01 · Candidatas por apresentação e por minuto — respondido.**
- Por apresentação: 25.903 / 15.851 / 4.700 / 2.177 / 6.399 (faixa 790); 42.451 / 10.140 / 2.458 / 2.020 / 4.963 (faixa 263); 29.937 / 6.127 / 1.227 / 1.011 / 3.286 (compacta).
- Na compacta, por minuto: Alciatore 11.996 / 14.103 / 3.837; Chaconne 2.210 / 632 / 415. Também cai dentro da Chaconne.

**D02 · Uints que nunca dispararam — respondido.**
- 63% · 63% · 68% de todas.
- Na compacta, nunca dispararam 18.029 das 29.937 criadas na Alciatore e 2.887 das 3.286 criadas na Chaconne.
- Nada é removido. Da criação ao último disparo: mediana de 831 s (compacta).

**D03 · Ramos — respondido.**
- Candidatos / habilitados / percorridos / participantes:
  - faixa 790: 435.646 / 213.664 / 213.465 / 176.483;
  - faixa 263: 501.919 / 231.692 / 231.469 / 194.939;
  - compacta: 343.291 / 144.088 / 143.955 / 116.170.
- Variantes: 54% · 54% · 61% dos ramos.

**D04 · Da criação à habilitação — respondido.**
- Ramos-base, mediana: 0,9 / 1,4 / 2,0 s (na compacta, 95% em até 465 s). Variantes: mediana de 0,3 s (compacta).
- Criação do ramo-base = instante do par; da variante = primeiro passo registrado, que é gravado na criação.

**D05 · Da primeira constituição ao primeiro disparo — respondido.** Mediana de 36 / 35 / 38 s; mínimo de 0,1 s. Precisão: float32.

**D06 · Variantes — respondido.**
- Pares com variantes: 40.744 / 45.793 / 30.165. No teto de 8: 14.334 / 17.933 / 19.279.
- Faixa de diferenças: mediana de 8,1 / 8,4 / 9,0 cubos (ver o achado 3).
- Ramos-base compartilhados por mais de um par (na compacta): 9.831.

**D07 · Variantes que participam e que não participam — respondido.**
- Participam: base 27–28%; variantes 38–51%. Entre as variantes habilitadas, 92–95%.
- As variantes se ajustam à diferença de chegada: é a função delas.

**D08 · Reuso de Uint — respondido.**
- Uints com mais de um par: 28.348 / 33.097 / 15.490 (mediana de 1, máximo de 21).
- Diferença de contagem explicada em A08.

**D09 · Tipos de par — respondido.**
- Entrada–entrada / entrada–Uint / Uint–Uint:
  - faixa 790: 21.764 / 39.593 / 41.941;
  - faixa 263: 23.397 / 48.160 / 47.747;
  - compacta: 24.457 / 30.230 / 17.046.
- Na Chaconne, predominam os pares entrada–entrada: 4.667 de 11.712 (faixa 790); 2.856 de 9.914 (faixa 263); 2.728 de 4.950 (compacta).

**D10 · Por território e geração — respondido.**
- Geração máxima 6 / 6 / 5. A maioria é de geração 1–2: na compacta, 19.701 e 20.506; acima disso, 1.328, 45 e 8.
- Territórios com Uint: 3.941 / 4.288 / 5.228.

**D11 · Taxas por oportunidade — respondido.**
- Uints novas por par pronto disponível, por apresentação:
  - faixa 790: 2,05 / 0,99 / 0,29 / 0,13 / 0,29;
  - faixa 263: 2,24 / 0,51 / 0,12 / 0,10 / 0,21;
  - compacta: 1,48 / 0,29 / 0,06 / 0,05 / 0,13.
- As taxas por milhão de incidências, calculadas pela Clara, conferem.

**D12 · A cadeia, do fracasso à participação — parcial.**
- Contadores por apresentação: fracassos → coincidências → pares → passos → ramos habilitados → participações → disparos.
- **Não registrado:**
  - quais fracassos coincidiram com quais;
  - a contagem de coincidências por par ao longo do tempo (só a final);
  - a punição por ramo;
  - a composição de cada integração.

## E — Integração e plasticidade (P0b)

**E01 · Disparos de Uints antigas e novas — respondido.** Na Kolodin, as antigas fazem 99,5–99,9% dos disparos. Na Chaconne: 96,5% / 92,7% / 93,9%.

**E02 · Participação de ramos antigos e novos — respondido.** Passagens e participações por apresentação estão no json. Os números conferem com os da Clara (por exemplo, compacta: 15,70 / 11,04 / 133,50 milhões de passagens por ramos novos).

**E03 · Quem dispara — respondido.**
- Uints que disparam por apresentação, na compacta: 9.084 / 11.253 / 9.905 / 7.971 / 7.412.
- Mediana de 5–11 disparos por Uint ativa.

**E04 · Origens distintas por integração — indisponível.**
- Só há estimativa pelos anéis finais (achado 2).
- Requer registrar a composição de cada integração.

**E05 · Duplicação de emissão e ramo — parcial.**
- Pares origem→Uint com mais de um ramo: 49.896 / 53.852 / 31.139. Os redundantes são quase sempre todos percorridos e quase sempre participam juntos: um só participa em 115 / 106 / 27 casos.
- Janelas de uma só emissão: achado 2.

**E06 · Distribuição das forças — respondido.**
- Força máxima: 0,94 / 0,93 / 0,81. Nenhum ramo dispara uma Uint sozinho, porque o limiar é 1,5 e a magnitude é quase sempre menor que 1.
- Os ramos habilitados na Alciatore terminam mais fracos (mediana de 0,18 na compacta) que os novos (0,33). A punição acumula.

**E07 · Promoções — respondido.** Na compacta: 2,8 M / 4,0 M / 4,2 M / 2,7 M / 2,1 M participações por apresentação (ganho total de 13,9 a 27,3 mil).

**E08 · Punições — parcial.**
- Na compacta: 6,4 M / 8,4 M / 8,5 M / 5,5 M / 4,1 M por apresentação, mais punições que promoções.
- Por ramo: não registrado.

**E09 · Força dos ramos que nunca participaram — respondido.**
- 259.163 / 306.980 / 227.121 ramos; quase todos com a força inicial.
- Mesmo assim, 37.181 / 36.753 / 27.918 estavam habilitados e foram percorridos sem nunca participar.

**E10 · Força, atraso, participação e idade — respondido.**
- Correlação de Spearman entre a força final e as participações: −0,33 a −0,44. A punição domina nos ramos mais ativos.
- Participações × disparos da Uint de destino: 0,88–0,90.
- É a força final, não a força no momento de cada evento.

**E11 · Intervalos entre disparos — respondido.** Mínimo de 1,1 ms na compacta (0,5 ms de refratariedade + 0,6 ms); mediana de 6,3–6,4 ms. Resolução de 0,12 ms.

**E12 · Reserva, refratariedade e janelas — respondido (estatuto).**
- Aprovados [R 24/11]: limiar 1,5, disparo em 0,6 ms, refratariedade 0,5 ms, reserva da V0.18.
- Provisórios [A]: janela de 0,3 ms, forma da janela, ganho, punição, reuso de cubo, variantes e teto de 8.

**E13 · Concentração — respondido.**
- Gini dos disparos por apresentação: 0,65 → 0,80 (faixa 790); 0,69 → 0,80 (faixa 263); 0,71 → 0,84 (compacta).
- A atividade fica mais concentrada a cada apresentação. O 1% mais ativo faz 17–24% dos disparos (compacta).

## F — Topologia e temporotopologia (P1)

**F01 · Distribuição 3D e ocupação — respondido.**
- Profundidade mediana, contada a partir do plano de entrada: 2 / 2 / 12 cubos (máximo de 41 na compacta).
- Na Chaconne, as Uints da compacta nascem um pouco mais fundo: mediana de 15 cubos, contra 12.

**F02 · Profundidade espacial × funcional — respondido.** Spearman entre profundidade e geração: 0,20 / 0,23 / −0,02. Na compacta, a geração não acompanha a profundidade.

**F03 · Comprimentos e atrasos — respondido.** Na compacta: comprimento de 1–8 cubos (mediana 4); atraso de 0,07–0,61 ms; a razão entre a distância em linha reta e a contada em passos tem mediana de 1,21.

**F04 · Convergência — respondido.** Origens distintas por Uint: média de 1,5 / 1,5 / 1,4. Uints com 2 ou mais origens: 31.334 / 34.841 / 23.724.

**F05 · Divergência — respondido.** Ramos que saem de cada chegada: mediana de 5 (compacta). Chegadas sem ramo: 6.702 / 5.575 / 6.134.

**F06 · Ciclos estruturais — respondido.**
- Componentes fortemente conexos com mais de uma Uint: 349 / 406 / 163, com até 4 / 5 / 8 Uints.
- Uints em ciclo: 1.196 / 1.357 / 467. Nenhum autolaço.

**F07 · Os ciclos são percorridos? — respondido.**
- Ramos de ciclo percorridos: 2.781 de 2.785; 3.107 de 3.108; 759 de 768.
- Ramos de ciclo que participaram de integração: 2.291; 2.615; 702.
- Há recorrência funcional, mas sem medida do tempo dos laços.

**F08 · Profundidade alcançável — respondido.** Geração máxima de 6 / 6 / 5. A recorrência posterior não foi separada.

**F09 · Redundância — respondido.** Ver E05: a redundância topológica quase sempre também é funcional.

**F10 · Relações dentro e entre bandas — respondido.**
- Uints de uma banda só × de várias bandas: 51.218 × 3.812 (faixa 790); 57.745 × 4.287 (faixa 263); 5.773 × 35.815 (compacta).
- Disparos das de várias bandas: 0,5% / 0,4% / 32%.

**F11 · História — respondido.**
- Idade × disparos: Spearman 0,41–0,50.
- Na Chaconne, as Uints da Alciatore fazem 89–90% dos disparos.
- É sedimentação; não chamo de consolidação.

## G — Reuso, especificidade e generalização (P0b)

**G01–G03 · Vetores por sessão — respondido.** Guardados em `retro-*-interno.npz`.

**G04 · Coorte fixa de antes da Kolodin (cosseno) — respondido.**

| | Faixa 790 | Faixa 263 | Compacta 263 |
|---|---|---|---|
| Disparos por Uint: Kolodin × Coleman / Kolodin × Chaconne | 0,78 / 0,38 | 0,77 / 0,41 | 0,75 / 0,39 |
| Passagens por ramo: Kolodin × Coleman / Kolodin × Chaconne | 0,99 / 0,81 | 0,99 / 0,77 | 0,99 / 0,81 |

Jaccard e Jensen–Shannon no json.

**G05 · Semelhança temporal em janelas de 10 s — parcial.**
- Kolodin × Coleman na mesma posição: 0,34; em posições diferentes: 0,32–0,33. Não há especificidade temporal visível sem alinhar as gravações.
- Kolodin × Chaconne: 0,11.
- Requer alinhar pela partitura ou pelo áudio.

**G06 · Seletividade — parcial.**
- Uints ativas só na volta / só na Chaconne / nas duas:
  - faixa 790: 4.562 / 2.420 / 13.114;
  - faixa 263: 5.575 / 2.060 / 14.140;
  - compacta: 4.692 / 1.099 / 6.313.
- Sem correção pela oportunidade de entrada.

**G07 · Estruturas das duas obras — respondido.** Ramos percorridos nas duas: 130.181 de 141.220 percorridos na Chaconne (compacta). Não chamo isso de "genérico" sem um nulo de entrada (ver I02).

**G08 · Estruturas preferenciais — parcial.** As Uints exclusivas de uma obra cobrem mais bandas (compacta: média de 0,98–0,99 de extensão) que as das duas obras (0,71). Falta confrontar com a entrada ponto a ponto.

**G09 · (b) recalculada com todas as aferências — respondido (exploratório).** Praticamente igual à original. Ramos usados, comuns × exclusivos: 97,5 × 99,0 / 97,8 × 89,3 / 98,8 × 94,3.

**G10 · Agudos da Chaconne — respondido (exploratório).**
- Pela classificação simétrica, as bandas 53 e 54 (4,6–4,8 kHz) são exclusivas da Chaconne.
- Uints só dessas bandas nascem quase todas na Chaconne: 665 / 888 / 160 nela, contra 0–121 antes.

**G11 · Territórios virgens em detalhe — respondido.**

| Chaconne | Faixa 790 | Faixa 263 | Compacta 263 |
|---|---|---|---|
| Territórios virgens no início | 2.267 | 1.679 | 2.040 |
| Virgens ocupados | 656 | 415 | 529 |
| Uints novas em território virgem | 2.646 | 1.721 | 1.436 |
| Dessas, de pares entrada–entrada | 73% | 61% | 85% |

Na volta, os virgens ocupados foram 28–184 por gravação.

**G12 · Interno × entrada × nulos — parcial.** Ver I02. Nulos de ocupação e disponibilidade não foram feitos.

## H — Contrastes (P1)

**H01 · Faixa 790 × 263 — respondido.**
- Com 790 cubos, 56% das incidências da Alciatore param antes do núcleo (22% com 263), e a mediana até pronta é 147 s (59 s).
- A malha de 790 nasce mais tarde, sobretudo na Baiocchi (15.851 Uints novas), e P2a cai para 87%.

**H02 · Faixa × compacta 263 — respondido.**
- Pares possíveis da mesma banda: 98% na faixa, 23% na compacta.
- Uints de várias bandas: 7% × 86%; seus disparos: 0,4% × 32%.

**H03 · Densidade e saturação — respondido.** Territórios cheios: 576 na faixa 263, 0 na compacta. O bug do achado 1 só aparece nas faixas.

**H04 · Diversidade de origens — respondido.** Média de 1,49 (faixa 263) × 1,43 (compacta) origens por Uint. Nos dois, ~57% têm 2 ou mais origens.

**H05 · Relações derivadas — respondido.** Geração 3 ou mais: 6.431 (faixa 263) × 1.381 (compacta). A compacta tem menos profundidade derivada.

**H06 · Redundância, seletividade ou prejuízo — parcial.**
- A compacta tem 1/3 dos disparos da faixa 263 e uma separação entre obras pelos disparos parecida (0,39 × 0,41).
- Não dá para escolher entre as três hipóteses sem intervenção.

**H07 · Custo e memória — respondido.** 2,1 / 2,3 / 2,2 h de máquina; pico de ~4 GB para dois braços juntos.

## I — Explicações concorrentes (P0b)

**I01 · Reuso esperado pelo acúmulo — respondido (decomposição).**
- Cada incidência desce por todos os ramos habilitados do emissor. Por isso, a fração "antigos" das passagens é quase mecânica: depende só de quantos ramos novos habilitam e de quanto seus emissores emitem.
- Ramos habilitados na apresentação × antigos, na Kolodin: 4.855 × 124.564 (compacta). A previsão 1 mede sobretudo que quase não nasce ramo na volta.
- Isso não a invalida, mas restringe o que ela mostra.

**I02 · Reuso esperado pelas bandas compartilhadas — respondido.**
- Passagens por ramo, internas (cosseno): Kolodin × Coleman 0,98; Kolodin × Chaconne 0,76–0,80.
- Entrada por banda: 0,988 e 0,757.
- **A semelhança interna de passagens é a da entrada.** A dos disparos é menor que a da entrada (0,38–0,41 contra 0,76 entre obras). Ela é o candidato a "mais do que a entrada", e ainda requer nulo.

**I03 · Coincidência esperada pelas taxas — respondido (nulo simples).**
- Tempo até a primeira coincidência dos pares entre chegadas na Alciatore, descontada a condução: mediana de 11 / 12 / 40 ms.
- Com Poisson independente e as taxas médias: 144 / 276 / 218 ms.
- A entrada é fortemente correlacionada. Um nulo independente não serve para a transdução da V0.18, como a Clara já disse.

**I04 · Teto e medidas alternativas da (b) — respondido (exploratório).**
- Com o limiar de pelo menos 10 passagens: comuns × exclusivos = 87 × 93% / 87 × 78% / 96 × 87%. O sinal é o mesmo da medida pré-registrada.
- Passagens medianas por ramo: comuns 22–27 mil, exclusivos 0,2–1 mil. Isso reflete a carga de entrada.

**I05 · Ordem e maturação — parcial.**
- A Chaconne vem sempre por último, com a malha mais madura. Ordem e obra não se separam.
- **Requer nova execução** com a ordem trocada.

**I06 · Carga e intensidade — respondido.** As taxas por incidência calculadas pela Clara conferem. A Chaconne tem 1,7–3× mais entrada por segundo e recruta mais pontos (Gini 0,43 × 0,56–0,72).

**I07 · Organização dada pela geometria — respondido.**
- A geometria fixa os pares possíveis (98% × 23% da mesma banda) e a regra de pontuação fixa o cubo.
- O que se constitui é qual par coincide e quando. As relações entre bandas da compacta foram possibilitadas pela geometria, não descobertas.

**I08 · Contraexemplos representacionais — respondido (argumento).**
- Há malha, reuso e disparo:
  - com Uints que disparam a partir de uma só emissão (achado 2);
  - com passagens que só espelham a entrada (I02);
  - com 63–68% das Uints que nunca disparam.
- Nada disso especifica conteúdo.
- Falta o controle que mostraria a diferença: ruído com o mesmo espectro e o mesmo envelope deve formar malha e "reuso" parecidos. **Requer nova execução.**

## J — Consolidação (P1)

**J01 · Pré-registrado separado do exploratório — respondido.** O resultado pré-registrado está em `resultado-rodada-principal.md`; este documento e `analise/` são o exploratório.

**J02 · Negativos e discrepâncias — respondido.**
- (b) não confirmou na faixa 790.
- Bug de território cheio nas faixas.
- Diferença de 38–173 na contagem de reuso.
- Medida (b) com uma só banda exclusiva e perto do teto.
- Previsão 1 quase mecânica (I01).

**J03 · Dados indisponíveis — respondido.**
- Composição das integrações.
- Punição por ramo.
- Coincidências por par ao longo do tempo.
- Quais fracassos coincidiram.
- Tempos de disparo em float64.
- Variáveis de ambiente no npz.
- Versões das dependências na época.
- Licença da Coleman.

**J04 · Antecedentes — parcial.** Não li os textos da lista da Clara nesta etapa.

**J05 · Matriz de reivindicações — parcial (proposta).**
- **Sustentado:** constituição de malha local e histórica; reutilização de estruturas na volta; criação em territórios novos com obra nova (P2c).
- **Não sustentado:** especificidade da obra além da entrada; integração por fontes distintas (achado 2); representação.

**J06 · Pacote reprodutível — parcial.**
- Prontos: scripts, commits e hashes.
- Faltam: onde guardar os dados brutos (~1 GB, fora do Git), licença da Coleman e manifesto de ambiente.

**J07 · Parecer final e revisão humana — indisponível.** É de Paulo, da Clara e de revisores humanos.

**J08 · Lacuna discriminativa da próxima versão — parcial (proposta).** Três testes, em ordem de importância:
1. Especificidade dos disparos além da entrada, com controle de ruído de mesmo espectro e envelope.
2. Integração exigindo emissões distintas, ou medindo quantas integrações são de uma emissão só.
3. Correção do território cheio antes de qualquer nova rodada das faixas.
