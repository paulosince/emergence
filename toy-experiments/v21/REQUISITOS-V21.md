# V21 · Requisitos funcionais e não funcionais

> **Estado:** proposta da V21, aguardando a revisão do Paulo Rogério da Silva (26/12/2026). Nada aqui está aprovado nem implementado. Os itens marcados como pendentes são decisões dele. Espelho, em Markdown, do documento de revisão: https://claude.ai/artifact/CrP7hWNsaGkqa6JcvZJYiJ

Mapa dos módulos Rust: [MAPA-MODULOS-V21.md](MAPA-MODULOS-V21.md).

## Objetivo e escopo

A V21 é o motor em Rust das regras de constituição novas, rodando sobre o ambiente que as V19 e V20 já usam, sem trocar nada dele. Este documento diz o que a V21 tem de fazer e como, para o Paulo revisar antes de qualquer código.

- **Entra no escopo:** ler o ambiente das V19 e V20 (sala, cabeça, regiões, núcleos e Ustrs já sorteadas), receber as incidências da borda da V18 e constituir Upros, Uints e ligações pelas regras aprovadas, com telemetria completa e saída para a interface do próprio Sdom.
- **Fica fora:** rodar as 9 notas ou a Tocata, fazer página nova, mexer no main e escolher qualquer regra que o Paulo ainda não decidiu.
- **O que a madrugada deixa:** os resultados de 26/12 não valem como resultado do Sdom, porque o motor montou um mundo próprio (placa de entrada, núcleo em elipsoide de camundongo, rede regular de cerca de 11,9 mil Ustrs). O código que não depende desse mundo pode ser aproveitado, e o mapa de módulos diz qual.

- **Onde fica, no padrão das versões anteriores:** o ramo `claude/v21` (como `claude/v18` e `claude/v19`), com o código em `toy-experiments/v21/motor/`, os arquivos de configuração em `toy-experiments/v21/config/` e o arquivo de pesquisa das decisões em `toy-experiments/v21/pesquisa-decisoes-v21.md`. A interface continua sendo a bancada da V20 (`bancada-v20/`). O trabalho da madrugada não é V21: fica no ramo `discarded/motor-sdom-madrugada-2026-12-26`.

Cada requisito diz de onde vem: palavras do Paulo, uma regra registrada no repositório (com o número só entre parênteses) ou um arquivo do ambiente. O que ainda não está decidido aparece como pendente do Paulo, com as palavras dele, sem leitura escolhida por mim.

## O ambiente das V19 e V20, que fica como está

O motor lê o ambiente dos arquivos da bancada da V20 e não redesenha nenhuma parte dele. Li os arquivos abaixo hoje, no repositório (main e ramos); o que não encontrei está marcado.

| Elemento | Como está hoje | Onde está |
| --- | --- | --- |
| Sala | Entra como está: 2 × 2 × 3 m, da V0.17, sem reflexão; robô a 0,6 m de uma fonte sonora e a 1,4 m da outra; fontes em x = 0 e x = 2 m, robô em (0,6; 1,0; 0,355) m | `toy-experiments/v18/especificacao-transducao.md` (linha 19), `bancada-v20/v204-resultado/sala-v20.4.json` |
| Cabeça do robô | Entra como está. Para o som, cabeça esférica de 10 cm (Brown e Duda), usada pela borda da V18. Para a anatomia, o cérebro do atlas neonatal de 40 semanas (Schuh et al., TemplateFlow dhcpVol, CC BY 4.0), escalado para 257.064 mm³ de tecido (fator linear 0,928); pavilhões em x = ±53 mm, microfones em ±50 mm, cócleas em ±42 mm | `toy-experiments/v18/encerramento-transducao.md` (linha 16), `bancada-v20/mapa-sdom.json` |
| Regiões do Sdom | Dez malhas: frontal, parietal, temporal, occipital, ínsula, cíngulo, subcortical, tálamo, tronco encefálico e ventrículos | `bancada-v20/mapa-sdom.json` |
| Núcleos cocleares | Os dois núcleos que recebem as unidades na V20, com a forma, a posição e o volume que já têm: centros em (−5,45; −5,72; 0,46) mm e (6,85; −5,72; 0,46) mm; 15,49 mm³ cada; forma de elipsoide com eixos de 1,12 mm (lateral) e 1,64 mm (anterior), e o terceiro eixo tirado do volume. Substituem o elipsoide de camundongo da madrugada | `bancada-v20/mapa-sdom.json`, `bancada-v20/ustr-iniciais.js` |
| Cóclea | Espiral com 64 faixas, a mesma geometria da borda da V18 | `bancada-v20/geometria-coclear.js`, `bancada-v20/coclea-compartilhada.mjs` |
| Ustrs já sorteadas | 106.500 por núcleo coclear, sorteadas com semente fixa (uma por lado) dentro do núcleo; densidade cresce do lado medial para o lateral (de 1,5 para 2 relativos) | `bancada-v20/ustr-iniciais.js` |
| Ligação entre Ustrs | Raio territorial de 60 µm nos contatos da interface | `bancada-v20/contatos-ustr.js` |
| Interface | A bancada da V20: cena, atlas e replay | `bancada-v20/index.html`, `bancada-v20/replay.html`, `bancada-v20/replay.js` |

Dois números do ambiente diferem das regras aprovadas e estão na seção de choques: o território da Ustr (60 µm de raio na interface, 50 µm de diâmetro na regra) e o corpo desenhado da Ustr (8,4 µm de raio no desenho, 8 µm de diâmetro na regra).

## Requisitos funcionais

Cada linha é uma coisa que o motor tem de fazer, dita em palavras. Quando a fonte é uma regra do repositório (`docs/settings-fontes.md`), o número vem entre parênteses só para achar a linha.

### Mundo e tempo

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 1 | Tratar espaço e tempo como discretos, em quanta de 100 pm e 1 ns, e decidir todo contato pela geometria inteira exata | Paulo, 25/12, “Feito de quanta” (S-73, S-01, S-02) |
| 2 | Processar os acontecimentos em ordem de tempo; o que cai no mesmo quantum de espaço e tempo segue o desempate do Paulo | Paulo, 25/12 |
| 3 | Desempatar duas pontas no mesmo cubo e instante assim: primeiro a mais longa, da origem até aquela ponta pelos ramos; depois a de sinal de plasticidade de propagação mais antigo; depois sorteio com semente | Paulo, 25/12 |

### Ambiente

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 4 | Carregar sala, cabeça, regiões, núcleos e Ustrs dos arquivos da V20, sem redesenhar, e converter milímetros em quanta com o arredondamento escrito no arquivo de configuração | Paulo, 26/12 |
| 5 | Usar as 106.500 Ustrs de cada núcleo coclear nas mesmas posições da interface, conferidas uma a uma contra o sorteio da interface | Paulo, 26/12 (“Toda uma estrutura de Ustr já sorteada e disposta”) |
| 6 | Saber em que região do atlas está cada ponta, para registrar quando ela sai do núcleo coclear | Paulo, 25/12 (“se extravasar o núcleo se tornar necessário”) |

### Entrada

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 7 | Receber as incidências da borda da V18 sem mudanças (som para incidências, fechada em 20/11) | Paulo, 25/12 |
| 8 | Entregar cada incidência por uma Utrd, que se liga só a Upro | Paulo, 19/12 (S-60) |
| 9 | Pôr a origem de cada Upro no ponto da cóclea do ambiente de onde vem a incidência | Ambiente da V20; o caminho da cóclea até o núcleo está pendente |

### Rede de Ustr

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 10 | Ligar duas Ustrs só quando os territórios se sobrepõem de fato (centros a menos de 50 µm; tangência não liga), com um registro próprio por par | Paulo, 19/12 (S-61, S-62, S-64, S-65) |
| 11 | Desenhar a ligação entre Ustrs como um tubo reto entre os corpos | Paulo, 25/12 (“Tubo entre os corpos”); espessura pendente |
| 12 | Passar o sinal de Ustr em Ustr a 60 µm/s (1.667 ticks por 100 pm, arredondado para cima) | Paulo, 19/12 (S-36, S-37) |
| 13 | Não deixar Ustr ser origem nem destino de Upro; a Ustr capta o sinal de plasticidade de propagação por dispersão | Paulo, 19/12 (S-58) |
| 14 | Entregar a distância à Upro só pelo tempo de ida e volta na rede de Ustr, sem número de distância no sinal | Paulo, 18/12 (S-11) |

### Upro

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 15 | Nascer a Upro com 0,8 µm; a cada divisão, filhos iguais com a área de seção conservada; mínimo de 0,2 µm | Paulo, 20/12 (S-69, S-70) |
| 16 | Crescer entre a velocidade basal de 0,8 µm/min e o teto de 58 µm/h, com os arredondamentos aprovados | Paulo, 18/12 (S-04, S-05, S-10, S-13) |
| 17 | Fixar a marca na primeira emissão, com vida de 24 h, sem nunca aumentá-la; repetições não criam marca nova | Paulo, 18 e 19/12 (S-14, S-15, S-16, S-49) |
| 18 | Chegar à região de contato com tempo para 60 min de exploração e 1 min de contato | Paulo, 18/12 (S-06, S-07, S-08) |
| 19 | Explorar com filopódios de 3 µm e 0,2 µm, de 1 a 6 por vez, cada um com direção sorteada por igual e vida sorteada entre 5 e 10 min | Paulo, 19 e 21/12 (S-38 a S-42, S-71) |
| 20 | Tratar o encostar como o gatilho de desvio e nunca deixar uma Upro atravessar outra peça | Paulo, 25/12 (“Encostar não é um problema. É o trigger de desvio”; “Problema é atravessar”) |
| 21 | Ao encostar em Upro, Ustr ou ligação de Ustr, só desviar; ao encostar em Uint, avaliar o aceite primeiro e desviar se for negado | Paulo, 25/12 |
| 22 | Desviar como o Paulo descrever | **Pendente**: a leitura da madrugada não era a dele |
| 23 | Não fazer revezamento de Upro em Upro | Paulo, 25/12 (“saímos da ideia de interneurônio”) |
| 24 | Dividir a Upro (Tiamat) quando a regra mandar | **Pendente**: a madrugada usou uma escolha minha |
| 25 | Regredir sem contato antes de a marca acabar | Paulo, 18/12 (S-12) |

### Criação de Uint

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 26 | Criar Uint pela rede de Ustr quando a busca não encontra Uint que atenda | Paulo, 19/12 (S-50) |
| 27 | Fazer a Uint nascer na posição de uma Ustr da região central entre as Upros do grupo, sorteada por igual entre as que servem | Paulo, 19/12 (S-51, S-54) |
| 28 | Só criar onde o volume está livre, sem regra de espaçamento a mais | Paulo, 19/12 (S-52) |
| 29 | Manter a Uint viva só enquanto vale o prazo das Upros do grupo; com conexão parcial, ela fica com as ligações que tem | Paulo, 19/12 (S-53, S-55) |
| 30 | Fazer o corpo da Uint como esfera de 15 µm | Paulo, 20/12 (S-68) |

### Uint, aceite e ligação

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 31 | Integrar só chegadas de origens diferentes; chegadas da mesma origem não integram entre si | Paulo, nov/2026 |
| 32 | Integrar juntas, na mesma janela, as incidências que chegam no mesmo instante | Paulo, 25/12 |
| 33 | Contar a tangência entre Upro e Uint como contato, que já permite avaliar o aceite | Paulo, 19/12 (S-66) |
| 34 | Aceitar ou recusar pela janela de 100 ms, comparando a primeira emissão; repetições antes do aceite não mexem em nada | Paulo, 18 e 19/12 (S-03, S-43, S-46, S-49) |
| 35 | Dar à ligação aceita estabilidade inicial entre 0,1 e 0,5, pela exponencial de 33 ms normalizada, e confiança inicial 0,1 | Paulo, 19/12 (S-43, S-44, S-47, S-48) |
| 36 | Permitir que um ramo se ligue à própria Uint de origem | Paulo, 19/12 (S-56) |
| 37 | Conduzir a incidência na Upro a 0,37 m/s, com atraso proporcional ao comprimento | Paulo, 25/12 (S-74) |
| 38 | Reforçar e decair as ligações pelas três classes, com período refratário, teto de três reforços em 4 h e meias-vidas aprovadas | Paulo, 18 e 19/12 (S-19 a S-35) |

A janela e o limiar de disparo da Uint, o lugar exato da Uint nova e quando a Upro se divide ficaram como escolhas minhas na madrugada, por isso estão entre os pendentes.

## Requisitos não funcionais

Estes requisitos dizem como o motor faz o trabalho: o que garante que o resultado é do Sdom, e não do código.

| Nº | O motor tem de | Fonte |
| --- | --- | --- |
| 39 | Ser determinístico: a mesma entrada, a mesma configuração e as mesmas sementes dão a mesma saída, bit por bit, em qualquer máquina | Paulo, 25/12 (“Tudo determinístico”) |
| 40 | Sortear só com semente registrada no arquivo de configuração | Paulo, 25/12 (“Sim, com semente”) |
| 41 | Ter toda variável num arquivo de configuração, com a fonte em cada linha; o motor recusa chave faltando, chave sobrando ou linha sem fonte | Paulo, 25 e 26/12 |
| 42 | Ter, para cada variável, a decisão que levou a ela num arquivo de pesquisa: o fenômeno no NB, a fonte lida, a simplificação, as perdas e quem aprovou | Paulo, 26/12; método do programa (`docs/program-methodology.md`) |
| 43 | Nunca trocar exatidão de cálculo por desempenho; atalhos de velocidade só valem se derem saída idêntica à conta completa, com teste que prove | Combinado com o Paulo na madrugada de 26/12 |
| 44 | Não programar o fenômeno: nenhuma ligação, Uint, destino ou caminho escolhido de fora; nenhum disparo inventado ou suprimido | Método do programa, regra de não substituição do fenômeno |
| 45 | Gravar a telemetria pedida: contatos, desvios, aceites e recusas, saídas do núcleo coclear, pontas que não alcançam Uint | Paulo, 25/12 |
| 46 | Gravar os tempos separados: tempo de algoritmo, tempo de decisão, tempo de cálculo e a diferença entre tempo de modelo e o tempo gasto por falta de eficiência da máquina; tempos de máquina ficam fora do resultado | Paulo, 25/12 (“Opaaa, tempos”; “As duas”) |
| 47 | Gravar a trilha de cada unidade criada: incidência, transdução, estados, regra que pediu a criação, argumentos e participação depois | Método do programa (trilha causal obrigatória) |
| 48 | Mostrar tudo na interface do próprio Sdom (a bancada da V20), no formato que ela já lê; nada de página nova | Paulo, 26/12 |
| 49 | Ficar no ramo claude/v21, na pasta toy-experiments/v21, sem tocar o main, e sem pedido de mescla até o Paulo pedir | Combinado com o Paulo |
| 50 | Usar só os nomes da nomenclatura do repositório; nenhum termo novo sem aprovação | Paulo (`docs/nomenclature.md`) |
| 51 | Separar, em todo relato, o que foi implementado, executado, observado e inferido | Método do programa |
| 52 | Ter testes automáticos: geometria exata, regras uma a uma, repetição bit a bit e conferência das Ustrs contra a interface | Paulo, novembro de 2026 (módulos com testes antes de qualquer mescla) |

## Pendentes do Paulo e choques com o ambiente

Nenhum destes itens tem leitura escolhida por mim. Enquanto um item estiver aberto, o módulo que depende dele não é escrito.

### Regras ainda não decididas

1. **Desvio ao encostar.** Palavras dele (25/12): “A ponta sorteia uma direção, por exemplo, nordeste. E aí vai mudando o ângulo e tentando se livrar. Ainda tocou? Aumenta o ângulo e tenta de novo. Se livrou? Avança um cubo e volta para a direção original através do inverso do ângulo de fuga.” Efeito esperado: “ir margeando o obstáculo”. A leitura da madrugada (manter a direção de fuga enquanto encosta no mesmo obstáculo) não era a dele (26/12).
2. **Quando a Upro se divide (Tiamat).** A madrugada dividiu uma vez por resposta de Uint nova, por escolha minha.
3. **Janela, limiar e refratário do disparo da Uint.** A madrugada usou 1 ms de janela e duas origens ou mais, por escolha minha.
4. **Lugar da Uint nova** quando a posição da Ustr está ocupada pelo corpo da própria Ustr.
5. **Espessura do tubo entre Ustrs:** 0,12 ou 0,2 µm.
6. **Para onde a ponta pode ir ao sair do núcleo coclear**, e se pode sair.
7. **Protocolo de audições:** quantas, o intervalo entre elas e se o crescimento pode ser congelado antes da segunda.
8. **Com que frequência a ponta reconfere a rota.** Na madrugada isso mudou as trajetórias depois de cerca de 74 s de modelo, então pode não ser só engenharia.

### Choques entre regra nova e ambiente

| Ponto | No ambiente | Na regra aprovada | O que preciso saber |
| --- | --- | --- | --- |
| Território da Ustr | 60 µm de raio (`contatos-ustr.js`) | 50 µm de diâmetro (S-62) | Qual vale para ligar Ustrs no motor |
| Corpo da Ustr | 8,4 µm de raio, marcado como só visual (`ustr-iniciais.js`) | 8 µm de diâmetro (S-72) | Confirmar que o motor usa a regra e a interface só desenha |
| Ustrs fora dos núcleos cocleares | Só há Ustrs sorteadas nos dois núcleos cocleares | A rede pode se expandir onde for preciso (S-59, S-63) | Se outras regiões têm Ustrs de saída e quantas |
| Caminho da cóclea até o núcleo | A V20.4 levou as Upros pela cóclea e pelo feixe até a entrada do núcleo | As regras novas não falam desse trecho | Se a Upro cresce desde a cóclea pelas regras novas ou parte da entrada do núcleo como na V20.4 |
| Revezamento Upro com Upro | As regras de autapse e autorreconhecimento (S-56, S-57) falam dele | Fora, desde 25/12 | Confirmar que S-56 e S-57 ficam só na parte que não depende do revezamento |

## Fontes

Todos os arquivos estão no repositório do EMERGENCE e foram lidos hoje.

- [Regras registradas com fonte](https://github.com/paulosince/emergence/blob/main/docs/settings-fontes.md) (de S-01 a S-74)
- [Método do programa](https://github.com/paulosince/emergence/blob/main/docs/program-methodology.md)
- [Nomenclatura](https://github.com/paulosince/emergence/blob/main/docs/nomenclature.md)
- [Mapa do Sdom: atlas, núcleos, microfones e cócleas](https://github.com/paulosince/emergence/blob/main/bancada-v20/mapa-sdom.json)
- [Ustrs já sorteadas](https://github.com/paulosince/emergence/blob/main/bancada-v20/ustr-iniciais.js)
- [Contatos entre Ustrs na interface](https://github.com/paulosince/emergence/blob/main/bancada-v20/contatos-ustr.js)
- [Sala da V20.4](https://github.com/paulosince/emergence/blob/main/bancada-v20/v204-resultado/sala-v20.4.json)
- [Motor da madrugada, descartado](https://github.com/paulosince/emergence/tree/discarded/motor-sdom-madrugada-2026-12-26/motor-sdom) (ramo `discarded/motor-sdom-madrugada-2026-12-26`)
- Palavras do Paulo nesta conversa, de 25 e 26/12, citadas em cada linha
