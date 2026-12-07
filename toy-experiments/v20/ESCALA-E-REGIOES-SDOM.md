# Régua espacial do SDOM · primeiro mapa regional

**Estado:** proposta de referência geométrica para inspeção. Não muda parâmetros da PCRT, não constitui caminhos, não atualiza a interface e não torna a bancada anterior uma rodada comparável.

## Uma régua para tudo

- Unidade da cena e da PCRT: **milímetro**. Um cubo de indexação tem **0,020 mm** de lado e **0,000008 mm³**. Centros, trajetórias e campos podem ter posição fracionária de cubo. Um cubo de índice não é um volume de célula, nem um voxel de ressonância.
- Um mesmo referencial do robô, com **X positivo à direita, Y para frente, Z para cima**, e origem proposta no plano mediano ao nível da junção entre ponte e bulbo. Na cena Three.js, converter eixos apenas uma vez, por rotação, sem esticar. A interface pode enlarguecer um glifo para legibilidade, não a posição ou distância usada pelo modelo; declarar o glifo como simbólico.
- **64,52%** veio de uma razão entre contagens: 21.731 pontos transdutivos do robô por ouvido e 33.679 células do gânglio espiral na referência humana pediátrica [Makary et al., tabela 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC3214241/#Tab1). Usá-la também como razão volumétrica é a convenção adotada no modelo, não um resultado da literatura. Se a forma for reduzida uniformemente, o fator **linear** correspondente é **86,41%** (raiz cúbica); não aplicar 64,52% a cada eixo e não reduzir de novo regiões já em milímetros do robô.
- Os **100 mm** entre microfones são uma referência histórica do robô, não largura do SDOM nem diâmetro da cabeça. Cabeça externa, canais e posição dos microfones são geometria mecânica; só influenciam o áudio se a simulação acústica consumir essa mesma geometria. Não esticar o atlas para essa distância nem inflar a cabeça para esconder diferenças.
- O zoom e os recortes por região só mudam a câmera. A bancada legada com coordenadas normalizadas deve ser marcada sem escala comum, e não reinterpretada como uma trajetória em milímetros. A cena definitiva deve ler a mesma geometria da execução.

## Orçamento de volumes

| Referência | Humano | Projeção do modelo |
|---|---:|---:|
| Tecidos encefálicos sem cerebelo (2–4 semanas) | 398,40 cm³ | **257,06 cm³** |
| Hemisférios cerebrais (substância cinzenta e branca, não só córtex) | 370,69 cm³ | 239,18 cm³ |
| Região subcortical e tronco em conjunto (medida publicada separadamente) | 27,68 cm³ | 17,86 cm³ |
| Cada núcleo coclear (grupo 0–10 anos, n=4; não média neonatal) | 24 ± 2 mm³ | **15,49 mm³**, ~1,94 milhão de cubos |

As médias dos subtotais publicados têm pequena diferença de soma; não redistribuir a diferença entre regiões sem a máscara do atlas. Os dois núcleos somados são aproximadamente **0,012%** do volume de referência do SDOM. O cuboide 121 × 200 × 80 tinha esse volume local, mas era uma geometria de carga, não o contorno do núcleo. O volume de 257 cm³ é um orçamento de tecido, não o espaço intracraniano com cavidades ou o volume do casco. É equivalente a cerca de 32 bilhões de cubos: indexar sob demanda; nenhuma necessidade de alocar uma matriz densa.

Fontes: [Knickmeyer et al., tabela 3](https://pmc.ncbi.nlm.nih.gov/articles/PMC2884385/#T3) e [Sharma et al., tabela 1](https://asiindia.in/Previous-Issues/2014%20dec%20issue/Changing-population-of-neurons-and-glia-in-the-human_2014_Journal-of-the-Ana.pdf#page=4). Contagem de Ustr e densidade permanecem hipóteses separadas do volume.

## Separação de regiões do primeiro mapa

| Grupo | Onde entra no mapa | O que entra na PCRT agora |
|---|---|---|
| Cabeça e duas Utrds | Casco do robô com base plana; pavilhões elípticos posteriores; canal → microfone no fundo → cóclea mais interna, cada lado no mesmo referencial. | As duas Utrds. A geometria acústica frente/trás vai a um teste próprio, não decorre do desenho. |
| Tronco encefálico | Bulbo, ponte e mesencéfalo como referências. **Núcleos cocleares E/D nas laterais da junção ponte–bulbo**, não encostados na cóclea nem nos lobos. Delimitar núcleo inteiro e, dentro dele, zona de chegada. | Núcleos E/D e a região física de entrada definidos no protocolo. Sem ligação cruzada pronta. |
| Marcos centrais auditivos | Complexos olivares superiores, colículos inferiores e corpos geniculados mediais (tálamo). | Reservas geométricas para análise de percurso, não destinos programados nem evidência de que a relação cruzada surgiu. |
| Hemisférios cerebrais | Frontal, parietal, temporal e occipital de cada lado; ínsula separada. Reservar a região auditiva no temporal sem colapsar todo o lobo nela. | Contornos de referência; não semear Uints/Upros ou exigir uma função pelo nome da região. |
| Profundidade e limites | Tálamo e outras estruturas subcorticais separadas dos lobos. Ventrículos marcados como cavidades, não tecido. Cerebelo fora do SDOM desta fase conforme o recorte anterior. | Não ocupar ou ativar por omissão. |

Base para lobos e tronco: [dHCP – segmentação neonatal](https://pmc.ncbi.nlm.nih.gov/articles/PMC6783314/) e [atlas volumétrico de Schuh et al.](https://doi.gin.g-node.org/10.12751/g-node.d2b353/), com referência inicial proposta à **40ª semana pós-menstrual**. O atlas neonatal ancora o desenho macroscópico; a posição fina dos núcleos usa [mapeamento histológico humano de Sitek et al.](https://elifesciences.org/articles/48932) como referência relativa, **não** como coordenada neonatal exata. Não somar os pequenos núcleos ao tronco como se fossem volumes externos.

## O que medir para fechar o mapa

1. Fixar a máscara de referência neonatal, a transformação rígida para os eixos do robô e uma única conversão volumétrica. Conferir o volume medido após transformação e as dimensões globais resultantes, sem converter a antiga semiesfera de referência em contorno real.
2. Marcar em cortes axial, coronal e sagital a cóclea, a saída do trajeto coclear, a entrada e o centro dos dois núcleos, os limites do tronco e dos hemisférios. Medir separação entre os núcleos e distâncias do percurso pelas coordenadas da execução; não tirar medidas da imagem enfeitada.
3. Validar que ambos os núcleos cabem no tronco à escala, que os lados não foram invertidos, que as posições programadas da região não saem da máscara e que **1 mm = 50 cubos** na PCRT, no log e no replay. O zoom exterior pode mostrar o casco; dentro, a inspeção não deve depender dele.
4. Só depois usar o mapa inicial para rodar outra vez. Se mudar a geometria usada em condução, detecção ou campo, é uma rodada diferente; não remapear o replay antigo e chamá-lo de equivalente.
