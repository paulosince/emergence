# Origem coclear no diagnóstico de alcance

A matriz de entrada usada na bancada tem seis colunas por ouvido. Na ordem gravada no pré-voo do Rondó: faixas 24, 32, 28, 23, 21 e 22 (índices de 0 a 63). Pontos amostrados nessas faixas: 1, 41, 60, 0, 0 e 1. O lado direito sincronizado recebe a mesma seleção.

O pré-voo já empacotava os eventos em passos de 2 ms, com um passo de trânsito de bancada. O diagnóstico inicia a simulação na saída, com posições e chegadas de entrada predefinidas; não simula a geometria nem mede a condução individual ao longo do primeiro trecho.

No replay, o trecho claro que liga o centro de cada faixa ao início da respectiva trajetória é **referência visual**. Ele passa pela região central da cóclea e termina no primeiro quadro gravado, sem mover nenhum ponto registrado, sem acrescentar tempo ou incidências. O manifesto guarda a ordem das colunas; o replay não deduz a origem pela proximidade espacial. Isso não valida o feixe na PCRT. Um ensaio que passe a simular o feixe e possa alterar as condições de chegada precisa ser executado novamente.
