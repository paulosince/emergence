# Controle R7: meta de disparos

A base científica é a R7, commit `18185059c9da8b55367ad93ab5fead4522f9cecb`, não a V19′. Usa as duas disposições executadas na R7 e as mesmas cinco gravações, ouvido esquerdo, borda contínua, blocos de 5 s, máximo de 184 s de áudio por gravação, pausas originais e correções históricas.

A única intervenção no cálculo é o fator dependente da taxa da Uint em `gd`, dentro de `_marca`. Com a meta, `gd = GAMA_D × (nu/KAPPA)²`; sem a meta, `gd = GAMA_D`. Preservam-se os demais mecanismos, inclusive a depressão basal, a marca e os contadores de taxa. O valor constante é a própria taxa de depressão da configuração histórica no ponto-alvo; não é uma calibração nova. O resultado responde se remover esse feedback altera o desempenho da R7, não se a V19′ está validada.

A condição irmã com a meta roda no mesmo ambiente de software para controlar mudanças de ambiente e fornecer vetores comparáveis. Não transportar IDs diretamente entre condições após divergência. Arquivar os totais e os vetores por apresentação. Analisar especificidade dentro de cada execução e comparar os contrastes; disparos são desfecho histórico, não medida exclusiva de conteúdo. O registro da R7 não basta para analisar tempo fino ou atribuição a todas as incidências.
