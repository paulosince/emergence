# V20 · Marcas direcionais nos ramos do Tiamat e a pergunta do freio

**Controle sintético local, separado da rodada V20.** Uma Upro com ponta livre já existe. Não há som, cóclea, Uint, contato, aceite, retração nem linha na interface. As incidências são horários de chegada à ponta (não transmissão ao alvo, nem teste de tempo de condução). A ponta em atividade avança a 0,8 µm/min, com ou sem incidência. Nenhum freio está ligado neste controle.

## O que foi comparado

Mesma Upro, mesmo relógio (4 min observados), pistas de alcance finito em duas direções. A ponta só vê amostras de concentração vizinhas; não recebe um ID ou posição de fonte. Uma chegada reforça picos locais. Dois picos distintos podem abrir uma bifurcação; cada ponta mantém marcas no seu próprio setor e continua tendo a mesma origem. Sem pista retida, volta à direção do corredor inicial. A velocidade não é multiplicada pela intensidade. O ensaio limita-se a uma bifurcação para isolar o mecanismo, não fixa um teto para Tiamat.

| Controle | Resultado |
| --- | --- |
| Duas pistas, com ramos | Uma bifurcação; duas pontas exploraram direções opostas. |
| Mesmas pistas, ponta única | Seguiu a mais intensa; sem segundo percurso. |
| Uma pista, com ramos permitidos | Uma ponta só. |
| Sem pista / sem incidências | Uma ponta só, sem reforço, ainda avançando. |
| Duas pistas, sem persistência das marcas | Abriu dois ramos; a orientação diferenciada desapareceu sem novas chegadas. |
| Pistas espelhadas | Resultado espelhado, sem mudar comprimentos. |

Com ramos, a chegada observada em t=20 s marcou as duas pontas sem somar uma nova origem. A t=120 s, as marcas ainda orientavam a ±45° no silêncio, após o campo sintético já ter expirado. A t=210 s, as marcas já não orientavam e as pontas continuavam avançando; a t=240 s todas as pontas tinham percorrido 3,2 µm. Isso demonstra a separação direção/velocidade **nesta implementação**, e também a falta de freio. Não demonstra formação de relações ou um mecanismo biológico.

### Convenções instrumentais (não valores biológicos)

Os 11 setores angulares (−75° a +75°, a cada 15°), amostragem a 10 µm, alcance de 5 µm, amplitudes 0,85/1, limiar 0,15, quatro chegadas espaçadas de 10 s, passo de 1 s, campo de 4 s, marcas com e-fold de 60 s e expiração a 180 s são da bancada. Separam sinais distintos, silêncio e expiração dentro da janela de observação; não são parâmetros de PCRT, ITS, aceite ou condução. A geometria planar apenas isola a escolha de direção. Este código não pode avaliar janela hebbiana de 1 ms.

Reprodução: `node --input-type=module -e 'import {check} from "./ensaio.mjs"; console.log(JSON.stringify(check(),null,2))'` nesta pasta. [Saída dos sete controles](./resultados.json).

## O que o NB sustenta sobre frear

- [Druckenbrod & Goodrich (2015), Figs. 5–7](https://pmc.ncbi.nlm.nih.gov/articles/PMC4682787/#F5): filmagem de processos **periféricos** do gânglio espiral embrionário de camundongo. Pontas vizinhas foram distintas: avanço contínuo, cruzamento seguido de retração, pouca progressão líquida. Sustenta estados locais distintos, não uma velocidade líquida fixa nem ausência de pista como gatilho demonstrado.
- [Defourny et al. (2013), Fig. 5](https://www.nature.com/articles/ncomms2445#Fig5): sinal repulsivo ephrin-A5/EphA4 causou colapso do cone tipo I; na ausência da via, um subconjunto ultrapassou a região esperada. Tipo II não teve a mesma resposta em cultura. Sustenta um freio dependente do que a ponta encontra, sem importar a molécula ou inferir esse mesmo mecanismo na projeção central.
- [Meyer & Smith (2006), Figs. 4–5](https://pmc.ncbi.nlm.nih.gov/articles/PMC6673851/#F5): na via visual de peixe-zebra, o tempo de ~19 min descreve a maior parte dos ramos novos no ajuste, mas 17% persistiram ≥3 h. Marcadores pré-sinápticos estáveis apareceram em pontos onde retrações se detiveram. Não calibra um temporizador de abandono e não equivale ao aceite da CLEAR.
- [Mutalik et al. (2023)](https://www.nature.com/articles/s41467-023-39516-z): em outro preparo neural, ephrin-A5 e Slit1 produziram trajetórias diferentes durante o colapso. Parada transitória de avanço e retração são respostas distinguíveis; não é preciso começar a modelá-las como uma coisa só.

## Candidata de ensaio, não decisão

**Freio reversível por ponta exploratória**: após ingresso na exploração local, comparar pausa quando não houver suporte direcional local sustentado versus controle sem freio. Se voltar uma pista suficiente, a ponta pode retomar a mesma velocidade, sem reconstruir o trecho já existente. Medir pausas úteis, ramos que voltam a avançar, pontas paradas por falta de pistas e possibilidade de estagnação antes de qualquer pista. Não fazer a expiração de uma marca de direção equivaler automaticamente a fim de crescimento, fazê-la agir dentro da Cpro ou permitir poda de conexão. Um braço negativo explícito por sinal repulsivo é uma comparação distinta; recuo de ramo ainda livre e aceite por ITS ficam em testes próprios. Nenhum desses freios foi executado aqui.
