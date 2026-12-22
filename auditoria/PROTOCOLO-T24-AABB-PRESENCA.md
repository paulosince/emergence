# Protocolo · T24 · Caixas de presença (AABB)

**22/12/2026 · Protocolo fechado** com as decisões de Paulo de 19 a 22/12/2026. Substitui a [proposta](PROPOSTA-PROTOCOLO-T24-AABB-PRESENCA.md), que fica como histórico. Este documento descreve o ensaio; não contém resultado.

**Definição no plano:** "Incluir corpo, ramos e expansões relevantes; atualizar ao nascer, crescer, mover, podar ou desaparecer, sem falsos negativos." Princípio: "Presença e influência por AABB conservadores".

**Em palavras simples.** Cada corpo ganha uma caixa alinhada aos eixos que o envolve por inteiro. Se duas caixas não se cruzam, os corpos certamente não se tocam. Se se cruzam, o par é só **candidato**: quem decide contato é o predicado exato (T21/T22), fora da T24. A caixa pode avisar à toa, mas nunca pode deixar passar um par que se toca.

## 1. Corpos, tamanhos e formas (decisões S-62 e S-67 a S-72)

| Corpo | Forma na bancada | Tamanho | Unidades (100 pm) |
|---|---|---|---|
| Uint | esfera | 15 µm de diâmetro | raio 75.000 |
| Ustr | esfera do corpo + território esférico; o território é presença | corpo 8 µm; território 50 µm | raios 40.000 e 250.000 |
| Upro | árvore de ramos; cada ramo é uma fila de segmentos com espessura constante (cápsulas) | 0,8 µm na origem; a cada divisão, dois filhos iguais com metade da área do pai; mínimo 0,2 µm | raio² 16.000.000 → 8.000.000 → 4.000.000 → 2.000.000 → 1.000.000 (mínimo) |
| Filopódio | segmento a partir da ponta de um ramo, até 3 µm (S-39) | 0,2 µm de espessura | raio² 1.000.000; comprimento ≤ 30.000 |
| Cpro | invólucro de um conjunto de Upros | derivado | — |

**Representação exata da espessura.** A espessura é guardada como **raio ao quadrado inteiro**. Assim a divisão (raio² ÷ 2) é exata em todos os degraus até o mínimo, sem raiz e sem arredondamento da geometria. Só a caixa usa o raio: o menor inteiro maior ou igual à raiz exata (raiz inteira arredondada para cima). Isso é decisão de engenharia que não perde informação; não muda nenhum tamanho decidido.

## 2. Eventos que mudam as caixas

| Evento | Corpo | O que a caixa precisa fazer |
|---|---|---|
| nascer | Uint (inclusive na posição de uma Ustr, S-51), Ustr, Upro | criar a caixa no evento, nunca antes |
| crescer | ramo de Upro: a ponta avança até um destino | a caixa inclui o novo segmento no início do avanço (cobre todo o trecho até o destino) |
| dividir | ramo de Upro | dois ramos filhos iguais (S-70); caixas dos filhos e dos ancestrais |
| podar | ramo e descendentes, com filopódios | as caixas somem; os ancestrais encolhem ao que restou |
| estender / recolher / recolher todos | filopódio | idem |
| desaparecer | Uint (S-53) | a caixa some |

"Mover": nas decisões vigentes nenhuma unidade se desloca inteira; não entra. **Limitação declarada:** a bancada verifica a presença nos instantes de evento; o trecho de crescimento é coberto por inteiro desde o início do avanço.

## 3. O que reprova a implementação (eixo obrigatório)

1. **Contenção:** em cada evento, cada caixa folha contém a geometria exata, e cada caixa de grupo (ramo, Upro, Cpro) contém a união das partes.
2. **Zero falsos negativos:** todo par de corpos vivos de unidades diferentes que se toca ou é tangente na geometria exata tem caixas que se cruzam (intervalos fechados).
3. **Sem presença fantasma:** nenhuma caixa antes do nascimento ou depois de podar ou desaparecer; caixas de grupo iguais à união exata do que resta (sem sobra antiga).
4. **Atualização local:** cada evento lê e escreve só as caixas do corpo afetado e dos ancestrais; a contagem não cresce com unidades distantes.
5. **Sem falha silenciosa de capacidade:** estouro de inteiro vira recusa explícita, sem saturação nem volta modular.
6. **Reprodutibilidade:** traços idênticos entre x86 e ARM, release e com verificação de estouro.
7. **Detecção de defeitos:** o verificador precisa reprovar defeitos plantados de propósito (omitir a última ponta, arredondar o raio da caixa para baixo, deixar a caixa de unidade eliminada).

## 4. Caracterização (sem meta)

- Falsos positivos: pares candidatos que não se tocam, sobre todos os candidatos.
- Folga: volume da caixa ÷ volume do corpo, por forma (a conta de volume usa ponto flutuante só como caracterização; nada decide).
- Custo por tipo de evento: caixas lidas e escritas, e tempo.
- Conversão de fonte física para a grade (herança do T23): casos em que a relação antes da conversão difere da relação na grade, com o exemplo de fronteira S-65 (50 µm − 10 pm, 50 µm, 50 µm + 10 pm). São resultados, não falhas da caixa.

## 5. Casos

Baseados nos 12 casos da [revisão](https://github.com/paulosince/emergence/blob/5146c2139cba042a44509f90a79bba3f8b177c20/auditoria/revisao/t24.md): origem, sinais negativos, igualdades e tangências, caixas excedentes, extremos compartilhados na poda, ciclo completo com renascimento, permutação de eventos simultâneos independentes, composição com muitas unidades remotas, capacidade, invariâncias (translação, reflexão, troca de eixos), detecção de defeitos; mais histórias aleatórias com semente registrada. O caso de percurso contínuo (08) não se aplica sem movimento de unidades; fica declarado.

**Conflito sem regra.** Poda e extensão no mesmo instante e no mesmo ramo não têm regra decidida; a bancada não os gera e o caso fica aberto.

## 6. Bancada

- **Oráculo em Python** com números exatos (`Fraction`): gera as histórias, reconstrói a geometria do zero a cada evento sem usar o estado do Rust, calcula os pares que se tocam e confere o traço.
- **Implementação em Rust** das caixas e da atualização por evento, em inteiros com aritmética verificada; tamanhos lidos de `settings.rs`.
- **Execução** no GitHub Actions, x86 e ARM, release e com verificação de estouro. Execuções locais servem só para depurar a bancada e não contam como resultado.

## 7. Pendências que não bloqueiam a T24

- **S-51 × S-52:** a Uint nasce na posição da Ustr, mas o nascimento exige espaço livre. Com Uint de 15 µm e Ustr de 8 µm no mesmo centro, os corpos se sobrepõem. A T24 só registra os casos; a decisão é de Paulo antes da T27.
- Uint que desaparece: o destino das Upros dela não está decidido; na bancada, as Upros seguem existindo até serem podadas.
- Kasthuri 2015 continua sem leitura.
