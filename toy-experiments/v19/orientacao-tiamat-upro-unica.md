# V19 — Upro única, ramificação Tiamat e identidade da incidência

Orientação de Paulo para Claudinha · 1º de dezembro de 2026

## Decisão de arquitetura

Para cada par dirigido de unidades A → B, deve existir no máximo uma Upro. Se outro percurso entre as mesmas unidades for necessário, a Upro existente ganha um ramo. Chamamos de **Tiamat** essa Upro ramificada. A unicidade vale também quando pares de coincidência diferentes do motor solicitam uma ligação A → B já existente.

A origem A emite uma vez por disparo. Cada cabeça transmite uma chegada que conserva a identidade da emissão original. A Uint B integra os efeitos que chegam pelos ramos. Portanto, um disparo de A pode produzir várias chegadas físicas a B e contribuir para **no máximo um episódio de integração em B**. Dentro desse episódio, as chegadas da mesma emissão contam como **uma única incidência independente**. A ramificação, por si só, jamais habilita A a disparar B sozinha. A regra é local a cada destino.

Separar nos registros emissão de origem, Upro, ramo percorrido, instante de chegada, amplitude e episódio de integração. Os ramos podem ter efeitos somáveis conforme a regra de força do motor. A decisão sobre identidade não autoriza multiplicar a força total ao criar cabeças. Documentar como a força é distribuída antes de interpretar ganho de convergência.

## Garantia temporal

Para todos os ramos ativos da Upro A → B, calcular a dispersão Δ como o maior atraso efetivo menos o menor. Considerar a família inteira, inclusive o ramo-base. Se os atrasos puderem mudar com emissões em trânsito, usar limites que cubram também essas emissões.

Sejam W a janela máxima durante a qual B ainda conta uma chegada, I_A o menor intervalo possível entre emissões de A e I_B o menor intervalo possível entre inícios de integração de B. Verificar simultaneamente:

1. **I_A − Δ > W.** A chegada tardia de um disparo e a precoce do disparo seguinte ficam separadas além da janela de B.
2. **Δ + W < I_B.** Quando B puder integrar de novo, até a chegada mais tardia da emissão que participou do episódio anterior já terá expirado.
3. Manter a dispersão dentro da janela de soma pretendida para as cabeças. No motor de referência, a janela de peso integral é 0,300 ms.

No [motor congelado da rodada 6](https://github.com/paulosince/emergence/blob/60e9844/toy-experiments/v19/motor/sdom_c.py), para Uint → Uint, o ciclo mínimo é 1,100 ms (0,600 ms até o disparo e 0,500 ms de refratariedade). A janela inclusiva é 0,900 ms. Segue **Δ < 0,200 ms**. À velocidade basal, dois cubos de diferença satisfazem o limite, três atingem a fronteira excluída e quatro a ultrapassam. Evitar que arredondamentos admitam a igualdade. Recalcular a garantia para outras classes de origem, velocidades ou parâmetros. Se faltarem limites de emissão para uma origem, registrar a lacuna.

Essas condições impedem a sobreposição entre emissões sucessivas e o reaproveitamento entre episódios. Duas cabeças da mesma emissão ainda podem chegar juntas e ultrapassar um limiar de amplitude. Preservar também o critério de independência na decisão de disparo. O identificador no log, sozinho, não faz essa garantia operar.

## Verificação antes da rodada

| Caso mínimo | Resultado esperado |
|---|---|
| Dois processos de formação pedem A → B | Ambos encontram a mesma Upro. Um percurso adicional, se admissível, recebe identidade de ramo. |
| Só A emite uma vez, com duas cabeças ativas e soma potencialmente supralimiar | Uma emissão, duas chegadas, uma incidência independente e zero disparos de B. |
| A emite duas vezes no intervalo mínimo, com ramo longo do primeiro disparo e curto do segundo | Nenhuma janela de B contém chegadas das duas emissões. |
| Cabeça curta de A e entrada independente C iniciam uma integração. Outra entrada D chega assim que B se recupera | Nenhuma cabeça daquela emissão de A contribui para o segundo episódio. |
| B recebe A e C independentes, dentro da janela e com força suficiente, estando apta a integrar | O disparo legítimo continua possível. |
| Dispersão abaixo, exatamente na fronteira e acima dela | Apenas o primeiro caso satisfaz a garantia estrita. |

Testar também várias cabeças e o reencontro de um caminho já existente. Informar separadamente o que foi demonstrado por inspeção, o que passou nos testes e o que ocorreu em execução. Usar as volumétricas 263 e 790 como referências para comparação. O critério de nascimento das cabeças, a seleção por participação e a poda permanecem questões experimentais próprias.
