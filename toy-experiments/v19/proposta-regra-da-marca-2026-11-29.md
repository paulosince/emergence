# V0.19 (extensão) — Proposta da regra de competição e punição ("a marca")

**29/11/2026, Claudia.** Proposta para decisão do responsável. **Nada aqui está decidido além do que está marcado [R].** Não foi implementado nem rodado.

Marcas usadas:
- **[R]** decidido pelo responsável ([decisões em construção](decisoes-em-construcao.md), 29/11);
- **[M]** medido na rodada principal;
- **[L]** literatura, com o nível de leitura;
- **[I]** inferência ou proposta nossa;
- **[C]** número a calibrar.

"Marca", "camada rápida" e "camada lenta" são descrições, não nomes de termos. O nome final, se houver, é do responsável.

---

## 1. O que a regra precisa fazer

**Decidido pelo responsável [R]:**
1. Chegou tarde (depois de um disparo para o qual não contribuiu): **é punida**.
2. Não contribuir é chegar cedo ou chegar tarde: "de certa forma, o mesmo caso".
3. Chegar cedo pode deixar uma marca que se acumula para punição (hipótese dele, a pesquisar). A marca tem **dois limiares**: o acúmulo moderado pune, o acúmulo forte fortalece. E **apaga-se com o tempo**.
4. A Upro que contribuiu e cuja emissão seguinte chega depois: "não dá pra dizer" agora. A emissão "está contando o tempo para uma próxima".
5. Na mesma emissão, a variante que chega depois do disparo perde e o ramo que entrou na janela ganha. Isso faz a **seleção das variantes pelo tempo**.
6. A poda fica fora do escopo, como em 24/11. Os números de 28/11 não serão aplicados.

**O que a regra atual faz e por que falha [M, rodada principal]:**
- Promove +0,0065 por participação (aditivo) e pune ×(1 − 1/60) cada chegada até 34 ms depois do disparo (multiplicativo).
- Resultado: ~1,9 punição por participação. Correlação de postos participações × perda = 0,98. Os mais usados terminam os mais fracos e não há vencedoras ([AC05](analises-adicionais-AC01-AC12-claudia-2026-11-29.md)).
- Pela literatura, esse tipo de regra (depressão proporcional à força e ganho constante) é estável e pouco competitiva (van Rossum, Bi e Turrigiano 2000 [L, resumo]).

---

## 2. O que o modelo neurobiológico oferece

| Ponto | O que diz | Fonte e leitura |
|---|---|---|
| A marca é o cálcio da célula-alvo | Aumento breve e grande → potenciação; aumento modesto e prolongado → depressão | Yang, Tang e Zucker 1999 [L, resumo] |
| Dois limiares | A força muda enquanto o cálcio está acima de θd (depressão) e de θp (potenciação); θd = 1 e θp = 1,3, fixos no ajuste | Graupner e Brunel 2012 [L, texto integral] |
| Apagamento | Decaimento do cálcio ajustado: 12 ms (culturas), 23 ms (córtex), 49 ms (hipocampo). Shouval e colegas usam 50 ms | idem; Shouval, Bear e Cooper 2002 [L, texto integral] |
| A mudança é lenta | Constante da força: 34 s, 346 s, 688 s. A depressão exige protocolos mais longos que a potenciação | Graupner e Brunel [L, texto integral] |
| Uma chegada sozinha | Abaixo de θd, não muda nada | idem |
| Ritmo | Poisson: nada em taxa baixa, depressão em intermediária, potenciação em alta. 900 pulsos: 1–3 Hz deprimem, 10 Hz nada, 50 Hz potenciam | idem; Dudek e Bear 1992 [L, resumo] |
| Chegada cedo | Previsão de uma segunda janela de depressão para chegada ~45–100 ms antes do disparo; os autores dizem que quase não foi testada além de 20 ms | Shouval, Bear e Cooper [L, texto integral] |
| Estabilidade | Dois limiares sozinhos: "provavelmente instável" sem um limiar que se desloque com a história | idem |
| Emissões seguidas da mesma fonte | A eficácia de uma espícula cai com a anterior do mesmo neurônio (τ ≈ 28–34 ms) | Froemke e Dan 2002 [L, trechos] |
| A sinapse do nosso nível (nervo → bushy) | Mudanças bidirecionais e compensatórias, em dias. Mais atividade: cai a liberação (τ ≈ 1 d) e depois crescem os sítios (7 d). Menos atividade: caem os sítios (2 d). Plasticidade dependente do tempo não estudada | Wong e Xu-Friedman 2022 [L, texto integral] |

**Divergência a declarar.** A camada rápida vem do hipocampo e do córtex. Na sinapse do nervo auditivo, o que se conhece é a camada lenta.

---

## 3. A proposta

### 3.1 Camada rápida: a marca de cada ramo [I]

Cada ramo habilitado *r* que chega numa Uint *u* tem uma marca *c_r*, que decai com constante τ_c. Ela recebe três contribuições:

| Evento | Contribuição à marca de *r* | Equivalência neurobiológica [I] |
|---|---|---|
| Uma chegada por *r* | + *A_ch* (abaixo de θd sozinha) | Cálcio de uma chegada sem disparo |
| Essa chegada **participou** da integração que disparou *u* | + *A_part* (leva a marca acima de θp) | A coincidência chegada × disparo que abre os receptores NMDA. No Sdom o motor sabe exatamente quem participou; não precisa ser estimado por tempo |
| *u* disparou | + *A_d* em **todos** os ramos que chegam em *u* | O potencial que volta pelo dendrito e alcança todas as sinapses |

**A força muda** enquanto a marca está acima dos limiares:
- acima de θd: perde, a uma taxa γd;
- acima de θp: ganha, a uma taxa γp, maior que γd.

O tempo acima de cada limiar tem fórmula fechada (o decaimento é exponencial). Por isso a regra é por evento, sem passo de tempo fixo.

### 3.2 O que ela faz com cada caso

| Caso | O que acontece | Coerência com [R] |
|---|---|---|
| Participou | *A_ch + A_part* passa de θp: ganha | — |
| Chegou tarde (*u* acabou de disparar e esta chegada não participou) | *A_d* decaindo + *A_ch* fica entre θd e θp: perde | 1 ✓ |
| Cedo e isolada | *A_ch* sozinha não passa de θd: nada | — |
| Cedo e repetida (a fonte chega muitas vezes sem que *u* dispare) | O acúmulo pode passar de θd: perde | 3 ✓ (a sua hipótese) |
| Emissão seguinte da Upro que contribuiu | Soma ao que restou da marca; o destino depende do que vem depois | 4 ✓ (sem regra especial) |
| Variante de atraso errado, mesma emissão | O ramo que entrou na janela ganha; a variante chega depois do disparo e perde | 5 ✓ |

**A competição aparece sem regra própria.** Num disparo, quem participou ganha, e quem chegou tarde para aquele disparo perde. Quem perde é sempre relativo a um disparo causado por outros.

### 3.3 Camada lenta: o contrapeso [I, a aprofundar]

Os dois limiares sozinhos tendem a ser instáveis (Shouval e colegas), e no nervo auditivo o modelo neurobiológico mostra justamente uma camada lenta compensatória. As duas formas candidatas:
- **(a) Na Upro, como no endbulb:** a amplitude que a Upro entrega se ajusta lentamente à sua própria atividade média. Mais atividade, menos entrega.
- **(b) Na Uint, como o limiar deslizante:** θp sobe quando a Uint dispara muito e desce quando dispara pouco.

**Problema de escala.** No modelo neurobiológico isso leva dias, e a rodada inteira dura ~20 minutos. Ou escalamos o tempo (decisão sua), ou a camada lenta fica estática nesta extensão.

### 3.4 O que sai e o que fica
- **Sai:** +0,0065 por participação, ×(1 − 1/60) por chegada tardia, e a janela fixa de 34 ms. Ela passa a ser consequência de τ_c e *A_d*.
- **Fica:** o limiar de 1,5 da Uint e a regra de integração (regra B, se decidida). As variantes continuam nascendo como hoje. O que muda é que a marca passa a selecioná-las.

---

## 4. O que fica para calibrar [C] e uma consequência a aceitar

**Números:** *A_ch*, *A_part*, *A_d*, τ_c, θd, θp, γd, γp, os limites da força (rígidos ou suaves) e, na camada lenta, a constante e o ponto de equilíbrio.

**O ritmo decide muito.** Com marca que se apaga em τ_c, uma fonte que chega em ritmo *f* empilha até *A_ch* / (1 − e^(−1/(f·τ_c))).

Exemplo ilustrativo (números não propostos), com τ_c = 23 ms e θd = 1:
- a 150 chegadas/s, a marca empilha ~3,9 × *A_ch*;
- então *A_ch* = 0,25 fica abaixo de θd, e a fonte nunca é punida por acúmulo;
- *A_ch* = 0,30 fica entre θd e θp, e a fonte é punida só por chegar muito;
- *A_ch* = 0,35 passa de θp, e a fonte se fortalece só por chegar muito. É o que o córtex faz e o que reintroduz o problema.

Como as nossas fontes variam muito de ritmo, **a punição por acúmulo vai depender do ritmo de cada fonte**. Isso precisa ser aceito ou contido (pela camada lenta, por exemplo).

**Limites suaves ou rígidos.**
- Os suaves (Graupner e Brunel), com o termo de dois estados, levam cada ramo a um de dois níveis.
- Os rígidos aditivos (Song, Miller e Abbott [L, resumo]) dão competição forte.
- Os dois produzem vencedoras e perdedoras, por caminhos diferentes.

---

## 5. Previsões que a extensão poderia pré-registrar [I]
1. **Seleção das variantes:** dentro de cada par, a força se concentra em poucas diferenças de atraso.
2. **Uso e força:** a correlação entre participações e força final passa a ser positiva (hoje a perda acompanha o uso com 0,98).
3. **Sem fortalecimento só por ritmo:** fontes de ritmo alto que não participam não ganham.
4. **Estabilidade:** a força média não deriva para os limites ao longo das sessões (se houver camada lenta).
5. **Registro novo**, necessário para testar tudo isso: ganhos e perdas por ramo, na ordem.

---

## 6. Decisões necessárias [R]
1. A forma da camada rápida (3.1): especialmente usar a **participação** como o sinal forte, em vez de estimá-la pelo tempo.
2. τ_c em escala absoluta (dezenas de ms, como no modelo neurobiológico e próxima da janela atual de 34 ms), ou outra.
3. Aceitar ou conter a dependência do ritmo (4).
4. Camada lenta: entra ou não nesta extensão; se entra, (a) ou (b), e com que escala de tempo.
5. Limites suaves ou rígidos.
6. Se a supressão entre emissões da mesma fonte (Froemke e Dan) entra ou fica de fora (caso 4 ainda em aberto).
