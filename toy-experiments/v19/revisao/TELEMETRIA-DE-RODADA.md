# EMERGENCE · Progresso e previsão de duração

**05/12/2026 · Desenho para as próximas rodadas.** É telemetria operacional, não regra científica. Não altera a rodada em curso, o relógio do Sdom, as incidências, a ordem dos eventos, o estado do gerador aleatório nem as decisões da PCRT.

## O que o executor registra

Um evento estruturado e versionado por bloco concluído, mudança de etapa ou checkpoint confirmado. Cada evento identifica rodada, condição, disposição, tentativa, commit e instante de máquina. Para duração usar relógio monotônico; usar data e hora apenas para localizar o registro.

- **Etapa:** preparação da entrada, compilação, transdução, processamento da malha, intervalo simulado, checkpoint ou exportação. Distinguir tempo gasto em cada etapa, inclusive as que não avançam a obra.
- **Progresso real:** índice e nome da apresentação, posição processada e duração planejada; tempo simulado da rodada e total do manifesto. O progresso de uma obra não é o progresso da rodada inteira. Informar se o próximo bloco começou ou o anterior terminou.
- **Carga:** contadores por bloco já disponíveis (por exemplo, incidências processadas, tamanho atual da malha e fila quando disponível), tempo de máquina do bloco, memória amostrada. Nenhuma contagem nova no caminho crítico só para estimar duração.
- **Checkpoint:** caminho ou ID operacional, posição que representa, horário, tamanho e tempo de gravação; distinguir “gravando” de “checkpoint íntegro confirmado”.
- **Sinal de vida independente:** uma supervisão fora da PCRT pode emitir sinal periódico, inicialmente a cada minuto, sem declarar progresso que não ocorreu. Registrar separadamente o último sinal de vida e o último avanço confirmado. Um bloco longo pode estar vivo sem concluir; ausência de avanço é alerta de risco, não prova de travamento.

## Como calcular a referência

1. Projetar o restante **por apresentação e etapa**, usando primeiro o ritmo dos últimos blocos comparáveis da apresentação corrente e a dispersão entre eles. Separar a preparação/compilação do ritmo de processamento. Para etapas futuras, usar histórico da mesma disposição, versão/condição e ambiente comparáveis; não usar o ritmo da primeira Gymnopédie como se fosse o da Chaconne. Sem amostra ou histórico comparável, mostrar **“sem estimativa confiável”** ou estimar apenas a etapa atual.
2. Somar o restante de uma mesma execução, incluindo intervalos, checkpoint e exportação quando estimáveis. Para execuções em paralelo, o fim da rodada é ditado pela **última disposição a terminar**, não pela média. Fila e falhas de instância aparecem separadamente do tempo de cálculo.
3. Mostrar uma **faixa** com hora da atualização e base (histórico, blocos recentes ou ambos). No início é uma faixa heurística, não intervalo de confiança estatístico. A faixa deve se alargar quando a carga muda ou o histórico não se sustenta. Se a faixa tocar o limite do executor, marcar risco e mostrar a idade do último checkpoint válido. O limite do executor nunca é estimativa de chegada.
4. Validar antes de confiar: simular previsões usando apenas informações disponíveis em cada instante dos logs históricos e medir erro, cobertura da faixa e antecedência do alerta. Não calibrar e avaliar no mesmo conjunto sem separar essa limitação.

## Como mostrar durante a rodada

Exemplo ilustrativo, não dado da execução atual: **Volumétrica encurtada · Chaconne 1:20/3:04 · previsão 35–55 min · último avanço há 40 s · checkpoint válido há 3 min**.

Persistir eventos leves em JSONL separado do registro científico. No GitHub Actions, a saída do console é útil, mas o download do log pelo conector nem sempre fica acessível com o job aberto. O canal de acompanhamento em tempo de execução precisa ser verificado independentemente e sem custo novo antes de ser anunciado; não presumir que um artefato publicado só no fim resolve acompanhamento ao vivo. Se o acompanhamento externo ainda não estiver disponível, manter a telemetria útil para análise e calibração posterior sem publicar arquivo de áudio, trilha científica bruta ou segredo.

**Critério de engenharia:** com as mesmas entradas e configuração, a telemetria ligada ou desligada deve deixar os resultados científicos equivalentes pelo critério acordado. Medir o custo de gravar, limitar a frequência e evitar que falhas na saída de telemetria modifiquem a execução científica. O relatório de progresso nunca é uma regra de poda, de plasticidade ou de interrupção automática.
