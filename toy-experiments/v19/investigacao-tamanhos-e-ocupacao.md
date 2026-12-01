# V0.19 — Investigação: tamanho das unidades e ocupação do espaço

**01/12/2026 · Claudia.** Para a nova correção de ocupação espacial, decidida por Paulo antes da correção 06 [R 01/12].
- Pedido: "Pesquisar os tamanhos antes".
- Princípio [R]: cada unidade ocupa o volume do seu tamanho. O cubo de 20 µm continua sendo a unidade de medida, com frações onde for preciso.

Marcas: [L] literatura (com o nível de leitura); [C] código; [R] decisão do responsável; [A] proposta da Claudia.

## 1. O que o motor faz hoje [C]

- Um cubo guarda uma unidade só (`cubos`, em `sdom_c.py`). Ocupam cubo os pontos de entrada, as Uints e as Ustr.
- A Uint candidata pula cubos com ponto de entrada ou com Ustr. Se o cubo escolhido já tem Uint, o par novo **reutiliza** essa Uint (linhas 337–342 e 357–359).
- As Upros não ocupam cubo: são caminho (comprimento e atraso).
- Não há decisão registrada de "uma unidade por cubo". O registrado é:
  - "uma unidade ocupa cerca de um cubo" (24/11);
  - "o tamanho só entra no motor se a unidade ocupar mais de um cubo" (27/11).

## 2. Tamanhos no modelo neurobiológico [L]

| Unidade do Sdom | Referente | Tamanho | Fonte e leitura | Confiança |
|---|---|---|---|---|
| Uint | Corpo de neurônio do núcleo coclear ventral anterior (camundongo) | **~18–25 µm** de diâmetro | BioNumbers 111420, citando um estudo de imunorreatividade a neuroglobina — trecho; já registrado em 27/11 | média |
| Ustr (corpo) | Corpo de astrócito do hipocampo (camundongo) | **mediana 8,5 µm** (319 µm³, diâmetro de esfera equivalente; humano: 10,7 µm) | Estudo em *Glia* (2019) sobre astrócitos humanos e glia NG2 — trecho | média |
| Ustr (corpo) | Mesmo referente | soma oval de **~10 µm** (critério de seleção de células) | Estudo em *Glia* (2024), métodos — trecho | baixa-média |
| Ustr (território) | Território de um astrócito de roedor | diâmetro **~40–60 µm** (hipocampo); **~56–58 µm** (córtex de camundongo) | Revisão em *Trends Cell Biol* — trecho; tabela de revisão (Oberheim et al.) — trecho | média-alta |
| Ponto de entrada | Terminal do nervo auditivo no núcleo coclear (camundongo adulto) | perfil de **1,3–2,2 µm²** de área em corte (mediana; faixa 0,3–16), isto é, ~1,3–1,7 µm de diâmetro equivalente; os terminais cobrem 59–74% do contorno do corpo da célula | Lauer et al. 2013, *PLoS ONE* — texto integral, pela ferramenta | alta |
| Ponto de entrada (desenvolvimento) | Endbulb de Held | nasce como **botão pequeno** e vira terminal grande e ramificado no adulto | Limb e Ryugo 2000, *JARO* — resumo | alta |

**Não encontrado:** o tamanho do corpo dos astrócitos do **núcleo coclear** (os números acima são do hipocampo e do córtex).

## 3. Leitura [A]

Em cubos de 20 µm:

| Unidade | Diâmetro | Em cubos |
|---|---|---|
| Uint | ~20 µm | **~1,0** (o cubo atual serve) |
| Ustr (corpo) | ~8,5–10 µm | **~0,45** |
| Ponto de entrada (terminal jovem) | ~1–2 µm | **~0,05–0,1** |

- **A exclusividade superestima o espaço da Ustr e do ponto de entrada.** Hoje cada um ocupa um cubo inteiro, quando seu corpo cabe numa fração dele.
- **Território × alcance:** o território biológico de um astrócito tem raio de ~20–30 µm (**~1–1,5 cubo**). O alcance aprovado para a correção 06 é de 3 cubos (60 µm de raio), duas a três vezes o biológico. Fica registrado para a 06; não muda esta correção.

## 4. Duas formas de implementar o princípio [A]

| | **Contínua (esferas)** | **Subcubos** |
|---|---|---|
| Como | Cada unidade é uma esfera com o seu diâmetro, numa posição que aceita frações. Ocupado = as esferas se sobrepõem | O cubo de 20 µm é dividido em subcubos (por exemplo, 10 µm). Cada unidade ocupa os subcubos do seu volume |
| Medida mínima | Nenhuma imposta: é o limite da subdivisão | O tamanho do subcubo (a escolher) |
| Ponto de entrada (~1–2 µm) | No tamanho real | Com subcubo de 10 µm, ocupa 5 a 10 vezes o real; no tamanho real, o subcubo teria de ser ~1–2 µm |
| Custo | Parecido com o de hoje: o motor continua indexando por cubo de 20 µm e testa a sobreposição só com as unidades dos cubos vizinhos | Subcubo de 10 µm: busca ~8 vezes mais cara. De 2 µm: ~1.000 vezes, inviável |
| Reutilização de Uint | Reutiliza quando a posição candidata cai dentro da esfera de uma Uint existente | Reutiliza quando o subcubo candidato pertence a uma Uint existente |

**Leitura [A]:** a forma contínua é a que segue o princípio sem impor uma medida mínima nova ("1,43 m³"), e é a única que põe o ponto de entrada no tamanho real com custo viável.

## 5. Decisões do responsável (01/12) [R]

1. Tamanhos: "Aprovado".
2. Forma contínua (esferas): "Nem tem o que escolher, né?".
3. Posições: "Aceitam frações. Mas sem dois corpos ocupando o mesmo lugar no espaço".
4. Reutilização pelo volume: "Aprovo".

## 5a. Como estavam formuladas

1. **Tamanhos:** Uint ~1,0 cubo; Ustr ~0,45 cubo (corpo); ponto de entrada ~0,05–0,1 cubo.
2. **Forma:** contínua (esferas) ou subcubos (e de que tamanho).
3. **Posições candidatas da Uint:** continuam nos centros dos cubos de 20 µm (só a ocupação muda) ou passam a aceitar frações.
4. **Reutilização:** a nova definição (posição candidata dentro do volume de uma Uint existente). Uma mudança na reutilização mexe na Previsão 1; vai pré-registrada.

## 6. Implementação e verificação (01/12) [R, M]

- **Nome:** é a **correção 06** ("Renumerar: esta é a 06"); a glia passa a ser a correção 07 [R].
- **Primeira implementação:** posição de toda Uint nova no ponto médio exato, com frações.
  - Fumaça de 45 s [M]: coincidências de pares diferentes de Upros com o mesmo ponto médio passaram a apontar para a mesma Uint, que recebia os ramos e as incidências das quatro Upros.
  - Planar encurtada: 7.241 → 2.985 Uints para as mesmas 8.043 coincidências; disparos ×4,2.
  - Paulo: "não era pra ter mudado nada antes de ter Uints extrapolando a capacidade de uma Ustr". A causa eram as frações aplicadas a toda Uint; a ocupação por tamanho, sozinha, não muda nada enquanto as posições são inteiras.
- **Decisão [R]:** frações "Só quando fazem falta".
  - A Uint segue a escolha de hoje (centro do cubo), com a ocupação testada por esferas.
  - A busca com frações (malha de 0,25 cubo, ±3 cubos, mesma pontuação) só entra quando nenhum centro de cubo serve.
- **Verificação [M]:** com `V19_CORR=territorio,integracao,marca,ocupacao`, 45 s, Planar encurtada e Volumétrica encurtada: **resultado idêntico** ao da rodada 3 (todos os dados e contadores). Buscas sem centro de cubo livre: 0; Uints com fração: 0. Tempo igual.
  - Também verificado: sem o bit, o código novo dá resultado idêntico ao commit anterior (45 s, as duas buscas de território).
- **Para a 07:** a Ustr nova (0,45 cubo) pode nascer onde já há corpos menores ou espaço parcial, sem precisar de cubo vazio.
