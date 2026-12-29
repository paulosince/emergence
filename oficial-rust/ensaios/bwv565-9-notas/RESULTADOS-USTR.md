# Ustr e constituição de centros — exercício no cubo interorigens

29/12/2026. Paulo propôs semear unidades estruturais aleatoriamente antes
de formar os agrupamentos e permitir o nascimento de Ustr quando uma região
de convergência careça de suporte. Trata-se de exercício observacional
no [cubo interorigens](RESULTADOS-INTERORIGENS.md), não implementação de Ustr
ou Uint na PCRT. Nenhum motor foi reexecutado.

[Execução](https://github.com/paulosince/emergence/actions/runs/52531311802) ·
[Código](ustr_clusters_v4.py) · [Resultados das 60 comparações](analise-ustr-v4/ustr-resultados.json) ·
[Gráfico](analise-ustr-v4/ustr-comparacao.png) ·
[Comparação interativa 3D](analise-ustr-v4/ustr-comparacao-3d.html).

## Protocolo

- Exatamente o mesmo campo observacional de suporte/densidade, 132.289.425
  relações dirigidas e o controle de 339 volumes (127.748.409 relações
  dentro dos volumes). As Ustr são pontos amostrados uniformemente,
  sem reposição, no cubo de características normalizado; não representam
  posições anatômicas, quanta físicos nem contagens biológicas.
- 256, 1.024 ou 4.096 Ustr iniciais; raios normalizados 4%, 6%, 8% em
  cinco condições, três sementes aleatórias por condição (18, 29, 43).
  Raio é distância euclidiana após normalização independente dos três
  eixos para 0–1. Não é raio anatômico.
- **Restrição de centro:** somente centros com uma Ustr próxima podem
  ser constituídos. Centros secundários podem surgir em uma parte
  suportada de um componente de convergência se seu máximo original
  não tiver suporte. O volume ao redor do centro pode extrapolar a
  vizinhança da Ustr.
- **Restrição de território (hipótese adicional):** tanto centro quanto
  todo o volume precisam estar próximos de alguma Ustr.
- Nos dois casos com crescimento adaptativo, quando um máximo local de
  convergência não está próximo de uma Ustr, uma Ustr é criada no local
  antes de permitir a constituição do centro. Os candidatos são processados
  em ordem decrescente de densidade. A regra admite nascimentos sem limite,
  custo ou duração: a restauração do conjunto dos máximos originais no
  caso de restrição apenas do centro é consequência do protocolo.

## Resultados ao variar a quantidade inicial de Ustr — raio 6%

Média de três sementes por linha.

| Ustr iniciais | Picos originais com suporte | Centros iniciais | Novas Ustr | Centros após nascimento |
|---:|---:|---:|---:|---:|
| 256 | 68 | 75,7 | 163 | 339 |
| 1.024 | 194,7 | 204,7 | 97 | 339 |
| 4.096 | 324,7 | 328,3 | 13,3 | 339 |

Em 1.024 Ustr, semente 18, surgiram 210 centros com a disponibilidade
inicial (198 máximos originais e 12 secundários); 92 novas Ustr
permitiram os 339 centros originais. Foram utilizadas 210 Ustr ao final
(118 iniciais + 92 novas); uma Ustr viabilizou até seis centros.
Portanto, o número de Ustr não determina biunivocamente o número de Uints.

A restrição apenas do centro ainda atribui quase todas as relações dos
volumes originais à partição (99,92%–100% nas condições de 6%), pois
centros disponíveis passam a abranger regiões que teriam outros
centros. Cobertura não equivale a preservação das distinções.

| Ustr iniciais | Cobertura com restrição territorial inicial | Após nascimento adaptativo |
|---:|---:|---:|
| 256 | 19,9% | 71,0% |
| 1.024 | 66,5% | 84,2% |
| 4.096 | 96,4% | 97,4% |

Na restrição de território, as fronteiras e os centros secundários
mudaram e, portanto, o número final pode superar 339. Não é evidência
de que tal restrição deva ser instalada no motor.

## O que melhorou ou piorou?

1. Disponibilidade inicial: condicionou a granularidade do agrupamento
   sem alterar as incidências. Poucos centros podem agrupar quase todas
   as relações, mas com menor diferenciação.
2. Nascimento adaptativo: preservou, por construção no cenário sem
   custo/tempo de criação, os 339 máximos e a partição original. Isto
   demonstra que o nascimento estrutural pode liberar centros ausentes,
   não que uma PCRT real produziria necessariamente o mesmo mapa.
3. A imposição de território reduziu cobertura e não trouxe ganho
   sistemático de discriminação. Essa regra adicional não deve ser
   confundida com a mera existência próxima de uma Ustr para criar Uint.
4. Uma descoberta independente: a sobreposição média medida no suporte
   agregado por rótulo dos 339 clusters foi 74,23% (mesma altura) contra
   74,18% (alturas distintas), diferença +0,044 p.p., embora a comparação
   por voxel original tivesse +7,02 p.p. O agrupamento macroscópico
   apagou distinções internas importantes. Com 256 Ustr iniciais e
   restrição apenas do centro, a diferença agregada foi −2,97 p.p.
   Não é métrica de desempenho do Sdom e nem representa disparos: reforça
   a necessidade de preservar o conjunto específico de aferências
   efetivamente participantes de cada acesso.
5. A coluna interna `concordancia_particao_baseline` é correspondência
   *unidirecional* ponderada (melhor rótulo novo para cada rótulo antigo);
   não é uma medida simétrica de partição e não penaliza fusões entre
   vários rótulos originais no mesmo destino. Não a usar para afirmar
   equivalência das partições, exceto na condição em que a igualdade
   foi explicitamente testada voxel a voxel.

## Limites e implicação

A estrutura é um requisito adicional de viabilidade e pode introduzir
dependência histórica: qual Ustr existe antes de cada tentativa, qual Ustr
precisou nascer e qual centro se tornou possível. O exercício ainda
não simula a cronologia efetiva, custo/tempo do nascimento, distâncias
físicas do Sdom, orientação de crescimento, efeitos integrativos ou
disparos. O próximo teste temporal deverá preservar a ordem original
dos eventos e observar essas consequências, não simplesmente preencher
todos os máximos após conhecer o estímulo completo.
