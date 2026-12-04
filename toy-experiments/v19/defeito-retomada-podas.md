# Defeito na retomada depois da poda de Uints (achado em 03/12/2026)

Defeito de engenharia, sem decisão científica envolvida. Registrado por Claudia na campanha de especificidade.

## Como apareceu

O braço A da campanha (esp-a-compacta790) tem o mesmo código e as mesmas condições da rodada final, braço "tudo", e devia reproduzir o arquivado (final-tudo-compacta790). As contagens bateram nas apresentações 1 a 3, incluindo os resumos dos intervalos 1, 2 e 3. Divergiram a partir do primeiro bloco da apresentação 4 (Coleman).

O arquivado tinha parado e sido retomado exatamente ali ("pausa (estado salvo): apresentação 4, 0.0 s"), logo depois do intervalo 3. Foi no intervalo 3 que houve as primeiras podas: 1344 ramos e 113 Uints órfãs. A campanha não parou nesse ponto.

O sinal mais claro: no arquivado, a apresentação 5 tem 481 "fracassos de Uint fora da lista do território". Na execução contínua, esse número é 0.

## Causa

Na retomada, o executor (teste_c.py) reconstrói o índice de corpos (celas) e o mapa de cubos com todas as Uints de N a ne, sem excluir as podadas.

No intervalo, a Uint podada sai do índice (_tira_corpo) e libera a vaga no território (mem = −1). Depois de uma retomada, ela voltava ao espaço:

- ocupava lugar outra vez, o que muda onde as Uints novas nascem;
- a busca podia "reaproveitar" a Uint morta, que não está mais na lista do território. Daí os 481 fracassos.

O estado salvo está correto (u_dead e ustr_dead vão para o arquivo). O erro estava só na reconstrução do índice ao carregar.

## Correção

Em `corpos_iniciais` e na reconstrução de `cubos`, as Uints com u_dead e as Ustr com ustr_dead não voltam ao índice. Também entrou `V19_PAUSA="ap,s"`, uma pausa forçada uma única vez nesse ponto, para testar que a retomada reproduz a execução contínua. A campanha usa `V19_PAUSA=3,0`, que força a retomada logo depois do intervalo 3, o ponto exato do defeito.

## O que foi afetado

- **Rodada final, braço "tudo" (final-tudo-compacta263 e final-tudo-compacta790):** as duas volumétricas foram retomadas depois do intervalo 3 (790 em "apresentação 4, 0.0 s"; 263 em "apresentação 4, 50.0 s"). A partir daí, os números delas misturam o efeito das podas com o defeito. O tamanho do efeito em cada medida ainda não é conhecido.
- **Rodada final, braço "ramos":** sem poda de Uints, então não é afetado por este defeito (0 fracassos nas duas volumétricas).
- **Rodada 7 e braços R7 da campanha:** não têm poda, não são afetados (identidade conferida).
- **Campanha, primeira execução do braço A:** 790 retomado em "apresentação 5, 80,0 s" e 263 retomado na apresentação 5. Os arquivos foram renomeados para `esp-a-retomada-defeituosa-*` e o braço A está sendo rodado de novo com a correção.

## Conferência (feita em 03/12)

- **esp-a-compacta790 com a correção:** retomado à força em "apresentação 4, 0,0 s", o ponto exato do defeito. Saiu idêntico à primeira execução em todas as linhas de progresso e em todo o JSON, contadores incluídos. A correção está confirmada.
- **A primeira execução de 790 não foi alterada pelo defeito:** a retomada em "apresentação 5, 80,0 s" não chegou a esbarrar em nenhuma Uint morta.
- **O arquivado final-tudo-compacta790 é diferente:**
  - na apresentação 4, tem 61654 emissores contra 61766 e 39923 Uints contra 40035;
  - na apresentação 5, tem 44763 Uints contra 44922 e 261653 ramos contra 261843;
  - tem 481 fracassos de Uint fora da lista do território contra 0.
- **esp-a-compacta263 com a correção:** idêntico à primeira execução em todas as linhas de progresso.
- **final-tudo-compacta263 arquivado:** o efeito é mínimo.
  - ramos, disparos e todos os contadores são iguais;
  - só a contagem de Uints difere: 48852 contra 48853 na apresentação 4 e 52871 contra 52873 na 5;
  - é uma Uint morta "reaproveitada" no lugar de uma nova, depois da retomada em "apresentação 4, 50,0 s".
- **Resumo:** o defeito alterou de forma visível só o final-tudo-compacta790. O 263 mudou em 1 ou 2 Uints. Os braços A da campanha (corrigidos) servem de "tudo" limpo.
