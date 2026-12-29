# S-91 / S-93 — Territórios elásticos: primeira bancada

[Run 52634436036](https://github.com/paulosince/emergence/actions/runs/52634436036), commit dcfc22e075d1162d5a2b41034e4e56b5c6c1826a. 45 inserções independentes, centros imóveis, células de potência racionais, três perturbações, três locais de inserção, cinco pesos atribuídos à nova Ustr (pesos existentes zero). Todos os somas permanecem no interior de seus respectivos domínios. O volume exato da caixa e a reciprocidade das faces foram verificados nos 45 casos.

| Jitter µm | Local | Peso (% distância² mínima) | Grau nova | Máximo | Ustrs >14 | Faces antigas perdidas |
|---:|---|---:|---:|---:|---:|---:|
|0|void|-80%|4|15|4|0|
|0|void|-40%|8|15|8|0|
|0|void|0%|8|15|4|2|
|0|void|40%|16|16|13|2|
|0|void|80%|16|16|13|6|
|0|mid|-80%|8|15|6|1|
|0|mid|-40%|8|15|6|1|
|0|mid|0%|8|15|6|1|
|0|mid|40%|14|15|6|7|
|0|mid|80%|14|15|6|7|
|0|void2|-80%|4|15|4|0|
|0|void2|-40%|8|15|8|0|
|0|void2|0%|8|15|4|2|
|0|void2|40%|16|16|13|2|
|0|void2|80%|16|16|13|6|
|2|void|-80%|4|15|4|0|
|2|void|-40%|8|15|8|0|
|2|void|0%|8|15|4|2|
|2|void|40%|15|15|12|2|
|2|void|80%|16|16|13|6|
|2|mid|-80%|8|15|6|1|
|2|mid|-40%|8|15|6|1|
|2|mid|0%|8|15|6|1|
|2|mid|40%|14|15|8|5|
|2|mid|80%|14|15|6|7|
|2|void2|-80%|5|15|5|0|
|2|void2|-40%|8|15|8|0|
|2|void2|0%|8|15|4|2|
|2|void2|40%|16|16|13|2|
|2|void2|80%|16|16|13|5|
|5|void|-80%|8|15|8|0|
|5|void|-40%|8|15|4|2|
|5|void|0%|10|15|6|2|
|5|void|40%|14|15|10|3|
|5|void|80%|16|16|13|4|
|5|mid|-80%|8|15|6|1|
|5|mid|-40%|8|15|6|1|
|5|mid|0%|9|15|7|1|
|5|mid|40%|12|15|8|3|
|5|mid|80%|13|15|7|5|
|5|void2|-80%|5|15|5|0|
|5|void2|-40%|8|15|8|0|
|5|void2|0%|12|15|10|1|
|5|void2|40%|15|15|12|4|
|5|void2|80%|16|16|11|7|

## Resultado

- 45/45 coberturas geométricas exatas; **0/45** configurações respeitaram o máximo de 14 vizinhos por face. Grau máximo 15–16; ampliar ou diminuir somente o território novo não resolve.
- Mesmo retração suficiente para que a nova tenha somente quatro vizinhas na BCC ideal deixa quatro antigas com 15. A expansão permite eliminar algumas faces antigas, porém gera outras.
- Não refuta deformação local conjunta. A alternativa de inserir a nova como intermediária de uma fronteira completa, subdividindo a relação A–B em A–C–B, é candidata a investigar (geometria não necessariamente convexa). Isso implica reconstituir a ligação física: não é substituição causalmente equivalente nem permite descartar incidências em trânsito.
- Peso geométrico é proxy analítico, não regra fisiológica. Nenhum ajuste no motor oficial; dados brutos nos logs e artifact da execução.
