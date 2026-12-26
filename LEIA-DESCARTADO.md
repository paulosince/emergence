# Descartado: motor do Sdom da madrugada de 26/12/2026

**Este ramo não vale como resultado do Sdom.** Fica guardado só como registro, a pedido do Paulo ("Tudo da madrugada de hoje pode ir pro lixo…"; "Jogue em um discarded", 26/12/2026).

## Por quê

O motor montou um mundo próprio, fora do ambiente das V19 e V20:

- uma placa de entrada inventada, em vez da cóclea do ambiente;
- o núcleo coclear como um elipsoide com o volume do de camundongo, em vez dos núcleos do mapa do Sdom (`bancada-v20/mapa-sdom.json`);
- uma rede regular nova de cerca de 11,9 mil Ustrs por núcleo, em vez das 106.500 já sorteadas e dispostas (`bancada-v20/ustr-iniciais.js`);
- sem sala, cabeça do robô nem as outras regiões do Sdom;
- uma página nova, em vez da interface do próprio Sdom.

Por isso as rodadas das 9 notas e do primeiro minuto da Tocata, as análises e as "decisões da madrugada" deste ramo não servem como evidência sobre o Sdom.

## O que continua valendo (fora deste ramo)

As regras que o Paulo decidiu na noite de 25/12 (encostar dispara o desvio; com Uint, avaliar o aceite antes de desviar; tubo reto entre Ustrs; desempate pela mais longa, depois pelo sinal mais antigo, depois sorteio com semente) continuam valendo. Elas estão no documento de requisitos do motor no ambiente das V19 e V20, que aguarda a revisão dele. A regra do desvio segue pendente: a leitura usada aqui (manter a direção de fuga enquanto encosta no mesmo obstáculo) não era a dele.

O ramo antigo `claude/motor-sdom` foi renomeado para este, sem apagar nenhum commit.
