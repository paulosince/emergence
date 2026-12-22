# T24 · Rodada 2 · desenho proposto

**22/12/2026 · Proposta para Paulo; nada implementado.** Responde às quatro ressalvas da revisão de 22/12 ([resultado da rodada 1](T24-CAIXAS-PRESENCA.md)). O subescopo de contenção geométrica estática já está aprovado.

## 1. Envelope de busca × ocupação efetiva

- Cada avanço da ponta passa a ter início e fim no tempo. A **caixa de busca** (envelope) cobre o trecho inteiro desde o início, como na rodada 1.
- A **ocupação efetiva** no instante t é só o trecho de a até a ponta em t. A referência calcula a ponta em t, a menor caixa da ocupação e os pares que se tocam **pela ocupação**.
- Para cada par, a referência acha o primeiro tick de contato pela ocupação (busca exata nos ticks inteiros; a ocupação só cresce, então o contato é monótono dentro do avanço).
- Verificações: a caixa de ocupação em cada instante consultado é a mínima; envelope ⊇ ocupação; zero falso negativo pela ocupação em cada instante consultado; o par vira candidato pelo envelope no tick do primeiro contato ou antes; e nenhum par conta como contato antes desse tick (o envelope sozinho nunca vira contato).
- Instantes consultados: os de evento, o primeiro tick de contato de cada par, o tick anterior e instantes sorteados dentro dos avanços.
- **Decisão pendente (Paulo):** como a ponta se move entre o início e o fim do avanço (seção 5).

## 2. Incerteza da grade (S-65)

- Na caracterização de conversão, um par passa a ser **indeterminado** quando a grade não permite decidir a relação original (distância convertida a menos de meio passo da fronteira), em vez de ser contado como tangência.
- A contagem de indeterminados vira pendência explícita para a T27, no registro.

## 3. Localidade

- O Rust passa a registrar a **identidade** de cada caixa lida, e o verificador confere que todas pertencem ao corpo afetado, aos ancestrais e às partes diretas deles.
- Caracterização (sem meta): o mesmo evento com 3, 30 e 400 Upros na mesma Cpro, e com ramos de comprimento e profundidade crescentes. Espera-se que leituras cresçam com o tamanho da Cpro; o resultado só descreve.

## 4. Rastreabilidade e simultaneidade

- O traço passa a trazer o instante de cada evento, e a permutação compara o estado **ao fim de cada instante**, não só o final.
- Um fluxo de preservação no GitHub Actions grava os artefatos brutos na branch (`auditoria/evidencias/2026-12-xx-t24`), com hash conferido, como na T21.

## 5. Decisão pendente: a ponta entre o início e o fim do avanço

1. **Avanço linear:** a ponta vai de a até b em linha reta, com posição proporcional ao tempo. O fim é início + teto(k × comprimento), com k em ticks por unidade dentro de S-04 e S-10; arredondar para cima deixa a velocidade um pouco acima de k, nunca abaixo (mesmo espírito de S-05, chegar no prazo ou antes). Posições racionais, exatas.
2. **Avanço em passos:** a ponta anda uma unidade de espaço a cada k ticks. Fica mais perto da forma "ticks por unidade", mas em diagonal os passos não caem na grade e a posição precisa ser arredondada a cada passo.
