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
| Liu et al. 2021 (PMC8008129). Nervo auditivo humano | só por **resumo de modelo**, que se contradiz | Fibras radiais mielinizadas "around 2 μm"; fibras sem mielina "less than 0.5 μm"; trecho sem mielina "around 1 μm". Sem n, média ou desvio | **baixa: não usar sem ler o texto** |
| Kelly et al. 2026, *Sci Adv* 12(37):eaec4911 (PMC13564900). Células granulares do giro denteado, camundongo, microscopia de expansão | ~40k de 136k caracteres na íntegra | Dendrito: 0,80 ± 0,07 µm (1–100 µm do corpo); 0,62 ± 0,08 (100–200 µm); 0,54 ± 0,07 (> 200 µm). n = 6 dendritos, 5 células, 4 animais. O texto não diz se ± é desvio-padrão ou erro-padrão | alta nos números; um só tipo celular |
| Kasthuri et al. 2015, *Cell* 162:648 (sem cópia no PMC) | não lido | Axônios sem mielina e dendritos do córtex: **não obtido**. Há PDF gratuito no site da Cell, ainda não buscado | — |

## Filopódio

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Atherton et al. 2022, *J Cell Sci* 135:jcs259234 (PMC9016625). Cones de crescimento de hipocampo de camundongo em cultura, tomografia crio-eletrônica | ~54% na íntegra | "Smaller filopodial extensions (< 400 nm diameter) contained a single F-actin bundle"; os maiores têm 2–3 feixes. **Sem diâmetro médio** | alta no limite; não é uma média |

## Corpo da Ustr (astrócito)

| Fonte | O que foi lido | Medida | Confiança |
|---|---|---|---|
| Bushong et al., método citado em página de busca (CA1, *stratum radiatum*) | **só trecho de resultado de busca** | Astrócitos escolhidos para injeção com corpo de "approx. 7–11 µm" (critério de escolha, não levantamento) | baixa |
| PMC4468969, legenda da Figura 1 | **só trecho de resultado de busca** | astrócito identificado por corpo "with diameter <10 μm" | baixa |
| Bushong et al. 2002 (PMC6757596) | integral (figuras não vistas) | território de 65.900 µm³ (≈ 50 µm, S-62); o diâmetro do corpo **não** foi registrado na nossa leitura | — |

## Território da Ustr

Decisão de Paulo (19/12/2026): **o território da Ustr (50 µm, S-62) é presença** e entra na T24.

## O que falta para fechar com texto lido
- Kasthuri 2015 (PDF da Cell): axônios sem mielina e dendritos do córtex.
- Liu 2021, parte central do texto: diâmetros das fibras do nervo auditivo humano.
- Diâmetro do corpo do astrócito com texto lido (Bushong, Martone e Ellisman 2004; PMC4468969).
