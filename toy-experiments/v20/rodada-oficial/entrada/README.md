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
