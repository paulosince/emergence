# EMERGENCE — Rastreabilidade das decisões científicas na V19 revisada

## Regra

Todo parâmetro que afeta o resultado científico e toda escolha de algoritmo ou heurística que possa mudar o comportamento do experimento devem ter uma referência junto ao ponto do código que os aplica. A referência aponta para um registro legível, versionado junto com a implementação. Não basta anotar só o nome do artigo ou linkar uma bibliografia geral.

- **No código:** um comentário curto diz para que serve a regra e aponta para o arquivo Markdown e a seção exata. O comentário não replica a justificativa inteira.
- **Ao lado do módulo:** um Markdown por responsabilidade científica, por exemplo, `pcrt.py` e `pcrt.decisoes.md`. Decisões que valem para mais de um módulo têm uma única entrada canônica, referenciada pelos módulos envolvidos. O identificador permanece estável mesmo se a função mudar de nome.
- **Nas saídas da rodada:** registrar o commit e a configuração efetivamente usada, incluindo substituições de parâmetros. A documentação explica o valor de referência; o manifesto da rodada informa o valor efetivamente executado.
- **Quando algo mudar:** código, ficha e teste mudam juntos. Uma mudança de comportamento científico é declarada como tal, mesmo que venha num refactor. O histórico não é apagado.

## Ficha mínima por decisão

1. **Identificador, data, versão e estado:** hipótese em teste, escolha aceita no modelo, provisório, ou substituído. Distinguir aprovação para uso experimental de validação científica.
2. **O que o código faz:** função, parâmetro, valor e unidade; condição em que se aplica e comportamento ao atingir o limiar, quando houver.
3. **Fonte e medida original:** link permanente ou DOI e localização no artigo (figura, tabela ou seção). Dizer espécie, tecido/circuito, estágio e preparação, quando relevantes, e o que foi efetivamente medido. Se não houver fonte direta, escrever “sem calibração biológica direta” e dizer qual é a justificativa.
4. **Como a medida virou regra:** declarar conversões, aproximações e saltos de interpretação. Classificar a base: medida neurobiológica direta, analogia de outra preparação, ajuste em simulação, hipótese da CLEAR ou escolha de engenharia. Não confundir limites de máquina com propriedades do sistema.
5. **O que depende dela:** qual inferência pode mudar se o parâmetro mudar. Referenciar o teste de comportamento e, quando existir, a análise de sensibilidade que mede o efeito da escolha.

## Exemplo histórico: crescimento por coincidência na V19

### PCRT-CRESCIMENTO-001

**Decisão:** 27/11/2026. Referência histórica da V19; uso experimental aprovado à época; transposição biológica de baixa confiança. Valor para a nova constituição não decidido.

**Implementação:** `PASSO_COINC = 12`. Um ramo de quatro cubos fica apto a conduzir ao atingir 48 coincidências válidas do par. [Constante](https://github.com/paulosince/emergence/blob/532889fef12262e23e4e1b55baadae4b00fc5b14/toy-experiments/v19/motor/sdom_c.py#L65-L68) · [Ativação](https://github.com/paulosince/emergence/blob/532889fef12262e23e4e1b55baadae4b00fc5b14/toy-experiments/v19/motor/sdom_c.py#L724-L736) · [Decisão datada](https://github.com/paulosince/emergence/blob/532889fef12262e23e4e1b55baadae4b00fc5b14/toy-experiments/v19/decisoes-em-construcao.md#L115).

**Fonte primária:** Kwon e Sabatini, *Nature* (2011), Fig. 2a–c, [doi:10.1038/nature09986](https://doi.org/10.1038/nature09986). Em fatias do córtex de camundongos P8–P12, a liberação local de glutamato por luz induziu espinhas dendríticas. Nas espinhas que se formaram, o volume da cabeça passou de 10% a 90% do máximo em 11,8 ± 1,5 pulsos.

**Transposição adotada:** arredondou-se cerca de 12 pulsos para 12 coincidências do par por cubo. A fonte não analisou coincidência entre duas entradas nem extensão de axônio, e não dá uma equivalência entre crescimento da cabeça da espinha e distância de percurso. Portanto: **analogia neurobiológica, sem calibração direta do número**.

**Impacto e verificação proposta:** alterar esse valor muda quando os ramos ficam prontos e quais chegam a conduzir no tempo disponível. O teste mínimo de comportamento, se a V19 revisada mantiver o valor, é verificar ramo de quatro cubos ainda inativo com 47 coincidências válidas e ativo na 48ª. Esse teste verificaria a implementação, não a plausibilidade biológica da regra. A sensibilidade científica a esse parâmetro fica pendente.

Exemplo do ponteiro a usar quando houver a decisão correspondente no módulo, sem alterar o arquivo histórico da V19:

```python
PASSO_COINC = 12  # Coincidências por cubo; ver pcrt.decisoes.md#pcrt-crescimento-001.
```

## Critério de revisão

Quem lê uma regra no código deve conseguir responder, em um salto: **por que é assim, o que a fonte realmente mostrou, o que foi escolha do modelo e o que pode mudar se a regra for alterada**. Se a origem não for conhecida, registrar a lacuna. Não completar por plausibilidade nem herdar um número só porque ele já estava no código.
