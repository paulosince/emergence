# Adendo ao protocolo de especificidade: o conteúdo é a malha percorrida

Paulo e Claude (Claudia) · 03/12/2026 · Adendo ao [protocolo de diagnóstico da especificidade](protocolo-diagnostico-especificidade.md), para revisão de Paulo e Clara antes do congelamento.

## Por que

A medida de especificidade das rodadas 7 e final usou **só os disparos das Uints** (contagem por Uint e por apresentação). As Upros entraram apenas como chegadas somadas por Uint de destino, no nulo e na "entrada aferente". Isso equivale a supor que axônios e dendritos, que no modelo são as Upros, não carregam conteúdo, o que contradiz a definição de temporotopologia e o método, que separou o soma das unidades propagadoras. Responde cerca de um terço da pergunta.

Palavras do responsável: "o conteúdo é a malha percorrida", um pedaço de toda a malha que é o domínio representacional; as Upros entregam parte do conteúdo, mas nem sempre: em alguns casos o tempo é constitutivo do que se representa, em outros não. Por isso é preciso saber **o que foi percorrido, em que tempo, e se aquelas incidências contribuíram ou não para a integração**.

## Decisões do responsável (03/12/2026)

| Item | Decisão |
|---|---|
| Conteúdo para as medidas | **Malha percorrida, em quatro partes**: percurso, tempo relativo, contribuição e integração; cada uma com seu nulo; relatadas separadamente, sem soma num número só |
| Rodada 7 | **Rodar de novo**, com o registro completo, para ter os vetores de referência (os da rodada original ficaram na sessão antiga). Conferir identidade com as contagens arquivadas |

## As quatro partes (propostas de medida, a revisar)

| Parte | Pergunta | Vetor por apresentação | Nulo proposto | Registro |
|---|---|---|---|---|
| **Percurso** | Quais Upros e ramos foram percorridos | chegadas por ramo | Descontar o que a borda já impõe: comparar com a semelhança das incidências por ponto transdutivo e das emissões por origem (uma chegada acontece sempre que a origem dispara) | já existe |
| **Tempo relativo** | Com que diferenças de tempo as incidências chegaram aos ramos que convergem numa mesma Uint, dentro da janela de integração | histograma, por Uint amostrada, das diferenças de chegada entre pares de Upros distintas em cada integração | deslocamento circular das chegadas de cada ramo dentro da apresentação (mantém taxas, destrói o tempo fino) | **novo** |
| **Contribuição** | Se as incidências daquele percurso contribuíram ou não para a integração | participações por ramo (e participações ÷ chegadas) | nulo por postos dentro de cada Uint: participações reordenadas pelas chegadas | já existe |
| **Integração** | Quais Uints dispararam | disparos por Uint | o nulo por postos atual | já existe |

- Tempo **relativo**, não pelo relógio da música: as gravações têm andamentos diferentes. Onde as diferenças se repetem de forma estável entre gravações da mesma obra, o tempo é candidato a constitutivo; onde não se repetem, não.
- Amostra determinística para o tempo (proposta: 1 Uint em cada 16 por identidade, mais contadores de cobertura e truncamento), porque o registro integral é grande demais.
- Relatar as seis semelhanças individuais em cada parte e o contraste Gymnopédie × Chaconne, como no protocolo.
- Critério de recuperação da campanha 2 × 2: definido sobre as quatro partes, não só sobre os disparos.

## Decisões do responsável (03/12/2026, 10:20)

| Item | Decisão |
|---|---|
| Condição "sem dia no relógio" | **Incluir**: só os 60 s entre as obras, como na rodada 7, mantendo estabilidade, plasticidade por classe e podas no intervalo |
| Contraste pareado pela distância na ordem | **Incluir**: Gym × Gym contra Gym × Chaconne à mesma distância entre apresentações, em cada uma das quatro partes |

Condições por geometria: **R7** (rodada 7 de novo) · **A** (final "tudo") · **B** (sem deriva passiva) · **C** (plasticidade por classe = 1) · **D** (B e C) · **E** (sem dia no relógio). Doze braços nas duas volumétricas.

## Implementação (03/12) [T]

- Motor `motor/sdom_c.py` e executor `motor/teste_c.py`: bits novos do `V19_CORR` — `sem_deriva` (2048, condições B/D: o intervalo pula só a deriva passiva integrada por RK4; o resíduo de 1 s da marca e o avanço do relógio do ramo ficam), `pf1` (4096, condições C/D: fator de plasticidade por classe = 1 em toda chamada da marca, inclusive no escoamento dentro do intervalo; a estabilidade segue), `sem_dia` (8192, condição E: o relógio não avança o dia; o intervalo aplica estabilidade e podas; a deriva acontece só nos 60 s, como na rodada 7).
- Registro de participações (instante, Uint, ramo, emissão, magnitude, instante da chegada): agora uma **amostra fixa por identidade, 1 Uint em cada 16, em todas as apresentações**, e **dentro do estado salvo** (antes guardava só as 2 milhões primeiras participações, e as linhas anteriores a cada retomada se perdiam: o registro de participações da rodada final não serve). O contador de todas as participações segue igual (identidade com os arquivados); um contador novo conta as gravadas.
- Pareamento: em vez de transplantar estado, **todos os braços rodam do zero**. O motor é determinístico, então A, B e E coincidem até o primeiro intervalo, e C e D também; a coincidência da primeira apresentação entre pares é conferida, em vez de suposta (~1 h de máquina a mais).
- Testes: casos mínimos **16/16** (inclui ρ abaixo, igual e acima de 0,5 sem deriva, relógio e marca; pf = 1 no escoamento). Tiamat idêntico fora do registro de participações (a Uint dos mundinhos não cai na amostra). Fumaças de identidade de 45 s: **R7 idêntica à rodada 7 e A idêntica à rodada final** nas 9 marcas.
- Fila da campanha: `motor/rodar-campanha.sh` (12 braços, prefixo `esp-`).

## Ainda aberto

- Desenho exato dos nulos de percurso e de tempo (revisão de Clara), a congelar antes de qualquer leitura das saídas.
