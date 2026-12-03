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

## Conferência prevista

O novo esp-a-compacta790 (retomado à força depois do intervalo 3, já com a correção) tem de ser idêntico à primeira execução (contínua até "apresentação 5, 80,0 s") em todas as linhas de progresso até esse ponto. Se for, a correção está confirmada.
