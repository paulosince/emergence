# Proposta de protocolo · T24 · AABB de presença

**19/12/2026 · Preparação autorizada.** Território e branch já definidos por Paulo. Dimensões dos corpos e fechamento do protocolo em aberto. Sem resultado de execução.

[Revisão técnica e 12 casos de teste](https://github.com/paulosince/emergence/blob/5146c2139cba042a44509f90a79bba3f8b177c20/auditoria/revisao/t24.md) · [Critérios T24 a T30](https://github.com/paulosince/emergence/blob/5146c2139cba042a44509f90a79bba3f8b177c20/auditoria/revisao/criterios.md#t24-a-t30)

**Definição no plano** (`PLANO-TESTES-REFATORACAO.md`, branch `auditoria/arquitetura-v20`): "Incluir corpo, ramos e expansões relevantes; atualizar ao nascer, crescer, mover, podar ou desaparecer, sem falsos negativos." Princípio do plano: "Presença e influência por AABB conservadores".

Uma AABB (*axis-aligned bounding box*) delimita a extensão de uma presença nos eixos x, y e z. Se as caixas contêm as geometrias de referência e estão separadas, os corpos também estão separados. Uma interseção de caixas apenas seleciona um **candidato**. O predicado exato (E2, T21/T22) decide sobre os dados recebidos. A incerteza introduzida antes da comparação deve ser verificada separadamente.

## 1. O que a T24 precisa demonstrar
1. **Contenção:** em todo instante, a caixa de cada corpo contém o corpo inteiro (geometria exata).
2. **Zero falsos negativos:** todo par de corpos que se toca ou se sobrepõe na geometria exata tem caixas que se tocam.
3. **Sem presença fantasma:** depois de podar ou desaparecer, não sobra caixa; antes de nascer, não existe caixa. Nada surge ou some sem o evento que o causa.
4. **Atualização local:** cada evento atualiza só as caixas do corpo afetado e de quem o contém (ramo → Upro → unidade), sem varrer o resto.
5. **Caracterização (sem meta):** quanto as caixas são folgadas (falsos positivos, volume da caixa ÷ volume do corpo) e quanto custa cada atualização.

## 2. Corpos e eventos (a partir das decisões vigentes)

| Corpo | Forma proposta | Eventos que mudam a caixa | Valor de tamanho |
|---|---|---|---|
| Uint (soma) | esfera | nascer (Pcrt; criação pela Ustr, S-50), desaparecer (S-53) | **em aberto** |
| Upro e ramos (Tiamat) | sequência de segmentos com raio (cápsulas) | nascer, crescer pela ponta (entre a basal de 0,8 µm/min e o teto de 58 µm/h, S-04 e S-10), dividir, podar (estabilidade zero) | raio **em aberto** |
| Filopódio | segmento de 3 µm a partir da ponta (S-39), 1 a 6 por exploração (S-42), direção sorteada (S-40), dura 5–10 min (S-41) | estender, recolher, recolher todos após aceite | espessura **em aberto** |
| Ustr | corpo + território esférico de 50 µm (S-62); o território é presença (decisão de Paulo, 19/12) | nascer (rede inicial; criação por Ustr, S-59) | corpo **em aberto** |
| Cpro | invólucro de um conjunto de Upros | acompanha as Upros que contém | derivado |

"Mover": nas decisões vigentes nenhuma unidade se desloca inteira; o que muda de lugar é a ponta (crescimento) e os filopódios. Se houver movimento de unidade, entra quando for decidido.

## 3. Bancada proposta (mesmo padrão do T23)
- **Oráculo em Python** com números racionais exatos: gera histórias de eventos com semente registrada e calcula, a cada evento, a geometria exata e os pares que se tocam.
- **Implementação em Rust** das caixas e da atualização por evento, em inteiros, com arredondamento das caixas **para fora** (mínimo para baixo, máximo para cima). Essa expansão preserva a contenção se os limites anteriores ao arredondamento já envolvem a geometria de referência. Converter antes os centros ou raios pode perder informação. Verificar separadamente a geometria recebida pelo Rust, a cobertura da busca e a fidelidade à referência anterior à conversão.
- **Constantes** lidas de `settings.rs` (sem números novos no código da bancada).
- **Execução só no GitHub Actions**, x86 e ARM, release e com verificação de estouro, como no T23.
- **Verificações:** contenção, zero falsos negativos, zero caixas fantasma, igualdade de traços entre máquinas; falsos positivos e custo só como caracterização.
- **Herança do T23:** onde a penetração for menor que a unidade de espaço, registrar o caso como **incapacidade da implementação** em vez de decidir (questão 2 do T23). A T24 mede quantos casos caem nessa zona. A revisão propõe incluir também separações ou tangências indistinguíveis após conversão. Conservar candidatos possíveis na busca e informar o que não se consegue decidir.

**Caso de fronteira proposto.** Para dois territórios de 50 µm de diâmetro, fixe um centro em zero. No mesmo eixo, 50 µm − 10 pm, 50 µm e 50 µm + 10 pm viram 500.000 unidades ao arredondar ao múltiplo de 100 pm mais próximo. Apenas o primeiro caso satisfaz a sobreposição estrita S-65 na referência. S-66 usa outra regra para Upro e Uint, em que tangência já permite avaliar o aceite. O território conta como presença. A exclusão material de S-52 exige especificar qual volume impede um nascimento em S-51.

## 4. Decisões registradas e dimensões pendentes

1. **Tamanhos dos corpos** (Uint, raio da Upro, espessura do filopódio, corpo da Ustr): Paulo pediu a pesquisa no NB (19/12/2026). Levantamento em [literatura-tamanhos-2026-12-19.md](../docs/literatura-tamanhos-2026-12-19.md). **Escolha em aberto.**
2. **O território da Ustr (50 µm):** decidido por Paulo (19/12/2026), **é presença** e entra na T24. No NB, o território é ocupado pelos processos do astrócito (Bushong 2002).
3. **Upro com um tamanho só:** decidido por Paulo (20/12/2026). A Upro não separa o papel de axônio do de dendrito na T24; o valor está em aberto. **Afina em degraus** (Paulo, 20/12/2026): cada segmento tem a própria espessura, constante dentro dele, menor longe da origem. O degrau muda **a cada divisão do ramo** (Paulo, 20/12/2026): os ramos filhos são mais finos que o ramo de origem. **Área conservada** (Paulo, 20/12/2026, a partir de Kubota 2011): a soma das áreas de seção dos filhos é igual à área do pai. **Filhos sempre iguais** (Paulo, 20/12/2026): cada um recebe metade da área do pai (espessura do pai ÷ √2, cerca de 71%); a desigualdade do NB fica como diferença declarada. **Espessura mínima de 0,2 µm** (Paulo, 20/12/2026; menor diâmetro distal em Fiala e Harris 1999): ao atingi-la, os filhos não afinam mais, e a área deixa de se conservar dali em diante (diferença declarada). O afinamento contínuo (cone) fica fora, porque exigiria um predicado exato não testado em T21/T22.
4. **Critério dos valores:** decidido por Paulo (20/12/2026), **valor típico da faixa lida no NB** (o meio do que foi medido), dentro da regra "nunca maior que no NB". Valores por corpo em confirmação, um de cada vez. **Uint: 15 µm de diâmetro** (Paulo, 20/12/2026; meio da faixa auditiva lida, 8 a 21 µm; 150.000 unidades de grade). **Upro: 0,8 µm de espessura na origem**, antes da primeira divisão (Paulo, 20/12/2026; Kelly 2026, dendrito a até 100 µm do corpo; 8.000 unidades). Com área conservada e filhos iguais, atinge o piso em 4 divisões (0,57; 0,40; 0,28; 0,20 µm); as espessuras após divisão não são exatas na grade (√2) e serão arredondadas sem reduzir o corpo. **Filopódio: 0,2 µm de espessura** (Paulo, 21/12/2026; abaixo do teto de ~400 nm de Atherton 2022 e igual à espessura mínima da Upro; sem média medida encontrada; 2.000 unidades).
5. **Branch:** decidido por Paulo (19/12/2026), branch nova `claude/t24-aabb-presenca`, criada a partir de `claude/t23-resolucao`.
