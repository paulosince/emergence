# Exclusão de volume · bancada local

Três verificações geométricas: aproximação do soma, cruzamento perpendicular
entre Upros e encontro de frente entre Upros. Sem áudio, ITS ou regra de aceite.
As cores servem só para separar unidades, não indicam conexão.

A ponta propõe um segmento. Antes de registrá-lo, a bancada verifica a distância
mínima ao longo de todo o segmento até o soma e a outras Upros. Quando há
interseção de volumes, tenta uma direção tangencial com afastamento ou uma
direção para fora. Se não encontra passo admissível, espera. Não move trechos já
formados. Propostas são processadas em ordem fixa no ensaio; extremos
simultâneos e arbitragem distribuída não estão validados.

Reproduzir: `python toy-experiments/v20/controles/colisao-local/rodar.py bancada-v20/colisao-local.json`.
O script testa a mesma geometria com e sem barreira; o replay mostra só os
passos efetivamente realizados com barreira. A regra não está ativa na rodada
anterior nem na PCRT oficial. Contato, aceite e repulsa por recusa são testes
distintos.
