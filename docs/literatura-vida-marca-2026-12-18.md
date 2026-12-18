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
