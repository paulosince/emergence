# Repasse de engenharia: V20

**Divisão proposta:** Claudinha cuida da engenharia da V20. Clara audita os resultados e o método da V19. Paulo decide alterações do modelo e do desenho experimental. Não há mudança retroativa nos resultados da V19.

Para a sequência completa, com números e limites da evidência, leia [Decisões e evidências de eficiência](decisoes-eficiencia.md).

O [desenho do GitHub Actions e dos checkpoints](github-actions-e-checkpoints.md) detalha a orquestração, a publicação intermediária e o critério de aceite da recuperação.

## Base e contrato científico

- Partir de [`43be001`](https://github.com/paulosince/emergence/commit/43be001d6a60b6d3734c0174307527e61bdbfbdb), em um ramo próprio de engenharia da V20. A [base auditável](README.md) foi derivada de uma referência anterior da V19. Comparar o núcleo e o executor com a revisão que efetivamente fechou a campanha antes de definir o controle; não assumir identidade com o último commit de campanha.
- [PCRT](mapa-pcrt.md) é o processo constitutivo; `simulacao/pcrt.py` é sua implementação experimental nesta base. `rodada_estimulos_auditivos.py` conduz as apresentações. Não usar «motor auditivo/visual», «braços» ou sufixos de ensaio para novos componentes. Não presumir se outras modalidades e níveis usarão o mesmo algoritmo.
- Usar **Planar, Planar encurtada, Volumétrica e Volumétrica encurtada**. Não mudar as regras de constituição, integração, Tiamat, estabilidade, poda, duração, estímulos ou intervalos junto com uma otimização. Qualquer mudança de resultado exige decisão explícita e experimento separado.

## Ordem do trabalho

1. **Reprodutibilidade antes da velocidade.** Medir tempo de preparação auditiva, processamento de eventos, intervalos, gravação e restauração separadamente; registrar CPU/RAM e contagem de eventos por bloco. Fazer casos mínimos de chegadas no mesmo instante. Preservar o comportamento de desempate até que se saiba se mudar a ordem altera o resultado.
2. **Checkpoint durável e trilha separados.** O checkpoint preserva malha, fila e ordem interna, chegadas ainda elegíveis, estado da transdução, relógios e sequência. Guardar código, configuração, estímulos e integridade dos arquivos. Uma rodada que perde a VM precisa conseguir encontrar o último checkpoint válido fora dela. A trilha científica responde quais incidências percorreram quais ramos e quais contribuíram; não substituir a trilha por contadores e não apresentar uma amostra como se fosse completa.
3. **Quatro rodadas contínuas; quinta VM só para validar.** Sem campanha preliminar duplicada. Cada rodada parte do zero. Uma quinta VM abre o checkpoint de uma das quatro, idealmente pós-poda e com eventos em trânsito, e reproduz um trecho que a original executou sem interrupção. Comparar ordem de chegadas e disparos, estado e topologia, não apenas totais. As originais não param para esperar a quinta.
4. **Otimizar onde o perfil justificar.** Priorizar o caminho crítico das buscas territoriais/Tiamat e das janelas somente se as medições confirmarem. Não criar objetos Python por evento no laço compilado. Interfaces legíveis para inspeção podem ser vistas dos arrays. Fazer mudanças pequenas, comparando resultados antes e depois. Sem comprar capacidade; separar ganho por rodada do ganho de rodar disposições em paralelo.

## Entrega esperada

Para cada mudança, anotar o problema, a regra que deve permanecer, os arquivos alterados, o caso de teste e os valores antes/depois. Descrever qualquer divergência em termos de eventos, unidades ou relações, sem mascará-la com totais iguais. O alvo é aproximar **uma rodada** do tempo de reprodução, não apenas caber no limite do GitHub Actions.
