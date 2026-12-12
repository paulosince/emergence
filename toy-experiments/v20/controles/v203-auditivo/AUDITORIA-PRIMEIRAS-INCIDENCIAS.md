# Primeiras incidências por posição · auditoria V20
Não é uma rodada de crescimento nem uma alteração do atlas. Os 12 caminhos/suportes do piloto V20.3 não são escala de referência para a simulação integral. Identificadores aqui são chaves de auditoria da origem, nunca endereço de destino.

## Reprodução
Em um diretório de saída novo, rode o comando da auditoria integral com o argumento adicional `--primeiras-incidencias` após o diretório de saída. O WAV, microfones, regras V18 e seleção histórica são os mesmos. `primeiras-incidencias.json.gz` registra uma linha por posição com pelo menos uma incidência positiva: faixa, posição, primeiro tempo em segundos, primeira magnitude, contagem positiva total. Não registra cada tempo posterior; a PCRT deve consumir o fluxo real de incidências se precisar deles. Compare com o visual integral prévio e o registro binário de pulsos do piloto:

```sh
python verificar-primeiras.py "$DESTINO/primeiras-incidencias.json.gz" "$WEB/v203-transducao-todas.json.gz" "$WEB/v203-pulsos-cpro.bin.gz"
node auditar-corredores.mjs "$WEB" "$DESTINO/primeiras-incidencias.json.gz"
```

## Resultado do minuto
- Esquerda: 18.663 posições em 62 faixas, 17.292 até 1 s.
- Direita: 18.320 posições em 63 faixas, 16.546 até 1 s.
- Primeiras incidências por volta de 223 ms. Ao fim, 307.399.869 incidências positivas somadas. Contagens completas coincidem com o relatório visual anterior. Para as 12 origens comuns, primeira incidência (tempo e magnitude) e contagem iguais às do registro histórico. O arquivo verde foi reproduzido byte a byte.
- SHA-256 do arquivo de primeiras incidências: `00d2a79867e65a46a1905f0150e3cf4171565ef24463b01912b9175c61245af1`.
- A regra condicional “uma Upro por primeira incidência positiva” faria 33.838 origens elegíveis no primeiro segundo. Não equivale a conexões, nascimentos efetivos nem alvos.
- Reutilizar literalmente o eixo antigo por faixa para o conjunto inteiro resultaria em apenas 62/63 coordenadas distintas de saída, com até 425/420 pontas na mesma posição. Isso vem da geometria, não de uma convergência hebbiana. Sob a velocidade intrafeixe do piloto, todos os percursos reconstruídos sairiam antes do fim do áudio; isso não resolve o crescimento posterior nem autoriza afirmar que saíram em uma rodada integral.

## Próximo teste
Implementar em bancada a formação a partir da entrada integral, separando trajetórias por posição e testando exclusão mútua/continuidade em 3D. Comparar os eventos e tempos de entrada/saída, incluindo os percursos que ficam bloqueados. Não trocar somente o gerador de caminhos por uma multiplicação dos mesmos eixos. A geometria visual orgânica vem depois; a simulação precisa registrar o que aconteceu, sem forçar a chegada, criar Uint por endereço ou reapresentar o áudio. Qualquer regra nova para agregação local ou início de crescimento precisa ser explícita, com controle e sem ajustar para a saída desejada.
