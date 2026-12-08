# V20 · Freio reversível do ramo exploratório

**Controle local sintético**, separado da rodada V20 e do aceite por ITS. Começa com Upro livre já constituída. Não simula formação da Upro, aproximação, Uint, conexão, poda ou recuo. A interface oficial não foi alterada.

## Regra ensaiada

- Cada ramo olha só para o suporte de uma pista no seu setor e mantém seu próprio relógio de ausência. Enquanto ativo, avança a **0,8 µm/min**, independentemente de incidências.
- Sem suporte local por um intervalo, pausa no ponto já alcançado. Um sinal local detectável faz retomar à mesma velocidade, mesmo sem outra incidência. A pausa não apaga a trajetória.
- O sensor de pausa/retomada mede a pista física atual. É separado da marca de direção acumulada por incidências; não se esperou que a marca expirasse para frear. Não há alvo preatribuído, consulta por IDs nem freio global.
- **Instrumental, não biológico:** 25 s de ausência, limiares de 0,10 para manter a detecção e 0,15 para voltar a detectar, e as pistas e relógio da [bancada anterior](./README.md). Valores separam as fases no controle, não calibram tempos constitutivos da PCRT.

## Resultados em 4 min observados

| Condição | Resultado |
| --- | --- |
| Dois ramos, uma pista some, volta e some de novo | O ramo correspondente pausou aos **58 s**, retomou aos **120 s**, do mesmo ponto, e pausou de novo aos **168 s**. Fechou com **1,413 µm**; o outro avançou **3,2 µm**, sem pausa. O último percorrimento da entrada foi aos 30 s, então a retomada não foi acionada por nova incidência. |
| Mesmas pistas, sem freio | Ambos avançaram **3,2 µm**. |
| As duas pistas acabam | As duas pontas pausaram aos **58 s**, com **0,773 µm** cada. |
| Pista real do controle fora do alcance inicial | Com freio, ponta parou aos **25 s**, **0,333 µm**, sem detectar a pista; sem freio, entrou no alcance e detectou-a aos **130 s**. |
| Pistas espelhadas | Espelhou o lado da pausa, preservando os tempos e os comprimentos. |

Checagens automáticas verificam as transições locais, posição idêntica durante a pausa, ausência de encurtamento, comprimento acrescentado constante enquanto ativo e preservação exata dos sete resultados do controle anterior. [Saídas deste controle](./resultados-freio.json).

## Conclusão

**O freio funciona onde a pista já é acessível, mas não serve como regra geral de busca.** Pode parar uma ponta antes que ela chegue ao alcance de uma pista. Próxima comparação sugerida (não executada): uma fase local de busca inicial com alcance ou orçamento explícito, separada da gestão de um ramo que já encontrou uma pista; medir quantas pontas ficam bloqueadas e quantas voltam a explorar. Um orçamento não é uma constante do NB e não deve ser escolhido para forçar encontro. Recuo de ponta livre, sinais repulsivos, dinâmica territorial de Ustr e aceite devem ser ensaiados à parte.

Reprodução: `node --input-type=module -e 'import {checkBrake} from "./ensaio.mjs"; console.log(JSON.stringify(checkBrake(),null,2))'` nesta pasta. Nenhum parâmetro do modelo oficial foi alterado.
