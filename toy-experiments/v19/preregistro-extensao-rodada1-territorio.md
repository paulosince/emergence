---
title: "EMERGENCE V0.19 (extensão) — Pré-registro da rodada 1: atribuição de origem nos territórios saturados"
author: "Paulo Rogério da Silva (responsável) · Clara (método e auditoria) · Claudia (engenharia)"
date: "29/11/2026"
lang: pt-BR
---

# EMERGENCE V0.19 (extensão) — Pré-registro da rodada 1

**Estado: CONGELADO** em 29/11/2026, ~23h20 (Lisboa), por Paulo ("Congela e roda agora"). Previsões T1–T3: "Aprovo as três". Controle da seção 4: "Aprovo esse nulo". **Código congelado:** commit `40e309d` (branch `claude/v19`). Qualquer mudança depois disso fica na seção 5, como desvio.

Marcas:
- [R] decisão do responsável, com a data;
- [A] proposta da Claudia, a validar;
- [M] medido antes desta rodada (na rodada principal ou nas análises AC01–AC12).

## 0. O plano da extensão [R 29/11]

"Se temos 5 problemas, faremos 5 novas rodadas para ver o que cada correção muda. Cada uma delas no mesmo formato do 'pra valer'."
- **Acumulativas:** cada rodada acrescenta a sua correção às anteriores.
- **Ordem:** território → integração → marca (competição e punição) → variantes.
- **O quinto item** (a especificidade dos disparos ultrapassa a das incidências?) **não é uma rodada**. É um controle pré-registrado, aplicado depois de cada rodada, incluindo a principal.
- A rodada principal continua congelada (`965cb88`) e é a referência de todas.

## 1. A pergunta

O que muda na formação do Sdom quando a Uint que não cabe na lista do seu território **deixa de ser comparada como se fosse o membro 0**?

## 2. O desenho

**Igual à rodada principal em tudo** ([pré-registro](preregistro-rodada-principal.md), seções 2.1–2.3):
- mesma sequência (Alciatore, Baiocchi, Kolodin, Coleman, Chaconne, 184 s cada, 1 min de silêncio);
- ouvido esquerdo, três braços, modo contínuo com retomada;
- mesmo ganho (0,0065), mesma punição (1/60), mesma regra B espacial (folha ou mais para dentro);
- mesmos limites de registro (disparos em float32), para o formato ser idêntico.

**A única mudança: correção 1.**

| | V0.19 original | Rodada 1 |
|---|---|---|
| Fracasso de uma Uint que não está na lista do território (território cheio, 32 membros) | A posição dela não é encontrada e fica 0. A Ustr compara o fracasso com os outros membros **como se fosse o membro 0** e credita pares (membro 0, outro) | **Não compara.** Sem posição no registro, não há com quem compará-la |
| O resto | — | Igual |

- **O que a correção não decide:** onde uma Uint de um território cheio deve ficar registrada. Ela continua fora da lista, como antes. Essa é uma decisão do responsável, para depois.
- **Código:** `motor/sdom_c.py` (parâmetro `corr`, bit 1) e `motor/teste_c.py` (`V19_CORR=territorio`). Sem a variável, o motor é o da rodada principal.
- Contador novo, nos dois modos: "fracassos de Uint fora da lista do território".

## 3. Previsões [A, derivadas da AC02 antes da rodada; R 29/11: "Aprovo as três"]

**Previsão T1 (a compacta não muda).** A compacta nunca teve Uint fora da lista. A rodada 1 deve **reproduzir exatamente** a rodada principal na compacta: todos os contadores, por apresentação, e os números de pares, ramos e Uints.
- O contador novo deve ser 0.
- **Refuta** se houver qualquer diferença. Isso revelaria indeterminismo ou um defeito escondido.

**Previsão T2 (a correção age onde deve).** Nas faixas, os pares com o membro 0 criados no instante de um disparo de uma Uint de fora caem ao nível do controle.
- Na principal [M]: 14,4% (790) e 13,3% (263) dos pares candidatos, contra ~1% nos pares de controle.
- **Confirma** se ficarem na faixa do controle (≤ 2%).

**Previsão T3 (os vereditos não mudam).** Nas faixas, as quatro medidas pré-registradas da rodada principal têm o **mesmo veredito**:
- Previsão 1 confirma;
- 2(a) confirma;
- 2(b): não confirma no 790 e confirma no 263;
- 2(c) confirma.

As magnitudes são relatadas ao lado das da principal, sem limiar de tolerância.
- **Ressalva declarada:** depois da primeira Uint de fora (90,6 s no 790; 50,1 s no 263 [M]), a trajetória diverge. A AC02 estimou o efeito por exclusão, não por uma nova rodada. Nenhum veredito mudou nem retirando o envelope inteiro; o que acontece com a dinâmica refeita é justamente o que se quer ver.

**Relatado, sem previsão:** quantas Uints ficam fora da lista e quantos fracassos delas deixam de ser comparados (na principal: ~9,3 mil e ~10,6 mil Uints; ~78 mil e ~50 mil disparos).

## 4. Controle da especificidade (item 5) [A; R 29/11: "Aprovo esse nulo"]

**Pergunta [R]:** a especificidade dos disparos ultrapassa a especificidade das incidências?

**Medida:** o contraste entre obras, para os disparos por Uint:
- contraste = média do cosseno entre as Gymnopédies (Baiocchi, Kolodin, Coleman, três pares) − média do cosseno de cada uma delas com a Chaconne;
- na principal [M]: 0,745 − 0,360 no 790.

**Nulo (proposta):** uma não linearidade estática aplicada à entrada que chega em cada Uint.
- Para cada apresentação, toma-se o vetor das passagens que chegam em cada Uint (a sua entrada).
- Transforma-se esse vetor por postos, para ter **exatamente** a distribuição dos disparos reais daquela apresentação: o mesmo número de zeros e os mesmos valores, na ordem da entrada.
- Isso preserva a esparsidade e qualquer limiar monotônico, e remove o que depende do tempo fino das chegadas e da estrutura.
- **Leitura:** se o contraste real for maior que o do nulo em cada braço, os disparos separam as obras além do que uma não linearidade da entrada faria.

**Aplicado:** à rodada principal (como linha de base) e a cada rodada da extensão, sempre depois do fim da rodada, sem rodar o motor de novo.

## 5. Execução [A/E]

- O mesmo script da principal, com `V19_PREFIXO=ext1` e `V19_CORR=territorio`. Compacta e faixa 263 em paralelo; a faixa 790 entra quando a primeira terminar.
- Corrigido no script: o `wait` final, que na principal ficou preso no laço de monitoramento.
- **Antes da rodada:** um teste de fumaça de ~2 s de som num braço, só para o motor recompilar e não cair. Sem olhar resultado.
- **Tempo estimado [E]:** a principal levou 4 h 13 min (22:09–02:22). Esta deve levar o mesmo: **~4 h**, mais ~1 h para medidas, controle e comparação.
- **Commit congelado:** `40e309d`.
- **Teste de fumaça [M]:** 2 s da Alciatore na faixa 263, com a correção: compilou e terminou (rc = 0, 17 s); saída apagada sem leitura além de conferir que a correção estava ativa.
- **Desvios:** nenhum no código. Tempo real: 4 h 51 min (23:31–04:22), acima da estimativa de ~4 h. Registrado antes de olhar os resultados.
- **Resultado:** [resultado-extensao-rodada1-territorio.md](resultado-extensao-rodada1-territorio.md).

## 6. Análise

- As medidas só são calculadas depois do fim dos três braços.
- **Comparação com a principal:** as quatro medidas, T1–T3, os contadores por apresentação e o controle da seção 4.
- Os números vão para Paulo e Clara sem leitura.
