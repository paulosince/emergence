# Tempos constitutivos: evidência neurobiológica

Pesquisa para a revisão da PCRT. Não é decisão de implementação, calibração para humano ou alteração do replay. O tempo da incidência não é o tempo da estrutura.

| Etapa | Resultado experimental | Limite da transposição |
| --- | --- | --- |
| Avanço de neurito auditivo | [Druckenbrod et al., 2020, Fig. 3](https://doi.org/10.1038/s41467-020-19521-2). Em explantes de camundongo embrionário, neuritos periféricos do gânglio espiral avançaram em média 0,205 µm/min junto ao gânglio, 0,337 na zona intermediária e 0,190 perto do órgão de Corti. Ponta amostrada a cada 7–14 min; a grandeza é deslocamento entre extremos dividido pelo tempo, não comprimento produzido. Em desenvolvimento in vivo, a frente desse percurso foi acompanhada entre E14 e E15,5. | É projeção periférica rumo ao órgão de Corti, não projeção central ao núcleo coclear. Usar só como ordem de grandeza para sensibilidade de avanço líquido local. A 0,190–0,337 µm/min, 20 µm equivalem a aproximadamente 59–105 min de avanço líquido: não é um atraso obrigatório por cubo. |
| Exploração e recuo | [Meyer & Smith, 2006, Fig. 2](https://pmc.ncbi.nlm.nih.gov/articles/PMC6673851/). Ramo axonal no sistema visual do peixe-zebra larval: ~19 min foi a média do ajuste que descreveu a maior parte dos ramos novos; 17% observados persistiram por pelo menos 3 h. Marcadores pré-sinápticos associaram-se a estabilização e a paradas no recuo. | Não mede axogênese auditiva, nem valida um cronômetro de abandono ou a suficiência do ITS. Apoia testar ramos transitórios e persistentes sem misturar recuo de ponta livre com poda de relação funcional. |
| Contato → montagem | [Friedman et al., 2000](https://pubmed.ncbi.nlm.nih.gov/10939331/). Em cultura de neurônios do hipocampo, alguns botões novos reciclaram vesículas em resposta à atividade até 30 min após contato; montagem avaliada por marcadores em cerca de 1–2 h. | Reciclagem pré-sináptica não prova que a conexão já faz a célula-alvo disparar. Não mede o tempo de busca nem parâmetros do núcleo coclear. |
| Via auditiva funcional | [Marrs & Spirou, 2012](https://pubmed.ncbi.nlm.nih.gov/22371481/). Em camundongo, sinapses do nervo auditivo no núcleo coclear ventral já funcionavam em E15; a conexão deste com o núcleo medial do corpo trapezoide apareceu pelo menos um dia depois. A função inicial antecede a audição aérea, embora já haja atividade espontânea. | Idades de desenvolvimento populacionais, não cronômetro da mesma Upro. Não sustenta que as primeiras conexões biológicas dependam de ouvir sons. |

## Proposta de teste, não parâmetro adotado

1. Manter timestamps das incidências e janela hebbiana do ensaio (1 ms provisório) independentes de avanço físico, duração de marcas e tempo pós-contato.
2. Registrar separadamente primeira incidência, início do avanço, primeiro contato, aceite e primeira passagem funcional; marcar também a condição sem alvo. Não confundir aceitação geométrica, transmissão e disparo.
3. Antes de um percurso longo, medir sensibilidade em avanço local com distâncias conhecidas e comparar apresentações espaçadas. Se houver crescimento entre apresentações, registrar qual estado local persiste; o pulso atual de 20 ms no controle com Mozart não demonstra persistência biológica.
4. Não extrapolar a velocidade periférica do camundongo pelo corredor macroscópico do SDOM. Para o replay, distinguir ritmo de exibição de tempo do modelo. Comparar procura com e sem recuo separadamente do aceite temporal.

## Velocidade enquanto a ponta avança

- [Mason & Wang (1997), Tabela 2](https://pmc.ncbi.nlm.nih.gov/articles/PMC6573162/#T2): via óptica de camundongos E15–17. Rastreamento da base do cone para não confundir movimento de filopódios com extensão do axônio. Médias por região de **50–58 µm/h** só durante avanço. No quiasma medial e no trato foram 51 e 50 µm/h durante avanço, mas 38 e 49 µm/h no total, respectivamente. Médias regionais semelhantes não implicam velocidade individual fixa.
- [Skaliora et al. (2000), Tabela 2](https://pmc.ncbi.nlm.nih.gov/articles/PMC6772677/): axônios talamocorticais em fatias embrionárias de camundongo, **42–55 µm/h** só durante avanço, comparando duas regiões. A taxa líquida foi 8–17 µm/h; houve avanço em cerca de 38% e 79% dos intervalos nas duas regiões, respectivamente.
- [Druckenbrod & Goodrich (2015), Figs. 6–7](https://pmc.ncbi.nlm.nih.gov/articles/PMC4682787/#F6): prolongamentos periféricos auditivos avançam, recuam e exploram perto de alvos; a média publicada inclui deslocamentos em diferentes direções. Não é uma medida condicionada ao avanço na via até o núcleo coclear.
- **Primeiro valor aprovado para o próximo ensaio (08/12/2026):** 0,8 µm/min (48 µm/h), proxy de desenvolvimento central de camundongo, não velocidade auditiva medida. São 25 min *em avanço* por 20 µm de comprimento acrescido, sem pausas nem recuo. Medir separadamente o tempo ativo, o comprimento acrescido, o retraído e o avanço líquido. Não igualar esse tempo ao da persistência de um sinal de crescimento nem ao do aceite.
 
A aprovação fixa somente o parâmetro do próximo ensaio. A velocidade é aplicada enquanto há avanço; não determina a fração de tempo ativo, a duração de uma marca, a velocidade de recuo ou o tempo de aceite. Nenhuma mudança de PCRT ou de replay está implícita nesta nota.

## Dois regimes espaciais aprovados para o próximo ensaio (08/12/2026)

- **Da origem até a saída da Cpro:** o crescimento guiado não é a variável do ensaio. A Upro aparece na origem e avança pelo trajeto com duração finita e acelerada. A taxa desse trecho ainda não foi fixada. É uma aproximação de implantação experimental, não uma velocidade biológica nem um trecho criado só pelo visualizador.
- **Após a saída da Cpro:** começa a exploração livre, com **0,8 µm/min apenas enquanto a ponta avança**. Pausas, recuos, marcas, contato e aceite permanecem distintos. Não determinar a chegada de antemão.
- Registrar separadamente nascimento, passos no trecho guiado, instante de saída e passos livres. Manter os horários nativos das incidências e não usar a aceleração do crescimento para zerar atrasos de propagação ou sincronizar as saídas. O replay deve refletir o que for registrado. A versão atual de transdução sem crescimento não muda.

## Aproximação entre a saída da Cpro e o núcleo (08/12/2026)

Esta revisão **substitui** a aplicação de 0,8 µm/min imediatamente após a saída da Cpro. Para viabilizar os jobs na VM, usar **6,25 µm/min** como primeiro valor no trecho de aproximação, cerca de **7,8×** o valor de referência do avanço livre. Uma rota nominal de 250 µm, em avanço contínuo, leva **40 min simulados**; curvatura e distância real podem variar. Não usar cronômetro para forçar contato, detecção nem aceite. Ao entrar na exploração local junto ao núcleo, usar **0,8 µm/min** em avanço ativo. A implementação deve declarar onde muda de regime e registrar o ponto e tempo de cada transição.

**O que se perde:** não usar o trecho acelerado para inferir duração biológica, amadurecimento, ordem ou sobrevivência de marcas que atravessem a aproximação. Registrar as marcas que nascerem/expirarem nesse trecho; não renovar, recalibrar ou esconder essas marcas só para compensar a aceleração. Preservar relógios de propagação, campo, marcas e aceite. O primeiro controle deve distinguir aproximação acelerada de exploração local e verificar contatos que ocorram antes da borda.

**Custo computacional:** 40 min simulados não garantem 40 min de execução. Medir tempo real e throughput num piloto curto na mesma VM, com a carga efetiva, e usar essa medida para estimar o job completo. Não percorrer o silêncio em passos finos vacantes apenas para avançar o relógio; quando possível, ir ao próximo evento sem pular vencimento de marca nem crescimento em curso. Sem meta de conexão ou rerun publicado por esta nota.
