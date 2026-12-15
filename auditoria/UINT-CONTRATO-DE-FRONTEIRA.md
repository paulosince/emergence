# Núcleo Uint · decisões e convenções para os primeiros casos
    
**Escopo:** integração local, não formação da malha nem implementação definitiva. Convenções abaixo explicitam os primeiros fixtures; nenhuma duração ou escala ilustrativa vira parâmetro biológico.

## O que veio diretamente de Paulo

Na [conversa de infraestrutura](https://chatgpt.com/c/6b1fcc02-eed0-83e8-be6c-e3a39d11a61d), Paulo explicou que cada incidência soma independentemente por X ms e depois reduz a integração pelo mesmo montante; só ultrapassar o limiar produz disparo. Novas chegadas somam durante a refratariedade. Paulo confirmou que, ao terminar a janela, a Uint deve emitir se a integração ainda superar o limiar, mesmo que nenhuma incidência nova chegue. O desenho discutido usou consumo integral; restringir inicialmente esse comportamento ao contrato dos casos propostos, sem generalizar a outros mecanismos silenciosamente.

## Convenção explícita de fronteira para o ensaio

- Para uma contribuição que chega em A e expira em E, sua magnitude vale em A e já não vale em E: intervalo `[A,E)` com duração positiva. É a leitura operacional de contribuir por X ms, não por X ms mais um instante. Para a refratariedade, vale o mesmo princípio: no primeiro instante fora da janela, emissão pode ocorrer.
- Para cada instante simulado, dar efeito a todas as expirações e chegadas daquele instante antes de avaliar ultrapassagem e disponibilidade de emissão. Se o mesmo instante for o término da janela, avaliar no estado após essas alterações. Não avaliar estados intermediários criados pela ordem de processamento. Não fixar resolução, tipo numérico ou a forma de implementação por esta convenção de fixture.
- Quando um caso usar consumo integral, marcar todas as contribuições vivas consumidas explicitamente; uma expiração pendente de contribuição consumida não altera a integração novamente. Não fundir identidades. Repetir com permutações da mesma entrada quando houver simultaneidade. Não forçar independência bit a bit sem especificar também a redução numérica.

## Casos de borda a rodar (valores sintéticos; unidades ilustrativas)

| Caso | Estado no instante crítico | Resultado esperado, não executado |
|---|---|---|
| Acima ao fim da refratariedade | Limiar 1,5; duas contribuições vivas de 1,0 cada; o fim de janela é em 1,3 ms e não há chegada em 1,3 | Um disparo em 1,3, sem esperar nova chegada. |
| Expiração e fim simultâneos | 2,0 imediatamente antes; uma contribuição de 1,0 expira exatamente no fim | Soma 1,0, nenhum disparo. |
| Expiração, chegada e fim simultâneos | 2,0 antes, expira 1,0, chega 0,5 e acaba a janela | Soma 1,5, nenhum disparo, em todas as ordens físicas. Controle: chegada de 0,75 deve dar 1,75 e exatamente um disparo. |
| Expiração de contribuição consumida | Disparo consome integralmente A e B. C chega depois. Em seguida expira A | C permanece integralmente viva; nem A nem B volta a subtrair. |

Condição fora deste fixture: se a decisão sobre consumo parcial, função de decaimento ou duração variável mudar, registrar o contrato novo e casos que o distinguem. A escolha do limite temporal aqui é uma convenção declarada de teste. Não descrevê-la como medida neurobiológica.
