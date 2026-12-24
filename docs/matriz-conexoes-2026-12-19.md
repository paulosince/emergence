# Matriz de conexões (refeita em 19/12/2026 com as definições novas)

Item 9 da checklist. Refaz a matriz de 16/12/2026 ("quem pode se ligar em quem", com a Ustr incluída) à luz das decisões de 17 a 19/12. **Aprovada em 19/12/2026** com as respostas do responsável (S-58 a S-65).

Tipos de relação (16/12):
- **Ligação representacional:** uma Upro com origem e destino, que transporta incidências.
- **Ligação entre Ustrs:** registro próprio criado quando os territórios se sobrepõem (S-64 e S-65).
- **Contato físico:** dois corpos se encontram no espaço; ainda não é ligação.
- **Sinal químico por campo:** uma unidade libera algo e outra, perto, detecta; não há ligação.
- **Constituição:** uma unidade dá origem a outra.

Marcas: **[D]** decisão do responsável (com o S-número quando houver); **[B]** regra de bancada V20, hipótese não consolidada; **[I]** inferência do assistente; **[?]** nada encontrado.

## Matriz (linha age sobre coluna)

| De ↓ / Para → | **Utrd** | **Upro** | **Uint** | **Ustr** |
|---|---|---|---|---|
| **Utrd** | nenhuma (S-60) | **Ligação:** é origem de Upro [D] | só através de Upro [I] | nenhuma (S-60) |
| **Upro** (ponta e filopódios) | **Ligação:** destino na Utrd motora, via eferente [D] | **Revezamento** por Upro intermediária que só repassa, sem integrar; a incidência conta como da Upro original [D 16/12, em investigação: item 10]. **Autorreconhecimento:** ramos da mesma origem não se ligam (S-57). **Contato proibido:** não atravessa outra Upro [B] | **Contato** pelos filopódios (S-38 a S-42). A tangência com a Uint permite avaliar o aceite (S-66). **aceite** sim/não pela janela Hebbiana de 100 ms, comparando a marca da primeira emissão (S-49) com o sinal de plasticidade de integração; ligação nasce com estabilidade de 0,1 a 0,5 pela [exponencial normalizada da diferença entre emissões](settings-calculos.md#aceite) (S-43, S-47, S-48) e confiança 0,1 (S-44). **Autapse permitida:** ramo na própria Uint de origem (S-56). **Sinal:** emite o sinal de plasticidade de propagação a partir do disparo da origem [D 17/12] | **Sinal:** a Ustr capta o sinal de plasticidade de propagação da ponta [D 17/12] |
| **Uint** | só através de Upro [I] | **Ligação:** a saída é por Upro própria [D]. **Sinal:** emite o sinal de plasticidade de integração enquanto estimulada e até ser atingida [D 17/12] | só através de Upro [I]. **Neuromoduladora:** age por difusão [D] | **Sinal:** recebe da rede a contagem atualizada (dispersão) [D 17/12]; uma Uint que atende ao requisito encerra a busca, e a rede não cria outra [D 8/12, compatível com S-50] |
| **Ustr** | nenhuma (S-60) | **Guiamento:** distância pelo tempo de ida e volta na rede (S-11); sinal regenerativo a 60 µm/s nominais, [59,988 µm/s efetivos](settings-calculos.md#propagação) (S-36, S-37); a Upro ajusta a velocidade ao prazo (S-05, S-08, S-13). Ligação com o sistema representacional é **por dispersão de partículas**, não por Upro (item 8, S-58) | **Sinal:** dispersão para as Uints da região de conexão [D 18/12]. **Constituição:** cria Uint sob demanda, numa Ustr sorteada da região central, em volume livre; a Uint vive enquanto vigora o prazo do grupo (S-50 a S-55) | **Rede:** revezamento regenerativo de célula em célula (S-36). **Ligação por registro:** centros separados por menos de 50 µm. A tangência não cria o registro (S-61, S-62, S-64 e S-65). **Plasticidade prevista**, com mecanismo em aberto (S-63). **Ustr criando Ustr** para expandir a cobertura onde necessário; a rede é a única pré-feita, em parte (S-59) |

Fora da matriz:
- **Pcrt** constitui, em conjunto, a primeira Uint e pelo menos duas Upros [D].
- **Cpro** é invólucro de um conjunto de Upros; não se liga a nada por si [D, nomenclatura].

## O que mudou desde 16/12
1. Upro→Uint: contato por filopódios e aceite gradual decididos (eram [B]).
2. Upro→Upro: revezamento em investigação e autorreconhecimento decidido (era [?]).
3. Ustr→Upro: guiamento por tempo de ida e volta decidido (era [B], "intensidade" do piloto V20.3).
4. Ustr→Uint: constituição sob demanda detalhada; "na direção do ponto que detectou o sinal" (8/12) substituído por "região central de conexão" (S-51).
5. Ustr nunca é origem nem destino de Upro: a relação com o sistema representacional é por sinal disperso (S-58).

## Perguntas de 16/12 respondidas em 19/12

- Contato territorial entre Ustrs: respondido (S-61, S-62, S-64, S-65).
- Ustr criando Ustr: respondido (S-59). Utrd↔Utrd e Utrd↔Ustr: nenhuma (S-60).
