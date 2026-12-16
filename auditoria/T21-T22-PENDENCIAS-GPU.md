# T21/T22 · pendências de GPU (sem medição, sem implementação)

**Data:** 16/12/2026 · **Origem:** continuidade da Clarinha, `CONTINUIDADE-T21-T22-H2-E2.md` §8.
**Estado:** lista de pendências. **Nenhum codepath de GPU foi escrito ou simulado**, nada foi medido e nenhuma política de GPU foi decidida. A política é decisão de Paulo, depois de medir em hardware real.

Base: os resultados de CPU em [T21-T22-GEOMETRIA-CERTIFICADA.md](T21-T22-GEOMETRIA-CERTIFICADA.md) e a prova em [CG-PROVA.md](CG-PROVA.md). Nada do que está aqui herda validade da CPU sem medição própria.

## 1. Pré-requisito

Hardware real com GPU, num runner autorizado. O T22 registrou a GPU como bloqueada por hardware, e isso continua valendo. Não há simulação aceitável: a decisão de disparo não pode depender de um substrato que não foi exercitado.

## 2. O que medir, por item

| Item | Pergunta | Critério mínimo (proposta, a aprovar) |
|---|---|---|
| Transferência e latência | Custo host↔dispositivo por lote, e latência de ida e volta por passo causal | Medir por tamanho de lote; comparar com o custo da CPU (E2 local ~16–32 ns por consulta) incluindo a transferência |
| Vazão | Consultas/s em regime estacionário, com o caminho completo | Mesmo corpus fixado (hashes de `cg-fixtures.csv` e `cg-sup.csv`) e mesmas rotas |
| Divergências | Decisões iguais ao oráculo racional? | **Tolerância zero**, como na CPU: 0 divergências em 34.269 casos válidos, e invariância e crescimento por caminho |
| i64/i128 | O dispositivo tem i64 nativo? O i128 é emulado e a que custo? | Verificar no código gerado (PTX/SPIR-V/ISA) e cronometrar |
| 512 bits | Viável no dispositivo ou só como recurso na CPU? | Se for só na CPU, medir o custo do retorno e a taxa de rota de 512 bits (21% no corpus total, 50% em adv; 0,3% em esc) |
| FMA e arredondamento | O compilador contrai `a*b+c` em FMA? Há flush-to-zero ou modos de arredondamento diferentes? | O filtro estático (H2) pressupõe operações IEEE separadas com arredondamento ao mais próximo. Com contração ou FTZ, **a prova de H2 não vale** sem refazer o modelo de erro |
| Filtro estático (H2) | As constantes `e_C` e a verificação `mm_C·D^k ≤ 2⁵³` continuam válidas? | Só com aritmética IEEE binary64 comprovada no dispositivo; caso contrário, apenas os caminhos inteiros |
| Redução inteira | `split32`/faixas exatas em GPU, e a capacidade explícita | Mesmos 1.054 casos de C1, 0 divergências, nenhuma capacidade convertida em "não disparo" |
| Traço Uint | O mesmo contrato (estrito, consumo integral, refratário, simultâneos resolvidos antes da avaliação) | Os mesmos 184 traços de C2 idênticos à simulação independente |
| Consumo | Energia por consulta e por passo | Registrar o método de medição; comparar com a CPU |
| Continuidade de estado | Como o estado da Uint persiste entre lotes e passos sem reordenar eventos do mesmo instante | Demonstrar que a ordem dentro do lote não muda decisões, como nas permutações de C2 |

## 3. Riscos já identificáveis (inferência, não medição)

- Muitas GPUs emulam i128. O custo relativo pode inverter a escolha entre E2 i128 e o filtro estático. Já na CPU, o ARM teve um comportamento i128 não explicado (relatório, §3.4).
- Contração FMA, modos *fast-math* ou FTZ invalidam silenciosamente a prova do filtro. O caminho inteiro (E/E2) não depende disso.
- Ramos divergentes (filtro → recurso) penalizam *warps* heterogêneos. A taxa de recurso por cena real ainda não foi medida.

## 4. O que não fazer

- Não escrever codepaths "falsos" de GPU nem simular a GPU na CPU.
- Não reutilizar as constantes de H2 sem verificar a semântica de ponto flutuante do dispositivo.
- Não adotar política de GPU sem a revisão de Paulo.
