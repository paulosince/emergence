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
