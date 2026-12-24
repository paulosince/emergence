# Tamanhos dos corpos no NB (T24) · 19/12/2026

Para que serve: escolher os tamanhos de Uint, Upro, filopódio e corpo da Ustr para as caixas de presença (AABB) da T24. A regra é do responsável: "Nunca maior que no NB". Nenhum valor abaixo foi decidido; a escolha é de Paulo.

Os diâmetros "de esfera equivalente" são **conta nossa**, feita a partir de área ou volume publicados. Ela supõe um corpo esférico, o que é só aproximado.

## Corpo do neurônio (Uint)

| Fonte | O que foi lido | Medida | Conta nossa | Confiança |
|---|---|---|---|---|
| Spirou et al. 2023, *eLife* (PMC10435236). Camundongo, núcleo coclear, microscopia eletrônica de blocos seriados | ~11% do texto | Área de superfície do corpo da célula *bushy* globular: 1352 µm² | esfera ≈ 20,7 µm | alta no número; média na equivalência |
| Ngodup et al. 2020, *eLife* (PMC7744103). Camundongo, núcleo coclear | ~23% do texto | Volume do corpo: estrelada L 1826,6 µm³; estrelada D 4289,5 µm³ | ≈ 15,2 µm e ≈ 20,2 µm | alta no número; média na equivalência |
| Wallace et al. 2021, *Front Neural Circuits* (PMC8592287). Colículo inferior | ~25% do texto | Área do corpo em corte: 53–308 µm² | ≈ 8–20 µm | média, porque é área de corte e não volume |
| Liu et al. 2021, *Front Cell Neurosci* (PMC8008129). Nervo auditivo humano | ~40k de 195k caracteres lidos na íntegra | Tamanho do corpo do gânglio espiral: **não encontrado** no trecho lido; só as proporções de células grandes (87–97%) e pequenas (3–13%) | — | — |

Faixa no NB auditivo lido: cerca de **8 a 21 µm** de diâmetro.

## Upro (axônio e dendrito)

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Liewald et al. 2014, *Biol Cybern* 108:541 (PMC4228120). Humano e macaco | ~35% na íntegra | Axônios **mielinizados**, diâmetro interno: médias 0,45–1,34 µm; faixa 0,16–9 µm. Axônios sem mielina não foram medidos | alta |
| Liu et al. 2021 (PMC8008129). Nervo auditivo humano | parte central lida em 20/12 por citação literal do serviço de leitura (não conferida no texto bruto) | Fibras radiais mielinizadas: "Their fiber diameter was around 2 μm." Fibras radiais sem mielina: "They have a diameter of less than 0.5μm." Trecho sem mielina sob a habenula perforata: "~20–30 μm" de comprimento, "with fibers having a diameter around 1μm"; no canal, "the neurite diameter diminished to around 0.5 μm". Sem n, média ou desvio. O texto não traz tamanho do corpo do gânglio espiral | **média**: os números existem no texto, mas são aproximados ("around", "less than") e a citação veio do serviço de leitura |
| Kelly et al. 2026, *Sci Adv* 12(37):eaec4911 (PMC13564900). Células granulares do giro denteado, camundongo, microscopia de expansão | ~40k de 136k caracteres na íntegra | Dendrito: 0,80 ± 0,07 µm (1–100 µm do corpo); 0,62 ± 0,08 (100–200 µm); 0,54 ± 0,07 (> 200 µm). n = 6 dendritos, 5 células, 4 animais. O texto não diz se ± é desvio-padrão ou erro-padrão | alta nos números; um só tipo celular |
| Kasthuri et al. 2015, *Cell* 162:648 (sem cópia no PMC) | não lido | Axônios sem mielina e dendritos do córtex: **não obtido**. Em 20/12 o site da Cell não está liberado na rede desta sessão. Há uma cópia em página de curso universitário, que não usamos por não ser do editor | — |

## Filopódio

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Atherton et al. 2022, *J Cell Sci* 135:jcs259234 (PMC9016625). Cones de crescimento de hipocampo de camundongo em cultura, tomografia crio-eletrônica | ~54% na íntegra | "Smaller filopodial extensions (< 400 nm diameter) contained a single F-actin bundle"; os maiores têm 2–3 feixes. **Sem diâmetro médio** | alta no limite; não é uma média |

Leituras de 20/12 em busca de um diâmetro típico (não encontrado):
- Atherton et al., versão bioRxiv 2021.08.06.455451v1 (mesmo estudo), texto principal e legendas: o único diâmetro em nm é o "less than ∼400 nm". O feixe de actina mede em média 11,6 ± 1,7 (DP) filamentos de largura e 6,4 ± 1,2 de altura (n = 14 feixes, 4 tomogramas), com 12,1 ± 1,2 nm entre filamentos (n = 60). Conta nossa: feixe de cerca de 140 × 77 nm, sem a membrana; é estimativa, não medida do filopódio.
- Bray e Chapman 1985, *J Neurosci* 5:3204 (texto integral, OCR com erros): sem diâmetro de microespícula; comprimento médio 6,89 ± 0,42 µm (EPM, n = 81, gânglio de pintinho).
- Portera-Cailliau, Pan e Yuste 2003, *J Neurosci* 23:7129 (até o meio dos Resultados): sem diâmetro.

## Corpo da Ustr (astrócito)

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Bushong et al. 2002, *J Neurosci* 22:183, texto lido em 20/12 (cerca de 83%, até a referência 23) | quase integral | "Astrocytes were chosen for dye injection based on the shape (rounded to oval) and size (7–9 μm in diameter) of their soma." É **critério de escolha**, não medição da população. O artigo não traz outra medida do corpo. **Correção:** a faixa "7–11 µm" anotada em 19/12 veio de trecho de busca e não confere com o texto, que diz 7–9 µm | alta no texto; baixa como tamanho típico |
| PMC4468969, legenda da Figura 1 | **só trecho de resultado de busca** | astrócito identificado por corpo "with diameter <10 μm" | baixa |
| Munger et al. 2022, *J Comp Neurol* 530:3106 (PMC9588662). Córtex pré-frontal de primatas, estereologia (nucleator, 6 raios) | texto lido em 20/12 até a referência 40, com tabelas e legendas | Volume do corpo, média ± DP (n animais), Tabela 4. Camada I, GFAP: macaco 356 ± 25 (6), babuíno 431 ± 56 (6), chimpanzé 388 ± 116 (7), humano 597 ± 89 (6) µm³. Substância branca, GFAP: 157 a 418 µm³; EAAT2: 91 a 146 µm³. Conta nossa (esfera de mesmo volume): GFAP camada I ≈ 8,8 a 10,5 µm; substância branca GFAP ≈ 6,7 a 9,3 µm; EAAT2 ≈ 5,6 a 6,5 µm | alta nos números; média na esfera equivalente. É primata, não roedor, e o tamanho depende do marcador usado |
| Bushong et al. 2002 (PMC6757596) | integral (figuras não vistas) | território de 65.900 µm³ (≈ 50 µm, S-62); o diâmetro do corpo **não** foi registrado na nossa leitura | — |

## Território da Ustr

Decisão de Paulo (19/12/2026): **o território da Ustr (50 µm, S-62) é presença** e entra na T24.

## Tentativas de 20/12 que não deram resultado
- Kasthuri 2015, de novo depois da liberação do site da Cell por Paulo: a rede desta sessão ainda recusa o site (a liberação talvez só valha para sessões novas), e o serviço de leitura também falhou no site.
- Corpo do astrócito medido em população: obtido em primatas (Munger 2022, acima). Em roedor, a página da *Glia* (Wiley, 2024) e a da *Nature* (Elabbady et al., células do córtex de camundongo) falharam no próprio site; páginas do PMC e da Europe PMC ficaram temporariamente indisponíveis pelo limite do serviço de leitura (não do site).

## Afinamento nas divisões da Upro (20/12)

Paulo decidiu (20/12) que a espessura da Upro muda a cada divisão do ramo. Leituras sobre quanto os ramos filhos afinam:

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Kubota et al. 2011, *Sci Rep* 1:89 (PMC3216575). Rato Wistar de 19 a 23 dias, córtex, quatro tipos de interneurônio, reconstrução por microscopia eletrônica | texto integral, tabelas e legendas (sem as imagens das figuras e das equações) | "the cross-sectional area of parent dendrites matched well with the summed cross-sectional areas of the two daughter branches". Índice de conservação da área na microscopia eletrônica (Tabela 2): Martinotti 0,93 ± 0,15 (n = 7 divisões); cesto de disparo rápido 1,08 ± 0,29 (7); duplo buquê 1,07 ± 0,21 (11); cesto grande 1,03 ± 0,31 (10). O índice de conservação de condutância (a premissa da regra 3/2 de Rall) ficou mais longe de 1: 1,12 a 1,24. O texto não diz se ± é desvio-padrão ou erro-padrão. "Dendritic thickness steeply tapered over the first 50 µm of dendrite, where bifurcations were frequently found." | alta nos números; média na generalização (n pequeno, só interneurônios de rato jovem) |
| Liao, Liang e Howard 2021, *PNAS* (preprint bioRxiv 2020.04.13.039388v2). *Drosophila*, neurônio sensorial de classe IV | texto principal, legendas e métodos (sem tabelas, equações e referências) | Expoente médio da relação pai-filhos 2,40 ± 0,80 (média ± DP, 31 larvas) ao longo do desenvolvimento; num estágio, 7,2 com DP 8,8 (253 divisões, 6 células). Diâmetro mínimo dos ramos terminais: 240 nm. Os autores dizem que os dados não seguem Rall, da Vinci nem Murray com precisão | média; inseto, não mamífero |

Conta nossa: se a área se conserva e os dois filhos são iguais, cada filho tem a espessura do pai dividida por √2, cerca de 71%. Pela regra 3/2 de Rall, cerca de 63%.

## Espessura mínima e corpo do neurônio em outros tipos celulares (20/12)

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Fiala e Harris 1999, "Dendrite structure", cap. 1, pp. 1–34 (livro *Dendrites*, Oxford; cópia no site do laboratório da autora) | capítulo inteiro; a Tabela 1.1 veio achatada pela extração, então o alinhamento das colunas é inferido | Diâmetro distal dos dendritos (µm): célula granular do cerebelo (gato) 0,2–2; amácrina estrelada (macaco) 0,2–2; granular do giro denteado (rato) 0,5–1; CA1 (rato) basais 0,5–1, *stratum radiatum* 0,25–1, *lacunosum-moleculare* 0,25–1; globo pálido (humano) 0,3–0,5; Purkinje (cobaia) 0,8–2,2; motoneurônio (gato) 0,5–1,5. A primeira coluna parece ser o diâmetro do corpo (µm): 7, 9, 14, 21, 25, 33, 35 e 58 nos mesmos tipos | média: números do texto, colunas inferidas |
| Harris e Spacek, "Dendrite structure" (edição posterior do mesmo capítulo) | quase todo o texto; tabelas não vieram | "In thin dendrites (<0.5 [µ]m diameter)…" e "The diameter of dendrites at their origin from the cell body is proportional to the diameter of the cell body." | média; sem valor mínimo |

## O que falta para fechar com texto lido
- Kasthuri 2015 (PDF da Cell): axônios sem mielina e dendritos do córtex.
- Liu 2021, parte central do texto: diâmetros das fibras do nervo auditivo humano.
- Diâmetro do corpo do astrócito com texto lido (Bushong, Martone e Ellisman 2004; PMC4468969).
