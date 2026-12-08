# V20 · Plano da rodada completa: uma apresentação por condição

**Estado: plano consolidado para execução; nenhuma VM foi disparada por este registro.** Atualiza o desenho do primeiro ensaio para retirar a reapresentação e separar crescimento de atividade espontânea. O registro anterior permanece como histórico.

## Matriz oficial

| VM | Obra (renderização aprovada) | Condições pareadas |
|---|---|---|
| 1 | Beethoven · Für Elise | controle: sincronizado × atraso unilateral, sem alterar nível ou timbre |
| 2 | Mozart · Rondó alla turca | controle: sincronizado × atraso unilateral, sem alterar nível ou timbre |
| 3 | Beethoven · Für Elise | sala simulada: equidistante × aproximação unilateral |
| 4 | Mozart · Rondó alla turca | sala simulada: equidistante × aproximação unilateral |

Cada condição parte de uma cópia do mesmo estado inicial do seu par, com duas Utrds no mesmo SDOM e relógio comum. Estímulo uma única vez (sem loop, sem reapresentação inclusive nos controles), seguido de silêncio externo e observação. Usar as renderizações longas aprovadas como entrada da campanha, cerca de 3min28s (Beethoven) e 2min19s (Mozart); congelar hash, duração decodificada, nível, atraso medido e geometria antes do envio. Os 0,88 s foram a entrada da bancada, não definição da campanha.

## Como incorporar o teste de atividade espontânea

Proposta para a campanha: comparar, em cada uma das oito condições, partida idêntica **sem atividade espontânea** versus **disparos endógenos na origem da Upro, conduzidos fisicamente até a ponta**. Isso dá 16 execuções lógicas distribuídas nas quatro VMs, não 16 VMs. Não confundir a saída tardia de um disparo endógeno com entrada sensorial nova. A implementação registra atividade sensorial, endógena e liberação local como eventos diferentes. O disparo espontâneo não deve copiar a obra, depender de ITS, esperar uma aproximação nem ser disparado por um relógio único no minuto 50. Antes da campanha, pré-fixar regra de início, frequência/duração, término e sementes em comparação curta, sem calibrar por meta de nascimentos. O piloto anterior demonstrou suficiência condicional com rajadas sorteadas e não calibra estes parâmetros.

Liberação exclusivamente na ponta e alvos imaturos preexistentes são comparações de mecanismo separadas. Também manter, conforme decisões anteriores, o aceite por marcas e a ramificação exploratória do Tiamat como ablações separadas. Não ligar tudo de uma vez para obter um resultado. Manter a geometria oficial dos núcleos, distribuição aleatória graduada de Ustrs, expansão local como teste, crescimento contínuo enquanto ativo, com freio reversível, sem meta de disparos nem poda. Sinais e contatos são locais; IDs servem somente ao observador. Velocidades e limites provisórios do controle não passam automaticamente à versão experimental definitiva.

## Constituição funcional de Uints

A Ustr pode constituir uma Uint por ação local, sem unidade progenitora adicional. Ustr e Uint não são tipos celulares biológicos. A constituição não é neurogênese, aceite nem conexão. O [registro da decisão](USTr-UINT-ORIGEM-FUNCIONAL.md) delimita a regra, suas hipóteses e a simplificação.

## O que medir e condição para iniciar as VMs

- Registrar criação e avanço progressivo das Upros desde a faixa/Cpro correta; depósitos e expiração de glutamato, resposta/ITS, constituição de Uint e expansão de Ustr em eventos distintos.
- Separar aproximação, detecção, contato, aceite e conexão funcional. Só contar convergência binaural funcional quando uma mesma Uint receber pelo caminho funcional incidências de origens dos dois ouvidos; mera proximidade, ITS detectado ou contagem de disparos não bastam. Avaliar reuso só dentro da execução (se houver recorrência no próprio estímulo ou atividade posterior), sem reintroduzir a obra.
- Pré-voo obrigatório: executar de ponta a ponta um par binaural curto, com e sem disparo endógeno, pelo mesmo executor que irá para as VMs. Conferir origens e relógio comum, uma única leitura/transdução por condição, fila de incidências e fenômenos posteriores ao fim do áudio, aceite no contato e prova de transmissão. Se não houver conexão espontânea no pré-voo, validar o mecanismo também num cenário mínimo controlado; não exigir uma ligação cruzada para permitir a campanha.
- Verificar log por etapas/rotação, checkpoints e estimativa de duração a partir de um lote com entradas reais. ~40 min de **tempo de job** é orçamento operacional, não relógio constitutivo nem critério de resultado; pausa, limite temporal ou mudança de escala devem ser explicitados. Não interromper por contagem de disparos.
- A interface oficial continua única e intacta. Só alimentar o replay com estados e trajetórias gravadas pela execução; se não existe trajetória registrada, não desenhá-la como se fosse dado.

**Bloqueio verificado:** a bancada de apresentação única mede nascimento e detecção de ITS, não aceite, conexão funcional ou dois sinais de ouvido distintos. O módulo `entrada_binaural.py` combina entradas preservando o instante nativo, mas `rodada_estimulos_auditivos.py` ainda exige um único lado (`esq|dir`) e contém o legado da V19. Esses caminhos isolados não constituem o executor completo. Não despachar esse launcher para as quatro VMs como se fosse a V20 nova.

Referências internas: [decisões do primeiro ensaio](DECISOES-PRIMEIRO-ENSAIO.md), [controle com uma apresentação](controles/apresentacao-unica/README.md).
