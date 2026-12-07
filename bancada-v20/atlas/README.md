# Mapa de escala do SDOM

Geometria-base do espaço da V20, em milímetros, no seletor oficial. O switch ao lado dos gestos oculta só a anatomia desenhada, nunca move nem redimensiona unidades. O estado de apresentação mostra a população inicial provisória (abaixo), sem rodada. A antiga bancada normalizada permanece arquivada e não é sobreposta a esta geometria. Em **Ajustes → Tronco e núcleos** vê-se o detalhe; a vista geral mostra também o casco do robô quando a câmera está do lado de fora.

## Fonte e transformação

Atlas neonatal dHCP de 40 semanas pós-menstruais: Schuh et al. [preprint](https://doi.org/10.1101/251512), [dataset](https://doi.gin.g-node.org/10.12751/g-node.d2b353/); distribuído por [TemplateFlow](https://www.templateflow.org/templates/dhcpVol/), **CC BY 4.0**. Usamos a segmentação volumétrica rotulada. Fonte material: `tpl-dhcpVol/cohort-40/tpl-dhcpVol_cohort-40_desc-structures_dseg.nii.gz` e sua [tabela de rótulos](https://templateflow.s3.amazonaws.com/tpl-dhcpVol/tpl-dhcpVol_desc-structures_dseg.tsv). O exportador agrupa as classes em frontal, parietal, temporal, occipital, ínsula, cíngulo, subcortical, tálamo, tronco e ventrículos. Gera superfícies simplificadas, sem cerebelo; os ventrículos são cavidades de referência e não contam como tecido.

A máscara selecionada do atlas soma 321,5905 cm³. Aplicamos **um fator linear de 0,9280676** à geometria inteira para o orçamento combinado de **257,0645 cm³** do SDOM, derivado separadamente de Knickmeyer et al. e da convenção de volume da CLEAR. Não se aplicou outro fator de escala no renderizador. Após conversão, a extensão da máscara é de cerca de **80,7 × 101,2 × 84,5 mm**; não é a dimensão do casco nem a distância entre microfones. A simplificação das superfícies não é usada para recalcular o volume ou para simular ocupação.

## O que não vem da segmentação

Os dois núcleos cocleares (* na legenda) são volumes de referência equivalentes a 15,49 mm³ cada. Posições aproximadas junto à junção ponte–bulbo, apoiadas na topografia humana descrita em [Sitek et al.](https://elifesciences.org/articles/48932), mas não segmentadas ou medidas no atlas neonatal. As cócleas, os canais, os microfones e o casco têm geometria provisória do robô, incluindo os 100 mm históricos entre os microfones. As proporções e limites dessas peças não são anatomia do atlas. O desenho do pavilhão não produz efeito acústico no mapa.

Para reproduzir: coloque o arquivo de segmentação em `structures.nii.gz` ao lado de `exportar.py` e execute com nibabel, NumPy, SciPy e scikit-image. O resultado inclui o SHA-256 do arquivo de entrada. Para o arquivo derivado do atlas, preservamos atribuição conforme a [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## População inicial de Ustrs (inspeção, sem rodada)

**106.500 por núcleo**, cenário de inspeção retomado da bancada, não um valor biológico medido nem uma calibração consolidada da V20. A contagem, as sementes independentes de E/D e a regra estão em `../ustr-iniciais.js`. Centros em milímetros nos mesmos elipsoides do atlas. Há um gradiente contínuo (densidade teórica de até 2:1 entre extremos) com entrada presumida na face lateral, voltada ao lado da cóclea. Não há demarcação histológica específica da entrada no atlas. O sorteio não impõe distância mínima, contatos ou territórios; não cria Upros, Uints ou ligações cruzadas. Nenhuma coordenada da bancada normalizada foi reaproveitada.

A cena 3D e a projeção 2D mostram subconjuntos dos mesmos centros, aumentando a amostra visual com o zoom; isso não altera a população. Há um tamanho mínimo de desenho na tela para visibilidade. Ocultar as regiões não oculta as Ustrs. A distribuição pode ser reproduzida a partir dos parâmetros, sem rodar a PCRT.
