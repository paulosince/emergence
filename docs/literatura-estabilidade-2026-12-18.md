# Regulação da estabilidade: antes do contato e na consolidação (18/12/2026)

Pedido do responsável: aplicar o método aos dois mecanismos que regulam a estabilidade, (A) a repetição do mesmo conjunto antes do contato (S-17, S-18 em [settings-fontes.md](settings-fontes.md)) e (B) a estabilidade em cascata já proposta no programa ([consolidação e decaimento](consolidation-decay-v0.1.md); [motor constitutivo, incremento 2](constitutive-engine-v0.md)). Depois, sugerir.

## A. Coatividade estabiliza estruturas nascentes

| Achado | Fonte | Leitura |
|---|---|---|
| Ativação sincronizada com os vizinhos: menos ramos novos, mais estáveis, com fração maior sobrevivendo ≥ 30 min; a queda na adição de ramos só fica significativa após ~40 min de estimulação sincronizada; depende de NMDAR | Munz et al. 2014, *Science* 344: 904 | integral |
| Um único estímulo indutor de LTP (30 pulsos de 1 ms a 0,5 Hz, desencadeamento de glutamato com despolarização) num espinho recém-nascido: sobrevivência a 70 min de 65% (sem estímulo, n = 54) para 95% (n = 21); a ~20 h, 85% maior que sem estímulo. Estímulo abaixo do limiar de LTP: sem efeito. Depende de NMDAR. Estímulo repetido: não testado | Hill e Zito 2013, *J Neurosci* 33: 678 ([PMC6704923](https://pmc.ncbi.nlm.nih.gov/articles/PMC6704923/)) | integral até o início da discussão |
| O ponto sináptico trava a regressão do ramo | Meyer e Smith 2006 | integral |

**Função abstraída:** coincidência suficiente numa estrutura nascente a torna estável (sobrevive), com limiar; não há dado sobre quanto cada coincidência adicional acrescenta. Essa estabilização precoce ocorreu em fatia, sem neuromodulador.

## B. Consolidação: estados discretos, cascata e portão

| Achado | Fonte | Leitura |
|---|---|---|
| Na sinapse individual, potenciação e depressão são eventos tudo-ou-nada, em menos de 1 min, entre dois extremos; a gradação na população vem da probabilidade. A transição ocorreu após 8 ± 7 pareamentos (1 a 26) para potenciação e 61 ± 42 para depressão | O'Connor, Wittenberg e Wang 2005, *PNAS* 102: 9679 ([PMC1172253](https://pmc.ncbi.nlm.nih.gov/articles/PMC1172253/)) | integral até a Fig. 5 |
| "once a synapse had undergone potentiation it was unable to exhibit further potentiation" (100 pareamentos a mais: −2 ± 4%); limiares diferentes entre sinapses | Petersen et al. 1998, *PNAS* 95: 4732 ([PMC22559](https://pmc.ncbi.nlm.nih.gov/articles/PMC22559/)) | integral até a discussão |
| Modelo em cascata: cada força (fraca, forte) tem n estados; a mudança de força no estado i ocorre com probabilidade qᵢ = xⁱ⁻¹, com x = 1/2; eventos do mesmo sinal empurram para estados mais profundos (mais resistentes) com probabilidade pᵢ = xⁱ/(1−x); a mudança de força recomeça no estado 1 do outro lado ("reset"). Um neuromodulador que aumente pᵢ levaria a memória de um só episódio a estados profundos; treino espaçado vence o concentrado se uma nova transição só for tentada depois de completada a anterior | Fusi, Drew e Abbott 2005, *Neuron* 45: 599 | integral (texto extraído do PDF) |
| Marcação e captura: um estímulo fraco deixa marca local que só vira forma duradoura se proteínas de plasticidade forem induzidas, o que depende de receptores D1/D5 (dopamina) e novidade; janela de minutos a horas | Wang, Redondo e Morris 2010, *PNAS*; Moncada e Viola 2007; revisões ([PMC3150922](https://pmc.ncbi.nlm.nih.gov/articles/PMC3150922)) | resumos e trechos |

**Função abstraída:** estados discretos; subir exige eventos repetidos e, para os níveis profundos, portão modulador; cada nível mais profundo é mais difícil de alcançar e mais resistente; um nível já alcançado não sobe com mais do mesmo evento sem o portão.

## Sugestões do assistente (para decisão do responsável)

1. **Antes do contato (A):** a repetição do mesmo conjunto pode levar o ramo do nível 0 (provisório) ao nível 1, sem portão modulador, como a estabilização precoce de Hill e Zito e de Munz. Níveis acima de 1 só pela cascata, com portão, depois do aceite. Quantas repetições levam ao nível 1: **em aberto**. O NB dá duas leituras que dependem do que conta como "um episódio" no modelo: um episódio supralimiar basta (Hill e Zito: um protocolo de 30 pulsos), ou cerca de 8 pareamentos (O'Connor: média).
2. **Cascata (B), versão inteira e determinística:** em vez de sorteio com probabilidade (1/2)ⁱ⁻¹, contar eventos: subir do nível i exige 2ⁱ⁻¹ reativações com portão aberto (o mesmo número médio do modelo de Fusi). O decaimento já proposto no programa, constante de 10 min × 4ⁿⁱᵛᵉˡ, também é potência de 2 (4 = 2²). Tudo em inteiros, por deslocamento de bits. **Perda declarada:** a variabilidade entre sinapses (no NB, de 1 a 26 pareamentos) some.
3. **Espaçamento (Fusi):** uma nova subida só pode ser tentada depois de completada a anterior. Duração da transição: em aberto.

## C. Achado: as três classes de consolidação já decididas (18/12, depois da pergunta do Paulo)

Fonte: ramo `clara/v20-base-auditavel`, arquivos `toy-experiments/v19/decisoes-rodada-final-podas.md` (decisões de 02/12),
`docs/regras-cientificas-e-continuidade-2026-11-11.md` (item Consolidação), `research/ARQUITETURA-UNIDADES.md` e o motor
`toy-experiments/v20/simulacao/pcrt.py` (linhas 222–258). Lidos os trechos citados, não os arquivos inteiros.

- Consolidação = confiança × estabilidade; três classes: **efêmera** (abaixo de 0,25), **estável** (de 0,25 a 0,6) e **consolidada** (0,6 ou mais) [R 11/11; R 02/12].
- Estabilidade nasce em 0,1 quando o ramo passa a funcionar; ramo crescendo não decai [R 02/12].
- Sobe por recorrência espaçada: mais 0,3 × (1 − estabilidade) por apresentação em que o ramo participou; várias participações na mesma apresentação contam uma [A aprovado; "sem número na literatura"].
- Decai só para quem não participou, por intervalo (no V0.19, 1 intervalo = 1 dia): efêmera 0,1/3 (some em 3 intervalos), estável 0,027, consolidada 0,005; passagem não linear entre as classes (logística de largura 0,02) [A aprovado; R].
- A classe também muda a plasticidade (fator 0,92 · 0,6 · 0,28).
- Confiança = participações ÷ disparos da Uint-alvo desde que o ramo funciona (0,5 antes do primeiro disparo); só define a classe, não poda [R 02/12, revê a definição anterior].
- Poda: uma porta só, a estabilidade chegar a zero [R 02/12].
- Base no modelo neurobiológico citada lá (resumos): Holtmaat 2005; Matsuzaki 2004; Bourne e Harris 2007; de Vivo 2017.

Consequência: as sugestões 1–3 da seção anterior (cascata 1, 2, 4 passagens; decaimento 10 min × 4^nível) ficam suspensas,
porque há regra decidida. Pontos que precisam de decisão do responsável ao trazer essa regra para o núcleo em Rust:
a unidade de "apresentação" e de "intervalo" no tempo em ticks; o conflito com S-18 (estabilidade acumulada antes do contato
vs "ramo crescendo não tem estabilidade"); números com vírgula e exponencial (logística) no núcleo inteiro.

## D. Subir e descer usam a mesma curva em cada região? (pesquisa de 18/12) — FORA DO ESCOPO

**Correção do Paulo (18/12):** "Isso não é sobre neurogênese e sinaptogênese. É sobre o reforço das ligações, uma vez que elas já tenham sido formadas." Esta seção mede tamanho e formação de espinhas; não serve para a decisão. Mantida só como registro. A pesquisa no escopo certo está na seção E.

Pergunta do Paulo: reforço e decaimento seguem a mesma curva nas três classes? Suspeita: na estável, não.
Ressalva de equivalência (inferência nossa, não da literatura): a literatura mede **tamanho** de espinha ou de sinapse;
tratar tamanho como estabilidade é a mesma aproximação já usada na base das classes de 02/12 (Holtmaat, Matsuzaki,
Bourne e Harris). Não é equivalência demonstrada.

Leituras (nível de leitura entre parênteses):
- Matsuzaki, Honkura, Ellis-Davies e Kasai 2004, *Nature* 429:761, PMC4158816 (resultados e discussão integrais; métodos parciais).
  Pequenas (< 0,1 µm³): aumento duradouro (> 50%, ≥ 100 min) em 55%; grandes: 5%. Aumento transitório igual nos dois tamanhos.
  "large spines are resistant to LTP"; grandes como "physical traces of long-term memory" (interpretação dos autores).
- Oh, Hill e Zito 2013, *PNAS* 110:E305, PMC3557099 (resultados integrais, discussão quase toda). Estímulo de baixa frequência
  encolhe espinhas de forma duradoura (> 60 min), raramente elimina. Todas precisam do receptor NMDA; **as grandes precisam
  também de mGluR do grupo I e de receptor de IP3**; as pequenas não. Sem porcentagens por tamanho no texto. Encolhimento
  revertido por estímulo de alta frequência.
- de Vivo et al. 2017, *Science* 355:507, PMC5313037 (manuscrito do autor; resultados e discussão integrais; métodos e suplemento não).
  Interface axônio–espinha ~18% menor após sono, proporcional ao tamanho na maioria; sinapses pequenas −12%; **as 20% maiores
  não encolheram** (+0,7% e +2,0%, não significativo); só espinhas com endossomos encolheram (−21 a −25%). Autores: ~80% "mais
  fracas, mais plásticas" e uma fração "mais fortes, mais estáveis"; não sabem se e quando uma passa para a outra.
- Loewenstein, Kuras e Rumpel 2011, *J. Neurosci.* 31:9481, PMC6623170 (integral, sem suplemento). Córtex auditivo in vivo,
  579 espinhas que sobreviveram ao período (só sobreviventes). Mudanças "approximately proportional to the size"; **as pequenas
  tendem a crescer e as grandes a encolher, em direção a um tamanho médio**. Duas escalas de tempo: 2,87 dias e 212 dias.
  O texto não separa ritmo de crescimento e de encolhimento.
- Statman, Kaufman, Minerbi, Ziv e Brenner 2014, *PLoS Comput. Biol.* (primeiro terço integral; o resto só por resumo).
  Cultura: "large synapses tend to grow smaller on average, whereas small synapses tend to grow larger"; processo multiplicativo
  mais aditivo. Valores para sinapses novas e estabelecidas vistos só no resumo, não conferidos.
- Yasumatsu et al. 2008: bloqueado (403), nada lido.
- Já registrados: Holtmaat 2005 (resumo): finas somem em dias, grossas duram meses; Hill e Zito 2013: um episódio leva a
  sobrevivência de espinha nova de 65% para 95%.

O que o modelo neurobiológico sugere por classe (inferência nossa a partir das leituras; confiança entre parênteses):
- Efêmera: reforço forte e duradouro com um episódio; decaimento rápido; enfraquecimento só com receptor NMDA. Subir e descer
  rápidos (média).
- Consolidada: reforço quase nulo; decaimento passivo no sono quase nulo; **mas enfraquecimento por atividade existe, por uma
  porta adicional** (mGluR e IP3). Não é "nada muda": é "o tempo não muda; um sinal específico muda" (média).
- Estável: não achei estudo que isole o tamanho médio. A evidência indireta é a **volta ao meio**: abaixo do meio a tendência é
  subir, acima é descer (Loewenstein 2011; Statman 2014). Medida em flutuação espontânea de sobreviventes, não em reforço por
  atividade (baixa a média).
- Conflito a declarar: Loewenstein mede mudança absoluta proporcional ao tamanho (grandes oscilam mais em valor absoluto),
  enquanto Matsuzaki e de Vivo mostram grandes resistentes a reforço e ao encolhimento do sono. São medidas diferentes
  (flutuação espontânea vs. resposta a estímulo ou sono); não reconciliado.

## E. Reforço e enfraquecimento de ligações já formadas, por fase (pesquisa de 18/12, escopo corrigido)

Correspondência usada (inferência nossa, confiança média; o programa não a decidiu): efêmera ≈ potenciação de fase inicial
(sem síntese de proteína); estável ≈ potenciação tardia que ainda decai; consolidada ≈ potenciação estável (meses).
A classificação LTP1/LTP2/LTP3 (Abraham e Otani 1991; Abraham 2003) seria a fonte direta, mas não foi lida: só o resumo de
Abraham 2003 ("can either be decremental, lasting from hours to weeks, or stable, lasting months or longer"; "the maintenance
of LTP is also governed by activity patterns post-induction").

Leituras:
- O'Connor, Wittenberg e Wang 2005, *PNAS*, PMC1172253 (~62% verbatim). Sinapse única, ingênua: potenciação após 8 ± 7
  pareamentos (1–26); depressão após 61 ± 42 (16–112). Degrau igual nos dois sentidos (6,1 vs 6,2 pA). Depois de potenciar,
  deprimir funcionou em 7 de 10 células (ingênua: 1 de 7); depois de deprimir, potenciar funcionou em 12 de 12. Observação
  só até 21 min.
- Stäubli e Scafidi 1999, *J. Neurosci.* 19:8712, PMC6783049 (~60% verbatim). Rato acordado, CA1: estímulo teta de 1 min
  apaga a potenciação "permanently" se dado 30 s ou 15 min depois; a 30 min "no longer had any impact". Reversão "all-or-none".
  Janela de vulnerabilidade "<30 min" (in vivo); em fatia, 1–2 min (citado).
- Abraham, Logan, Greenwood e Dragunow 2002, *J. Neurosci.* 22:9626, PMC6758050 (integral). Giro denteado, in vivo, meses.
  Constante de decaimento cresce com a quantidade de indução: 5 trens 0,7 dia; 20 trens 1,0 dia; 4 × 5 trens espaçados
  3,3 dias nos que decaíram; 50 trens 32 dias nos que decaíram. Fração estável (≥ 42 dias): 0/6, 1/6, 3/6 (espaçado, mesmo
  total de 20 trens), 8/12. Um animal: 369 dias, constante 127 dias. Ambiente enriquecido iniciado 14 dias depois reverteu
  a potenciação gradualmente; iniciado ~90 dias depois não mudou (16 ± 6% → 20 ± 7%, n = 6): "resistant to reversal by
  enrichment by 3 months". Experiência nova reverte em 1 h mas não em 24 h em CA1 (citado de Xu 1998 e Manahan-Vaughan 1999, não lidos).
- Hardt, Nader e Wang 2014, *Phil. Trans. R. Soc. B* 369:20130141, PMC3843873 (revisão; ~63% verbatim). Fase inicial decai
  em uma a poucas horas, por redução homeostática; tardia, de semanas a 1 ano, com ritmo dado por parâmetros metaplásticos;
  as duas exigem retirada ativa de receptores AMPA com GluA2. Antagonista do receptor NMDA (CPP) "prevented LTP decay"
  começando 1 h ou 2 dias depois (Villarreal 2002, citado; original não lido). Hipótese: decaimento predominante no sono.
- Não lidos (bloqueio): Park 2019 (*Mol. Brain*, login); Abraham 2003 (PDF não entregue); Villarreal 2002 (desafio de navegador).

O que isso sugere por classe (inferência nossa):
- Efêmera: sobe fácil (poucos pareamentos); desce fácil por atividade contrária, em degrau, dentro de uma janela curta;
  decai sozinha em horas. Subir e descer rápidos (média).
- Estável: não simétrica. Subir depende de quantidade e espaçamento (o espaçado consolida mais com o mesmo total).
  Descer acontece por tempo (dias a semanas) e também por experiência nova que interfere. O ritmo de decaimento não é fixo
  dentro da faixa: quanto mais reforço, mais lento (0,7 → 32 dias). Contra a ideia de reta única (média).
- Consolidada: a experiência nova já não reverte; decaimento muito lento ou nenhum (média-baixa: poucos animais).
- Transversal: no modelo neurobiológico o decaimento é ativo (retirada de receptores, dependente de receptor NMDA), não
  simples passagem do tempo (média; Villarreal só via revisão).

### E.1 Escopo (correção do Paulo, 18/12)

"Regulação, Ancoragem, não estão sendo analisados agora. Só decaimento e reforço. Mesmo que esses mecanismos levem a
decaimento e reforço também." O que leva ao decaimento, no postulado do Paulo, é **tempo sem disparo**. Ficam fora desta
análise: interferência entre ligações e redução homeostática (regulação), sono como momento do decaimento, ancoragem.
Disparo sem coincidência é contradição, que mexe na confiança. A nota "Transversal" da seção E (decaimento ativo) e o
item 4 sobre reversão em degrau saem desta decisão.

## F. Intervalo de espaçamento do reforço (pesquisa de 18/12, para S-21)

Leituras:
- Kramár et al. 2012, *PNAS* 109:5121, PMC3323981 (texto integral; figuras só pelas legendas). Fatia de hipocampo, CA1,
  rato e camundongo adultos; um trem de teta (10 salvas de 4 pulsos a 100 Hz). Segundo trem a 10 ou 30 min: "short-term,
  but not additional long-term" facilitação; a 60 min "doubled the level of potentiation"; 90 min igual a 60. Terceiro a
  +60 min soma de novo; quarto e quinto não: "Three trains each separated by 1 h, thus, fully saturate LTP". O atraso de
  ~1 h não é explicado ("Left unaddressed"); hipótese dos autores: sinapses "preparadas" pelo primeiro trem só respondem depois.
- Cao e Harris 2014, *J. Neurophysiol.* 112:1916 (texto integral extraído do PDF; lidas as partes de resultados e discussão
  sobre intervalo). Estímulo forte (8 trens) em rato adulto: fração de fatias com potenciação adicional por intervalo
  0% (30 e 60 min), 13% (90), 35% (120), 36% (150), 66% (180), 92% (240). Estímulo fraco (1 trem) em rato jovem: 60 min
  bastam. "initial stimulation appears to be critical in determining the time needed to prepare synapses for later
  augmentation"; repetição próxima "either exhausts resources ... or extends the refractory period".
- Kim, Huang, Abel e Blackwell 2010, *PLoS Comput. Biol.* 6:e1000691, PMC2829045 (~27% verbatim: resumo, introdução,
  início dos resultados). Escala de segundos, entre trens de um mesmo episódio: 3–40 s geram potenciação tardia sem PKA;
  80 s e 300 s, dependente de PKA; modelo prevê o limiar em ~62 s.
- Smolen, Zhang e Byrne 2016, *Nat. Rev. Neurosci.* 17:77 (preprint arXiv 1606.08370, texto extraído do PDF; lidas as
  seções do modelo conceitual e dos mecanismos). Modelo de Landauer: um reforço cedo demais quase não soma (período
  refratário, sobreposição); tarde demais a chance de reativar o traço anterior cai; o ótimo fica entre os dois
  (conceitual). Intervalos ótimos relatados: Aplysia 45 min (não 15 nem 60), camundongo 60 min (não 20 nem 120),
  abelha até 1 min, previsões de ~12 h para ciclos de transcrição. "An extremely broad range of inter-trial intervals
  ranging from seconds to days".

O que isso sugere (inferência nossa; confiança média):
- Não há um intervalo único: cada etapa do processo tem a sua escala (segundos, dezenas de minutos a horas, ~12 h).
- Reforço cedo demais não prejudica; só não soma (Kramár: só facilitação de curto prazo).
- O intervalo necessário cresce com a força do reforço anterior (Cao e Harris: 60 min depois de estímulo fraco;
  180–240 min depois de forte). Ligação direta com S-20 (mais reforço, mais lento) é inferência nossa.
- Há teto: três reforços espaçados saturam (Kramár), sem medida de quanto tempo dura o teto.
- Limite superior (tarde demais não reativa) só no modelo conceitual; sem número medido nas leituras.

## G. Duração da janela do teto (pesquisa de 18/12, para S-24)

Resultado: **nenhum estudo encontrado mede quanto tempo dura o teto** depois de saturado por reforços espaçados.
Dados próximos:
- Kramár 2012 (integral): depois de três trens espaçados de 1 h, "a fourth and fifth had no effect". O texto não dá
  explicitamente os intervalos do quarto e do quinto; se seguiram o espaçamento de 1 h (inferência), o teto valeu
  pelo menos até ~2 h depois do terceiro reforço.
- Frey et al. 1995 (não lido; descrito por Cao e Harris 2014 e pela revisão de Lynch): mais potenciação ~4 h depois de
  saturar, mas com estímulo de intensidade reduzida; tetânico, não teta. Confunde intervalo e intensidade.
- Cao e Harris 2014 (integral): 92% das fatias ganham potenciação extra 240 min depois de **um** episódio forte que
  saturou; não é o teto de três reforços.
- Buscas por reindução diária in vivo com aumento até assíntota não acharam estudo direto.
Confiança: baixa para qualquer número de duração.

Decisão (Paulo, 18/12): "Calibramos. Começamos com 4h e vemos o impacto disso." Registrado como S-25: sem bibliografia direta; valor por inferência, a testar.
