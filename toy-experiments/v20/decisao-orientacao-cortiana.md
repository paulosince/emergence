# V20 — Decisão metodológica: orientação espacial do órgão de Corti

**Data:** 08/12/2026. **Origem:** decisão do responsável (Paulo Rogério da Silva), após revisão da orientação da cóclea no SDOM. **Estatuto:** decisão de modelagem, não resultado experimental nem equivalência demonstrada.

## Decisão

Manter a orientação da geometria coclear herdada da V19 na V20. Não reproduzir a orientação anatômica humana apenas por fidelidade morfológica. Justificar expressamente a divergência no método e, oportunamente, no artigo.

## Referência neurobiológica e divergência

Na cóclea humana, o modíolo termina basalmente junto ao meato acústico interno; seu ápice aponta anterolateralmente e inferiormente. As fibras aferentes provenientes do órgão de Corti convergem pelo modíolo e saem pela base. A geometria visual da V20 reaproveita a nuvem coclear da V19 por translação e reflexão bilateral, sem rotação anatômica adicional. O eixo basal–apical preserva a orientação lateral geral, mas não reproduz deliberadamente todas as inclinações anatômicas humanas.

Referências consultadas para a descrição anatômica:
- *Comprehensive microsurgical anatomy of the middle cranial fossa: Part I—Osseous and meningeal anatomy*, seção Cochlea: https://pmc.ncbi.nlm.nih.gov/articles/PMC10080110/
- Behrbohm et al., *Ear, Nose, and Throat Diseases*, figura 1.17: https://thieme-webshop.cstatic.io/media/36/97/41/1747828778/9783131702142_sample_pages.pdf
- Código auditado: [geometria-coclear.js](https://github.com/paulosince/emergence/blob/c635a2869a09d0277036e391a5d2cfb2e37dc5fb/bancada-v20/geometria-coclear.js); [feixe-coclear.js](https://github.com/paulosince/emergence/blob/c635a2869a09d0277036e391a5d2cfb2e37dc5fb/bancada-v20/feixe-coclear.js).

## Justificativa e limites

A referência neurobiológica informa a arquitetura, mas não estabelece a reprodução de toda particularidade morfológica como requisito. O objeto da investigação é a constituição autônoma de unidades e relações temporotopológicas, em arquitetura agnóstica de substrato. A orientação absoluta da espiral em relação aos eixos da cabeça não foi identificada como condição necessária desse fenômeno.

Uma rotação rígida preserva distâncias internas e relações geométricas intrínsecas da espiral; não preserva necessariamente distâncias em relação às estruturas externas fixas. Logo, **não se afirma equivalência operacional entre a geometria atual e a humana**, nem irrelevância geral da orientação espacial.

Preservar a identidade e a organização das 64 faixas de frequência, as relações temporotopológicas relevantes e a possibilidade de convergência. A decisão deverá ser reavaliada se houver evidência de dependência de distâncias/latências aferentes, vizinhanças entre faixas, topologia de chegada aos núcleos cocleares ou integração binaural em relação à orientação escolhida.

Não há teste de equivalência por rotação nesta decisão. As guias visuais das Cpros não são trajetórias operacionais da PCRT nem evidência de propagação. Não se modifica código, parâmetros, registros anteriores ou resultados por meio deste documento.

## Rastreabilidade para o artigo

Registrar como **divergência morfológica deliberada, metodologicamente justificada, com equivalência funcional ainda não demonstrada**, e não como reprodução anatômica integral nem como propriedade comprovadamente dispensável.

Diretriz aplicável: [Metodologia do programa CLEAR](../../../docs/program-methodology.md), em particular mínimos constitutivos e funcionais e regra de divergência e simplificação.
