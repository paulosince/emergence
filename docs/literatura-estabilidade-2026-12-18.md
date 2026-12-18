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
