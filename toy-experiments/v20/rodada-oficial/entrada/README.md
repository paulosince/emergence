# Adaptadores da entrada integral · execução oficial V20

Componentes de I/O, sem mudança de hipótese ou de telas. O fluxo recebe as
duas pressões calibradas, mantém o estado V18 em todas as faixas, devolve
incidências no mesmo relógio em lotes e não divide instantes simultâneos.
O consumidor não deve tratar a ordem de registros empatados como prioridade
nem consolidar origem, defasagem ou magnitude num total por janela.

O leitor UPRO v1 valida a trilha e devolve a posição mundial, tempo de
abertura e comprimento percorrido até a boca da Cpro. Uma Upro bloqueada
não desaparece do registro, e um corte intermediário não é tratado como
boca. O leitor não espera o nascimento de Uints nem agenda chegadas:
pulsos anteriores à abertura precisam percorrer a trajetória que existia
no instante causal, sem ficar artificialmente armazenados para depois.

## Verificações (não são condições experimentais)

    python teste_fluxo_binaural.py /caminho/toy-experiments/v18/borda
    python teste_rotas_cpro.py /caminho/para/prefixo-de-um-registro-UPRO

A regressão de entrada reproduziu 305.697 eventos da borda, preservando
faixa, ponto, magnitude e timestamp em ambos os lados. O leitor foi
verificado com a trilha existente de 121.661 eventos e rejeitou usá-la como
saída por ser um corte intermediário. O executável final ainda deve ligar
esses adaptadores ao estado vivo compartilhado da PCRT e a seu relógio.
Nenhuma execução nas quatro VMs ou publicação decorre desses testes.

## Entrada sem seleção de seis pontos

Recebe a matriz original das pressões calibradas (Pa, E/D, float64, 48 kHz).
A primeira incidência realmente positiva alista a posição. Guardamos o
primeiro tempo e magnitude, a contagem total positiva e os hashes dos
microfones; não convertemos luz agregada ou MP3 normalizado em pressão.
O atlas confere as capacidades, a chave física e todas as 64 faixas de
cada lado. As silenciosas ficam no denominador, mas não ganham Upro.
A entrada integral não permite escolher faixa ou parar em corte intermediário.

    bash toy-experiments/v20/rodada-oficial/entrada/rodar-ate-boca.sh \
        PRESSOES_CALIBRADAS.npy DIRETORIO_NOVO PASSO_MAX_UM

O passo é explicitado pelo protocolo, não escolhido para produzir uma
contagem. Esta primeira etapa entrega nascimentos, saídas e a trilha UPRO
v1 auditada; não simula/reivindica guiamento distal, Uint, aceite ou
reutilização. Para a PCRT, a condução ainda deve receber o histórico de
incidências do áudio existente, não apenas os primeiros instantes.

Para conferir a entrada contra o Rondó de referência do diagnóstico, use
`python entrada/pressao-mozart.py BORDA RONDO_INTEGRO.mp3 PRESSOES_CALIBRADAS.npy`
a partir deste diretório. O reprodutor exige o SHA da gravação original
e confere bit a bit a pressão de cada lado. Esta recuperação de entrada
não substitui as outras condições da campanha oficial.

## Retomar a transdução sem perder blocos completos

`python entrada/alistar-retomavel.py BORDA PRESSOES_CALIBRADAS.npy ALISTAMENTO.json.gz CHECKPOINTS`

A variante de entrada mantém os blocos de 2 s e chama a mesma Borda V18
com a mesma configuração dos microfones. Por faixa, conta todos os eventos
positivos e escolhe a primeira chegada por posição pelo menor timestamp
(evitar confundir ordem de emissão com chegada). Empates na mesma posição
mantêm o primeiro evento original. Não é um substituto do fluxo completo
de incidências para a PCRT; produz o catálogo da primeira passagem.

Cada checkpoint contém o estado da cóclea, a reserva, os acumuladores e
contadores de um ouvido. É escrito atomicamente após o bloco; a retomada
confere versões, amostras e hashes. O produto continua sendo alistamento,
não uma contagem de Upros constituídas, saídas ou aceites.
