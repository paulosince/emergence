# Alcance e capacidade de apoio da Ustr — investigação NB

**29/12/2026 · decisão vinculada a S-75/S-76.** Pergunta do responsável: existe tanto uma distância quanto uma quantidade de Uints por Ustr; os parâmetros devem decorrer da investigação do substrato neurobiológico. Paulo aprovou a proposta de calibração às 14h30 BRT. Não equivale a afirmar que uma Ustr é um astrócito ou uma Uint é um neurônio.

## 1. O fenômeno e as medidas que não devem ser confundidas

- Alcance anatômico de um astrócito individual (território dos processos); distância entre centros de somas; contato de um processo com um soma; alcance fisiológico de sinalização; e quantidade de células influenciadas não são uma única grandeza.
- A quantidade de somas abrangidos por um domínio anatômico pode servir de proxy para uma primeira capacidade de apoio a Uints neste modelo; não é medida de limite de neurogênese, simultaneidade de atendimento nem de todos os neurônios influenciáveis por sinapses.
- Volume livre para criação, alcance espacial e capacidade de Ustr são condições distintas.

## 2. Evidências primárias consultadas

| Fonte | Achado relevante | Método e limites |
|---|---|---|
| [Bushong et al. (2002), J Neurosci](https://pmc.ncbi.nlm.nih.gov/articles/PMC6757596/) | Volume médio de domínio em CA1 stratum radiatum de rato: 65.900 ± 3.200 µm³. O diâmetro da esfera de igual volume é aproximadamente 50,1 µm. | Artigo integral consultado em levantamento anterior. Preenchimento de astrócitos individuais e reconstrução tridimensional; territórios não perfeitamente esféricos e distintos por região. Base original da decisão S-62 (50 µm de diâmetro). |
| [Halassa et al. (2007), Synaptic Islands Defined by the Territory of a Single Astrocyte](https://pmc.ncbi.nlm.nih.gov/articles/PMC6672436/), seções de métodos e resultados, figs. 1–3 | No córtex de camundongos, média de 4 somas neuronais envolvidos por astrócito e máximo observado de 8. O proxy de 300–600 segmentos dendríticos não é contagem de somas. | Integral, reconstrução 3D e marcadores celulares; critério de inclusão: contato de astrócito com pelo menos metade da superfície do soma; animais 6–12 semanas. Região distinta do núcleo coclear. Não mede capacidade de criação ou atendimento funcional máximo. |
| [Refaeli et al. (2021), Glia, DOI 10.1002/glia.24044](https://doi.org/10.1002/glia.24044) | Quase 14 neurônios piramidais por domínio em CA1; cerca de 5 neurônios excitatórios por domínio na amígdala. | Resumo e trechos de texto, >30 mil astrócitos visualizados com CLARITY. Variação por posição e região. Não autoriza teto universal de 14 nem confundir somas com quantidade de sinapses. |
| [Valderrama-Canales et al. (1993), Astrocyte cytoarchitecture in cochlear nuclei of the rat](https://pubmed.ncbi.nlm.nih.gov/8265113/) | Morfologia e organização astroglial, e sua relação com neurônios, diferem entre as três subdivisões do núcleo coclear. | Resumo, imunomarcação GFAP; não fornece no resumo contagem de somas por astrócito nem alcance de criação. Especificidade regional reforça cautela na inferência. |
| [Neuron–astrocyte interactions in the medial nucleus of the trapezoid body (2010)](https://pmc.ncbi.nlm.nih.gov/articles/PMC2888059/) | Evidência de interação local na via auditiva: interferir na sinalização de Ca²⁺ de astrócitos reduziu a ocorrência de correntes lentas em neurônios a 20–50 µm (1/6), em comparação aos >50 µm (4/6). | Trechos de resultados no índice e página editorial. MNTB, não núcleo coclear; manipulação experimental não estabelece raio geométrico universal, nem limite de neurogênese ou capacidade de suporte. |
| [Yao et al. (2023), Nature](https://www.nature.com/articles/s41586-023-06812-z) | Subtipo Astro-NT 5217 inclui os núcleos cocleares dorsal e ventral e outras regiões. | Trecho da classificação transcriptômica. Não mede a capacidade por astrócito; a distribuição de tipos não substitui evidência da função. |

Não encontramos ainda medição direta de um teto de somas atendidos por astrócito especificamente no núcleo coclear. Não tomar estimativa atlas de proporção neurônios/astrócitos como medida de capacidade de uma unidade individual.

## 3. Mínimos funcionais e abstração

- Uma Ustr precisa ter alcance de ação limitado, capacidade finita e acesso a volume físico para mediar a formação de uma Uint. Buscar nova mediadora/volume e expandir a rede conforme necessidade local, se estes recursos forem insuficientes.
- Manter território esférico de **50 µm de diâmetro** e usar seu raio de **25 µm** como alcance de criação da Uint (distância espacial de referência). É uma derivação geométrica de S-62 e uma abstração funcional candidata, não um limite fisiológico medido no núcleo coclear. Não alterar a regra S-65 de conexão Ustr↔Ustr por sobreposição de territórios; criação não equivale a alcance de todos os sinais dispersos.
- **8 Uints por Ustr** como capacidade inicial do modelo: máximo de somas anatômicos observado por Halassa na amostra cortical, aceito como parâmetro de calibração. Não é um limite biológico universal. Alternativas de teste: **4 e 14**, ancoradas nas médias relatadas no córtex/hipocampo, sem adotar simultaneamente três regras.
- Preservar distância, capacidade e ocupação como verificações independentes. Forma, mecanismos de processos finos, neurogênese e coordenação celular reais não são reproduzidos literalmente.

## 4. Teste de impacto e condição de revisão

Comparar capacidades 4/8/14 em configurações pareadas sem modificar outras regras; observar nascimento, volume indisponível, saturação da capacidade, necessidade de novas Ustrs, deslocamentos, relações efetivamente constituídas, participantes e instantes de disparo. Verificar não localidade, ausência de criação por oráculo, não confundir custo ou cobertura com reconhecimento. Se a restrição mudar fenômenos relevantes, registrar e revisar; não buscar um teto para produzir o resultado desejado. Os parâmetros foram aprovados agora, mas os ensaios científicos ainda não foram executados e o mecanismo de expansão ainda aguarda formalização das demais regras.

[Registro oficial de settings](settings-fontes.md) · [log E25](../oficial-rust/LOG-EXPERIMENTAL.md).
