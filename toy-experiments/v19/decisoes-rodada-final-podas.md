# V0.19 — Rodada final: decisões das podas (02/12/2026)

Conversa de Paulo com Claude (Claudinha), a partir da [orientação da Clara](orientacao-ultima-rodada-podas.md). Marcas: [R] decisão do responsável; [A] proposta do assistente aprovada pelo responsável; [L] literatura (dizendo o que foi lido).

**Estado:** todas as regras decididas (ramos, Upros, Uints, glias, estabilidade, confiança e decaimento) e implementadas; testes dos casos mínimos passando. O experimento ainda não rodou.

## Correção ao texto anterior

- O motor declara `ELIM_N = 1000` ("eliminação após 1.000 disparos sem participar — só observada"), mas **a constante nunca é usada**, e nenhum contador conta isso (conferido em `sdom.py`, `sdom_ab.py`, `sdom_c.py` e `sdom_vol.py`). Por ramo, o motor só guarda as participações (`r_part`) e o instante em que o ramo passou a funcionar (`r_born`). O texto "só contada" do docstring, do `piloto-10s.md` e da investigação dos 100 itens estava errado (erro de engenharia do Claude).
- O máximo de 3 ramos por família na rodada 7 **é imposto pela própria regra do Tiamat**: reencontro = mesmo comprimento, e a dispersão precisa ficar abaixo de 0,2 ms (3 cubos), então cabem os comprimentos L, L+1 e L+2. Não é observação sobre proliferação.

## Escopo e desenho

| Item | Decisão | Origem |
|---|---|---|
| O que podar | Glias, Upros (com seus ramos) e Uints, **mantendo tudo o que já foi alcançado** (todas as correções da rodada 7 ligadas) | [R] |
| Desenho | Tudo ligado e cada poda isolada; **"as regras isoladas que não fazem sentido caem fora de teste isolado"** (sai o teste "só Uint"; "só glia" depende da regra da glia). Referência: rodada 7, se a fumaça com as podas desligadas for idêntica a ela | [R] |
| Configurações | Volumétricas 263 e 790, mesma sequência de estímulos da rodada 7 | [R] |
| Poda de Upro | Inclui ramos isolados; a Upro sai quando perde o último ramo | [R] |

## Quando e como se poda

| Item | Decisão | Origem |
|---|---|---|
| Quando | Num **intervalo de tempo estrutural** entre as apresentações (confirmado pelo método, ver abaixo) | [R], [L] |
| Duração | 1 dia simulado por intervalo; marca num intervalo, remoção no seguinte (~2 dias, dentro de 1–4 dias da regra de 23/11) | [A] |
| Renascer | O percurso removido pode renascer livremente (cresce de novo do zero, 1 cubo a cada ~12 coincidências) | [R] |
| Critério | **Consolidação C = 0 implica poda** (regra de 11/11), substituindo "não participou e está fraco" com piso | [R] |
| Ramo crescendo | Conta como existente (eferente) | [R] |

## Uint

| Item | Decisão | Origem |
|---|---|---|
| Regra | **A Uint é podada quando fica totalmente órfã: sem nenhum aferente e sem nenhum eferente** | [R] |
| O que decide | "É o fato dela não disparar que vai matando tanto suas eferências quanto suas aferências." Uint que dispara sem eferente está em **disposição para criar eferências** (seus fracassos alimentam a Ustr) | [R] |
| Candidatura | "Muito tempo sem eferente" **não** é critério. Disparar sem eferente cria **disposição** para criar eferentes, não garantia: **não é erro** quando eles ainda não surgiram (correção do responsável, 02/12 16:09: "Não é erro. Eu me corrigi") | [R] |
| Medida "dispara sem eferente" | Observação (não critério de erro): disparou numa apresentação e terminou a seguinte sem nenhum eferente, nem crescendo | [R] |

## Estabilidade, consolidação e decaimento (as três classes de 11/11)

| Item | Decisão | Origem |
|---|---|---|
| Consolidação | **C = confiança × estabilidade**; classes **efêmera, estável e consolidada** | [R 11/11; R 02/12 "implemente as três classes"] |
| Confiança (c) | O ρ da correção 3 (participação = confirmação; punição = contradição; não muda pela simples falta de contato) | [A] |
| Estabilidade (s) | Cresce por recorrência espaçada: cada apresentação em que o ramo participou conta um degrau (várias participações na mesma apresentação contam uma) | [A] |
| Decaimento | No intervalo estrutural, **só para quem não participou** (a atividade protege); mais rápido quando baixo, mais lento quando alto, chegando a zero em tempo finito | [R], [A] |
| Classes | Mudam a **taxa de decaimento e a plasticidade (ganho e perda de ρ)**; taxas contínuas, **com mudanças não lineares entre as faixas** | [R], [L] |
| Números (sem número na literatura) | s nasce 0,1; cresce 0,3 × (1 − s) por apresentação com participação; decai 0,054 × (1 − s) por intervalo sem participação; plasticidade (1 − 0,8 × s); faixas de C: efêmera < 0,25 ≤ estável < 0,6 ≤ consolidada | [A], aprovado |

Como a não linearidade entre as faixas será aplicada sobre esse pacote está em [pendências](#pendências).

## Base no modelo neurobiológico [L] (resumos e trechos, salvo indicação)

- **Poda por glia, a atividade protege:** micróglia engole terminais no pico da poda retinogeniculada, dependente de atividade e de C3/CR3; o olho silenciado com TTX perde mais (Schafer et al. 2012, *Neuron* 74:691–705, texto integral, ~70% lido). Na audição, sem micróglia a poda do cálice de Held fica perturbada ou atrasada (Milinkeviciute et al. 2019, *Front. Neural Circuits* 13:55).
- **Remoção concentrada fora da atividade:** o sono REM poda espinhas novas (Li, Ma, Yang e Gan 2017, *Nat. Neurosci.* 20:427–437); a noradrenalina da vigília restringe a vigilância da micróglia (Liu et al. 2019, *Nat. Neurosci.* 22:1771–1781; Stowell et al. 2019, *Nat. Neurosci.* 22:1782–1792); sinapses marcadas com C3 mais abundantes em ZT0 (Choudhury et al. 2020, *Glia* 68:44–59). **Contra:** astrócitos fagocitam mais já com poucas horas de privação de sono ("Sleep Loss Promotes Astrocytic Phagocytosis and Microglial Activation in Mouse Cerebral Cortex", PMID 28539349; autoria e revista de memória, Bellesi et al. 2017, *J. Neurosci.*, **a conferir**) — perda declarada: a remoção em vigília fica fora.
- **Escalas:** ~1 dia do tratamento à medida (Schafer 2012); monoinervação do cálice de Held em 3 dias em dois terços das células (Holcomb et al. 2013, *J. Neurosci.* 33:12954–12969); axônio retirado ainda cresce de volta por até 2 dias (Turney e Lichtman 2012, sinopse).
- **Uint:** retirar o alvo cedo mata quase todos os neurônios que o inervavam (teoria neurotrófica; Oppenheim 1991, citado); retirar a cóclea em animais jovens mata neurônios do núcleo coclear, mas a dependência acaba entre P7 e P9 (Tierney, Russell e Moore 1997). Simplificações a declarar: período crítico; "todos" é mais conservador que o suporte graduado.
- **Decaimento no repouso:** interface axônio–espinha ~18% menor após o sono, proporcional ao tamanho, poupando as grandes e estáveis (de Vivo et al. 2017, *Science* 355:507–510).
- **Classes:** espinhas finas aparecem e somem em dias; grossas duram meses; persistentes também podem se desestabilizar com nova experiência (Holtmaat et al. 2005, *Neuron* 45:279–291; artigo da *Nature* doi:10.1038/nature04783 sobre aparar os bigodes; autoria de memória, Holtmaat et al. 2006, **a conferir**). Espinhas pequenas aumentam de forma persistente e as grandes só transitoriamente (Matsuzaki et al. 2004, *Nature* 429:761–766). Finas respondem a aumentos e quedas ("aprendem"), cogumelo estáveis ("lembram") (Bourne e Harris 2007, *Curr. Opin. Neurobiol.* 17:381–386). Ressalva: espinhas dendríticas de córtex e hipocampo; nossos ramos estão mais perto de terminais axonais no tronco auditivo (confiança média na transposição).

## Decisões de 02/12, segunda parte [R]

| Item | Decisão |
|---|---|
| Não linearidade | Patamares por classe com passagem logística estreita (largura 0,02 em C): decaimento por intervalo 0,05 · 0,027 · 0,005; plasticidade 0,92 · 0,6 · 0,28 (efêmera · estável · consolidada) [A aprovado; o 0,049 proposto virou 0,05 para manter "0,1 → 0 em 2 intervalos"] |
| Ramo crescendo | Não decai: a estabilidade só começa quando o ramo passa a funcionar |
| Par sem ramo-base | O par se desfaz; a próxima coincidência recomeça do zero |
| Medida "dispara sem eferente" | Disparou numa apresentação e terminou a seguinte sem nenhum eferente, nem crescendo (observação, não erro) |
| Testes | Casos mínimos sintéticos autorizados (não o experimento) |

## Decisões de 02/12, terceira parte [R]

| Item | Decisão |
|---|---|
| Confiança (c) | **Participações ÷ chegadas** desde que o ramo passou a funcionar (limite 1); 0,5 enquanto não chegou nenhuma vez. **Revê o 1a** (c = ρ): a força ρ é o que se transmite; a confiança é a confiabilidade. Nome: **confiança** |
| C conta como zero | Abaixo de 0,001, para todos |
| Deprimido | Ramo que **termina o dia deprimido** (ρ < 0,5, indo para o estado fraco) **e é efêmero** (C < 0,25) é podado; deprimido estável ou consolidado fica |
| Recuperação | Sem regra nova: o sobrevivente fica no estado fraco e pode voltar a ser potenciado pela atividade (simplificação declarada) |
| Classes | Decaimento e plasticidade usam o novo C |

Base [L] (resumos e trechos; texto integral bloqueado): a eliminação dos deprimidos é adiada e seletiva, as de alta probabilidade de liberação resistem, e a persistência acompanha a confiabilidade da transmissão, não o tamanho da espinha nem o cálcio (Wiegert e Oertner 2013, *PNAS* 110:E4510–E4519); a força das que ficam volta em 7 dias (revisão que cita o artigo); a última plasticidade domina o destino (Wiegert, Pulin e Oertner 2018, *eLife*, autoria de memória, a conferir); toda sinapse deprimida é podada salvo atividade específica, e vizinhas coordenadas se protegem (*iScience* 2025, 28:113093). Participar exige coincidir com outras emissões, então a confiança já carrega a coordenação.

## Regra das glias (02/12) [R]

| Item | Decisão |
|---|---|
| Quando a Ustr é podada | Quando o território fica **sem nenhum membro vivo** (todas as Uints dela foram podadas) |
| Em que momento | **Marcada num intervalo e podada no seguinte**, se continuar vazia: "se novas Uints surgirem, a Ustr já está lá" |
| O que acontece | Registro de fracassos descartado (não há membros), corpo sai do espaço, lugar livre para Ustr nova |
| Desenho | "Só glia" também cai como teste isolado. Condições: **tudo** e **só Upro/ramos**; referência: rodada 7 |

Consequência no motor: as Ustr iniciais têm pontos transdutivos como membros (que não morrem), então **só as Ustr novas da correção 07 podem ser podadas** (na rodada 7 foram 26 e 17).

Base [L] (resumos e trechos): a densidade da micróglia fica estável pelo acoplamento entre proliferação e apoptose (Askew et al. 2017, *Cell Rep.* 18:391–405); voltar à densidade normal depois do repovoamento exige a saída do excesso por apoptose (PMC6383943); as micróglias que proliferaram depois de lesões se resolvem por migração e morte (PMC8841846, revisão); a IL-34 vem sobretudo dos neurônios e, sem ela, a micróglia madura entra em apoptose (Easley-Neal et al. 2019, *Front. Immunol.*; artigo de 2026 no arXiv que cita Wang et al. 2012); no córtex adulto normal não nascem astrócitos novos (PMC6605576).

## Fumaça 1 e recalibração (02/12, 15:16) [R]

Fumaça com tudo ligado (5 apresentações de 45 s, Volumétrica encurtada; parada depois da 2ª): 99% dos ramos funcionando podados no 1º intervalo e 94% no 2º; 223 Ustr iniciais podadas. Causas: (1) confiança = participações ÷ chegadas tem escala ~0,005 neste motor (toda chegada transmite; a confiabilidade de Wiegert e Oertner é a probabilidade de liberação, que o motor não tem — erro do assistente na proposta); (2) "C < 0,001 conta como zero" e confiança zero podavam no primeiro intervalo; (3) 396 Ustr iniciais nascem sem ponto transdutivo (o assistente tinha afirmado o contrário). Fumaça de identidade (bits novos desligados, 45 s): idêntica à rodada 7 nas 9 marcas.

Princípio do responsável: **"A poda tem um custo altíssimo. Ela não pode acontecer por nada. [...] A poda serve para o que realmente não serve pra nada."**

| Item | Decisão |
|---|---|
| Porta da poda de ramo | **Uma só: a estabilidade chegar a zero** (não participar de nenhuma integração por tempo suficiente). Saem "C < 0,001 conta como zero" e a regra do deprimido efêmero |
| Recém-nascido sem participar | Sai depois de **3 intervalos** (decaimento do efêmero 0,1/3 por intervalo) |
| Confiança | **Participações ÷ disparos da Uint-alvo** desde que o ramo funciona (0,5 enquanto o alvo não disparou); só define a classe |
| Ustr | Só pode ser podada a que **já teve membro** e perdeu todos; as que nascem vazias ficam |

## Silêncio entre as obras e pobreza de experiência (02/12, 15:18–15:26) [R]

- O responsável apontou que, no modelo neurobiológico, "esse silêncio todo e essa pouquíssima experiência sensorial não existem": o robô ainda não tem interocepção, marca-passos nem pensamentos, então toda atividade que protege a malha vem do som. **Limitação a declarar no PDF**, e motivo a mais para a poda ser conservadora.
- Som ambiente entre as obras (e mais baixo durante elas): chegou a ser decidido (gravação real de licença livre), mas o responsável recuou: **"ruído muda tudo. Fica para V20."** A rodada final da V0.19 segue com silêncio entre as obras. Candidatas achadas para a V0.20 (CC0): BigSoundBank n.º 0080, "Paris Apartment. Closed Window." (4 min 2 s, estéreo); Freesound, gchase, "Room_Tone_Ambience_Medium_Control_Low_Hum.wav" (2 min 13 s, estéreo).
- Também para depois: atividade espontânea das fibras (decisão de 18/11, "sem espontânea por ora"), que mexeria na borda da V0.18.

## Fumaça 2, com as regras recalibradas (02/12, ~16:30) [M, sem leitura científica]

Tudo ligado, Volumétrica encurtada, 5 apresentações de 45 s (Alciatore, Baiocchi, Kolodin, Coleman, Chaconne), 4 intervalos de 1 dia; nuvem, em pedaços retomados; 2.005 s de máquina.

| Intervalo depois da | Ramos funcionando | Podados | Upros que saíram | Uints podadas | Ustr podadas | Efêmeros · estáveis · consolidados |
|---|---|---|---|---|---|---|
| ap1 | 49.055 | 0 | 0 | 0 | 0 | 46.293 · 2.762 · 0 |
| ap2 | 69.524 | 0 | 0 | 0 | 0 | 31.762 · 37.762 · 0 |
| ap3 | 74.441 | 848 (1,1%) | 203 | 45 | 0 | 24.343 · 48.803 · 447 |
| ap4 | 78.704 | 3.047 (3,9%) | 798 | 134 | 0 | 23.589 · 43.571 · 8.497 |

Uints e ramos ao fim de cada apresentação: 7.714 / 52.180; 18.875 / 112.356; 23.915 / 134.030; 26.327 / 146.655; 33.458 / 196.179.

Medida "dispara sem eferente", observação e não erro (disparou numa apresentação e terminou a seguinte sem nenhum eferente, nem crescendo): ap1→ap2 3 de 203 (1,5%); ap2→ap3 265 de 7.286 (3,6%); ap3→ap4 246 de 5.786 (4,3%); ap4→ap5 147 de 4.292 (3,4%).

## Implementação (02/12) [T]

- Motor `motor/sdom_c.py` e executor `motor/teste_c.py`. Bits novos do `V19_CORR`: `estabilidade` (128), `poda_ramos` (256, exige `estabilidade`), `poda_uint` (512, exige `poda_ramos`), `poda_glia` (1024, exige `poda_uint`); todos exigem as correções da rodada 7. Os nomes dos bits são só de código.
- Intervalo de tempo estrutural: função `intervalo`, chamada depois de cada apresentação menos a última (4 intervalos). Ela cresce e decai a estabilidade, poda ramos com C = 0 (tirando-os das listas de propagação, família e aferentes), conta as Upros que perderam o último ramo, desfaz pares, limpa variantes podadas e poda Uints totalmente órfãs (tirando o corpo do índice de ocupação e liberando a vaga no território, que a próxima Uint do território reaproveita).
- Chegada por ramo já podado: descartada e contada. A plasticidade por classe só age sobre os ganhos e perdas de ρ causados pela atividade (a deriva lenta de dois estados não é escalada) [A].
- **O relógio do motor avança 1 dia em cada intervalo** [R 1b]: a marca se apaga pela própria regra, a força segue a deriva de dois estados até o fim do dia (integrador RK4, passo 30 s) e só então a estabilidade é avaliada [A]; o detector de ritmo e as reservas acompanham o tempo pelas fórmulas fechadas que já existiam. Consequência: depois do dia, quase todo ramo fica no estado forte (~0,55) ou fraco (~0,10); o recém-nascido no ponto instável (ρ = 0,5) fica onde está.
- Registros por apresentação: eferentes por Uint (para a medida do erro), estabilidade e estado dos ramos, Uints podadas; contadores do intervalo no `.json` e no `.log`.
- Testes: `analise/teste_podas.py`, **14/14 casos passaram** com as regras recalibradas de 15:16 (`analise/dados/teste-podas.json`). Regressão: `analise/teste_tiamat.py` com os bits novos desligados deu **saída idêntica** à gravada.
- Não testado ainda: o reaproveitamento da vaga do território dentro do motor e a fumaça completa idêntica à rodada 7 (as duas exigem rodar o motor com som, o que espera a regra das glias).

## Pendências

1. **Execução na nuvem** ("não vamos usar o Mac ainda"): fumaça curta (bits desligados idêntica à rodada 7; bits ligados com as podas acontecendo), depois a rodada. Falta trazer as cinco gravações para cá.
2. **Pré-registro** (orientação da Clara): previsões e critérios antes da rodada completa.

## Referência [R 2b]

A rodada 7 é a referência sem poda. **Mistura declarada:** a estabilidade muda a plasticidade e o dia passa no relógio mesmo sem poda, então a diferença entre uma condição com poda e a rodada 7 junta o efeito das podas com o da estabilidade e do dia.
