# Piloto de custo na VM da V20

[GitHub Actions: execução 48097689561](https://github.com/paulosince/emergence/actions/runs/48097689561) — Ubuntu 24.04, 4 CPUs lógicas, 1 thread NumPy, 213.000 Ustrs e 1.814 depósitos por caso. Tempo medido: **19,54 s** no script (pico **132,4 MiB** de RAM); cerca de **43 s** do setup ao fim do job, sem estimar espera na fila.

| Caso | Relógio fixo | Agenda local | Resultado |
| --- | ---: | ---: | --- |
| 40 min simulados após expiração, sem crescimento | 24 milhões de passos; 14,41 s | 1 verificação final | Nenhum episódio |
| Registro real de Mozart, 879,1 ms (depósitos longe das Ustrs) | 0,110 s | 0,108 s | Zero detecções |
| Mesmos tempos e magnitudes, depósitos colocados artificialmente perto de Ustrs para gerar carga, 879,1 ms | 2,108 s | 2,112 s | Mesmas 4.098.408 avaliações de sensores, mesmos 6.833 episódios e mesmos instantes de fechamento |

Tempos dos dois casos de depósito excluem criação do índice (aprox. 0,11–0,12 s por caso). O relógio por eventos saltou passos realmente ociosos e ainda verificou o fechamento no primeiro passo frio. Com campo ativo, não trouxe ganho perceptível: a vizinhança e os sensores é que dominam esse recorte.

Este piloto chama o detector local da V20; não faz crescer novas trajetórias, não aplica o novo regime de aproximação a 6,25 µm/min, não testa aceite nem mede uma rodada com áudio integral. A cauda ociosa só é saltável quando não houver crescimento nem outro estado ativo a evoluir. O caso sintético é carga de desempenho, não evidência de constituição. Não extrapolar a carga concentrada ou a cauda vazia como previsão da rodada inteira. O próximo piloto integrado deve medir o crescimento/cauda realmente ativos, a expiração das marcas e o custo de entrada e de log com o áudio escolhido.
