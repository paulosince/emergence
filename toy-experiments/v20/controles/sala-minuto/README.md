# V20 · Mozart em sala assimétrica · piloto de 1 minuto

Uma apresentação dos primeiros 60,000 s da renderização integral do Rondó alla turca. Fade cosseno de 3 s, de 57 a 60 s, aplicado na fonte antes das reflexões, microfones e transdução. Cauda acústica de 100 ms; o WAV dos microfones dura 60,100 s. O MP3 reproduz o estéreo dos microfones com normalização única, não é outro estímulo. SHA-256 da fonte: afdf19832320787593789dbe9f512f715be5be01b6bce95a4cf29c4a943c0e12. O render integral não é literalmente o mesmo arquivo do motivo curto.

> **Limite do modelo:** a Ustr pode constituir uma Uint como ação local. Ustr não é astrócito, Uint não é neurônio, e o evento registrado não equivale a neurogênese. [Decisão de arquitetura e regra do piloto](../../USTr-UINT-ORIGEM-FUNCIONAL.md).

## Escopo e resultado

Sala 2 × 2 × 3 m, caixas nas extremidades, robô a 0,60 m da esquerda e 1,40 m da direita. Geometria, sombra, reflexões, controle de crescimento, seis pontos por cóclea, e rajadas endógenas do piloto curto permanecem como ensaio instrumental. Transdução V18 dos seis pontos pré-declarados por lado apenas: o estado dos demais pontos não é necessário para integrar o estado dos pontos escolhidos nessa implementação. A igualdade exata de instantes e magnitudes nesses pontos foi verificada **nos primeiros 250 ms de ambos os ouvidos**, comparando a execução reduzida à execução integral do mesmo sinal. Durante o minuto, a transdução foi contínua, sem reinicializar a borda a cada bloco. As luzes verdes mostram apenas as incidências das faixas amostradas.

- 65.662 incidências amostradas na esquerda e 65.595 na direita, todas antes da atividade endógena.
- 108 depósitos tardios após rajadas sorteadas na origem e conduzidas às pontas no minuto simulado 50. O trecho de atividade espontânea é uma intervenção instrumental, não emergência do gerador.
- Oito Uints nasceram, dez pontas detectaram ITS. Não mede aceite, transmissão funcional ou convergência binaural, e não é comparação causal de duração com o piloto curto. Não integra a campanha oficial.

O replay é a interface oficial. O áudio toca a 1×; a espera silenciosa é comprimida a 180×; a janela endógena é exibida a 0,04×. Primeira Uint a cerca de 1:24 de replay. Segundos de reprodução e de simulação não são intercambiáveis.

## Reprodução

Com a mesma base e caminhos descritos no [piloto curto](../sala-mozart/README.md), executar `entrada.py` com diretório da borda V18, o MP3 da obra integral e o arquivo de seleção histórico. Usar `nativo.mjs` do controle `formacao-pos-cpro` para gerar a geometria a partir de `sala.json`. Executar `rodar.py` com diretório de simulação, geometria, entrada, mapa SDOM e destino `trace.json`. Executar `empacotar.py`, que preserva tempos e posições dos depósitos em blocos binários de cinco Float64 em little-endian: tempo, x, y, z e magnitude. A cena lê todos os blocos sem reconstruir trajetos. A compactação foi conferida linha por linha.
