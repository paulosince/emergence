# Ensaio independente: nove ataques de BWV 565 — V18

29/12/2026. Estímulo `bwv565-9-notas-v4-estereo.wav` aprovado por Paulo.
Este ensaio testa **propriedades das incidências transdutivas**, não a constituição
de uma representação, nem reconhecimento pelo Sdom, nem a V21. Nenhuma regra
do motor ou código de frontend foi alterado.

## Reprodução e rastreabilidade
- Fonte musical: [Bach-Gesellschaft-Ausgabe XV, 1867](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1780), interpretação sintética própria.
- [Estímulo e tempos](estimulo-v4.json), [renderizador](render_v4.py).
- [Execução V18](https://github.com/paulosince/emergence/actions/runs/52524436211), [incidências brutas](https://github.com/paulosince/emergence/actions/runs/52524436211/artifacts/18145792451) (arquivo temporário, retenção de 30 dias).
- [Código da aquisição](incidencias_v18.py), [metadados e contadores](analise-v4/incidencias.json).
- [Execução do mapa](https://github.com/paulosince/emergence/actions/runs/52524765144), [código da análise](convergencias_v4.py), [volumes e núcleos](analise-v4/convergencias.json).
- [Execução da comparação](https://github.com/paulosince/emergence/actions/runs/52525110059), [matrizes](analise-v4/comparacao-notas.json).

V18 verificada pelos hashes Git dos quatro módulos e da calibração. A gravação
estéreo a 48 kHz foi adaptada explicitamente a 44,1 kHz, taxa pressuposta
por `cena.ler`, e a V18 fez sua conversão normal a 48 kHz.
Erro RMS medido no percurso, em escala digital normalizada, de aproximadamente
0,000139 à esquerda e 0,000133 à direita; erro máximo inferior a 0,001.
Não se presume equivalência perfeita à entrada original. Canais L/R
nos alto-falantes próximo/distante a 0,6/1,4 m; pico RMS calibrado em 85 dB
SPL pela regra da V18. A ressonância do estímulo está gravada; a sala V18
não adiciona reflexões. Os dois ouvidos compartilham a linha temporal e a
atenuação bilateral, mas a V18 não integra os dois no Sdom.

## Resultados observacionais

| Dado | Quantidade |
|---|---:|
| Incidências à esquerda | 10.851.996 |
| Incidências à direita | 9.892.179 |
| Total | 20.744.175 |
| Pares mútuos dentro de ±1 ms | 3.631.494 |
| Incidências com os três eixos utilizáveis | 7.216.490 (34,79% do total) |
| Voxels ocupados | 203.878 |
| Voxels compartilhados por ≥2 janelas nominais | 78.832 |
| Voxels compartilhados pelas 9 janelas nominais | 451 |
| Volumes delimitados a partir do suporte de origens | 166 |
| Incidências pertencentes aos volumes delimitados | 6.460.759 (89,53% das utilizáveis) |

[Mapa 3D estático](analise-v4/convergencias-3d.png) ·
[HTML interativo, baixar e abrir no navegador](analise-v4/convergencias-3d.html) ·
[Projeções da sobreposição](analise-v4/sobreposicao.png) ·
[Mapa de similaridade](analise-v4/comparacao-notas.png).

### O que se mediu

1. Região: faixa ERB da cóclea; intervalo: tempo entre incidências sucessivas
   no mesmo ponto e ouvido; atraso: diferença direita menos esquerda em
   pares mutuamente mais próximos da mesma faixa e índice de ponto.
   Este pareamento é uma hipótese analítica de correspondência, não uma
   relação constituída por Sdom. V18 usa o mesmo arranjo de pontos nas duas
   orelhas, mas isso não garante que duas emissões sejam causalmente homólogas.
2. Voxels de uma faixa × 0,1 ms × 0,025 ms, intervalo até 40 ms e atraso
   ±1 ms. Eventos sem par não recebem atraso inventado; primeiro evento
   de cada ponto sem intervalo anterior também não entra. Todas as incidências
   originais permanecem arquivadas. A contagem de pares é sensível ao limite:
   ±0,25 ms → 528.863; ±0,5 ms → 2.271.047; ±1 ms → 3.631.494;
   ±2 ms → 6.879.673. Esta escolha é explícita, não regra do motor.
3. Cada voxel acumula tanto incidências quanto pontos distintos; os volumes
   derivam de suporte de origens distintas. Suavização gaussiana no espaço do
   observador, corte no 75º percentil dos voxels ocupados, máximos locais
   e watershed. Não se estabeleceu um número de clusters, formato
   esférico nem posição anatômica de Uint. O número 166 é condicional
   à resolução e ao método; componentes conexos mudaram de 119, 71 e 47
   nos quantis 60, 75 e 90. O mapa rende os 16 volumes de maior suporte
   com superfícies externas translúcidas e núcleos mais densos.
4. Janelas nominais de ataque, marcadas só a posteriori, não constituem
   atribuição causal: reverberação, retardos e efeitos anteriores podem
   fazer uma incidência pertencer a mais de uma contribuição sonora.
   Uma décima janela preserva eventos nas pausas e caudas.

## Conclusões exploratórias

### 1. A geometria contém sobreposição e diferenças
Há 451 voxels com suporte em todas as nove janelas, mas 78.832 compartilhados
por pelo menos duas. A densidade se concentra em lâminas e volumes
irregulares com máximos locais, em vez de uma esfera isolada por nota.
Intervalos de 5,15, 5,35, 6,75, 5,45 e 4,65 ms concentram incidências.
5,35 ms está próximo do intervalo correspondente à taxa de 186 Hz
registrada na calibração da reserva da V18 (aprox. 5,38 ms).
Isto levanta uma hipótese alternativa, não prova causalidade: parte da
convergência pode ser propriedade do aparato transdutivo e não da altura musical.

### 2. Combinar propriedades ajuda, mas não garante discriminação
Sobreposição normalizada do suporte das origens (0 a 1), média entre
as três duplas de mesma nota versus as 33 outras duplas:

| Eixos | Mesma altura | Alturas diferentes |
|---|---:|---:|
| Região | 74,9% | 77,0% |
| Intervalo | 62,6% | 60,3% |
| Atraso | 84,3% | 80,1% |
| Região × intervalo | 42,3% | 34,4% |
| Região × atraso | 60,7% | 52,1% |
| Intervalo × atraso | 51,5% | 46,4% |
| Três eixos | 25,3% | 17,3% |

Em 3D, os pares de mesma altura tiveram 25,3% (Lá), 25,1% (Sol),
25,5% (Ré). Porém, o Lá longo e o Ré final mostram 34,3%, mais que
qualquer repetição da mesma altura. O Fá–Mi tem 28,7%. Duração, história
de reserva e ressonância são confundidores plausíveis. A região isolada
não discrimina satisfatoriamente; combinar propriedades melhora a
separação média nesta amostra, mas a estatística não garante reconhecimento
e não estabelece superioridade universal da combinação 3D.

### 3. Implicação para a V21
Estes volumes são hipóteses de padrões disponíveis para constituição;
não são Uints, nem unidades que devam ser posicionadas pelo observador.
Repetição/interpretação diversa deve mostrar **o próprio motor**
constituindo relações e reutilizando-as; não instalar este agrupador
como regra de constituição. Testes subsequentes controlados de mesma duração,
interpretação, histórico e posição permitiriam verificar se as relações de
altura são discriminantes, sem alterar o motor entre apresentações.
