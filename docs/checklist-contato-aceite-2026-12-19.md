# Checklist da discussão de contato, aceite e guia (reorganizada em 19/12/2026, aprovação do Paulo: "Ok")

[Decisões e fontes](settings-fontes.md) · [Conferência matemática de 19/12](settings-calculos.md). Os itens fechados registram decisões de projeto. Implementação e validação são etapas separadas.

| # | Item | Situação |
|---|---|---|
| 1 | Janela Hebbiana | Fechado |
| 2 | Vida da marca e parâmetros (marca 24 h, dois contadores, sem extensão de vida ou alteração de estabilidade antes do aceite (S-46); guia, velocidades, tempos) | Fechado em 19/12 (S-01 a S-18) |
| 2b | Regulação da estabilidade (classes, reforço, decaimento) — separado do item 2 | **Fechado em 19/12** (S-19 a S-35; S-33 a S-35 como calibração) |
| 3 | Idas e voltas na rede de Ustr (inclui velocidade de propagação) | **Fechado em 19/12**: distância pela ida e volta (S-11), 60 µm/s nominais, propagação regenerativa (S-36). O tempo por unidade é arredondado para cima (S-37), com velocidade efetiva de 59,988 µm/s |
| 4 | Filopódios na região | **Fechado em 19/12**: comprimento 3 µm (S-38, S-39); direção sorteada com chance igual (S-40); duração sorteada entre 5 e 10 min (S-41); quantidade sorteada de 1 a 6 a cada exploração (S-42, calibração); após contato com aceite, os demais recolhem |
| 5 | Casos de borda do aceite | **Fechado em 19/12**: aceite sim/não pela janela de 100 ms; estabilidade inicial de 0,1 (borda) a 0,5 (diferença zero), [exponencial normalizada](settings-calculos.md#aceite) com parâmetro de 33 ms (S-43, S-47, S-48); confiança inicial 0,1 na mesma escala inteira (S-44, S-45); repetições antes do aceite sem efeito (S-46); conta a primeira emissão (S-49) |
| 6 | Criação de Uint pela Ustr | **Fechado em 19/12**: sob demanda, sem Uints prévias (S-50); nasce numa Ustr da região central de conexão, sem localização precisa (S-51), sorteada entre as da região (S-54); espaço disponível = volume livre (S-52); vive enquanto vigora o prazo de conexão do grupo (S-53); com conexão parcial, continua com as ligações que tem (S-55) |
| 7 | Autorreconhecimento de ramos | **Fechado em 19/12**: vale só entre ramos no revezamento Upro↔Upro, pela referência de origem (S-57); autapses (Upro na Uint de origem) permitidas (S-56) |
| 8 | Ustr como origem de Upro | **Fechado em 19/12**: já coberto pela dispersão de partículas; a Ustr não é origem nem destino de Upro (S-58) |
| 9 | Refazer a matriz de conexões | **Fechado em 19/12**: [matriz-conexoes-2026-12-19.md](matriz-conexoes-2026-12-19.md); Utrd só com Upro (S-60); ligação entre Ustrs por registro explícito a partir de qualquer sobreposição de territórios de 50 µm (S-61, S-62, S-64, S-65); Ustr cria Ustr para expandir (S-59) |
| 10 | Revezamento Upro↔Upro | **Adiado em 19/12** pelo responsável: estudar o interneurônio mais a fundo mais adiante ("Se não precisamos, deixemos o interneurônio mais pra frente") |
| 11 | Diferenças da V20.3 | **Fechado em 19/12**: registro aprovado em [diferencas-v20-3-2026-12-19.md](diferencas-v20-3-2026-12-19.md), sem mudar a V20.3; tangência Upro→Uint conta (S-66) |
| 12 | Apreciação do T23 (PR #31) | **Fechado em 19/12**: T23 aprovado como caracterização; placar 23/70; T24 autorizada |
| 13 | GPU para T21/T22 | **Fechado em 19/12**: CPU por ora (só ouvidos); decisão sobre GPU adiada para o bloco I (desempenho), quando houver motor para medir. Opções gratuitas pesquisadas (Kaggle, Colab, Modal, Lightning, Studio Lab); Modal é a candidata por preservar a regra de rodar pelo GitHub Actions |
| 14 | Leituras bloqueadas | **Fechado em 19/12**: lista entregue ao responsável para pesquisa ([leituras-bloqueadas-2026-12-19.md](leituras-bloqueadas-2026-12-19.md)); leitura dos PDFs quando chegarem |

Geometria do "meio do caminho": decidida em S-51 (detalhes em aberto no item 6).

Para depois da T24 (responsável, 19/12/2026): plasticidade da rede de Ustr (S-63).
Mais adiante (responsável, 19/12/2026): revezamento Upro↔Upro / interneurônio (item 10).
