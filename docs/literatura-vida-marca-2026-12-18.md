# Literatura neurobiológica: vida da marca (18/12/2026)

**Contexto.** Item 2 da lista do responsável. A marca é a contagem regressiva do PropSignal e do IntSignal. Por decisão de 17/12, Upro e Uint decaem em sincronia, então a diferença entre as contagens fica constante, e a janela de 100 ms compara essa diferença. A **vida** da marca é outra coisa: é quanto tempo a marca de um episódio continua valendo até a Upro tocar a Uint. Ela precisa cobrir guiamento, crescimento e contato exploratório.

## Fontes

| Fonte | Leitura | Tempo relevante |
|---|---|---|
| Lohmann e Bonhoeffer (2008), *Neuron* 59: 253 | integral (PDF do responsável) | Contato filopódio–axônio: mediana de 73 s; sinal de Ca²⁺ em 10–40 s; sinapse funcional em "30–120 min, in some cases even days". |
| Munz et al. (2014), *Science* 344: 904 | integral (PDF do responsável) | Perda de força fora de sincronia em 10 min; aumento de ramos novos em <20 min; a estimulação sincronizada "requires ~1 hour to achieve its full effect". Os ramos estáveis vivem ≥30 min. A estimulação é **repetida** (a cada 2 s, por 2 h). |
| Nägerl et al. (2007), *J Neurosci* 27: 8149. [PMC6672732](https://pmc.ncbi.nlm.nih.gov/articles/PMC6672732) | ~57% literal (Resumo, Métodos, Resultados, início da Discussão) | CA1 em cultura, 35 °C. "Within tens of minutes, physical contacts are formed with existing presynaptic boutons". Espinhas de ~3 h (0,5 a 8 h) raramente têm sinapse; espinhas de 15–19 h têm marcas de sinapse. Modelo da Fig. 5B: contato ~1 h depois do estímulo; sinaptogênese completa em ~1 dia. |
| Le Bé e Markram (2006), *PNAS* 103: 13214 | integral | Ligações novas entre neurônios antes não ligados aparecem ao longo de horas (~1,2% dos pares por hora; comparação em 12 h). |
| Moncada, Ballarini e Viola (2015), *Neural Plast* 650780. [PMC4562088](https://pmc.ncbi.nlm.nih.gov/articles/PMC4562088) | ~20% literal; o resto só por resumo da ferramenta | **Marca sináptica** ("synaptic tag"): "30 min the first [tag] and 1 up to 2 hours the second [proteínas]". Marcas comportamentais: esquiva inibitória ~1 h; reconhecimento espacial de objeto ≥2 h e ausente em 3 h; extinção 1 h, ausente em 2 h. "the order in which tag and PRPs are induced is indistinct". |
| Clopath (2011), *Cogn Neurodyn* 6: 251. [PMC3368062](https://pmc.ncbi.nlm.nih.gov/articles/PMC3368062) | corpo integral | Resumo de Frey e Morris (1997): potenciação fraca volta ao basal "within about 3 h"; tétano forte 1 h antes do fraco ainda consolida. O artigo original não foi lido. |

## Síntese

1. **Três escalas no NB:**
   - contato e primeira seleção: segundos a ~1 min;
   - contato com botões e efeito da sincronia: dezenas de minutos a ~1 h;
   - sinapse madura: horas a 1 dia.
2. **O análogo funcional mais próximo de uma marca que espera ser "capturada" é a marca sináptica:** ~30 min a 1–2 h, ausente em ~3 h. *A analogia é do assistente:* a marca sináptica fica na sinapse ativada e captura proteínas; não é um sinal carregado até um parceiro.
3. **Diferença relevante:** no NB, a estabilização por sincronia é avaliada em **episódios repetidos** (Munz: flashes a cada 2 s por 2 h; Kleindienst: dias). Não há evidência de que um único episódio, guardado numa marca, baste para formar a ligação.
4. **Representação:** 1 h a 1 ns por tick = 3,6 × 10¹² ticks; cabe com folga em `u64` (horizonte de ~584 anos). 100 ms e 1 h são múltiplos exatos de 1 ns. O limite geral fica registrado: uma duração física que não seja múltipla do tick é arredondada na configuração (T23: nenhum tick demonstrado suficiente).

## Ponto de engenharia: exatidão da força inicial

A força inicial da ligação influencia disparos futuros. Pelo imperativo de 16/12, nenhum erro aritmético pode decidir um disparo. A exponencial com base *e* é irracional e não pode ser representada de forma exata. Uma exponencial de **base 2 por degraus** (a força cai pela metade a cada intervalo fixo de ticks) pode ser feita só com inteiros e deslocamentos de bits, e é exata. A escolha cabe ao responsável.

## Constante de tempo

Não há curva medida para formação. A única constante conhecida é da STDP (reforço): τ = 14,8 ms (Froemke e Dan 2002). Com esse τ, a força em 100 ms seria ~0,1% da máxima, e quase toda a janela ficaria no piso mínimo.

## Complemento (18/12/2026): tempos do guiamento astrocitário

Ver [literatura-guiamento-astrocitario-2026-12-18.md](literatura-guiamento-astrocitario-2026-12-18.md). Hung e Colicos (2008, integral): o viés de orientação de um episódio de atividade durou até ~5 min; atividade repetida a cada 5 min por 0,5–1 h gerou trajetórias orientadas. Os sinais astrocitários duram de centenas de ms a minutos (Savtchouk e Volterra 2018). É a referência mais direta para a vida da marca no guiamento. A marca sináptica (30 min a 2 h) refere-se a outra etapa, a captura depois da atividade.

## Crescimento sem novos disparos, regressão e episódios múltiplos (18/12/2026)

**Postulado do responsável (em investigação):**
- a Upro continua crescendo por um tempo depois do episódio, mesmo sem novos disparos;
- se encontra a unidade, conecta, sem precisar de novas incidências;
- se não encontra, o tempo passa e ela regride;
- novos episódios criam **novas marcas**, e cada marca segue sendo liberada durante o próprio tempo de vida, sem apagar as anteriores.

| Fonte | Leitura | Achado |
|---|---|---|
| Meyer e Smith (2006), *J Neurosci* 26: 3604. [PMC6673851](https://pmc.ncbi.nlm.nih.gov/articles/PMC6673851) | corpo integral | Axônios da retina, peixe-zebra in vivo, 3–4 e 9–10 dpf, imagem a cada 10 min. Ramos novos vivem em média **19 min** (103 ramos, 4 células); só 17% passam de 3 h. "with a single exception, no branch persists for >1 h without bearing a Syp:GFP punctum"; a exceção foi eliminada aos 110 min. "most nascent branches extend beyond the position of Syp:GFP accumulation, but then invariably retract back to the position of the newly formed punctum": o ponto sináptico **trava a regressão**. Os pontos aparecem "within 30 min of process extension" (até 40 min). Ramos novos nascem quase só em pontos sinápticos novos. **Não houve manipulação de atividade.** |
| Ruthazer, Li e Cline (2006), *J Neurosci* 26: 3594. [PMC6673865](https://pmc.ncbi.nlm.nih.gov/articles/PMC6673865) | ~46% literal | Girino de *Xenopus*. 81% dos ramos novos saem de pontos sinápticos brilhantes; só 32% dos ramos terminais ficam estáveis por 2 h; os ramos transitórios (<30 min) têm pontos mais fracos. |
| Niell, Meyer e Smith (2004), *Nat Neurosci* 7: 254 | resumo | Dendritos: quase todas as sinapses se formam primeiro em filopódios novos; as mantidas estabilizam o filopódio, que vira ramo ("synaptotropic model"). |
| Munz et al. (2014) | integral | Fora de sincronia: muitos ramos novos, eliminados rapidamente. Em sincronia: menos ramos, mais estáveis (≥30 min). |
| Hung e Colicos (2008) | integral | Um episódio orienta o cone por até ~5 min; episódios repetidos a cada 5 min geram trajetórias orientadas. |

### O que a literatura apoia

1. **"Cresce; se encontra, conecta; se não, regride":** apoio forte. É o modelo sinaptotrópico (Niell 2004; Meyer e Smith 2006). O ramo explora; se forma ponto sináptico, para de regredir naquele ponto; sem ponto, some em geral em menos de 1 h.
2. **Escala de tempo dessa exploração:** dezenas de minutos (média de 19 min; sinapse nascente em ≤30–40 min; quase nada sem sinapse passa de 1 h).
3. **"Sem novos disparos":** não testado nesses trabalhos (Meyer e Smith não manipulou atividade). O que existe: um episódio orienta por ~5 min (Hung e Colicos).

### O que não encontrei

**Coexistência de marcas de episódios diferentes.** No NB, o glutamato de liberações sobrepostas **se soma** numa concentração só. Nada lido mostra que o tecido guarde separadas as "idades" de episódios diferentes. Uma possibilidade é a separação pelo lugar (cada episódio com seus próprios ramos ou pontos de liberação), mas isso é inferência do assistente, sem fonte. Se a proposta mantiver marcas distintas e coexistentes, é preciso postular o mecanismo e declarar a diferença.

### Rascunho de postulado (para decisão do responsável; não aprovado)

1. Cada episódio de disparo das origens gera uma **marca própria**, com contagem inicial fixa e decaimento padrão.
2. A Upro continua crescendo enquanto houver marca viva, mesmo sem novos episódios.
3. Episódios novos geram marcas novas, que **coexistem** com as anteriores; nenhuma apaga outra. Cada uma expira no seu tempo.
4. No toque, basta uma marca viva compatível com a da Uint, dentro da janela, para o aceite.
5. Sem nenhuma marca viva e sem conexão, a Upro regride.
6. Diferença declarada: no NB, sinais sobrepostos se somam; não há evidência de idades guardadas em separado.

### Formulação do responsável (18/12/2026), que substitui o rascunho acima

- As marcas emitidas são sinal do que originou a busca de conexão. Exemplo: uma Upro com marcas vivas em 35, 42 e 45 (contagens inteiras que decaem).
- **Cada marca corresponde a um ramo (Tiamat).** Cada ramo tem sua origem e seu alvo, e pode conectar em Uints que aceitem aquela marca, junto com outras Upros.
- Marcas novas geram ramos novos, **a menos que a janela Hebbiana as coloque na mesma origem**; nesse caso, seguem no mesmo ramo.
- Assim, as marcas coexistem **separadas por ramo**, não somadas num mesmo ponto. Isso responde à objeção de que, no NB, sinais sobrepostos se somam: a separação é espacial. O apoio no NB é indireto: ramos novos nascem e se estabilizam de forma independente, cada um no seu ponto (Meyer e Smith 2006; Munz 2014). Nenhuma fonte lida mostra que **cada episódio** gere o seu próprio ramo.
- As Ustr **não** liberam glutamato numa Uint específica: fazem **dispersão**. Várias Uints recebem o sinal. Como há guiamento, só as que estão na região de conexão ficam ao alcance das Upros.

### Soma de vidas úteis (responsável, 18/12/2026)

- "Se somam" tem lugar na proposta, mas **não** como concentração ou magnitude: como **vida útil**. Emissões que caem na mesma janela Hebbiana somam suas vidas úteis no mesmo ramo, dando à Upro mais tempo para se conectar.
- Fora da janela, a emissão gera ramo novo, com marca própria.

### Simulação: janela Hebbiana × vida útil (assistente, 18/12/2026; para decisão do responsável)

> **Correção do responsável (18/12/2026): esta simulação usa a base de tempo errada.** A regra Hebbiana trata do que **disparou junto**, e quem dispara é a origem (Uint ou Utrd). A simulação aplicou a janela ao intervalo entre emissões sucessivas de um mesmo ramo, que é a repetição de uma mesma origem e não "disparar junto". O tempo que importa para a janela é o do disparo das origens. Os resultados abaixo ficam só como registro; não servem para decisão. A simulação será refeita com essa base.

Script e saída integral: [simulacoes/marcas-ramos-2026-12-18.py](simulacoes/marcas-ramos-2026-12-18.py) e [simulacoes/marcas-ramos-2026-12-18-saida.txt](simulacoes/marcas-ramos-2026-12-18-saida.txt). Rodado localmente (Python, inteiros, tick = 1 ns); não é teste do motor.

**Como funciona (modelo da simulação, não decisão):**
- Cada ramo guarda dois inteiros: a **vida restante** (contagem que cai 1 por tick) e o **instante de referência da janela**.
- Emissão nova: se algum ramo vivo tem a janela aberta (diferença < W), a vida restante dele ganha +L. Senão, nasce um ramo novo com vida L.
- Duas regras para "janela aberta", porque a pergunta do encadeamento segue aberta: **âncora** (mede da primeira marca do ramo) e **encadeada** (mede da última).
- Grade: W ∈ {50, 100, 200 ms} × L ∈ {5, 19, 60 min}. Os valores de L vêm do NB: ~5 min de orientação por episódio (Hung e Colicos 2008); 19 min de vida média de ramo novo e quase nada >1 h sem ponto sináptico (Meyer e Smith 2006).
- Os padrões são **emissões**, não disparos, e são ilustrativos (não vêm de dados).

**Valores iniciais em ticks:** 5 min = 300.000.000.000; 19 min = 1.140.000.000.000; 60 min = 3.600.000.000.000.

**Resultados com W = 100 ms:**

| Padrão de emissões | Regra | Ramos | Vida do ramo mais longo (L = 5 / 19 / 60 min) |
|---|---|---|---|
| 1 emissão | ambas | 1 | 5 min / 19 min / 60 min |
| 5 a cada 20 ms (80 ms) | ambas | 1 | 25 min / 95 min / 5 h |
| 10 a cada 30 ms (270 ms) | âncora | 3 | 20 min / 76 min / 4 h |
| 10 a cada 30 ms (270 ms) | encadeada | 1 | 50 min / 3,2 h / 10 h |
| 3 episódios, 1 s de intervalo | ambas | 3 | 5 min / 19 min / 60 min cada |
| 5 Hz por 60 s | ambas | 300 simultâneos | 5 min / 19 min / 60 min cada |
| 20 Hz por 60 s | âncora | 600 simultâneos | 10 min / 38 min / 2 h |
| 20 Hz por 60 s | encadeada | 1 | 100 h / 380 h / 1200 h |

**O que a simulação mostra (fatos do modelo):**
1. **Quando nasce ramo novo:** sempre que o intervalo até a referência do ramo é ≥ W. Com W = 100 ms, qualquer emissão com mais de 100 ms de distância gera ramo novo.
2. **Emissões espaçadas acima de W multiplicam ramos:** o número de ramos vivos ao mesmo tempo é cerca de *taxa de emissão × L*. A 1 emissão/s com L = 5 min, ~300 ramos vivos por Upro; com L = 19 min, ~1140.
3. **Encadeamento sem limite cresce sem fim:** emissões seguidas abaixo de W mantêm um ramo só e somam vida a cada uma. A 20 Hz por 60 s, o ramo vive 100 h (L = 5 min). Isso tem limite de representação: em `u64`, a soma estoura após ~61 milhões de somas com L = 5 min (≈ 36 dias a 20 Hz contínuos), ~16 milhões com L = 19 min (≈ 9 dias), ~5 milhões com L = 60 min (≈ 3 dias).
4. **A regra âncora quebra trens longos em blocos de W:** a 20 Hz, 600 ramos de 2 emissões cada.

**Conflito que a soma cria (para decisão):** no aceite, a diferença entre a marca da Upro e a da Uint mede o tempo entre os disparos. Se a vida do ramo recebe +L, o valor da marca deixa de representar o instante da emissão. Assim, o ramo precisaria guardar **dois** valores separados: o **tempo da emissão**, usado no aceite, e a **vida útil**, usada na exploração e regressão. Se houver várias emissões no mesmo ramo, falta definir qual tempo vale no aceite (a primeira, a última ou outra). Isso entra no item 5 (casos de borda do aceite).

**Ressalva NB:** nas fontes lidas, ramos novos não surgem a cada disparo. Na proposta, a emissão só ocorre quando as origens disparam juntas sem caminho que convirja (falha em convergir). Por isso, a taxa de emissões deve ser muito menor que a de disparos. O item 2 da conclusão depende dessa taxa, que não foi medida.

### Respostas do responsável sobre conjuntos e soma (18/12/2026)

1. **Soma de vida útil:** só ocorre quando o **mesmo conjunto dispara junto de novo**. A entrada de mais uma origem num conjunto não soma vida.
2. **Sem encadeamento:** A em 0 ms, B em 60 ms, C em 120 ms. A e B estão num conjunto; B e C, em outro. A janela não encadeia A com C. **Correção do responsável (18/12/2026):** o exemplo tinha pares por coincidência; os conjuntos **não** são por par e podem ter milhares de origens. **Definição confirmada pelo responsável (18/12/2026):** um conjunto reúne origens que dispararam a menos de 100 ms umas das outras (do primeiro ao último disparo do conjunto, no máximo 100 ms). Uma origem perto de algumas e longe de outras pode pertencer a mais de um conjunto.
3. **Ramo novo ou mesma Uint (em discussão, não decidido):** se A, que já tem ramo para uma Uint junto com B, dispara mais tarde junto com D, a pergunta é se a Uint de A+B também recebe outras origens (C, J, K...). Se há coincidência, usa-se a mesma Uint. Se não há, A cria ramo e vai para outra Uint, com D. E assim por diante.

### Critério de coincidência (responsável, 18/12/2026)

- Exemplo: uma Uint integra A, B, J e K. Depois, A dispara junto com D. A pergunta é se outras origens dispararam junto.
  - Se J e K estão no conjunto que disparou, usa-se **a mesma Uint**, e D é adicionado a ela.
  - Se não há outras coincidências além de A, usa-se **outra Uint**.
- Segundo exemplo: A dispara junto com D, Z e Y, e já existe uma Uint que integra A, Z e Y. Então D é **adicionado** a essa integração.
- Abertos: quantas origens em comum bastam (uma além de A? todas as que dispararam?); o que fazer se duas Uints coincidem em parte; se "outra Uint" é uma que já existe ou uma criada pelas Ustr (item 6).

### Subgrupos e destino do disparo (proposta do assistente pelo método, 18/12/2026; **aprovada pelo responsável em 18/12/2026**)

**NB (de memória, sem leitura integral nesta sessão; verificar):**
- Um soma recebe milhares de entradas e dispara quando a soma integrada cruza o limiar. Subgrupos diferentes podem bastar (confiança alta; princípio de livro-texto).
- O potencial de ação é tudo-ou-nada e percorre **todos** os ramos do axônio. O disparo não carrega qual subgrupo o causou (confiança alta).
- Exceções conhecidas, que modulam sem rotear por subgrupo: falhas de condução em pontos de ramificação do axônio e dinâmica de curto prazo diferente por alvo (confiança média; não li as fontes nesta sessão).
- O subgrupo importa do lado da **entrada**: a plasticidade local reforça as entradas que participaram.

**Função abstraída:** a Uint é a unidade de significado. Disparar quer dizer "meu padrão está presente", seja qual for o subgrupo (completamento de padrão). Rotear por subgrupo exigiria que a Uint carregasse a identidade do subgrupo, ou seja, seria mais de uma unidade.

**Proposta para as três perguntas abertas:**
1. **Quantas em comum bastam:** nenhuma contagem separada. Quem decide é a própria integração da Uint: se o subgrupo presente fez a Uint disparar, houve convergência por caminho existente, e D, que disparou junto com ela, se conecta a ela (Hebb: D e a Uint ativos juntos). Se a Uint não disparou (A sozinho não basta), não houve convergência, e a plasticidade cria integração nova para A e D.
2. **Duas Uints em parte coincidentes:** vale a mesma regra. D se conecta às que dispararam. Se as duas dispararam, às duas. Se a malha tiver inibição entre elas, quem disparar decide, sem regra extra.
3. **"Outra Uint":** precisa ser uma Uint **sem significado anterior**, porque usar uma Uint que já representa outra coisa misturaria representações. Se ela é criada pelas Ustr ou é uma Uint livre que já existe fica para o item 6.

**Consequência para os ramos:** como o disparo de A chega a todos os seus ramos, cada ramo recebe o disparo de A, qualquer que tenha sido a coincidência que o criou. O que diferencia os ramos é o alvo, não o sinal.

### Simulação v2, com as regras do responsável (assistente, 18/12/2026; para decisão)

> **Aviso (18/12/2026): esta simulação depende de regras inventadas pelo assistente, sem decisão do responsável. Não serve para decisão.** Invenções: limiar θ (retirado); tempo de contato fixo T_C e seus valores; Uint em formação renovada sem criar Uint nova (E3); uma camada só (E4); pesos iguais; ligação no contato sem verificação do aceite (janela e força); um ramo por par origem–Uint; critério "Uint formada" com ≥ 10 ligações; e todo o cenário de entrada (1000 origens, 20 padrões de 50, 80% de presença, dispersão de 50 e 150 ms, ritmos de 1 e 10 min). A conclusão "L comparado a T_C" decorre quase diretamente da regra E2, também inventada. Só a regressão por expiração (E5) vem do responsável.

Script e saída integral: [simulacoes/marcas-ramos-v2-2026-12-18.py](simulacoes/marcas-ramos-v2-2026-12-18.py) e [simulacoes/marcas-ramos-v2-2026-12-18-saida.txt](simulacoes/marcas-ramos-v2-2026-12-18-saida.txt). Rodada localmente (Python, inteiros, tick = 1 ns); não é teste do motor.

**Regras decididas pelo responsável, aplicadas:** janela de 100 ms no disparo das origens; conjunto = origens a ≤ 100 ms umas das outras, sem encadeamento, de qualquer tamanho; vida útil soma só quando o mesmo conjunto dispara de novo; se uma Uint existente dispara junto, as origens novas do conjunto ganham ramo para ela; se nenhuma dispara, nasce integração nova numa Uint sem significado anterior.

**Escolhas da simulação (não decididas):**
- E1. Limiar da Uint: dispara se as origens ligadas presentes são ≥ θ das ligadas (pesos iguais; θ = 0,5 por padrão).
  **Retirada (responsável, 18/12/2026): regra arbitrária, sem fonte.** O programa já tem regra de integração da Uint: soma das contribuições (magnitude × efeito) das aferências presentes, comparada ao limiar 1, com integração com vazamento e n ≥ 2 aferências ([engine-v2-design-proposal.md](engine-v2-design-proposal.md), [effects-v0.1.md](effects-v0.1.md)). A fração θ foi inventada pelo assistente e não deveria ter sido usada. Os resultados que dependem de θ (sensibilidade e duplicatas) não valem.
- E2. Tempo de contato fixo, T_C, contado do nascimento do ramo (sem geometria). Valores 2, 10 e 30 min: não vêm de dado; o NB fala em contatos em dezenas de minutos.
- E3. "Mesmo conjunto dispara de novo": Uint ainda em formação (sem ligação) cujos membros previstos presentes são ≥ θ; os ramos pendentes dos presentes ganham +L, e não se cria Uint nova.
- E4. Uma camada só. E5. Ramo que expira antes do contato regride.

**Cenário A (1 padrão de 50 origens, todas presentes, repetido a cada R):**
- A ligação acontece **se L > T_C** (basta um episódio), **ou** se as repetições chegam antes de a vida acabar, somando vida até cobrir T_C. Ex.: L = 5 min e T_C = 30 min ligam com repetição a cada 1 ou 3 min; não ligam com 10 ou 30 min.
- Quando não liga, cada repetição depois da expiração cria **outra Uint** em formação, que também falha: com L = 5 min, T_C = 10 min e repetição a cada 10 min, foram 36 tentativas e 1800 ramos regredidos em 6 h.
- A vida acumulada até o contato pode ficar longa (até 30 h com L = 60 min e repetição a cada minuto), mas acaba no contato.

**Cenário B (1000 origens, 20 padrões de 50, 80% das origens presentes por apresentação, dispersão de 50 ms, 6 h, 3 sementes):**
- Com L ≥ T_C, cada padrão apresentado vira **uma** Uint, sem duplicata, nos dois ritmos (1 e 10 min). Os 17,3 de 20 no ritmo de 10 min são os padrões que chegaram a ser apresentados.
- Com L < T_C, quase nada se forma no ritmo de 10 min (L = 5 e T_C = 10: 1 de 20; T_C = 30: 0), e sobram dezenas a centenas de Uints vazias (até 269) e milhares de ramos regredidos.
- Ramos pendentes ao mesmo tempo: de 84 a 643 na população toda.

**Sensibilidade (L = 19 min, T_C = 10 min, ritmo de 1 min):**
- θ = 0,8 com 80% de presença: 145 Uints para 20 padrões (125 "duplicatas"), porque muitas apresentações não alcançam o limiar e abrem integração nova.
- Dispersão de 150 ms, maior que a janela: o padrão se parte em conjuntos sobrepostos; com θ = 0,5, 156 Uints para 20 padrões. Com θ = 0,3, quase sem duplicata.
- "Duplicata" aqui é só uma contagem (mais de uma Uint cuja maioria das ligações é do mesmo padrão). Se isso é erro ou representação legítima de subpadrões não foi decidido.

**O que a simulação indica para a escolha de L:** o que importa é **L comparado ao tempo de contato** e ao intervalo entre repetições. A escala de contato não está decidida (depende da geometria, itens 3 e 4). Com as referências do NB (contato em dezenas de minutos; ponto sináptico em ≤ 30–40 min), L = 5 min só liga com repetição frequente, e L = 19 a 60 min liga com um episódio na maioria dos casos simulados.

### Requisito do responsável e conferência com a velocidade de avanço (18/12/2026)

**Requisito do responsável:** o tempo de vida da emissão do sinal de plasticidade (a marca) deve durar **mais** que o tempo de regressão em caso de não contato, para que não seja a marca a definir o insucesso da conexão.

**Velocidade de avanço já aprovada** ([toy-experiments/v20/TEMPOS-CONSTITUTIVOS-NB.md, histórico git, commit 987b591](../toy-experiments/v20/), aprovação de 08/12/2026): **0,8 µm/min (48 µm/h) só enquanto a ponta avança**, proxy do desenvolvimento central de camundongo (Mason e Wang 1997: 50–58 µm/h; Skaliora et al. 2000: 42–55 µm/h durante avanço, **8–17 µm/h líquidos**). O trecho de aproximação a 6,25 µm/min é aceleração instrumental para a VM, com perdas declaradas; não serve de referência biológica. O arquivo não está na árvore atual da branch; foi lido do histórico.

**Conferência (aritmética do assistente; nenhuma regra nova):**

| Tempo | Avanço contínuo a 0,8 µm/min | Avanço líquido a 8–17 µm/h |
|---|---|---|
| 5 min (orientação por episódio, Hung e Colicos 2008) | 4 µm | 0,7–1,4 µm |
| 19 min (vida média de ramo novo, Meyer e Smith 2006) | 15 µm | 2,5–5,4 µm |
| 30–40 min (ponto sináptico após contato, Meyer e Smith 2006) | 24–32 µm | 4–11 µm |
| 60 min (quase nenhum ramo sem ponto passa disso) | 48 µm | 8–17 µm |

| Distância até o alvo | Tempo a 0,8 µm/min, sem pausa |
|---|---|
| 3,9 µm (menor distância ponta–superfície no V20.3) | ~5 min |
| ~20 µm (alcance do glutamato axonal, Andreae e Burrone 2015) | 25 min |
| 42 µm (Hung e Colicos 2008) | 52,5 min |
| 126 µm (Hung e Colicos 2008) | ~2,6 h |

**Leitura:** a velocidade aprovada é compatível com a janela de regressão do NB (~19 min em média, ≤ 1 h) **só se o alvo estiver perto**: até ~15 µm no tempo médio de um ramo e até ~48 µm em 1 h de avanço contínuo (com pausas, 3 a 17 µm). As distâncias de orientação de Hung e Colicos (42 e 126 µm) levariam de ~1 h a ~2,6 h, mais que a vida típica de um ramo sem contato. Ressalva: as fontes são de preparações diferentes (peixe-zebra para a vida do ramo; camundongo para a velocidade; cultura de rato para a orientação). Assim, a compatibilidade depende da **distância da região de conexão**, que não está definida (item 3, idas e vindas na rede de Ustr).

### Conexões longas no NB: o que as mantém (pesquisa de 18/12/2026, a pedido do responsável)

Pergunta do responsável: quando neurônios se conectam longe, o que os mantém? Crescem mais rápido, ou novas incidências aumentam o tempo de procura?

**Nível de leitura:** salvo indicação, **resumos e trechos** obtidos por busca, não texto integral. Meyer e Smith 2006 foi lido em texto integral antes; Mason e Wang 1997 só pela tabela já registrada.

| Achado | Fonte | Leitura |
|---|---|---|
| O cérebro monta a conectividade sem liberação de neurotransmissor; a liberação é necessária para **manter** as conexões depois | Verhage et al. 2000, *Science* 287: 864 | resumo e citações |
| Velocidade não é maior nas vias longas: avanço ativo ~50 µm/h; líquido ~15 µm/h em axônios comissurais; surtos de até ~200 µm/h; taxas e pausas parecidas ao longo de toda a via óptica | Mason e Wang 1997 ([PMC6573162](https://pmc.ncbi.nlm.nih.gov/articles/PMC6573162)); [PMC3597210](https://pmc.ncbi.nlm.nih.gov/articles/PMC3597210/figure/F4); [PMC6564855](https://pmc.ncbi.nlm.nih.gov/articles/PMC6564855) | tabela; legendas; resumo |
| O cone de crescimento é autônomo: separado do corpo celular, continuou crescendo até 3 h e reconheceu o alvo | Harris, Holt e Bonhoeffer 1987, *Development* | resumo |
| O percurso é dividido em trechos curtos por alvos intermediários (células-guia, assoalho da medula) | Comer et al. 2019, *Neural Development* ([PMC6739980](https://pmc.ncbi.nlm.nih.gov/articles/PMC6739980)) | trechos |
| O alvo intermediário também mantém o neurônio vivo enquanto o axônio passa por ele; a dependência do alvo final vem depois, e mais tarde quanto mais longe ele está | Wang e Tessier-Lavigne 1999, *Nature* 401 ([doi](https://doi.org/10.1038/44471)) e revisões | resumo e trechos |
| Axônios pioneiros abrem o caminho; os seguintes crescem colados a eles (fasciculação). Remover os pioneiros desvia os seguintes | Raper e Mason, *Annu Rev Neurosci*; revisões ([PMC2869517](https://pmc.ncbi.nlm.nih.gov/articles/PMC2869517)) | trechos |
| Há "esperas" em zonas intermediárias (subplaca): dias em roedores, semanas em carnívoros e primatas, com interação e ramificação local | Ghosh e Shatz 1992 ([PMC6575701](https://pmc.ncbi.nlm.nih.gov/articles/PMC6575701)); Ghosh et al. 1990, *Nature* 347: 179 | resumo e trechos |
| Muitas conexões longas se fizeram quando as distâncias eram curtas e depois foram **esticadas** pelo crescimento do corpo, já conectadas | Pfister et al. 2004; Purohit e Smith 2021; Breau e Schneider-Maunoury | trechos |
| A atividade espontânea age em pontos de escolha, mudando a expressão de receptores de guiamento (frequência das rajadas), não prolongando a procura | Hanson e Landmesser 2004, *Neuron* 43: 687; Kastanenka e Landmesser 2010 ([PMC2934783](https://pmc.ncbi.nlm.nih.gov/articles/PMC2934783)) | resumo |
| No adulto, a plasticidade estrutural é local: ramos axonais crescem e recuam 1–150 µm em 4 dias (~5% do comprimento); a maior parte dos botões persiste por meses | De Paola et al. 2006, *Neuron*; Holtmaat e Svoboda 2009, *Nat Rev Neurosci* | resumo |

**Resposta às perguntas (síntese do assistente):**
- **Mais rápidos? Não.** A velocidade é parecida ao longo da via; o percurso longo leva dias.
- **Novas incidências aumentando o tempo de procura? Não há evidência disso.** A conectividade longa se forma até sem liberação de neurotransmissor. A atividade influencia escolhas em pontos de decisão, não a duração da procura.
- **O que mantém:** um programa de crescimento próprio do neurônio; trechos curtos entre alvos intermediários, que também dão suporte de sobrevivência; trilhas de pioneiros; esperas em zonas intermediárias; e o estiramento depois da conexão.
- **A procura dependente de atividade (a do modelo sinaptotrópico, ~19 min, ≤ 1 h) é local:** micrômetros a dezenas de micrômetros.

**Correção (18/12/2026): "Mais rápidos? Não" está errado como regra geral.** Vale ao longo de uma mesma via (Mason e Wang 1997). Entre populações, neurônios com alvo mais distante crescem mais rápido (ver abaixo).

**Inferência do assistente, recusada pelo responsável (18/12/2026):** o NB tem dois regimes. O longo é estrutural e não depende de atividade. O local é dependente de atividade e curto. Isso corresponde aos dois regimes já aprovados para o V20 em 08/12/2026: corredor da Cpro e exploração local. Se a correspondência for aceita, o tempo de regressão e o tempo de vida da marca dizem respeito só ao regime local.

**Resposta do responsável (18/12/2026):** a correspondência com o corredor da Cpro está recusada. O crescimento da Utrd até o fim da Cpro deve ser ignorado nesta discussão; o mecanismo em estudo vem **depois** disso. Pergunta do responsável: os axônios parecem "saber" que o alvo está longe?

### Os axônios "sabem" a distância? (pesquisa de 18/12/2026)

| Achado | Fonte | Leitura |
|---|---|---|
| Nos gânglios cranianos do embrião de galinha (vestibular, geniculado, petroso, nodoso), que nascem e começam a crescer ao mesmo tempo, "neurons with more distant targets extend axons at faster rates both in vivo and in vitro than neurons with nearby targets". Isso vale para neurônios isolados em cultura, portanto é programa intrínseco, sem interação com outras células | Davies 1989, *Nature* 337: 553 ([doi](https://www.nature.com/articles/337553a0.pdf)), pela descrição de Horton e Davies 2020 | resumo e texto integral do artigo de 2020; sem números de taxa ou distância |
| A duração da independência de neurotrofinas é ajustada ao tempo que leva para inervar o alvo; a dependência surge na chegada | Vogel e Davies 1991, *Neuron* 7: 819 ([doi](https://doi.org/10.1016/0896-6273(91)90284-7)) | só título e citações; relação com a distância não confirmada no texto |
| Diferença de 3× na taxa inicial de crescimento conforme a data de nascimento do neurônio; a taxa já está especificada nas células progenitoras. Os autores propõem "a timing mechanism in the proliferating progenitor cell population"; a base molecular é desconhecida | Horton e Davies 2020, *Dev Neurobiol* 80: 126 ([PMC8370019](https://pmc.ncbi.nlm.nih.gov/articles/PMC8370019/)) | texto integral (sem leitura numérica das figuras) |
| Membros contra tórax: neurônios do gânglio da raiz dorsal que inervam membros crescem mais rápido em cultura | Lallemend et al. 2012, citado por Horton e Davies 2020 | citação |

**Síntese:** sim, parece. Mas o neurônio não mede a distância: ele já nasce com um programa ajustado a ela. Esse programa dá (1) velocidade de crescimento maior para alvos distantes e (2) um tempo de procura sem depender do alvo (independência de neurotrofinas) compatível com o tempo de chegada. Durante o percurso, alvos intermediários também dão suporte de sobrevivência (Wang e Tessier-Lavigne 1999). Evidência principal em neurônios sensoriais periféricos de galinha; não encontrei o equivalente para conexões dentro do sistema nervoso central.

### Proposta do responsável: recrutamento, resposta pela rede e ajuste (18/12/2026)

1. As Upros são recrutadas pela regra Hebbiana. Iniciam o crescimento com **velocidade basal uniforme** e passam a emitir o sinal de plasticidade de propagação.
2. Ustrs próximas captam o sinal e o propagam pela rede estrutural até que Ustrs da rede encontrem Uint que atenda aos requisitos, ou respondam criando uma Uint nova, num determinado espaço. A resposta volta pela rede e **deixa de ser espalhada**: cria um **caminho de percorrimento** das Upros até a(s) Uint(s) selecionada(s).
3. As Upros recebem o sinal de resposta pela rede estrutural e **ajustam velocidade e caminho**.

**Conferência com o NB (assistente; nível de leitura indicado):**

| Passo | Apoio no NB | O que não encontrei / diferença |
|---|---|---|
| 1. Emissão antes do contato | Axônios liberam glutamato antes do contato (Andreae e Burrone 2015, resumo); astrócitos respondem com ondas de Ca²⁺ (Cornell-Bell 1990, resumo) | — |
| 1. Velocidade basal uniforme | — | No NB a velocidade inicial já difere por população, por programa intrínseco ajustado à distância (Davies 1989; Horton e Davies 2020, integral). Na proposta, o ajuste vem depois, pela resposta da rede. É uma divergência a declarar: a função (velocidade compatível com a distância) se mantém, mas a origem da informação muda |
| 2. Propagação pela rede de Ustr | Ondas de Ca²⁺ por junções comunicantes e ATP (Hung e Colicos 2008, integral; Fujii et al. 2017, parcial) | Busca de alvo e resposta de volta: não encontrado |
| 2. Criação de Uint pelas Ustr | — | Item 6, aberto |
| 2. Caminho de percorrimento | Glia forma trilhas e andaimes para axônios: glia da linha média em *Drosophila* aparece antes dos primeiros cones e envolve os axônios; glia radial regula o trajeto de axônios comissurais (revisão Frontiers 2023, [10.3389/fncel.2023.1241957](https://www.frontiersin.org/articles/10.3389/fncel.2023.1241957), trechos; [PMC3083859](https://pmc.ncbi.nlm.nih.gov/articles/PMC3083859), trechos) | No NB, essas trilhas são do desenvolvimento e não se formam em resposta ao sinal de uma Upro. Não encontrei caminho criado como resposta |
| 3. Ajuste de caminho | O cone vira em direção ao glutamato (Zheng, Wan e Poo 1996, resumo); assimetria de filopódios antes da virada (Hung e Colicos 2008) | — |
| 3. Ajuste de velocidade | A velocidade in vivo é controlada pela alternância entre avanço rápido e pausa; pistas de guiamento produzem pausas sem colapso; Ca²⁺ age como freio ([PMC6573162](https://pmc.ncbi.nlm.nih.gov/articles/PMC6573162) e outros, trechos) | Não encontrei aceleração dirigida por sinal vindo do alvo |

**Perguntas abertas, para o responsável (sem regra proposta):** valor da velocidade basal (é o 0,8 µm/min aprovado em 08/12?); quais são "os requisitos" da Uint (o critério aprovado de coincidência pelo disparo da própria Uint?); o que limita o "determinado espaço"; o que a resposta carrega (direção, distância, prazo); com que regra a Upro ajusta a velocidade; o que acontece com o tempo de vida da marca e da regressão nesse esquema; se, com várias Uints selecionadas, cada uma recebe um ramo (Tiamat).

**Respostas do responsável (18/12/2026):**
1. A velocidade basal é a aprovada em 08/12/2026: **0,8 µm/min** em avanço ativo.
2. Os requisitos da Uint são o critério já aprovado: coincidência pelo disparo da própria Uint.
3. O "determinado espaço" é dado pela **geometria**: quais Upros estão disparando juntas e onde fica o "meio do caminho" entre elas numa área com espaço disponível. Deve ser o **mesmo mecanismo** que liga fontes sensoriais diferentes etc.
4. O conteúdo da resposta: em discussão.
5. A Upro ajusta a velocidade **para chegar à região de contato dentro do prazo de vida útil das suas emissões**.
6. Ramos: segue a regra de ramos já discutida.

**Decisão do responsável (18/12/2026), item 4:** a distância chega à Upro **pelo tempo**, nas idas e vindas da rede de Ustr (opção A). A rede propaga com velocidade conhecida; o tempo de ida e volta mede o comprimento do caminho pela rede, que é o caminho que a Upro vai percorrer. Não há valor de distância carregado no sinal. Sem precedente direto no NB (Hung e Colicos 2008 sugerem que a ponta lê a passagem sequencial da onda, para direção); é parte nova. Pendente: regra de exatidão para o ajuste de velocidade (distância ÷ tempo restante).

**Decisão do responsável (18/12/2026), exatidão do ajuste:** a velocidade é guardada como **ticks por unidade de espaço** (inteiro), **arredondado para baixo**. Assim a Upro chega no prazo ou antes, nunca depois; o adiantamento é menor que um tick por unidade percorrida. Só inteiros; o arredondamento não pode fazer a Upro perder o prazo. Em aberto: chegada no tick da expiração; teto de velocidade; velocidade abaixo da basal.

**Decisão do responsável (18/12/2026), prazo de chegada:** a velocidade deve ser ajustada para que, ao chegar à região de contato, ainda reste tempo de vida da marca para a **exploração** na região, o **contato** e o **aceite**. O prazo de chegada é, portanto, anterior à expiração da marca, descontados esses tempos. Os valores desses tempos não estão definidos.

**Decisão do responsável (18/12/2026), aceite:** o aceite não tem duração própria no modelo; só o tempo de processamento, se houver.

### Tempos de exploração e de contato na região (pesquisa e proposta do assistente, 18/12/2026; **aprovada pelo responsável em 18/12/2026**)

| Achado | Fonte | Leitura |
|---|---|---|
| Filopódios dendríticos deslizam pelo axônio, crescem e recuam várias vezes, "searching for appropriate positions"; a mediana de vida de um contato novo foi de 73 s; muitos contatos somem na mesma gravação; a sinalização começa 10–40 s depois do contato; o parceiro é distinguido "within seconds" | Lohmann e Bonhoeffer 2008, *Neuron* 59: 253 | integral |
| Filopódios do cone do fotorreceptor R7 (*Drosophila*): transitórios vivem < 8 min e são > 90% dos filopódios; estáveis, > 60 min; velocidade média dos transitórios ~1,3 µm/min; a dinâmica dos transitórios não muda perto do alvo | Özel et al. 2015, *eLife* 4: e10721 ([PMC4728134](https://pmc.ncbi.nlm.nih.gov/articles/PMC4728134/)) | ~metade em texto integral (resultados e legendas) |
| Filopódios no tronco dendrítico: vida mediana de 10 min | Dailey e Smith 1996, *J Neurosci* 16: 2983 | trecho |
| Ramo novo: vida média de 19 min; ponto sináptico em ≤ 30–40 min; quase nenhum ramo sem ponto passa de 1 h | Meyer e Smith 2006 | integral |

**Proposta (para decisão do responsável):**
1. **Tempo de exploração na região: 60 min** (3.600.000.000.000 ticks). Justificativa: no NB, os ramos que conseguem formam ponto sináptico em até 30–40 min, e quase nenhum ramo sem ponto passa de 1 h. Usar a média (19 min) cortaria cerca de metade das explorações que no NB teriam sucesso; 60 min cobre a distribuição com a margem que o próprio NB mostra. Dentro desse tempo cabem muitas tentativas de filopódio (cada uma de minutos) e de contato (cada uma de cerca de 1 min).
2. **Tempo de contato: 1 min** (60.000.000.000 ticks). Justificativa: a distinção do parceiro ocorre em segundos, a sinalização começa em 10–40 s e os contatos recusados duram em mediana 73 s. Como o aceite no modelo é só processamento, esse minuto é a duração do toque final, não de uma decisão.
3. **Consequência:** o prazo de chegada fica 61 min (mais o processamento) antes da expiração da marca. Se a regressão sem contato acontece ao fim dos 60 min de exploração, ela vem antes da expiração da marca, o que atende ao requisito do responsável (a marca não define o insucesso).

**Limites declarados:** as fontes vêm de preparações diferentes (cultura e fatia de roedor, mosca, peixe-zebra); nenhuma mede o tempo total de busca dentro de uma região delimitada como a da proposta. O tempo de vida da marca continua sem valor: ele precisa cobrir o percurso, além dos 61 min, e depende da distância e de um eventual teto de velocidade.

**Decisão do responsável (18/12/2026), teto de velocidade:** a velocidade **nunca fica acima do encontrado na literatura**.

**O que a literatura lida oferece (para escolher qual valor é o teto):**
- Avanço ativo **sustentado** in vivo: médias regionais de 42–58 µm/h (Mason e Wang 1997, tabela; Skaliora et al. 2000, tabela). O maior valor é **58 µm/h**.
- Surtos **breves** in vitro: "peak rates of 200 microns/hr or more" em cones de neurônios do gânglio cervical superior de rato embrionário e perinatal, em colágeno (Argiro, Bunge e Johnson 1984, *J Neurosci* 4: 3051, [PMC6564855](https://pmc.ncbi.nlm.nih.gov/articles/PMC6564855/); **só resumo**). É limite inferior ("or more"), sem duração dos surtos. As médias de 4 h nessa mesma preparação foram 8–29 µm/h.

**Decisão do responsável (18/12/2026):** teto de velocidade = **58 µm/h**, o maior avanço sustentado in vivo encontrado. Em ticks por unidade, arredondado para cima (6.206.897), para nunca passar da literatura. Registrado em [settings-fontes.md](settings-fontes.md), S-10.

**Decisão do responsável (18/12/2026):** a velocidade **nunca fica abaixo da basal** (proposta do assistente pelo método). Perda declarada: viagem na velocidade ativa, sem pausas nem recuos. Registrado em [settings-fontes.md](settings-fontes.md), S-13.

### Duas contagens e fim da soma na repetição (decisões do responsável, 18/12/2026)

- **Aprovada a separação** em marca (tempo de origem, fixa, nunca aumentada, com sobra) e relógio de procura (no ramo, ajustado pela resposta da rede). Ver [settings-fontes.md](settings-fontes.md), S-14.
- **Fim da soma de vidas úteis na repetição** (substitui a decisão anterior desta data): o disparo repetido do mesmo conjunto passa a alterar só uma propriedade da ligação. Ver S-15. O responsável se inclina pela **estabilidade**.
- O tempo de vida da marca será fixado agora com um valor generoso.

**Decisão do responsável (18/12/2026):** tempo de vida da marca = **24 h** (valor generoso; S-16 em [settings-fontes.md](settings-fontes.md)).

**Decisões do responsável (18/12/2026):** a repetição do mesmo conjunto antes do contato altera só a **estabilidade** (sem expectativa, não há confirmação); a **confiança** só muda depois do aceite. A estabilidade acumulada antes do contato vira o **nível inicial** da ligação. Ver S-17 e S-18 em [settings-fontes.md](settings-fontes.md).
