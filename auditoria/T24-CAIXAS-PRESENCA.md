# T24 · Caixas de presença (AABB) · resultado

**22/12/2026 · Concluído. Rodadas 1 e 2 executadas; Paulo deu o aceite integral depois da rodada 2 (placar 24/70).** [Protocolo](PROTOCOLO-T24-AABB-PRESENCA.md) · [Execução no GitHub Actions 51043789538](https://github.com/paulosince/emergence/actions/runs/51043789538), revisão `2617a4a` · [Bancada Rust](benchmarks/t24.rs) · [Oráculo](benchmarks/t24-oraculo.py) · [Fluxo](../.github/workflows/t24-presenca.yml)

Os números abaixo foram lidos nos registros dos jobs. Os artefatos ficam no Actions (prazo de retenção padrão) e ainda não foram copiados para a branch, porque a rede desta sessão não alcança o armazenamento dos artefatos.

## 1. Eixo obrigatório: aprovado

Quatro jobs: x86 (Intel Xeon 6975P-C e AMD EPYC 9V74) e ARM (Neoverse-V3 e Neoverse-N2). 25 casos, 2.554 eventos.

| Exigência | Observado |
|---|---|
| Contenção | Toda caixa igual à menor caixa inteira que contém o corpo exato, e toda caixa de grupo igual à união exata do que resta, em todos os eventos |
| Zero falso negativo | Nenhum par que se toca ou é tangente ficou com caixas separadas (cada folha nova conferida contra todas as folhas vivas de outras unidades, distância exata em racionais) |
| Sem presença fantasma | Nenhuma caixa antes de nascer nem depois de podar ou desaparecer |
| Atualização local | Nenhuma escrita fora do corpo afetado e dos ancestrais. O mesmo evento custou 7 leituras e 5 escritas com 3 e com 400 unidades remotas |
| Capacidade | 4 recusas explícitas nos limites de i64, sem mutação; os eventos no limite exato foram aceitos |
| Invariâncias e permutação | Translação, reflexão e troca de eixos coincidem depois de desfeitas; eventos simultâneos independentes em duas ordens dão o mesmo estado |
| Reprodutibilidade | Traço release = traço com verificação de estouro; fontes, entradas, traços e verificações idênticos nos quatro jobs |
| Detecção de defeitos | Os três defeitos plantados foram reprovados: ponta omitida (caso 06, evento 1), raio da caixa arredondado para dentro (caso 05, evento 1), caixa de Uint eliminada que sobra (caso 01, evento 1) |

## 2. Caracterização (sem meta)

- **Falsos positivos:** de 1.551 pares candidatos, 867 se tocam; 44,1% são avisos à toa. O par segmento × segmento é o pior (104 candidatos, 8 tocam).
- **Folga das caixas** (volume da caixa ÷ volume do corpo; ponto flutuante só aqui): esferas 1,91 (= 6/π); segmentos de Upro mediana 41 (1,3 a 2.556); filopódios mediana 36 (1,3 a 73). Caixa alinhada aos eixos é muito folgada para segmento fino na diagonal.
- **Custo** (mediana por evento, 4 histórias de 3.000 eventos): Uint, Ustr e desaparecimento 0,16 a 0,40 µs; eventos de Upro 8,7 a 21,5 µs. O custo dos eventos de Upro vem sobretudo de refazer a caixa da Cpro, que lê todas as Upros dela; na bancada todas as Upros de uma história ficam numa Cpro só. Não é varredura global, mas cresce com o tamanho da Cpro.
- **Conversão para a grade (herança do T23, S-65):** de 1.000 distâncias físicas sorteadas a até ±200 pm de 50 µm, 273 mudam de relação ao arredondar ao múltiplo de 100 pm (144 separações e 129 sobreposições viram tangência). No exemplo do protocolo, 50 µm − 10 pm, 50 µm e 50 µm + 10 pm viram todos tangência. É limite da representação, não falha da caixa: a caixa conserva o candidato, mas o predicado na grade não recupera a relação original.

## 3. Limites declarados

- Presença conferida nos instantes de evento; o trecho de crescimento entra inteiro desde o início do avanço. Sem movimento de unidades (caso 08 não se aplica).
- O corpo da Ustr está dentro do território e não tem caixa própria.
- Direções sorteadas pela bancada; não implementam S-40.
- Segmentos da mesma Upro não são comparados entre si.
- Uint que desaparece não leva as Upros dela (destino não decidido).
- Poda e extensão simultâneas no mesmo ramo não foram geradas (sem regra).
- Execuções locais serviram só para depurar a bancada.

## 4. Revisão de Paulo (22/12/2026)

Aprovado: contenção geométrica estática. Em aberto até a rodada 2:
1. **Presença futura não é presença atual.** A bancada inclui o segmento inteiro no início do crescimento, também na referência. É preciso distinguir o envelope de busca da ocupação efetiva em cada instante.
2. **A grade ainda pode alterar a constituição.** 129 sobreposições viraram tangência; S-65 na grade suprimiria a ligação. A incerteza precisa ficar explícita antes da T27.
3. **Localidade demonstrada só em parte.** As unidades remotas eram Uints, não Upros da mesma Cpro; o verificador confere identidades escritas, não lidas.
4. **Rastreabilidade e simultaneidade.** O instante do evento não é usado; a permutação só compara o estado final; os artefatos brutos não estão no repositório.

## 5. Rodada 2 (22/12/2026): as quatro ressalvas

[Desenho](T24-RODADA-2-DESENHO.md) · [Execução 51065910241](https://github.com/paulosince/emergence/actions/runs/51065910241), revisão `171a190` · Artefatos brutos preservados na branch, conferidos por SHA-256: [rodada 1](evidencias/2026-12-22-t24-rodada1/manifest.tsv) e [rodada 2](evidencias/2026-12-22-t24-rodada2/manifest.tsv).

Eixo obrigatório aprovado nos quatro jobs (AMD EPYC 9V74 e 7763; Neoverse-N2 ×2), traços idênticos entre máquinas e entre release e verificação de estouro. 32 casos, 5.758 linhas. Os quatro defeitos plantados foram detectados, inclusive o novo, que devolve o envelope no lugar da ocupação.

1. **Envelope × ocupação.** A ponta avança em passos de no máximo uma unidade, um a cada k ticks (decisão de Paulo). 2.623 consultas de ocupação, 1.541 com a ponta no meio do avanço, todas iguais à menor caixa da ocupação exata e contidas na caixa de busca; 7.126 pares conferidos pela ocupação sem falso negativo. 672 pares têm primeiro tick de contato; em todos, as ocupações se tocam nesse tick e a caixa de busca já os apontava como candidatos. 501 pares foram candidatos só pela busca e nunca se tocaram. No caso 12, a ponta encontra a Uint exatamente no passo 50.000 (t = 310.344.850.001); outra Uint, com caixa cruzando a da Upro, nunca é tocada.
2. **Incerteza da grade (S-65).** Das 1.000 distâncias a até ±200 pm de 50 µm, 274 ficam **indeterminadas** depois da conversão: 129 sobreposições, 144 separações e a tangência exata. Usar a grade direto suprimiria as 129 ligações. Pendência explícita para a T27.
3. **Localidade.** Todas as caixas lidas pertencem ao corpo afetado, aos ancestrais e às partes diretas deles (identidades conferidas). Caracterização: o mesmo evento leu 6, 33 e 403 caixas com 3, 30 e 400 Upros na mesma Cpro, e 4, 13 e 53 com 1, 10 e 50 segmentos no ramo; com 3 ou 400 Uints remotas, 7 leituras e 5 escritas. A atualização é local à árvore da Upro e à Cpro, mas o custo cresce linearmente com o tamanho da Cpro e com o número de segmentos do ramo.
4. **Instante e simultaneidade.** O traço traz o instante de cada evento; a permutação coincide ao fim de cada instante (2 instantes comparados no caso 07).

**Limites da rodada 2:** a ocupação é conferida nos ticks consultados (primeiro contato, tick anterior e 40 sorteados por caso), não em todos os ticks; filopódios aparecem inteiros no evento (sem velocidade decidida); a contagem de N segue a decisão de passos de no máximo uma unidade, e com k igual à basal a ponta fica abaixo dela por menos de um passo por avanço.

## 6. Aceite

Paulo deu o aceite integral da T24 em 22/12/2026, depois da rodada 2. Placar 24/70.

## 7. Pendências que seguem

- Incerteza da grade (S-65) e sobreposição S-51 × S-52 (Uint de 15 µm e Ustr de 8 µm no mesmo centro), antes da T27.
- Custo linear com o tamanho da Cpro e com os segmentos do ramo, e folga dos segmentos finos: insumos para a T26 (índice), sem meta aqui.
- Kasthuri 2015 segue sem leitura.
