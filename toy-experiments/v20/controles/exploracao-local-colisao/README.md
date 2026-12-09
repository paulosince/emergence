# V20 · geometria da exploração local

Reexecução da bancada de exploração com as mesmas entradas sintéticas, intervalo temporal e regras originais de sinal e aceite. A única intervenção na PCRT desta bancada é a exclusão de volume. Não é um teste de conexão nem uma rodada completa da V20.

Antes de registrar cada avanço, a ponta testa apenas o segmento candidato em seu entorno. A Uint tem corpo de raio 20 µm e camada passiva de 22,5 µm de raio; os eixos das Upros têm raio de colisão de 3,6 µm. A ponta pode avançar parte do passo, tentar outra direção em 3D ou pausar. O desvio não substitui o rumo de referência nem consulta onde a barreira termina. Tocar a camada não é aceite. As duas Upros ainda compartilham a cor das unidades representacionais; os filopódios decorativos não contam como contato. A forma irregular da Uint e o núcleo interno são visuais.

No caso principal, a auditoria revisou 212 segmentos e 11.236 pares de segmentos de Upros distintas. Não houve penetração, houve desvios por obstáculos dos dois tipos e não houve conexão aceita. O desvio alterou a distribuição de ITS, sem mudar sua regra; o resumo auditável detalha as condições.

Para reproduzir (Python 3 com NumPy): `OPENBLAS_NUM_THREADS=1 python -B rodar.py`. O script gera o JSON visual, a trilha de auditoria e o resumo ao lado do gerador. A interface oficial carrega `bancada-v20/exploracao-local-colisao.json`; o registro anterior permanece intacto e acessível com `exploracao=historico`.
