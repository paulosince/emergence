# V0.19 — Análises adicionais AC01–AC12 (Claudia)

**29/11/2026.** Pedido do responsável: "Temos 12 análises adicionais a fazer". Feitas em paralelo às da Clara ([AC01–AC12 da Clara](analises-complementares-AC01-AC12-2026-11-29.md)), para comparação.

**Como foi feito.** Tudo só de leitura, sobre os arquivos gravados pela rodada principal (código congelado `965cb88`):
- scripts novos e versionados: [`analise/ac.py`](analise/ac.py) (AC01–AC10) e [`analise/ac11.py`](analise/ac11.py) (AC11);
- a AC11 recalcula a entrada da Alciatore com a mesma borda e cóclea da rodada (como `entrada.py`), sem rodar o motor;
- resultados em `analise/dados/ac-<braço>.json` e `analise/dados/ac11.json` (fora do Git, como os anteriores).

Nenhuma rodada nova, nenhuma medida pré-registrada alterada, nada da V0.19 corrigido.

**Conferência cruzada.** Rodei também o extrator da Clara ([`analise/complementar_clara.py`](analise/complementar_clara.py), commit `88318ae`), depois de ler o código: só lê, não importa o motor e não escreve nos dados. Saída em `analise/dados/complementar-clara.json`.
- Onde medimos a mesma coisa, os números coincidem exatamente: AC03, AC04, AC09 e as contagens de exposição da AC02.
- As medidas pré-registradas recalculadas sem exclusão reproduzem `principal-medidas.json`. Essa é a validação do `ac.py`.

## Onde eu e a Clara chegamos a coisas diferentes

Na maior parte concordamos; os números que medimos as duas batem. As diferenças são de alcance:
1. **Falha territorial:** ela delimita um envelope; eu identifiquei os eventos pelo instante. O efeito real é pequeno (≈ 0,1% das passagens, nenhum disparo) e não muda nenhum veredito. Concordo que a compacta seja a referência principal, mas as faixas não ficam comprometidas para as medidas pré-registradas.
2. **Multibanda:** a diferença bruta dela (13 a 18 vezes) cai, com controles, a quase nada nas faixas (era rótulo) e a 3–5 vezes na compacta (persiste).
3. **Ciclos:** a vantagem de participação que ela vê na compacta é compatível com seleção. Eu acrescento que 95–98% dos ramos de ciclo vêm do reuso provisório e que não houve nenhum disparo no silêncio.
4. **Sedimentação:** ela vê na perda acumulada um caminho para investigar a sedimentação basal. Os dados mostram que, com a regra atual, os ramos mais usados terminam os mais fracos. A regra trabalha contra uma sedimentação por acúmulo de força.
5. **Territórios virgens:** concordamos sobre o proxy. Normalizando pela entrada efetiva, a Chaconne não expande mais que a volta por unidade de entrada.
6. **Primeira coincidência:** ela estava certa sobre o desconto da condução. O nulo deslocado mostra que a rapidez vem da entrada alinhada.
7. **Regra de integração:** concordo que voltar à regra de 13/11 seria um erro, e os dados reforçam: ela deixaria passar ≤ 0,4% das integrações.

**Ordem dos braços nas tabelas:** faixa 790 / faixa 263 / compacta 263.

**Confiança.** As contagens são exatas: vêm de arrays inteiros gravados pela rodada. Onde não forem, digo:
- "estimativa": reconstrução que depende de uma suposição declarada;
- "limite": intervalo, não valor.

---

## AC01 — Regra B de integração e a arquitetura vigente

**Atenção ao nome.** Existem duas "regras B", e elas não têm relação entre si:
- **Integração** (15/11): o que conta como contribuição distinta numa Uint.
- **Espacial** (pré-registro da rodada): a Uint candidata nasce na superfície de entrada ou mais para dentro.

Esta AC trata da regra de integração, como a da Clara. A espacial está implementada como pré-registrada: o motor recusa `lado·cx > lado·xfolha`, conferido no código.

**Textos, em ordem (o que li):**

| Data | Fonte | O que diz | Leitura |
|---|---|---|---|
| 09/11 | `docs/clear-implementation-audit-v0.1.md` | "Fontes distintas: Upros diferentes, mesmo que venham da mesma origem transdutiva" | direta |
| 13/11 | V0.15, `experiment-spec.md` §5.2 | D17: chegadas da mesma origem não se somam. D17a: a chegada nova substitui a anterior da mesma origem. Origem era a Utrd (erro corrigido na V0.17: origem = Upro, 15/11) | direta |
| 13/11 | documento "Consolidação das Unidades" citado pela Clara | ≥ 2 Upros, origens distintas, da mesma origem só a mais recente | **não li**: não está no repositório, no projeto nem no Drive. Uso o resumo da Clara |
| 15/11 | `pre-v17-ramos/pre-registro.md` e `results.md` | Regra B: soma ≥ limiar **e** ≥ 2 contribuições distintas. Distintas = emissões diferentes, mesmo que da mesma Upro. A mesma emissão por vários ramos soma, mas conta como uma. Passou S1–S6 | direta |
| 16/11 | errata do mesmo `results.md` | A chave passa a ser Upro + emissão | direta |
| 24/11 e 27/11 | `pacote-de-numeros.md` e `decisoes-em-construcao.md` | Limiar 1,5 em unidades de força. Chegada = força × magnitude | direta |

Não encontrei revogação explícita do mínimo de duas contribuições, como a Clara.

**Código vigente** (`sdom_c.py`): soma todas as chegadas vivas na janela (×1 até 0,3 ms, ×0,5 até 0,9 ms) e compara com 1,5. Não verifica quantas origens nem quantas emissões entraram na soma.

**Quanto isso pesa.** Janelas acima do limiar, recalculadas nos anéis finais (as últimas 64 chegadas de cada Uint, sem refratariedade). É uma estimativa, não o registro das integrações, que não existe:

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Janelas acima do limiar (código) | 8.573 | 10.376 | 1.067 |
| Passariam na regra B (≥ 2 chaves Upro+emissão) | 76,4% | 77,5% | 92,9% |
| Passariam em "≥ 2 Upros" (09/11) | 75,3% | 75,3% | 87,6% |
| Passariam em D17/D17a (só a última de cada origem, ≥ 2 origens) | **0,2%** | **0,35%** | **0,1%** |
| Uma só emissão (dispararia só por somar ramos) | 23,6% | 22,5% | 7,1% |
| Uma só Upro com várias emissões (B aceita, "≥ 2 Upros" não) | 1,0% | 2,2% | 5,2% |

**Leitura:**
- Com a força atual (0,33 por chegada), a regra D17/D17a quase não deixaria integrar nada. Seriam precisas ≥ 5 origens distintas em 0,9 ms.
- A regra B cortaria cerca de 1/4 das janelas nas faixas e 7% na compacta.
- A diferença entre B e "≥ 2 Upros" é pequena: são os casos de autocorrelação de uma mesma Upro.

**Decisão sua:**
1. Qual regra é a canônica.
2. Se o "chegada = força × magnitude" de 27/11 manteve ou não o mínimo de duas contribuições.

A decisão não muda os dados da V0.19. Nenhuma das medidas pré-registradas depende diretamente dessa regra. As contagens de integração e participação dependem.

**Comparação com a Clara:** mesmos textos e mesma conclusão (precedência pendente). Ela leu o documento de 13/11; eu não consegui. Eu acrescento a quantificação das quatro regras sobre os mesmos anéis.

---

## AC02 — Quem foi exposto às atribuições incorretas de origem (faixas)

**O defeito.** Uma Uint que não coube no registro do território (território cheio) fracassa. A procura pela sua posição falha e `k` fica 0. A Ustr então a trata como se fosse o membro 0 e credita pares (membro 0, outro membro) no instante do disparo dela.

Essas Uints nunca tiveram ramo, então o fracasso é no próprio instante do disparo. Isso permite **identificar** os eventos, e não só delimitar:
- uma criação de par, um passo de crescimento ou uma habilitação cujo instante é igual (em float32) ao de um disparo de uma Uint de fora, no mesmo território;
- **controle:** os pares do mesmo território que não envolvem o membro 0. O defeito não os alcança; o que casar ali é coincidência genuína de instantes.

| | 790 | 263 |
|---|---:|---:|
| Uints fora do registro; territórios afetados; disparos delas | 9.285; 497; 77.621 | 10.553; 567; 49.786 |
| Pares candidatos (com o membro 0, em território afetado) | 5.789 | 6.714 |
| Pares criados no instante de um disparo de fora: candidatos × controles | 14,4% × 1,07% | 13,3% × 0,93% |
| → pares nascidos da atribuição incorreta (estimativa: excesso sobre o controle) | ≈ 770 | ≈ 830 |
| Passos de crescimento no instante de um disparo de fora: candidatos × controles | 1,73% × 0,10% | 1,40% × 0,09% |
| Habilitações no instante de um disparo de fora: candidatos × controles | 0,46% × 0,10% | 0,56% × 0,08% |

- O nulo com o instante deslocado (±50–200 ms) dá 0,03–0,05%.
- O controle (~1%) é maior que o nulo porque há disparos genuinamente simultâneos.
- Os passos são uma amostra sem viés das coincidências (registrados a cada 12, enquanto o ramo não funciona). Logo, ≈ 1,6% / 1,3% das coincidências dos pares candidatos, antes da habilitação, vieram do defeito (estimativa).

**Alcance.** O fecho inclui as Uints criadas pelos pares expostos, as descendentes, e os ramos que saem e chegam nelas:

| | identificado 790 | identificado 263 | envelope 790 | envelope 263 |
|---|---:|---:|---:|---:|
| Pares; ramos (habilitados); Uints | 890; 2.287 (233); 297 | 927; 2.178 (174); 263 | 5.789; 83.592 (27.655); 10.290 | 6.714; 86.758 (28.398); 10.072 |
| Parte das passagens por apresentação | 0,10–0,16% | 0,08–0,13% | 11–19% | 11–19% |
| Parte das participações | ≤ 0,16% | ≤ 0,17% | 5–11% | 3–10% |
| Parte dos disparos | **0** | **0** | 4–12% | 2–10% |

As Uints nascidas do defeito **nunca dispararam**.

**Medidas pré-registradas sem eles.** Fração das passagens por ramos antigos em Baiocchi / Kolodin / Coleman / Chaconne; Previsão 2(b) comuns × exclusivos; Previsão 2(c) virgens Chaconne × volta:

| | completo | sem os identificados | sem o envelope inteiro |
|---|---|---|---|
| 790 | 93,2 / 98,3 / 99,1 / 87,1; 97,5×98,8; 41,4×5,4 | 93,3 / 98,3 / 99,1 / 87,1; 97,5×98,8; 41,8×5,5 | 92,7 / 98,3 / 99,1 / 85,7; 97,4×98,6; 45,2×6,2 |
| 263 | 97,6 / 98,5 / 99,3 / 94,6; 97,8×89,3; 34,7×2,7 | igual até 0,1; 97,8×89,2; 35,1×2,8 | 97,6 / 98,5 / 99,3 / 94,1; 97,7×86,2; 39,1×3,3 |

**Nenhum veredito pré-registrado muda**, nem retirando o envelope inteiro.

**Comparação com a Clara:** o envelope dela (2.769 + 3.020 = 5.789; 3.375 + 3.339 = 6.714) é exatamente o meu conjunto de candidatos. Ela não tinha os dados para identificar os eventos. A identificação por instante mostra que o efeito efetivo é pequeno e funcionalmente mudo.

---

## AC03 — Variantes que não habilitaram por causa do teto

**O teto não limita a criação.** A janela de 0,3 ms vale ±4,5 cubos. O arredondamento dá diferenças de −4 a 4; sem o zero, são exatamente **8** possíveis, igual a `MAXVAR`. Em todos os pares no teto, a faixa final permite exatamente 8. Variantes que deixaram de nascer pelo teto: 0.

**Mas o teto fecha a habilitação.** A criação e a habilitação das variantes estão no mesmo `if (not supr) and ... and p_nv < MAXVAR`. A supressão (um ramo-base do par participou) também fecha esse portão. Os dois são permanentes: `p_nv` e `r_part` só crescem.

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Variantes; habilitadas | 236.713; 131.455 | 272.539; 139.372 | 210.771; 84.514 |
| Não habilitadas | 105.258 | 133.167 | 126.257 |
| … com contagem suficiente (`p_cnt ≥ 12·L`) | **63.471** | **83.772** | **105.670** |
| … só pelo teto | 38.487 | 47.778 | 67.249 |
| … pelo teto e pela supressão | 13.602 | 22.234 | 32.207 |
| … só pela supressão | 11.382 | 13.760 | 6.214 |
| … com o portão aberto (verificação) | 0 | 0 | 0 |
| Excesso de contagem, mediana (só teto) | 2.351 | 424 | 4.208 |

**Leitura:**
- Todas as variantes bloqueadas com contagem suficiente têm o registro de crescimento chegando até a Uint. O passo é registrado fora do portão. No visualizador elas **chegam, mas nunca funcionam**.
- Na compacta, as bloqueadas pelo teto (99.456) são mais numerosas que todas as variantes que habilitaram (84.514).
- A regra aprovada fala em parar de **ganhar** candidatas, não em parar de habilitar as existentes. Decidir antes de mexer.

**Comparação com a Clara:** números idênticos aos do extrator dela.

---

## AC04 — Ramos-base × variantes com o mesmo denominador

| | base 790 | variante 790 | base 263 | variante 263 | base compacta | variante compacta |
|---|---:|---:|---:|---:|---:|---:|
| Participam / candidatos | 28,0% | 51,0% | 27,3% | 48,5% | 27,4% | 37,9% |
| Participam / habilitados | 67,7% | 91,9% | 67,9% | 94,9% | 61,0% | 94,5% |
| Participações / passagem | 0,39% | 0,34% | 0,45% | 0,40% | 0,13% | 0,17% |
| Mediana de passagens por s de som | 55 | 88 | 40 | 73 | 70 | 94 |

**No mesmo par e da mesma origem** (variante habilitada × seu ramo-base), participações por passagem:

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Pares com o base maior | 72.498 | 82.236 | 47.748 |
| Pares com a variante maior | 48.602 | 50.280 | 32.207 |
| Diferença mediana | 0 | 0 | 0 |

**Pela origem**, os ramos que saem de Uints participam 10 a 20 vezes mais por passagem que os que saem de chegadas (790: base 3,8% × 0,37%; variante 8,1% × 0,33%).

**Leitura:** por oportunidade, variante e base se equivalem. Na comparação pareada, o base até ganha mais vezes. O "domínio das variantes" é efeito de número e de seleção: só habilita variante o par que continuou coincidindo. Não é eficiência.

**Comparação com a Clara:** os envelopes dela (63,5–67,9 / 67,5–71,9 / 60,1–64,3%) contêm os valores exatos (67,7 / 67,9 / 61,0%). Mesma conclusão.

---

## AC05 — Força, idade, participação e punição por coortes

A força perdida por ramo é exata: **perda = 0,326 + 0,0065·participações − força final** (mesma fórmula da Clara). O **número** de punições por ramo não é recuperável, porque a punição é proporcional à força e a ordem não foi registrada. Só há limites, e eles são fracos:

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Punições registradas | 69,5 M | 92,1 M | 32,8 M |
| Limite inferior somado | 18,8 M | 22,3 M | 10,8 M |
| Ramos sem limite superior | 124.014 | 143.220 | 70.270 |

**Coortes por apresentação de habilitação** (força mediana, fração abaixo da força inicial):

| | 790 base | 790 variante | 263 base | 263 variante | compacta base | compacta variante |
|---|---|---|---|---|---|---|
| Alciatore | 0,195 (82%) | 0,151 (94%) | 0,208 (77%) | 0,153 (94%) | 0,224 (67%) | 0,161 (94%) |
| Baiocchi | 0,282 (61%) | 0,206 (85%) | 0,307 (55%) | 0,263 (75%) | 0,297 (58%) | 0,242 (85%) |
| Kolodin | 0,326 (43%) | 0,292 (64%) | 0,326 (41%) | 0,296 (63%) | 0,326 (42%) | 0,291 (72%) |
| Coleman | 0,326 (45%) | 0,290 (70%) | 0,326 (39%) | 0,298 (65%) | 0,326 (36%) | 0,294 (67%) |
| Chaconne | 0,326 (42%) | 0,296 (66%) | 0,326 (39%) | 0,274 (71%) | 0,326 (17%) | 0,323 (51%) |

Correlações de postos (Spearman) nos habilitados:

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Participações × perda | 0,98 | 0,98 | 0,98 |
| Idade × força | −0,42 | −0,41 | −0,33 |

**Leitura:**
- Com a regra atual, quem é usado é punido: o ramo que participa chega também nos 34 ms depois do disparo. **Os ramos mais usados terminam os mais fracos**, quase todos abaixo da força com que nasceram.
- Metade dos ramos-base das coortes tardias nunca foi promovida nem punida.
- Idade e uso não indicam sedimentação: não há poda nem decaimento, e a exposição é desigual.

**Comparação com a Clara:** mesma fórmula e mesmas ressalvas. Ela pediu perda por passagem: 790, por coorte, 2,4 / 4,3 / 2,3 / 1,7 / 0,7 × 10⁻⁵.

---

## AC06 — Ancestralidade, aferências atuais e integração funcional

Três classificações das bandas de cada Uint. As duas últimas por ponto fixo no grafo (inclui ciclos), contando até o fim da Coleman, para não usar a própria obra diferente:
- **constitutiva:** as bandas do par que a criou;
- **aferente:** as bandas alcançáveis pelos ramos habilitados que chegam nela;
- **funcional:** as bandas alcançáveis pelos ramos que já participaram.

Uints monobanda / multibanda / sem banda:

| | 790 | 263 | compacta |
|---|---|---|---|
| Constitutiva | 51.218 / 3.812 / 0 | 57.745 / 4.287 / 0 | 5.773 / 35.815 / 0 |
| Aferente | 25.270 / 2.042 / 27.718 | 30.059 / 2.287 / 29.686 | 2.866 / 18.276 / 20.446 |
| Funcional | 16.911 / 1.019 / 37.100 | 19.896 / 1.088 / 41.048 | 2.416 / 10.180 / 28.992 |

**Leitura:**
- Metade das Uints não tinha nenhum ramo habilitado chegando nela antes da Chaconne.
- Onde as classificações coexistem, as máscaras concordam muito nas faixas (Jaccard 0,97–0,98) e menos na compacta (0,84).
- Na compacta, 1.107 Uints monobanda por ancestralidade são multibanda pelo que de fato integram.
- A Previsão 2(b) refeita com a origem classificada de cada um dos três jeitos não muda: exclusivos 98,8→99,0% (790), 89,3→89,0–89,1% (263), 94,4→94,4% (compacta). O critério pré-registrado continua sendo o constitutivo.

**Comparação com a Clara:** mesma distinção. Os "alcançáveis multibanda" dela batem com os meus aferentes (2.042 / 2.287 / 18.276). O subgrafo participante dela é menor (588, …) porque usa só as participações da própria sessão; eu uso as acumuladas.

---

## AC07 — Uints monobanda × multibanda, com idade e oportunidade controladas

Comparação feita nas Uints vivas no início de cada apresentação, dentro do mesmo estrato:
- **grau:** ramos habilitados que chegam nela (1, 2, 3–4, 5–8, ≥ 9);
- **coorte:** criada na Alciatore ou depois.

Medida: disparos por segundo e disparos por passagem aferente.

Exemplo, Kolodin, coorte da Alciatore, grau ≥ 9, disparos/s mono × multi:

| Classificação | 790 | 263 | compacta |
|---|---|---|---|
| Constitutiva | 0,73 × 0,14 | 0,77 × 0,11 | 0,77 × 0,14 |
| Funcional | 0,73 × 0,67 | 0,77 × 0,56 | 0,88 × 0,22 |

O mesmo padrão aparece nas outras apresentações e nos graus 5–8. Na compacta p < 10⁻⁶⁰ (Mann–Whitney, por passagem). Nas coortes tardias o n é pequeno e há inversões (compacta, Kolodin, grau 5–8, criadas depois: multi 0,32 × mono 0,15; p = 0,12).

**Leitura:**
- **Nas faixas**, a desvantagem multibanda é sobretudo rótulo. As multibanda por ancestralidade quase nunca recebem entrada de várias bandas; pela classificação funcional, a diferença quase some.
- **Na compacta**, a desvantagem persiste com todos os controles. Uints que integram bandas vizinhas disparam 3 a 5 vezes menos que as de uma banda só, com o mesmo número de aferentes e a mesma coorte.
- **Hipótese (nossa, não testada):** chegadas da mesma banda são mais correlacionadas no tempo e coincidem mais.

**Comparação com a Clara:** ela via a diferença bruta (13 a 18 vezes) e pediu controles. Com eles, a diferença cai a ~1 nas faixas pela classificação funcional e a 3–5 vezes na compacta.

---

## AC08 — Componentes recorrentes

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Componentes (> 1 Uint) | 349 | 406 | 163 |
| Uints neles | 1.196 | 1.357 | 467 |
| Tamanhos | 2–4 | 2–5 | 2–8 |
| Ramos de ciclo vindos só de pares que **reusaram** uma Uint existente | 2.694 de 2.785 (97%) | 3.036 de 3.108 (98%) | 732 de 768 (95%) |
| Disparos de Uint nos 239 s de silêncio entre as apresentações | **0** | **0** | **0** |

**Constituição:**
- As Uints dos ciclos nascem quase todas na Alciatore: geração 1, de pares de chegadas, num só território, monobanda nas faixas.
- O ciclo fecha depois (Baiocchi a Chaconne), por ramos Uint→Uint de pares que **reusaram** a Uint que já estava no cubo (regra marcada como provisória).
- A recorrência, portanto, é subproduto do reuso.

**Utilização:**
- As Uints de ciclo disparam mais (na coorte da Alciatore, média 774 × 132 no 790). Elas são as mais ativas desde o começo; é seleção, não efeito do ciclo.
- Nos ramos de ciclo, as participações equivalem a 3% das passagens (51 mil para 1,6 M no 790).
- Nenhuma Uint disparou no silêncio: não há atividade autossustentada.

**Comparação com a Clara:** os retratos por sessão dela batem com os meus (4 → 349 componentes no 790). Eu acrescento a origem no reuso e o silêncio sem disparos.

---

## AC09 — Matrizes de semelhança (cosseno, 5 × 5 apresentações)

**Identidade mecânica, agora exata.** Para os ramos que saem de chegadas, as passagens numa apresentação são **exatamente** as incidências do ponto de origem (cosseno 1,000, razão 1,000, nos três braços). O extrator da Clara confirma com discrepância 0. As passagens são, portanto, a entrada repetida por ramo.

Média dos três pares de Gymnopédies (Baiocchi, Kolodin, Coleman) e média com a Chaconne:

| | Gym × Gym | Gym × Chaconne | razão |
|---|---:|---:|---:|
| Entrada por ponto | 0,976 | 0,741 | 0,76 |
| Passagens 790 / 263 / compacta | 0,971 / 0,970 / 0,974 | 0,787 / 0,787 / 0,830 | 0,81 / 0,81 / 0,85 |
| Passagens por ramos de origem Uint, 790 | 0,656 | 0,310 | 0,47 |
| Participações 790 / 263 / compacta | 0,738 / 0,731 / 0,727 | 0,351 / 0,358 / 0,382 | 0,48 / 0,49 / 0,53 |
| Disparos 790 / 263 / compacta | 0,745 / 0,738 / 0,725 | 0,360 / 0,368 / 0,384 | 0,48 / 0,50 / 0,53 |

- A Alciatore fica abaixo em tudo (0,48–0,62 com as outras Gymnopédies): é a sessão em que a estrutura nasce.
- Com a coorte fixa viva antes da Baiocchi (4 × 4), os valores são os mesmos.
- Spearman entre o triângulo da entrada e o dos disparos: 0,77 / 0,83 / 0,77. São só 10 valores; é descritivo.

**Leitura:**
- Disparos e participações separam as obras mais do que a entrada separa.
- Qualquer limiar aplicado a entradas parecidas também baixa o cosseno. Sem um nulo que aplique o mesmo tipo de não linearidade à entrada sem a estrutura, isso não pode ser atribuído à arquitetura.
- A semelhança entre gravações da mesma obra também cai (de 0,98 para 0,74). O contraste não é só entre obras.

**Comparação com a Clara:** mesmos números e mesma ressalva (ela pede o nulo discriminativo offline). Fica como proposta para você decidir.

---

## AC10 — Expansão em territórios virgens normalizada pelas Upros disponíveis

**Definições:**
- **incidências efetivas:** as do ponto na gravação, menos as que ainda faltavam para a fibra ficar pronta. Conferido: a contagem da fibra da rodada é reproduzida exatamente pela entrada recalculada;
- **disponível:** território virgem com ≥ 2 Upros prontas no fim da apresentação;
- entre parênteses, contando pelo território do **par** criador (pode diferir do da Uint).

| | Kolodin | Coleman | Chaconne |
|---|---:|---:|---:|
| **790:** virgens disponíveis | 103 | 77 | 703 |
| incidências efetivas em virgens | 0,50 M | 0,43 M | 43,8 M |
| Uints novas em virgem | 281 (66) | 91 (105) | 2.646 (3.444) |
| … por milhão de incidências em virgens | 560 (132) | 210 (242) | **60 (79)** |
| … por território virgem disponível | 2,7 | 1,2 | 3,8 |
| novas em ocupados por milhão de incidências em ocupados | 37 | 13 | 12 |
| **263:** por milhão em virgens | 457 (105) | 322 (562) | **76 (103)** |
| … por território disponível | 0,6 | 0,6 | 3,4 |
| **compacta:** por milhão em virgens | 151 (46) | 216 (236) | **66 (79)** |
| … por território disponível | 0,4 | 1,0 | 2,8 |

**Leitura:**
- A Chaconne põe 40 a 250 vezes mais entrada em territórios virgens que a volta.
- Por unidade dessa entrada, ela cria **menos** Uints que a volta. Por território disponível, cria mais.
- Como a Clara mostrou, 626 dos 656 territórios virgens ocupados na Chaconne (790) nem estavam disponíveis no início: as fibras ficaram prontas durante a própria Chaconne.
- A confirmação da Previsão 2(c) reflete **onde a entrada da Chaconne cai** (bandas que ainda não tinham sido usadas). Não reflete uma propensão maior a expandir por unidade de entrada.
- O veredito pré-registrado não muda; a interpretação fica limitada a isso.
- Na volta os números absolutos são pequenos (dezenas de Uints). As taxas dela são ruidosas.

**Comparação com a Clara:** concordamos que o proxy de disponibilidade é imperfeito. Eu acrescento a normalização pela entrada efetiva.

---

## AC11 — Tempo até a primeira coincidência e seus nulos

**A Clara tem razão sobre o meu número anterior.** Os 11 / 12 / 40 ms da I03 eram a espera **depois de descontar a condução** (TRS). O tempo bruto desde a fibra pronta tem mediana 64 / 30 / 58 ms, e nenhum par fica abaixo do limite causal (o extrator dela confirma). Faltava dizer isso com todas as letras.

**O que fiz agora.** Recalculei a entrada da Alciatore (mesma borda e cóclea, pedaços de 5 s) e **repeti fora do motor** a regra exata da coincidência para cada par de chegadas que divide território:
1. a TRP-ésima incidência ainda para no ponto; as seguintes chegam TRS depois;
2. sem ramo funcional, a chegada fracassa na hora;
3. com ramo, o fracasso é verificado em t + atraso máximo + 0,9 ms, mantendo o instante t. Suponho que não integrou;
4. a Ustr compara com o último fracasso do outro membro (|Δ| ≤ 0,3 ms).

**Validação.** O instante previsto do nascimento do par é **idêntico** ao gravado em 99,0% / 98,7% / 99,5% dos pares (12.504 de 12.624; 18.687 de 18.931; 19.664 de 19.770). Nos que diferem, o gravado vem depois (mediana +180 / +215 / +51 ms). É o esperado quando a chegada prevista integrou e, por isso, não fracassou.

**Espera e nulos.** A espera conta a partir da primeira chegada possível dos dois membros, num horizonte de 3 s.

| | 790 | 263 | compacta |
|---|---:|---:|---:|
| Pares (ambos prontos na Alciatore) | 12.626 | 18.949 | 20.189 |
| Espera gravada, mediana (p25–p75) | 1,4 ms (1,1–28) | 1,4 ms (1,0–25) | 30 ms (3,7–144) |
| Nulo: trem real do outro membro deslocado 3 s, mediana | 85 ms | 96 ms | 88 ms |
| Pares mais rápidos que o próprio nulo deslocado (esperado: 50%) | 80% (79% sem os censurados) | 84% (81%) | 68% (65%) |
| Nulo de Poisson com as taxas **locais**: fração com transformada < 0,1 (esperado: 10%) | 65% | 70% | 41% |

O nulo deslocado preserva a taxa e a autocorrelação de cada trem e remove só o alinhamento comum. Por isso é o nulo certo, como a Clara pediu.

**Leitura:**
- Os pares coincidem muito mais cedo do que dois trens independentes com a mesma estatística. Nas faixas, a mediana é ~1 ms: coincidem já nas primeiras chegadas.
- A causa é a **entrada**. Pontos do mesmo território, na mesma banda ou em bandas vizinhas, são movidos pelo mesmo som e chegam quase juntos.
- A compacta mistura bandas nos territórios; lá o efeito é menor (68% e mediana de 30 ms).
- Isso mostra que a Ustr detecta o acionamento comum, que é o que ela foi feita para detectar. **Não é evidência de seletividade da arquitetura.**
- A conclusão anterior ("bem mais rápido que Poisson") continua de pé quanto aos números, mas a interpretação muda: não sustenta uma seleção pelo sistema.

**Comparação com a Clara:** concordo com as três críticas dela (TRS, taxas médias, censura) e as resolvi com dados. A comparação de medianas com Poisson sai; entra o nulo deslocado.

---

## AC12 — Reivindicações admissíveis para a publicação

Consolida a tabela da Clara com o que as AC acima acrescentam. **Proposta para você decidir; nenhuma é decisão.**

| Reivindicação | Estado | Base e ressalva obrigatória |
|---|---|---|
| Uma dinâmica local constitui unidades e relações particulares a partir de um domínio vazio | **Admissível** como evidência inicial | Nos três braços. Condicionada às regras vigentes, inclusive a de integração pendente (AC01). Compacta sem a falha territorial |
| Constituição, habilitação, passagem e participação são coisas distintas | **Admissível** | Contagens diferentes em todos os níveis (AC04, AC06) |
| Os caminhos já formados são reutilizados na volta da obra | **Admissível, com ressalva** | Previsão 1 confirmada. Em boa parte mecânica: passagem = entrada da origem (AC09) |
| A integração transforma as diferenças da entrada | **Exploratória** | Disparos separam mais que a entrada (AC09). Falta o nulo de não linearidade |
| Diante de uma obra diferente, o domínio expande para territórios virgens | **Admissível, com ressalva forte** | Previsão 2(c) confirmada. É onde a entrada nova cai, não propensão por unidade de entrada (AC10) |
| Separação por banda comum × exclusiva | **Mista** | Confirma em dois braços, não no 790. Só uma banda exclusiva. Robusta à classificação (AC06) e à exposição (AC02) |
| Recorrência estrutural | **Admissível só como estrutura** | Existe, mas vem do reuso provisório e não sustenta atividade sem entrada (AC08) |
| Superioridade das variantes, da compacta ou das multibanda | **Não admissível** | Variantes equivalem por oportunidade (AC04). Multibanda dispara menos na compacta (AC07) |
| Sedimentação ou consolidação | **Não admissível** | A punição enfraquece justamente os mais usados (AC05). Não há poda nem decaimento |
| A coincidência dos pares seleciona relações temporais | **Não admissível** | Os pares coincidem cedo porque a entrada já chega alinhada (AC11, nulo deslocado) |
| Integração conforme a regra B | **Não admissível até decidir** | O código soma sem verificar distinção; 7–24% das janelas seriam de uma só emissão (AC01) |
| Robustez à falha territorial | **Admissível** | Nenhum veredito muda, mesmo sem o envelope inteiro (AC02) |
| Representação, conteúdo temporal, atividade endógena, consciência | **Não demonstrados** | Nada nesta rodada os testa |
| Novidade, necessidade e suficiência da arquitetura | **Não estabelecidas** | Exige controles e comparação com a literatura |

**Pendências que dependem de você** (nenhuma autoriza rodada nova):
1. A regra de integração canônica (AC01).
2. Se a habilitação de variantes já criadas deve continuar depois do teto e da supressão (AC03).
3. Se a regra provisória de reuso deve continuar, dado que dela vem a recorrência (AC08).
4. A correção da falha territorial numa versão nova (a V0.19 fica congelada).
5. Se quer o nulo de não linearidade da AC09 (offline, sem estímulo novo).
