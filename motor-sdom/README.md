# Motor do Sdom · versão 0.2 (26/12/2026)

Motor em Rust que leva as incidências da borda da V18 (som → incidências, sem mudanças) para dentro do Sdom: Upros que nascem e crescem, Ustrs que captam e criam Uints, filopódios, aceite, ligações, integração e disparo nas Uints.

Pedido do Paulo (25–26/12): "Escreva-o"; "Muito cuidado para não escrever o que não deve"; listar cada módulo; cada regra num arquivo de config; listar cada algoritmo com o que ele faz; "Tudo determinístico" (sorteios com semente registrada contam: "Sim, com semente").

## Como rodar

```
rustc -O --edition 2021 -o sdom src/main.rs
./sdom config <incidencias.bin> <pontos_por_faixa.bin> <esq|dir> <pasta_de_saida>
```

- `incidencias.bin`: registros de 16 bytes em ordem de tempo (instante f64 em segundos, faixa u16, ponto u16, magnitude f32), escritos pela borda da V18 sem mudanças.
- `pontos_por_faixa.bin`: 64 inteiros u16, quantos pontos transdutivos há em cada faixa.
- Arquivo `PARAR` na pasta de saída: o motor para no próximo controle e grava tudo.
- Arquivo `TOCAR` na pasta de saída (decisão da madrugada D-31): depois de a entrada da 1ª audição acabar, congela o crescimento naquele instante e toca a 2ª audição uma espera (24 h + 1 s) depois.

Nenhum número de dinâmica está no código. Cada um vem de `config/<módulo>.conf`, linhas `CHAVE = valor  # fonte`. O leitor (`src/config.rs`) recusa chave faltando, chave sobrando e linha sem fonte. Três regras ainda estão no código e não no config (decisões da madrugada D-28, D-29 e D-30): ver `docs/decisoes-da-madrugada-2026-12-26.md`.

Determinismo: só inteiros no modelo (quanta de 100 pm e 1 ns, S-73), coleções de ordem fixa, um fio só, sorteios com a semente do config (SplitMix64). Mesma entrada e mesmo config dão os mesmos arquivos, menos `tempos.csv` (tempo de máquina).

## Módulos e algoritmos

| Módulo | Arquivo | O que os algoritmos fazem |
|---|---|---|
| 1 · Quanta | `quanta.conf`, `src/quanta.rs` | Converte as grandezas em quanta e ticks inteiros. Geometria inteira exata: contato ponto–segmento (encostar conta), distância por baixo para o trecho seguro, direções de norma fixa, passo ao quantum mais próximo. Seno e cosseno inteiros (série de Taylor em inteiros) para o ângulo de fuga. Sorteio com semente. Meia-vida e exponencial em inteiros. |
| 2 · Entrada | `entrada.conf`, `src/main.rs` | Lê as incidências, arredonda o instante ao ns mais próximo (D-02), escala a magnitude (D-03), entrega cada uma à Upro do seu ponto. Uma Upro por ponto (D-04), placa de entrada (D-05, D-27), ajuste de entradas encostadas (D-28). |
| 3 · Espaço | `espaco.conf`, `src/mundo.rs` | Elipsoide do núcleo coclear do camundongo (D-06), teste exato de dentro e fora, registro de cada saída e volta (D-07). |
| 4 · Ustr e rede | `ustr.conf`, `src/mundo.rs` | Rede cúbica de corpo centrado de cobertura (D-08), registro por sobreposição estrita dos territórios, um tubo reto por registro (D-01), passagem do sinal de Ustr em Ustr pelo caminho de menor tempo (S-36, S-37). |
| 5 · Upro | `upro.conf`, `src/sdom.rs` | Nasce na primeira emissão do ponto; avança em trechos seguros (nenhum corpo ou ponta pode chegar) ou de um quantum em um quantum perto de algo; segue o caminho da resposta (D-12); divide-se uma vez por resposta de Uint nova, afinando por área (S-69, S-70); desempate do Paulo; desvio do Paulo ao encostar (D-13, D-29); regressão quando o relógio de procura acaba (D-10, D-14). |
| 6 · Filopódios | `filopodio.conf`, `src/sdom.rs` | No território da Ustr criadora: quantos, direção, vida e alcance sorteados com semente (S-38 a S-42, S-71); contato com Uint. |
| 7 · Sinais | `sinais.conf`, `src/sdom.rs` | Marca na primeira emissão, nunca renovada; captação pelas Ustrs cujo território contém a ponta (D-15); dispersão pela rede. |
| 8 · Criação de Uint | `criacao.conf`, `src/sdom.rs` | Duas origens ou mais na mesma Ustr em 100 ms sem Uint que atenda: escolha da Ustr por sorteio (S-54) entre as que captaram (D-16); lugar livre mais próximo numa direção sorteada (D-17); remoção quando ninguém mais vem (S-53). |
| 9 · Aceite | `aceite.conf`, `src/sdom.rs` | Contato de um minuto (S-07); marcas dentro de 100 ms; estabilidade inicial pela exponencial normalizada (S-47, S-48); ligação ou recusa. |
| 10 · Uint | `uint.conf`, `src/sdom.rs` | Integra chegadas de origens diferentes (uma contribuição por origem) por 1 ms (D-18); dispara acima do limiar com duas origens ou mais (D-19); refratário (D-20). |
| 11 · Condução | `conducao.conf`, `src/sdom.rs` | Atraso da ligação = comprimento dos trechos × 10 / 37 ticks, arredondado para cima (S-74, D-22). |
| 12 · Estabilidade | `estabilidade.conf`, `src/sdom.rs` | Meia-vida e reforço espaçado com saturação, a cada disparo que a ligação ajudou. |
| 13 · Protocolo | `protocolo.conf`, `src/main.rs` | Duas audições, a 2ª 24 h + 1 s depois (D-24); congelamento e 2ª audição antecipada sob pedido (D-31). |
| 14 · Registro | `registro.conf`, `src/registro.rs` | CSVs de tudo o que acontece, fotografias em marcos fixos, contagens, tempos de máquina por algoritmo (fora do resultado). |

## O que sai na pasta da rodada

`ustr`, `ligacoes_ustr`, `entradas_ajustadas`, `ramos` (nascimentos), `trajetoria` (um ponto por µm), `captacao`, `respostas`, `uints`, `filopodios`, `contatos` (ponta e filopódio em Uint), `desvios` (episódios: encostos, sem saída, tentativas, ângulos que livraram), `disputas`, `aceites`, `recusas`, `ligacoes`, `disparos`, `reforcos`, `eventos` (explora, congelado, regressão, inalcançável, Uint removida, extravasa), `fotografias` e `fotografias_pontas`, `ramos_final`, `uints_final`, `resumo.json`, `tempos.csv`.

## Limites conhecidos (v0.2)

- O desvio anda um quantum por vez, como na regra. Perto das Uints, onde muitas pontas chegam juntas, isso dá cerca de 100 mil desvios por segundo de modelo, e cada um custa dezenas de µs de máquina. A primeira audição completa (60 min de modelo) ainda não coube numa noite.
- Sem Upro de saída da Uint (D-21), sem Ustr criando Ustr (D-09), sem confirmação e contradição (D-23).
