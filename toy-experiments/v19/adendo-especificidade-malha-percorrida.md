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

## Ainda abertos

1. Condição "sem dia no relógio" (só os 60 s, como na rodada 7), mantendo estabilidade e podas: incluir ou não, antes de congelar.
2. Contraste pareado pela distância na ordem (Gym × Gym contra Gym × Chaconne à mesma distância): incluir ou não.
3. Desenho exato dos nulos de percurso e de tempo (revisão de Clara).
