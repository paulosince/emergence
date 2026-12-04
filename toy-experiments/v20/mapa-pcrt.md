# Mapa do PCRT na V20

A **PCRT** é o processo constitutivo que a CLEAR investiga. O arquivo `pcrt.py` guarda a implementação experimental da V20. O arquivo contém tanto a realização experimental desse processo (constituição de unidades e caminhos) quanto as regras de propagação, plasticidade, disparo e poda que o cercam. O nome não afirma que as mesmas regras servirão a todas as modalidades ou níveis.

## Onde ler

[`simulacao/pcrt.py`](simulacao/pcrt.py) tem **1.167 linhas** (incluindo documentação e espaços), **17 funções de módulo e nenhuma classe**. As duas entradas usadas pelo executor são `simular` e `intervalo`.

| Linhas | Papel |
|---|---|
| 1–54 | Documentação herdada dos ensaios da V19, não um novo protocolo. |
| 55–365 | Parâmetros e funções auxiliares: fila por tempo, reservas, ocupação e territórios, confiança e marca plástica. |
| 367–958 | `simular`: processa um bloco de incidências, atualizando a malha e deixando na fila o que chega depois do fim do bloco. |
| 960–1158 | Regras entre apresentações e `intervalo` (a função começa na linha 989). |
| 1160–1167 | Nomes dos contadores para resultados e diagnóstico. |

## O que acontece com uma incidência

1. A entrada auditiva entrega **tempo, ponto transdutivo e magnitude**. O PCRT alterna a próxima emissão dessa entrada e o primeiro evento pendente da fila. A fila guarda entregas agendadas, não uma trajetória interpolada a cada milissegundo.
2. Um ponto de entrada pode primeiro contribuir para o crescimento da Upro do nervo. Quando há caminho funcional, o PCRT agenda as chegadas pelos ramos; os atrasos e as forças determinam quando e com qual magnitude elas chegam. Ramos de uma mesma emissão carregam o mesmo ID de emissão.
3. Uma Uint conserva chegadas recentes num buffer circular. Se está em condição de integrar, soma as chegadas na janela, ponderadas pelo tempo. Na condição com a correção da regra B, também exige pelo menos dois IDs de emissão distintos. Se passar, registra as participações e agenda um disparo; não confunde a chegada com o disparo.
4. Quando uma emissão não encontra caminho ou não participa de integração até o prazo, a lógica de fracasso a registra pelo emissor. A Ustr procura fracassos próximos no tempo entre outros membros de seu território. Essas coincidências têm consequências: quando as regras e a geometria permitem, podem constituir ou reaproveitar uma Uint, formar e alongar ramos. Com Tiamat habilitado, a mesma origem e destino formam uma família de ramos, não Upros duplicadas.
5. Entre apresentações, se a condição habilita o tratamento estrutural, o PCRT atualiza a estabilidade pelo histórico de participação e aplica as podas configuradas. A deriva de força e o relógio do intervalo dependem da condição. A malha não é reiniciada ao passar de uma gravação para a seguinte.

## Decisões de implementação para auditar

O estado está em arrays NumPy tipados, indexados por ID, e as rotinas são compiladas com Numba. Uma Uint não é um objeto Python com método próprio; coordenadas e atributos são colunas separadas. Isso evita objetos na parte mais executada, mas hoje o código mistura representação de estado, processamento e regras em `simular` (592 linhas). A assinatura passa muitas colunas por posição; trocar duas de tipo compatível pode não levantar erro. É uma prioridade de auditoria, não prova de um bug.

Separar, sem alterar o significado nem a ordem dos eventos: a fila e seu desempate, os grupos de arrays com nomes explícitos e as regras de constituição, integração e poda. Antes de separar, fixar comparações para o estado e para a sequência de eventos; totais iguais não bastam. Não alterar simultaneamente o formato de estado, a regra científica e a ordem de execução.

**Empates na fila:** a comparação do heap usa só o instante. A entrada sensorial tem precedência se empatar com a cabeça da fila; entre eventos internos de mesmo instante não há uma segunda chave explícita. A ordem depende da forma como o heap foi construído. Isso não prova divergência, mas torna a preservação da fila e os testes de empate importantes.
