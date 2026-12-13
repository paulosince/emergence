# Registro compacto do crescimento de Upros — V20

Este formato não muda o estímulo, a regra de crescimento ou a distribuição
das Cpros. Registra todo trecho aceito, inclusive quando a trajetória para
antes de atingir a boca. Um ponto é identificado pelo índice no fluxo, não
por um endereço que a unidade usa na simulação.

O gzip contém bytes `UPRO`, versão uint32 e contagem uint64; cada evento
de 40 bytes guarda quatro float64 (x, y, z, tempo) e dois uint32 (origem
para auditoria e índice do predecessor). Ordem little endian. Coordenadas
locais em µm, tempo em segundos. O JSON associado guarda a transformação
para o atlas e metadados por origem. A produção não usa este formato ainda.

A regressão com um registro existente compara cada ponto, o respectivo
relógio e predecessor, sem quantização e sem incluir eventos descartados:
121.661 eventos idênticos. Esse teste verifica a refatoração de armazenamento;
não é uma nova rodada e não demonstra que a execução integral caiba na VM.

O índice espacial considera segmentos de todas as faixas da orelha. O
relatório de interpenetração verifica pares depois do crescimento, além
da verificação durante o avanço. A distância mínima é consultada apenas
na vizinhança de colisão; `null` indica nenhum par candidato nela.

Para permitir que a etapa pare e retome após uma interrupção, execute
`rodar.mjs` com `EMERGENCE_CPRO_CHECKPOINT=1`. O mesmo prefixo conserva
`.segmentos` (journal binário) e `.estado.json` (fila, estados das pontas,
contadores e cursor de auditoria). Validação de hash impede retomar com
outro áudio, código ou parâmetros. Não substitui os arquivos finais
`.json` e `.upro.gz`: só estes, juntos e auditados, indicam conclusão.

A grade espacial usa blocos de arrays tipados e uma tabela por fatia X:
não muda o tamanho das células, a ordem de consulta, a prioridade ou a
distância de rejeição. A grade é refeita lendo o journal. Uma migração de
checkpoint de versão exige preservar exatamente segmentos, relógios e fila,
e verificar a equivalência de bytes e métricas antes de trocar a assinatura.
