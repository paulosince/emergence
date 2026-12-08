# EMERGENCE V20: base de referência auditável

Esta pasta é o primeiro passo da V20, não uma nova campanha nem uma nova regra
científica. A V19 fica intacta. Referência congelada:
[`94eee8cb`](https://github.com/paulosince/emergence/commit/94eee8cbf7baf1c4c73b48b51d5ce4b13f47bc49).
Quando a campanha V19 fechar, comparar sua versão final com essa referência
antes de escolher o controle da V20.

| Arquivo | O que faz | O que não decide |
|---|---|---|
| `simulacao/pcrt.py` | Implementação experimental da PCRT e da dinâmica do domínio: fila de eventos, propagação, constituição de unidades e relações, integração, disparo e poda conforme a configuração. É a cópia byte a byte de `v19/motor/sdom_c.py`. | Não escolhe obras, intervalos experimentais nem diz que toda a dinâmica é PCRT. |
| `simulacao/rodada_estimulos_auditivos.py` | Recebe gravações, dirige a transdução auditiva, chama o Sdom, aplica intervalos, guarda estado e resultados. | Não define o nome nem o alcance teórico da PCRT. |
| `simulacao/instante_zero.py`, `simulacao/coordenadas.py` | Geometria e territórios iniciais; cópias da referência. | Não aprendem a partir da obra. |
| `../v18/borda/` | Implementação legada da entrada auditiva, reutilizada como controle. | Não depende da interface. |
| `testes/` | Casos mínimos de Tiamat e poda e verificações de configuração. | Não substituem a validação da retomada em malha madura. |

O visualizador da V19 não foi alterado. Não há novo player nem exportador web
na V20 neste passo. Os resultados brutos e checkpoints da V20 vão, por padrão,
para `v20/simulacao/dados/` (não versionados). Use `V20_DADOS` e `V20_PREFIXO`
para isolar experimentos. Os demais parâmetros `V19_*` continuam aceitos
para reproduzir o controle e não alterar regras por engano. Use as quatro
denominações oficiais no lançamento: Planar, Planar encurtada, Volumétrica e
Volumétrica encurtada. Os IDs antigos são aceitos por compatibilidade.

## Fronteiras científicas e vocabulário

- **Transdução sensorial**: neste experimento, a entrada auditiva determinística
  converte o sinal em incidências de entrada. Não é a constituição da malha.
- **PCRT**: processo constitutivo pelo qual o próprio sistema forma unidades e
  relações representacionais. `pcrt.py` contém a realização experimental
  desse processo, mas também contém outras dinâmicas. Não renomear o arquivo
  inteiro para PCRT nem supor uma implementação por modalidade.
- **Leitura dos conteúdos**: etapa conceitualmente distinta, posterior à sua
  constituição. Não confundir reprodução visual da experiência com leitura
  proposta na hipótese da CLEAR. Os testes atuais não demonstram consciência.
- **Perguntas abertas**: uma implementação serve a várias modalidades? A
  constituição de nível superior, a partir da atividade de malhas já
  constituídas, usa a mesma regra? Não congelar nomes de componentes nem
  equivalentes em outros idiomas que presumam a resposta.

Para acompanhar o código linha a linha, veja o [mapa do PCRT](mapa-pcrt.md).

## Decisões orientadoras da V20

- [08/12/2026 — Orientação espacial do órgão de Corti](decisao-orientacao-cortiana.md): divergência morfológica deliberada, critérios de preservação temporotopológica e limites da equivalência funcional; consultar na redação do artigo.

## Auditoria e mudanças deste passo

1. **Configuração duplicada**: na referência, `territorio,territorio` somava
   `1+1` e ativava o bit de integração. A V20 rejeita repetição antes de simular.
   O resultado para listas válidas não muda.
2. **Fila saturada**: a função numérica pode interromper um bloco antes de
   consumir todas as entradas. A V20 rejeita o bloco se o contador de saturação
   aumentar. Não exporta resultado como se o bloco tivesse terminado. O
   limite da fila e a regra de propagação continuam os mesmos.
3. **Pendente, não corrigido aqui**: contrato de retomada com versão, código,
   configuração e hash dos estímulos; publicação atômica e retenção de
   checkpoints fora da VM; validação da trilha de auditoria; equivalência
   pós-poda contra um trecho contínuo; medição de custo. Não usar a conclusão
   do piloto de 15 segundos para extrapolar.
4. **Pendente, não lançado**: quatro rodadas isoladas e quinta VM para abrir
   um checkpoint da campanha em trecho de referência, sem reiniciar a
   disposição. Intervalos iguais entre apresentações dentro de cada condição.
   O protocolo científico, a execução de produção e os critérios de análise
   são decisões separadas desta reorganização.

Qualquer alteração de regra científica deve ficar em commit separado da
renomeação, com hipótese, observável, cenário mínimo e impacto esperado.

## Verificar sem rodar uma campanha

Com Python e as dependências em `requirements.txt`:

```sh
python toy-experiments/v20/testes/verificar.py
```

O verificador roda casos mínimos sem áudio, exige resultado explícito e confere
a proteção contra configuração duplicada. Não dispara VMs.
