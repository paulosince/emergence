# Literatura neurobiológica: janela de coincidência na plasticidade (17/12/2026)

**Contexto.** Decisão do responsável de 17/12/2026: as marcas de plasticidade são contagens regressivas inteiras de ticks. A rede de Ustr obtém a contagem das Upros, acompanha o decaimento e a entrega à Uint já atualizada, como se a Uint a recebesse diretamente das Upros. Assim, a única regra que resta é a **janela do "juntos"**. O responsável pediu que essa janela seja buscada pelo método: observar a neurobiologia antes de decidir.

## Fontes

| Fonte | Leitura | Janela medida |
|---|---|---|
| Bi e Poo (1998), *J Neurosci* 18: 10464. [PMC6793365](https://pmc.ncbi.nlm.nih.gov/articles/PMC6793365) | parcial (~45%: resumo, Métodos, Resultados, início da Discussão) | **Rato, cultura de hipocampo, temperatura ambiente.** Potenciação quando o disparo pós-sináptico ocorre até **20 ms depois** da entrada: +48,4 ± 9,9%, n=14. Depressão quando ocorre até **20 ms antes**: −18,0 ± 3,2%, n=12. "outside the 40 msec window, synaptic modification was essentially absent". Transição de ~5 ms em torno de 0. Depende de NMDAR. Potenciação sobretudo em sinapses fracas (<500 pA). Nenhuma mudança em alvos GABAérgicos. |
| Testa-Silva et al. (2010), *Front Synaptic Neurosci* 2: 12. [Link](https://www.frontiersin.org/articles/10.3389/fnsyn.2010.00012/full) | parcial | **Humano, hipocampo** (cirurgia de epilepsia, 20 a 66 anos). Potenciação de **−80 a +10 ms**; depressão de **−80 a −130 ms**. "the sign of plasticity does not sharply switch around 0-ms timing". n pequeno (1 a 4 por subgrupo). |
| Verhoog et al. (2013), *J Neurosci* 33: 17197. [PMC6618441](https://pmc.ncbi.nlm.nih.gov/articles/PMC6618441) | parcial | **Humano, neocórtex temporal** (31 pacientes, 18 a 65 anos). A potenciação se estende até **−100 ms** (disparo antes da entrada) e até +5 ms. Depressão acima de **+8 ms** (troca de sinal em ~+7 ms). Regras "reversed" em relação ao roedor juvenil. Depende de NMDAR; a inversão é atribuída a canais de Ca²⁺ tipo L dendríticos. |
| Butts, Kanold e Shatz (2007), *PLoS Biol* 5: e61. [Link](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.0050061) | parcial (Resultados até a Fig. 6) | **Rato, desenvolvimento, sinapses retina→tálamo**, em salvas de 1 s. Salvas sobrepostas: +21,3 ± 5,1% (n=7). Latências entre 0 e ±1.000 ms dão efeito intermediário. Salvas sem sobreposição: −5,9 ± 1,4% (n=13). É uma janela de **cerca de 1 s**, comparada pelos autores a ~10 ms no STDP. |
| Bittner et al. (2017), *Science* 357: 1033. [PDF](https://www.its.caltech.edu/~jkenny/nb250c/papers/Bittner-2017.pdf) | trechos do texto extraído do PDF (seção da Fig. 3) | **Camundongo in vivo, CA1 (BTSP).** Potenciação significativa até **~4 s** com a entrada antes do evento (τ = 1,31 ± 0,22 s, n=42) e **>2 s** com a entrada depois (τ = 0,69 ± 0,11 s, n=20). Janela assimétrica. Cinco pareamentos, às vezes um só. Os autores a descrevem como "notably different from Hebbian plasticity", porque é disparada por um sinal instrutivo (platô dendrítico). |
| Kleindienst et al. (2011), *Neuron* 72: 1012. PMID 22196336 | **resumo** (Europe PMC) e a descrição feita por Winnubst e Lohmann (2012); texto integral não acessível | **Rato, CA3 em cultura, desenvolvimento.** Sinapses próximas (**<16 µm**) eram mais frequentemente co-ativas. A co-atividade foi contada **dentro de um mesmo evento espontâneo de rede** ("burst"); a revisão não dá janela em ms. O agrupamento some com TTX (sem disparos) e com APV (sem NMDAR). |
| Winnubst e Lohmann (2012), revisão "Synaptic clustering during development and learning". [PMC3364493](https://pmc.ncbi.nlm.nih.gov/articles/PMC3364493) | corpo do texto integral (sem a lista de referências) | Relata Takahashi et al. (2012): espinhas a até **8 µm** eram mais co-ativas **dentro de 100 ms**. Propõe, sem números: sinapses sincronizadas com as vizinhas são fortalecidas e estabilizadas; as dessincronizadas "get eliminated". Relata Harvey e Svoboda (2007): após LTP numa espinha vizinha, a janela de STDP passa de 5 ms para 35 ms (efeito até 10 µm e 10 min). |
| Leighton et al. (2024), *eLife*. [PMC11239177](https://pmc.ncbi.nlm.nih.gov/articles/PMC11239177) | Resultados, Métodos e Discussão integrais (sem referências e pareceres) | **Camundongo in vivo, córtex visual, P8–13, antes da abertura dos olhos.** A unidade de "juntos" é a **salva de rede** ("barrage"; salvas separadas por ≥3 s), não uma janela em ms. Imagem a 5–15 Hz (quadro de ~67–200 ms). Vizinhança de **10 µm**. Co-atividade local dentro x fora dos domínios: 0,08 ± 0,02 x 0,02 ± 0,01 (P8–10). Sinapses sincronizadas com as vizinhas ficaram estáveis ou mais ativas; as fora de sincronia sofreram **depressão** (queda de frequência). Eliminação não foi medida. 354 sinapses, 11 animais. |

## Síntese

1. **Não existe uma janela neurobiológica única.** As janelas medidas vão de ~20 ms (roedor, cultura) a ~100 ms (humano, córtex), ~1 s (desenvolvimento) e alguns segundos (BTSP). Variam com espécie, região, idade, tipo celular, temperatura e mecanismo.
2. **Em humanos a janela é mais larga que no roedor**, e as regras de sinal podem ser invertidas (Verhoog). Os dados vêm de tecido cirúrgico e têm n pequeno.
3. **A janela não é um corte binário.** O efeito diminui gradualmente com a distância no tempo (exponencial em Bittner; transição em Bi e Poo).
4. **A janela é assimétrica: a ordem importa** (quem veio antes).
5. **Tudo isso mede mudança de força em sinapses já existentes, não aceite de uma ligação nova.** Não encontrei medida de janela de coincidência para **formação** de sinapse.
6. **Coincidência entre entradas (pré–pré) no desenvolvimento** é definida pela participação no **mesmo evento de rede**, não por uma janela fixa em ms (Kleindienst; Leighton). O único número em ms encontrado para esse tipo de coincidência é 100 ms (Takahashi, relatado na revisão de 2012). O desfecho medido para quem fica fora de sincronia é depressão (Leighton); eliminação é proposta, não medida.

## Pontos para decisão do responsável

- **Qual coincidência o aceite verifica.** Entre o disparo de origem e a atividade da Uint (pré–pós, como no STDP)? Ou entre as origens das Upros que convergem (pré–pré, como no agrupamento de entradas)? A referência neurobiológica muda conforme a resposta.
- **Qual escala tomar como referência funcional:** milissegundos (STDP), ~1 s (refinamento no desenvolvimento) ou segundos (BTSP).
- **Aceite binário contra efeito gradual.** A neurobiologia é gradual. Se o aceite for binário, a diferença deve ser declarada.
- **Ordem.** A janela pode ser simétrica ou assimétrica; a neurobiologia é assimétrica.
- **Restrição de implementação:** a janela, em ticks, não pode exceder a vida da marca (por exemplo, 20 ticks).


## Segunda rodada (18/12/2026): janelas por preparação, causas e formas

Pedido do responsável: tabela por região e tipo celular; dizer se há faixas, se a variação é gradual, se depende de tipo neuronal e do que depende.

**Fontes lidas nesta rodada**
- Feldman (2012), *Neuron* 75: 556, revisão. [PMC3431193](https://pmc.ncbi.nlm.nih.gov/articles/PMC3431193). Corpo integral do manuscrito do autor; as imagens das figuras não foram lidas, só as legendas.
- Froemke, Debanne e Bi (2010), *Front Synaptic Neurosci* 2: 19, revisão. [Link](https://www.frontiersin.org/articles/10.3389/fnsyn.2010.00019/full). Corpo integral.
- Markram, Gerstner e Sjöström (2012), [PMC3395004](https://pmc.ncbi.nlm.nih.gov/articles/PMC3395004). Lido inteiro, mas é só o editorial de uma coletânea e não traz números.

Os números abaixo vêm dessas revisões. Os artigos originais, salvo os da primeira rodada, **não foram lidos**.

### Tabela: janelas por preparação

Δt > 0: a entrada (pré) vem antes do disparo da célula (pós).

| Preparação | Espécie / condição | Janela | Forma | Fonte (via) |
|---|---|---|---|---|
| Hipocampo, cultura | rato | LTP 0 a +20 ms; LTD −20 a 0 ms; nada fora de 40 ms | Hebbiana | Bi e Poo 1998 (lido) |
| Hipocampo CA3, cultura organotípica | rato | exemplos: LTP em +15 ms, LTD em −70 ms | Hebbiana | Debanne 1998 (via Froemke) |
| Hipocampo, LTD com salva pós-sináptica | rato | LTD com pós antes de pré a <200 ms (1 disparo); 800 ms (4); 2.000 ms (10) | a janela de LTD cresce com o número de disparos | Debanne 1994 (via Froemke) |
| Neocórtex, regra canônica | rato | LTP 0 a +20 ms; LTD até −20 a −100 ms; transição de 1 a 5 ms | Hebbiana | Markram 1997; Celikel 2004 (via Feldman) |
| Neocórtex L5→L5 | rato | Hebbiana só a 10–20 Hz; >30 Hz dá LTP sem depender da ordem; <10 Hz só LTD | depende da frequência | Sjöström 2001 (via Feldman) |
| L5, sinapse proximal (<100 µm do soma) × distal (>500 µm) | rato | proximal: Hebbiana; distal: só LTD anti-Hebbiana | depende da posição no dendrito | Sjöström e Häusser 2006; Letzkus 2006 (via Feldman) |
| L2/3, sinapse distal | rato | menos STDP e janela de LTD mais larga | depende da posição | Froemke 2005 (via Feldman) |
| V1 L2/3, in vivo | rato anestesiado | LTP 0 a +20 ms; LTD −50 a 0 ms | Hebbiana | Meliza e Dan 2006 (via Feldman) |
| Córtex de barril L2/3, in vivo | rato | LTD −30 a 0 ms; em +20 ms, sem LTD e às vezes LTP | Hebbiana, LTP fraca | Jacob 2007 (via Feldman) |
| V1, in vivo | gato adulto | efeito com atraso <20 ms; nenhum com 42 ms | Hebbiana | Yao e Dan 2001 (via Feldman) |
| Tecto óptico, in vivo | girino (*Xenopus*) | LTP 0 a +20 ms; LTD −20 a 0 ms | Hebbiana | Zhang 1998 (via Feldman) |
| Corpo cogumelo KC→β-LN, in vivo | gafanhoto | LTP 0 a +20 ms; LTD −20 a 0 ms | Hebbiana | Cassenaer e Laurent 2007 (via Feldman) |
| Cerebelo, fibra paralela→Purkinje | rato | LTD máxima com a entrada **80 a 150 ms antes** do disparo | anti-Hebbiana | Wang 2000; Safo e Regehr 2008 (via Feldman) |
| Núcleo coclear dorsal | rato/camundongo | fusiforme: Hebbiana; *cartwheel* (inibitória): só LTD anti-Hebbiana | mesma entrada, regra oposta conforme o tipo de célula alvo | Tzounopoulos 2004 (via Feldman) |
| Estriado, neurônio espinhoso médio | rato | anti-Hebbiana bidirecional; com dopamina, Hebbiana | depende do tipo de célula e do modulador | Fino 2005; Pawlak e Kerr 2008; Shen 2008 (via Feldman) |
| Interneurônio rápido do neocórtex | rato | só LTD anti-Hebbiana | depende do tipo de célula | Lu 2007 (via Feldman) |
| Lobo eletrossensorial | peixe elétrico | anti-Hebbiana, "narrow"; mais larga em espécies sem descarga corolária precisa | anti-Hebbiana | Bell 1997; Harvey-Girard 2010 (via Feldman) |
| Retina→tálamo, desenvolvimento | rato | LTP com salvas a até ~500 ms a 1 s, **sem depender da ordem** | simétrica | Butts 2007 (lido; e via Froemke) |
| Hipocampo | **humano** | LTP −80 a +10 ms | não troca de sinal em 0 | Testa-Silva 2010 (lido) |
| Neocórtex temporal | **humano** | LTP até −100 ms; LTD acima de +8 ms | invertida em relação ao roedor | Verhoog 2013 (lido) |
| Córtex somatossensorial, EMT | **humano** (indireto) | aumento com ±5 ms; redução com estímulo 10–20 ms antes | "STDP-like" | Wolters 2005 (via Feldman) |
| Percepção de faces | **humano** (indireto) | efeito só com atraso <60 ms | "STDP-like" | McMahon e Leopold 2012 (via Feldman) |
| CA1, BTSP, in vivo | camundongo | entrada até ~4 s antes e >2 s depois do platô | assimétrica; não Hebbiana | Bittner 2017 (lido) |
| Corpo cogumelo + octopamina | gafanhoto | modulador até dezenas de segundos depois inverte o sinal | marca sináptica + 3º fator | Cassenaer e Laurent 2012 (via Feldman) |
| Coincidência entre entradas vizinhas | rato/camundongo, desenvolvimento | mesmo evento de rede; 100 ms (Takahashi) | pré–pré | ver primeira rodada |

### Por que as janelas diferem

1. **A janela é dada pelo detector de coincidência e pelo tempo que dura o rastro que ele lê.** "the window for LTP is set by the activation kinetics of NMDA receptors" (Froemke 2010). O NMDAR precisa de glutamato ligado e de despolarização que retire o Mg²⁺; o glutamato fica ligado por dezenas de ms, e por isso a janela de LTP é de ~20 ms. A LTD usa outros detectores: a via mGluR–PLC–endocanabinoide, NMDAR pré-sináptico e, nas sinapses anti-Hebbianas (Purkinje, peixe elétrico), o receptor de IP3. Por isso ela é "more variable across synapses" (Froemke 2010). Na BTSP o rastro dura segundos (Bittner); com moduladores, uma marca dura dezenas de segundos (Cassenaer e Laurent 2012; Feldman chama de "synaptic tag").
2. **Posição no dendrito.** O potencial de ação que volta pelo dendrito perde 50% em algumas centenas de µm e falha nos ramos mais distais (Feldman). Perto do soma a regra é Hebbiana; longe, só LTD ou janela mais larga.
3. **Tipo de célula alvo e de sinapse.** A mesma fibra pode ter regra oposta conforme a célula alvo (fusiforme × *cartwheel*). O estriado e os interneurônios rápidos têm regras próprias.
4. **Padrão de atividade.** Frequência (10–20 Hz Hebbiana; >30 Hz LTP sem ordem; <10 Hz só LTD), salvas (alargam a LTD de 200 para 2.000 ms), trincas de disparos (efeitos opostos em hipocampo e neocórtex), cooperação de 2 a 10 entradas vizinhas.
5. **Canais da célula.** Bloquear canais de K⁺ tipo A alarga a janela de LTD (Froemke 2005). No humano, a inversão é atribuída a canais de Ca²⁺ tipo L dendríticos (Verhoog).
6. **Neuromoduladores.** Dopamina, acetilcolina e noradrenalina liberam, bloqueiam ou invertem a regra, inclusive segundos depois do pareamento.
7. **Idade e espécie.** A LTD por NMDAR pré-sináptico é forte no jovem e diminui depois; no desenvolvimento a janela é de ~1 s; no humano é mais larga que no roedor.
8. **Força de partida da sinapse.** Sinapses fracas potenciam mais (Bi e Poo; Feldman).
9. Temperatura: nenhuma das duas revisões trata disso.

### Há faixas? É gradual?

- **Formas (Feldman):** quatro formas básicas: Hebbiana equilibrada, Hebbiana com mais LTD, anti-Hebbiana bidirecional, anti-Hebbiana só LTD. "Substantial variation exists within each form."
- **Escalas de tempo:** os números se agrupam em três ordens de grandeza, cada uma com um detector diferente: **dezenas de ms** (NMDAR e disparo isolado), **centenas de ms a ~2 s** (salvas, desenvolvimento) e **segundos a dezenas de segundos** (platô na BTSP, marca mais modulador). *Esse agrupamento é inferência do assistente a partir da tabela; nenhuma das revisões lidas o propõe assim.*
- **Dentro de uma janela, o efeito é gradual:** cai com a distância no tempo (ajuste exponencial, Froemke 2010, que adverte que "STDP is unlikely to be a true single exponential process"). A troca de sinal em torno de 0 é abrupta (1–5 ms).
- **Na sinapse individual pode ser tudo-ou-nada:** "expression of LTP or LTD might be all-or-none, possibly down to the level of single glutamate receptors"; a curva gradual pode vir da soma de muitas sinapses (Froemke 2010). Ponto aberto na literatura.

### Limite

Todas essas medidas são de **mudança de força** de sinapses que já existem. Nenhuma das revisões trata de formação de sinapse.

### As duas formas Hebbianas: tempos (18/12/2026)

Feldman (2012) dá uma janela comum para as duas formas: "LTP occurs when presynaptic spikes precede postsynaptic spikes by ~0 to 20 ms ... while LTD is induced when post leads pre by ~0 to 20–100 ms". O texto só as distingue assim: "Some synapses exhibit long LTD windows producing a net bias toward LTD". Não há número por forma, e a legenda da Fig. 2 não diz região nem idade dos exemplos. A imagem não foi lida.

| Forma | Potenciação (pré antes) | Depressão (pós antes) | Exemplo medido |
|---|---|---|---|
| Hebbiana equilibrada | 0 a +20 ms | 0 a −20 ms | Bi e Poo 1998 (lido): hipocampo de rato em cultura, temperatura ambiente. Também Zhang 1998 (girino) e Cassenaer e Laurent 2007 (gafanhoto), via Feldman. |
| Hebbiana com viés para depressão | 0 a +20 ms | 0 a −40 ms, até ~−100 ms em outras sinapses | Froemke e Dan 2002, *Nature* 416: 433 (**texto integral do PDF**): V1 L2/3 de rato com 2 a 5 semanas, 22–24 °C. Ajuste exponencial: potenciação A = 101%, τ = 14,8 ms; depressão A = −52%, τ = 33,8 ms. A janela de depressão dura ~2,3× a de potenciação. Sem mudança com GABA_A bloqueado. Outros exemplos, via revisões: Debanne 1998 (depressão em −70 ms) e Meliza e Dan 2006 in vivo (depressão de −50 a 0 ms). |

Observações:
- Feldman cita Froemke e Dan 2002 como exemplo das **duas** formas (Fig. 2A e 2B). A fronteira entre "equilibrada" e "com viés" não é nítida.
- A potenciação fica em ~20 ms nas duas formas. O que varia é a duração da depressão.
- Froemke e Dan mediram a 22–24 °C. Dizem que a dependência foi confirmada a ~36 °C, mas não mostram os dados.

## Terceira rodada (18/12/2026): regras nas primeiras sinapses depois da transdução

Pergunta do responsável: as malhas que vêm diretamente da transdução representacional usam só a regra Hebbiana? Ele desconfia que não.

### Fontes

| Fonte | Leitura | Achado |
|---|---|---|
| Fujino e Oertel (2003), *PNAS* 100: 265. [PMC140946](https://pmc.ncbi.nlm.nih.gov/articles/PMC140946) | ~57% (até o meio da Discussão) | **Núcleo coclear dorsal, camundongo P18–20, ~33 °C.** Nas sinapses do **nervo auditivo** (entrada primária): "Neither LTP (n = 12) nor LTD (n = 9) was observed". Nas fibras paralelas (entrada multimodal) da mesma célula fusiforme há LTP (138–141%) e LTD (74–75%); o mesmo vale nas células *cartwheel*. No mesmo neurônio, a estimulação de alta frequência no nervo auditivo não potenciou, e na camada molecular potenciou. Mecanismo nas fibras paralelas: liberação de Ca²⁺ dos estoques internos; NMDAR para a LTD nas *cartwheel*. |
| Zhao, Rubio e Tzounopoulos (2011), *Hear Res* 279: 67. [PMC3157579](https://pmc.ncbi.nlm.nih.gov/articles/PMC3157579) | corpo integral | **Nervo auditivo:** nenhuma plasticidade por endocanabinoide; nenhuma com protocolo de STDP (97 ± 8%, n = 5); nenhuma nem com modulador colinérgico. Explicação dos autores: "The lack of CB1R expression in the auditory nerve fibers ... determines the lack of endocannabinoid-mediated short- and long-term plasticities", o que garante entradas "non-plastic even under neuromodulatory influence". Frase geral dos autores: "Primary sensory inputs are usually not plastic, while modulatory inputs converging to the same principal neuron can be plastic." Parear fibra paralela com nervo auditivo potencia **a fibra paralela** (145 ± 13%, n = 5). |
| Itami et al. (2016), *J Neurosci* 36: 7039. [PMC4926245](https://pmc.ncbi.nlm.nih.gov/articles/PMC4926245) | corpo integral (figuras só pelas legendas) | **Tálamo → córtex de barril, camundongo, 27–30 °C.** Até ~P5: **só potenciação**, graduada pelo intervalo, nas duas ordens (−200 a +150 ms), dependente de NMDAR e PKA. Depois de P7–8: tálamo→L4 sem STDP nenhuma (n = 33); tálamo→L2/3 só depressão, nas duas ordens, dependente de CB1R. Os autores ligam o período de potenciação à formação de sinapses e o de depressão à retração dos axônios talâmicos ("matches closely", correlação; a causa não foi testada). Adultos não foram estudados. |
| Duménieu et al. (2021), *Cells* 10: 3162, revisão. [PMC8621502](https://pmc.ncbi.nlm.nih.gov/articles/PMC8621502) | ~25% literal; o resto só por resumo da ferramenta | **Retina → tálamo (dLGN).** Antes da abertura dos olhos, regra por **salvas** (Butts 2007): salvas coincidentes → LTP, salvas sem sobreposição → LTD leve. Refinamento de ~10 para 1 célula ganglionar por neurônio, sobretudo por eliminação. Também atuam mecanismos não Hebbianos: MHC-I (sem ele não há eliminação nem LTD), complemento C1q e micróglia (estes dois só pelo resumo). A homeostase pós-privação ocorre na entrada córtico-talâmica "but not on retino-thalamic inputs". |
| Butts, Kanold e Shatz (2007) | parcial (primeira rodada) | Janela de ~1 s, **sem depender da ordem**. |

### Síntese

1. **Nas primeiras sinapses depois da transdução, a regra não é só Hebbiana, e há uma ordem cronológica:**
   - **No desenvolvimento**, a regra é de coincidência sem ordem, com janela longa: salvas de ~1 s na retina→tálamo; −200 a +150 ms, só potenciação, no tálamo→córtex. Junto atuam competição, eliminação e sinais moleculares e gliais (MHC-I; C1q e micróglia, estes só pelo resumo).
   - **Depois**, a entrada primária **perde a plasticidade de longo prazo** ou nunca a teve: nervo auditivo sem LTP, LTD ou STDP; tálamo→L4 sem STDP após P8. Retina→tálamo não tem homeostase pós-privação.
2. **A plasticidade fica nas entradas que convergem sobre a mesma célula vindas de outros lugares** (fibras paralelas multimodais, córtico-talâmicas). Uma delas pode até ser potenciada **pela coincidência com a entrada primária**, que não muda.
3. **Mecanismo da invariância, no núcleo coclear:** o terminal do nervo auditivo não expressa o receptor CB1. Falta o detector, e por isso nem moduladores tornam a sinapse plástica.
4. **Limites:** são duas modalidades (audição e somatossensação, mais a visão subcortical pela revisão), todas em roedor, todas em fatia. A frase "Primary sensory inputs are usually not plastic" é uma generalização dos autores. Nada disso é medida em humanos. Na retina→tálamo adulta, a revisão relata mudança de dominância ocular após privação em camundongo; a entrada primária, portanto, não é totalmente fixa em todos os sistemas.

### Observação sobre a regra anti-Hebbiana (inferência do assistente, não testada)

Nos casos listados por Feldman (2012), a célula alvo da regra anti-Hebbiana é quase sempre **inibitória (GABAérgica)**: Purkinje, *cartwheel*, interneurônio rápido, neurônio espinhoso médio do estriado e a célula do lobo eletrossensorial, que é do tipo Purkinje. As exceções são as células estreladas espinhosas (excitatórias) e os dendritos distais de piramidais. Fujino e Oertel mostram a mesma fibra paralela fazendo sinapse numa célula excitatória (fusiforme) e numa inibitória (*cartwheel*), com mecanismos diferentes. Isso dá algum apoio à suspeita do responsável de que a regra anti-Hebbiana se ligue a malhas inibidoras. Nenhuma fonte lida afirma isso como regra.

### Leitura do responsável (18/12/2026)

"A estabilidade não vem disso. As malhas mais próximas das Utrd estão mais próximas da ancoragem do seu referente. E a plasticidade só ocorre na falha em convergir por um caminho pré-existente. Sendo assim, é absolutamente natural e esperado que, com o tempo, essas malhas se estabilizem muito mais que as demais."

Consequência: não se cria uma regra separada para as ligações vindas de Utrd. A estabilidade delas é efeito esperado da regra única.

Diferença a declarar: no nervo auditivo, a estabilidade é **imposta** pela falta do detector (sem CB1R). Na proposta, ela **emerge**. A sequência observada no tálamo→córtex (fase plástica na formação, depois sem STDP) é compatível com essa leitura: no começo quase tudo falha em convergir, depois o caminho existe. Essa compatibilidade é inferência do assistente e não foi testada.

## Quarta rodada (18/12/2026): janela de **formação** entre neurônios não ligados

Pergunta do responsável: "Quando não existe ligação entre dois neurônios, e eles disparam juntos... quanto tempo é juntos e quanto tempo não é mais?"

| Fonte | Leitura | O que mede | Tempo |
|---|---|---|---|
| Le Bé e Markram (2006), *PNAS* 103: 13214. [PMC1559779](https://pmc.ncbi.nlm.nih.gov/articles/PMC1559779) | corpo integral | **Ligações novas entre pares de piramidais L5 antes não ligados** (rato P12–14, 35 °C). Com glutamato aplicado a todo o grupo, a taxa de novas ligações em 12 h vai de 4 ± 1% para 16 ± 3%. Depende de disparos (TTX: 6 ± 2%) e de mGluR5 (MPEP: 7 ± 2%), não de NMDAR. As ligações novas nascem fracas (1,5 contra 2,4 mV); as fracas são as que somem. As novas seguem a regra de reciprocidade. | **Nenhuma janela.** Os autores dizem: "we do not yet know the precise activity patterns driving the switching on and off of connections". A escala é de horas (~1,2% de pares novos por hora). |
| Munz et al. (2014), *Science* 344: 904 | **só resumo** (Europe PMC; não aberto) | Axônio da retina estimulado em sincronia ou fora de sincronia com os vizinhos, girino in vivo. Fora de sincronia: perde a capacidade de ativar o alvo e cria muitos ramos novos. Em sincronia: menos ramos novos, mas **mais estáveis**. Depende de NMDAR e de liberação. | O intervalo que define sincronia **não foi obtido**. |
| Rahman et al. (2020), *PNAS* 117: 10636. [PMC7245132](https://pmc.ncbi.nlm.nih.gov/articles/PMC7245132) | integral | Mesmo modelo. A ativação de NMDAR suprime a adição de ramos; um sinal vindo dos vizinhos ("Stentian") aumenta a adição. Não nomeia a molécula. | Flashes de 10 ms a 0,5 Hz; não dá janela. |
| Hiramoto e Cline (2014), *PNAS* 111: E5105. [PMC4250144](https://pmc.ncbi.nlm.nih.gov/articles/PMC4250144) | ~40% literal | **Mudança estrutural** (deslocamento das pontas dos ramos do axônio) por estímulo sequencial dos dois olhos, girino, 2–4 dias. Depende de NMDAR. | **Eficaz com intervalos de 15 a 50 ms; 100 ms sem efeito significativo; 0 ms sem efeito.** É aprendizagem de sequência (direção), não aceite de par. |
| Lohmann e Bonhoeffer (2008), *Neuron* 59: 253 | só resumo e notícia | Contatos de filopódios com axônios: transientes locais de Ca²⁺ **independentes de glutamato** são mais frequentes nos contatos que se estabilizam. | Sem janela. |
| Kwon e Sabatini (2011) | parcial (primeira rodada) | Glutamato induz espinha nova em segundos (NMDAR, PKA). | Sem janela de coincidência. |
| Itami et al. (2016) | integral (terceira rodada) | Durante o período de formação tálamo→córtex: só potenciação, nas duas ordens. | −200 a +150 ms, mas mede força de sinapses já formadas. |

### Síntese

1. **Não encontrei medida direta** de quanto tempo dois neurônios não ligados podem estar separados no disparo e ainda formar ligação. Confiança média: busquei em várias frentes, mas três textos centrais não estão acessíveis (Munz 2014, Lohmann e Bonhoeffer 2008, Kleindienst 2011).
2. **A formação parece ter duas etapas no NB:** brotar ou contatar (exploratório; pode ser disparado por atividade global, como em Le Bé e Markram, ou independer de atividade, como em Nagappan-Chettiar 2023) e **estabilizar** (seleção pela sincronia, via NMDAR: Munz; Hiramoto). A coincidência temporal age na estabilização.
3. **O único número estrutural** com tempo variado é o de Hiramoto e Cline: eficaz de 15 a 50 ms; nada em 100 ms. Como depende de NMDAR, é compatível com a escala de dezenas de ms do detector Hebbiano. *Essa ligação é inferência do assistente.* E o desenho mede sequência, não par.
4. No desenvolvimento, o "juntos" entre entradas é o mesmo evento de rede (Kleindienst; Leighton), e a potenciação no período de formação vai de −200 a +150 ms (Itami).

## Quinta rodada (18/12/2026): textos integrais enviados pelo responsável

O responsável enviou os PDFs de três artigos. Os três foram lidos **por inteiro**. As linhas anteriores marcadas "só resumo" ou "não lido" para esses artigos ficam substituídas por esta seção.

| Fonte | O que mede | Tempo |
|---|---|---|
| Lohmann e Bonhoeffer (2008), *Neuron* 59: 253 | **Contato** de filopódio com axônio, CA3 em cultura organotípica, P0–2 + 2 dias, 35 °C. Mediana de vida do contato: 73 s; 15/39 somem no mesmo registro. Contatos com axônios GABAérgicos **nunca** se estabilizam. Transientes locais de Ca²⁺ começam "usually within 10–40 s" após o contato; são mais frequentes nos contatos que ficam. **Independem de glutamato**: com APV + NBQX, a estabilização ocorre igual. Os autores propõem moléculas de adesão (integrinas, NCAM, L1). A sinapse funcional leva "30–120 min, in some cases even days". | A seleção no contato acontece em **segundos a ~1 min** e **não depende de coincidência de atividade**. Os autores deixam em aberto se a atividade modula essa seleção. |
| Munz et al. (2014), *Science* 344: 904 | Axônio da retina (girino, in vivo). **"Synchronous"**: os dois olhos recebem flash de 10 ms (5 ms nas imagens) juntos, a cada 2 s. **"Asynchronous"**: os mesmos flashes, **1 s de defasagem**. Em 10 min fora de sincronia, a força cai (5/8 células abaixo de 20%); em sincronia, se mantém. Fora de sincronia, mais ramos novos em 20 min; em sincronia, menos ramos, porém **mais estáveis** (≥30 min). Exige liberação de transmissor e NMDAR (TeNT, MK-801). Os autores: o sinal estabilizador "must be very precisely spatially or temporally restricted". | Só duas condições: **0 s = juntos; 1 s = não juntos**. **Não há curva de janela.** |
| Kleindienst et al. (2011), *Neuron* 72: 1012 (capítulo 3 da tese de Winnubst, VU Amsterdam 2016, versão publicada) | **Coatividade entre entradas (pré–pré)** em dendritos de CA3 em desenvolvimento, cultura organotípica. Imagem a 10 Hz (resolução de 100 ms). Salvas espontâneas duram 367 ± 206 ms, com intervalo de ~3 s. "Coativo" = ativação simultânea **dentro de 100 ms**. Sinapses a <16 µm são mais coativas. Controle: com defasagem de **200–300 ms**, a relação com a distância **desaparece**: "the time window for correlation between neighbors was < 200 ms". O agrupamento exige disparos (TTX, dias) e NMDAR (APV, 3–4 dias). Sem disparos, sobem as coativações a 50–100 µm; os autores leem isso como estabilização das vizinhas coativas e perda das que são coativas a distâncias intermediárias. | **Juntos: ≤100 ms** (limite de resolução). **Não juntos: já em 200–300 ms.** |

### Síntese

1. **Duas etapas, com regras diferentes:**
   - **Contato**, segundos a 1 min: seleção por tipo de axônio, sem glutamato e sem coincidência de atividade (Lohmann e Bonhoeffer).
   - **Estabilização ou organização**, minutos a dias: exige sincronia, disparos e NMDAR (Munz; Kleindienst; Hiramoto).
2. **Janela da etapa de estabilização, pelas medidas disponíveis:**
   - juntos ≤100 ms (Kleindienst, pré–pré);
   - 15–50 ms eficaz e 100 ms sem efeito (Hiramoto e Cline, sequência);
   - 200–300 ms já não é juntos (Kleindienst);
   - 1 s não é juntos (Munz).
   
   O limite superior fica entre ~100 e ~200 ms. O limite fino abaixo de 100 ms não foi resolvido pela imagem de Kleindienst.
3. **Kleindienst é o caso mais próximo do nosso:** coincidência **entre entradas** (origens que disparam juntas), em desenvolvimento, com efeito estrutural dependente de NMDAR.
4. A compatibilidade com a escala do NMDAR (dezenas de ms) é inferência do assistente.
5. A primeira etapa (contato) dá peso à molécula, não ao tempo. Isso já está registrado como diferença declarada na decisão de 17/12 (sem identidade de tipo).
