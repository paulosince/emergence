# Criação de Uint pela Ustr: o que o NB mostra (19/12/2026)

Pedido do responsável (19/12/2026): pesquisar a geração de neurônios novos no adulto e tentar responder, a partir da pesquisa, três perguntas do item 6 (quando a rede cria; onde fica o "meio do caminho"; o que é "espaço disponível"), para comparar com as respostas dele.

Contexto dado pelo responsável: o uso da Ustr para criar Uint é uma **simplificação**, para não criar uma unidade a mais que não traria ganho à arquitetura.

## Leituras

| Fonte | Nível de leitura | Achados |
|---|---|---|
| Seri, García-Verdugo, McEwen e Alvarez-Buylla 2001, *J Neurosci* 21(18): 7153 (PMC6762987) | Texto integral (figuras não vistas) | Células da camada subgranular com características de astrócito (GFAP) "divide and generate new neurons under normal conditions or after the chemical removal of actively dividing cells". Cadeia: astrócito → célula D (precursor transitório, "probably") → neurônio granular. Células D "frequently localized adjacent to labeled astrocytes"; os neurônios novos ficam "in the granular cell layer close to the SGL–GCL border", isto é, perto de onde nasceram. Primeiros neurônios imaturos em 8 dias; maduros em 30 dias. Sem regra de espaçamento, densidade ou espaço disponível |
| Magnusson et al. 2020, *eLife* 9: e59733 (PMC7440914) | Texto integral (PMC) | Astrócitos fora dos nichos (estriado, córtex) entram em programa neurogênico quando cai a sinalização Notch, o que no NB acontece após lesão (AVC; Magnusson 2014, citado). Leva 2 a 4 semanas até o estado pré-divisão; "all astrocytes ... initiate a neurogenic program", mas só alguns chegam a dividir; no córtex, todos param antes. Neuroblastos aparecem em aglomerados no estriado medial. Sem distâncias, sem regra de território ou espaçamento. Córtex menos permissivo que estriado |
| Mu, Zhao, Toni, Yao e Gage 2015, *eLife* 4: e07871 (PMC4608052) | ~30% verbatim; restante por resumo | Sobrevivência do neurônio novo depende do NMDAR **da própria célula** numa janela de 2–3 semanas após o nascimento, logo depois das primeiras espinhas; sem NR1, a maioria morre antes de 4 semanas (cita Tashiro et al. 2006, não lido). "the connections between newly recruited members and their old counterparts are survivors of a selection process depending upon neuronal activity patterns" |
| Toni et al. 2008, *Nat Neurosci* 11: 901 (PMC2572641) | ~50% verbatim (introdução, resultados, discussão) | Os botões do neurônio novo primeiro compartilham alvos que já existem e depois ficam com alvo próprio; os autores levantam a possibilidade de competição por alvos ("may compete") |
| Toni et al. 2007, *Nat Neurosci* 10: 727 | Só trechos de busca, não lido | Filopódios do neurônio novo com ponta a até 200 nm de botões que já faziam sinapse com outros neurônios. **Não conferido** |
| Tashiro et al. 2006, *Nature* 442: 929 | Não lido (só citação em Mu 2015 e trechos de busca) | — |

## O que o NB faz (resumo)

1. Células com características de astrócito geram neurônios no adulto, nos nichos (hipocampo, zona subventricular) e, após lesão, também fora deles. **Apoio parcial** à simplificação Ustr → Uint.
2. O neurônio novo nasce **perto da célula que o gerou** (hipocampo: na base da camada granular, junto ao astrócito de origem).
3. No NB, o neurônio **não é criado para uma coincidência específica**. É gerado (de forma contínua nos nichos, ou após lesão) e depois **selecionado pela atividade**: sobrevive se a própria atividade (NMDAR) ocorrer numa janela de 2–3 semanas; caso contrário, morre.
4. O neurônio novo se liga primeiro a terminais que já existem e compete por eles.
5. Não encontrei regra de espaçamento, densidade ou "espaço disponível" para a posição do neurônio novo.

## Tentativa de resposta às três perguntas (assistente; para comparar com o responsável)

| Pergunta | Resposta a partir da pesquisa | Natureza |
|---|---|---|
| 1. Quando a rede cria uma Uint nova | O NB não cria sob demanda; cria e seleciona. Equivalente funcional: a rede cria quando a busca não encontra Uint que atenda ao requisito; a Uint nova **só sobrevive se a coincidência se confirmar** (aceite e disparo) dentro de uma janela, senão é removida | Divergência declarada (sob demanda × geração contínua); seleção pela atividade é do NB |
| 2. Onde fica o "meio do caminho" | No NB, o neurônio nasce junto da célula geradora. Equivalente: a Uint nasce na posição da Ustr que a cria. Qual Ustr: a que tem **tempos de ida e volta mais equilibrados** até as Upros do grupo (coerente com distância medida por tempo, S-11) | Posição junto à geradora: NB. Escolha pelo equilíbrio de tempos: inferência nossa |
| 3. O que é "espaço disponível" | Não encontrado no NB. Proposta mínima: o volume não estar ocupado por outra unidade (exclusão geométrica), sem regra de espaçamento extra | Inferência nossa, sem bibliografia |

Nada disto foi decidido; decisões são do responsável.

Decisões posteriores (19/12/2026): respostas 1 a 3 aprovadas, com emenda da 2 — sem localização precisa nem "tempos equilibrados"; a Uint nasce numa Ustr da região central de conexão, sorteada (S-50 a S-55 em settings-fontes.md).
