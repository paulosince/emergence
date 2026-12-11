# EMERGENCE — Matriz de reconciliação documental e operacional
**Data:** 11/12/2026. **Status:** auditoria documental parcial, sem execução. **Escopo:** main, ramo `clara/v20-base-auditavel` e documentação do ramo de consolidação.

## Fontes efetivamente examinadas
| Fonte | Ref | Papel |
|---|---|---|
| `README.md`, `CONTINUITY.md` | main | Panorama histórico; contém referências de novembro |
| `docs/decisions-log.md` | main | Decisões históricas, inclui decisão coclear 08/12 |
| `docs/effects-v0.1.md` | main | Efeito/magnitude de 09/11 |
| `docs/regras-cientificas-e-continuidade-2026-11-11.md` | main | Contrato de método e conflito de magnitude |
| `docs/nomenclature.md`, `docs/innovation-tracking.md` | main | Vocabulário e procedência de hipóteses |
| `toy-experiments/v20/README.md`, `mapa-pcrt.md`, `decisao-orientacao-cortiana.md` | clara/v20-base-auditavel | Base experimental e decisão V20 |
| `bancada-v20/feixe-coclear.js`, `canais-cpro.js`, `tests/v20-cpro-canais.test.js` | main | Geometria de observação; testes escritos, não executados |

**Limite:** este inventário é dos arquivos consultados, não de todos os arquivos dos ramos. O comparador GitHub truncou a lista em 300 entradas na consulta de main contra `clara/v20-base-auditavel`; não interpretar essa lista como inventário integral.

## Matriz de decisões e conflitos
| Tema | Documento e afirmação | Código verificado | Situação |
|---|---|---|---|
| Efeito | `effects-v0.1.md`: soma com sinal e contribuição = magnitude × efeito | Não auditado no motor V20 | Histórico aprovado; implementação não verificada |
| Magnitude | `effects-v0.1.md`: ganho multiplicativo `m'=min(1,m*g)`; documento de 11/11: magnitude após Upro = confiança × modulação, sem ganho independente | Não auditado no motor V20 | **CONFLITO ABERTO**; possível diferença de geração/escopo, sem conciliação autorizada |
| Upro/Uint iniciais | Documento de 11/11: zero Upro e zero Uint inicialmente; constituição sem destino predefinido | `mapa-pcrt.md` descreve constituição por fracassos locais, mas não é verificação independente da implementação | Conferir código, instante zero e causalidade |
| Ustr | `mapa-pcrt.md`: Ustr procura fracassos próximos no tempo entre membros do território; pode contribuir para Uint e ramos | Código `pcrt.py` não auditado neste passo | **Mecanismo documentado da base V20**, distinto da nova hipótese de sinalização recíproca |
| Orientação glial seletiva | `v20-hipotese-rede-ustr-convergencia-2026-12-11.md`: sinais locais, respostas recíprocas e orientação do crescimento | Não implementado nem testado nesta auditoria | **HIPÓTESE NOVA**, não decisão de motor |
| Cpro | `feixe-coclear.js`: 64 guias/canais ocos por cóclea; comentários os declaram visuais | `canais-cpro.js` constrói malhas, `tests/v20-cpro-canais.test.js` contém testes | **GEOMETRIA DO OBSERVADOR**; não representa Upros existentes ou trajetórias do motor |
| Anatomia coclear | `decisao-orientacao-cortiana.md`: manter orientação V19, declarar divergência e equivalência funcional não demonstrada | Não conferida com geometria final | Decisão metodológica registrada, teste de equivalência pendente |
| Integração/tempo | `mapa-pcrt.md`: fila de eventos, IDs de emissão, janela, buffer circular; empate sem chave secundária | Código não auditado | Risco metodológico identificado: ordem de desempate e reprodutibilidade |
| Retomada/checkpoints | `toy-experiments/v20/README.md`: contrato de hashes, publicação atômica, equivalência pós-poda e medição de custo pendentes naquele passo | Não conferido em commits posteriores | **PENDÊNCIA HISTÓRICA**, estado atual não determinado |
| Interface V20 | `README.md` em main fala de robô sem interface, historicamente; arquivos `bancada-v20/` existem | Geometria Cpro inspecionada | Separar estado do observador e estado do experimento |

## Próxima auditoria — sem decidir regras
1. Examinar código `toy-experiments/v20/simulacao/pcrt.py`, `instante_zero.py` e `coordenadas.py` e comparar com o motor V19 congelado; determinar efetivamente o que existe e o que é só documentação.
2. Examinar `bancada-v20/` para confirmar o contrato observador–motor e a origem dos estados renderizados.
3. Inventariar documentação normativa e protocolos da V20 nos ramos relevantes, incluindo decisões sobre tempos, escala e primeira campanha; separar fonte, decisão, implementação e teste.
4. Produzir tabela de equivalências e conflitos por versão. Não resolver magnitude por suposição.
5. Para a hipótese glial, não escolher mensageiro, compatibilidade, memória, latência ou direção sem primeiro formular hipóteses concorrentes e falsificadores.
6. Executar testes apenas depois de especificar ambiente, commit, sementes, critérios e autorização para o protocolo correspondente.

**Condição de conclusão:** não declarar a consolidação científica final enquanto itens de código, protocolos e conflitos acima permanecerem sem verificação.


## Restrição metodológica e incidente V19 — 11/12/2026
**Regra expressa do responsável:** NB como referência primária e obrigatória para fundamentar mecanismos; exceções de outras ciências somente pontuais, específicas e autorizadas exclusivamente por ele. O incidente “xerox de xerox” foi percebido após 29 horas de testes, sem que o responsável soubesse das substituições metodológicas. [Relato e orientação](v19-incidente-metodologico-xerox-de-xerox-2026-12-11.md). **Consequência para esta matriz:** divergências entre regras e NB não devem ser resolvidas por analogia com outros modelos sem autorização; auditoria de código e experimentos continua pendente.
