# V20 · bancada 3D: uma única apresentação, atividade espontânea e alvos imaturos

## Pergunta e desenho

A liberação local associada a atividade endógena hipotética é suficiente para iniciar a constituição, em silêncio externo, sem reapresentar a obra? Um alvo disponível antes da chegada responde, sem endereço pré-instalado?

- Uma única entrada: trecho nativo de 0,8791 s de Mozart, 907 incidências por cóclea, seis origens por lado. A configuração usa o atlas oficial, o sorteio Ustr nativo fixo (106 500 por núcleo), as Cpros já formadas e a aproximação axial do controle anterior. A primeira incidência a percorrer cada Cpro põe sua Upro em crescimento. Durante a cauda do som, as pontas ainda estão longe de qualquer sensor alcançável; o simulador verifica esse limite espacial, inclusive na variante com alvos antecipados. O avanço no silêncio até a janela de medida é analítico sob essas regras: 6,25 µm/min até a entrada e 0,8 µm/min na busca local, com limite exploratório provisório de 1 µm antes do ITS.
- Janela instrumental de 2,2 s no minuto 50, já com as 12 pontas no núcleo. Em cada condição ativa são sorteadas três rajadas de três eventos por Upro, em tempos independentes entre 50 e 1 900 ms da janela, intervalos de 0,6 ms dentro de cada rajada e magnitude provisória 0,35. As rajadas não copiam frequências, magnitudes nem tempos de Mozart. Não há gerador contínuo nem disparos condicionados à detecção de um alvo.
- Três condições pareadas, na mesma geometria: A) nenhuma atividade endógena; B) disparo na origem, conduzido ao longo da Cpro e da Upro até a ponta; C) liberação diretamente na ponta, sem disparo na origem. B e C usam o mesmo sorteio e a mesma regra de depósito no local alcançado. Sementes 2020–2022 são para atividade, não novos sorteios de Ustr.
- Cruzamento com ou sem alvos imaturos já existentes: 512 por núcleo, sorteados na casca lateral, sem consultar origem, trajetória ou eventos; os sorteios de alvo usam as sementes de atividade + 1000. Os alvos não soltam ITS sem responder ao glutamato. Não se testa neurogênese pela incidência remota. O crescimento só retoma quando a concentração local de ITS é detectada; não se mede aceite, conexão, reuso, integração binaural nem especificidade entre obras.

## Resultado

| Hipótese | Uints novas (sementes 2020/2021/2022) | Pontas com ITS |
| --- | --- | --- |
| Silêncio sem rajadas, com ou sem alvos prévios | 0 / 0 / 0 | 0 / 0 / 0 |
| Rajadas na origem, sem alvos prévios | 7 / 8 / 8 | 10 / 10 / 10 |
| Liberação nas pontas, sem alvos prévios | 7 / 8 / 8 | 10 / 10 / 10 |
| Origem ou ponta, com alvos prévios | 7 / 8 / 8 | 11 / 10 / 10 |

Nas variantes com alvos prévios, responderam 2 / 0 / 0 Uints já existentes. Não houve redução no número de novos nascimentos. Nos seis pares origem–ponta, as novas Uints nasceram nos mesmos locais dentro de cada par, apesar do atraso de condução de 121,4–127,4 ms. Este regime de rajadas esparsas não distingue os dois mecanismos pelo resultado espacial. A suficiência observada é condicional: rajadas artificiais em pontas já próximas, não atividade espontânea emergindo da experiência ou reconstituição musical. Nenhum valor biológico novo foi fixado.

## Reprodução

Usar os quatro arquivos JS/JSON e o binário oficiais de `bancada-v20/` na revisão `ac278d283b47621b8c96725ba8437dd2881caa0b` (mapa-sdom.json, geometria-coclear.js, feixe-coclear.js, ustr-iniciais.js, v19-origens.bin), e a entrada `toy-experiments/v20/controles/crescimento-atlas/entrada.json` nessa revisão. Em uma cópia de trabalho dos arquivos oficiais, ativar o modo ES modules do Node (por exemplo, package.json contendo `{"type":"module"}`). NumPy e SciPy são necessários.

```sh
node toy-experiments/v20/controles/formacao-pos-cpro/nativo.mjs DIRETORIO_NATIVO entrada.json > geom.json
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python toy-experiments/v20/controles/apresentacao-unica/rodar.py toy-experiments/v20/simulacao geom.json entrada.json DIRETORIO_NATIVO/mapa-sdom.json resultados.json
python toy-experiments/v20/controles/apresentacao-unica/resumir.py resultados.json > resumo.json
```

O arquivo bruto regenerado registra tempos e coordenadas dos depósitos, os nascimentos e as detecções. A bancada foi executada em processos locais, não nas quatro VMs oficiais; não houve alteração na interface.
