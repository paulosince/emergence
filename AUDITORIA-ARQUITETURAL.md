# EMERGENCE — Auditoria arquitetural

**Progresso inicial: 2/59 (3,4%).** Os dois itens fechados são preparação: branch isolada e linha de base. Nenhuma refatoração da auditoria foi iniciada.

**Linha de base:** `1ba53730352ce0616e1cc01c3b0adc17068fe99e` (cóclea V19 compartilhada entre V20.1 e V20.5). [Validação móvel em Chromium](https://github.com/paulosince/emergence/actions/runs/49269429183): cinco versões abrem; halo desligado em repouso; incidências registradas na V20.3 acendem os dois lados. A validação em iPhone real é separada.

## Contrato de trabalho

- **Interface e ciência não se confundem.** A interface pode ter metas de forma, clareza e desempenho. A PCRT não recebe metas de disparos, nascimentos, ramificações ou integração por causa de uma imagem. A representação ilustrativa não vira observação experimental.
- **Preservar o que já existe.** Versões selecionáveis, replays, dados gravados, feixes e regras de cada versão ficam identificáveis. Depois do inventário, mudanças visuais intencionais precisam de aceite separado; as demais precisam demonstrar paridade.
- **Só na nuvem externa.** GitHub e GitHub Actions para esta auditoria. Sem execução na máquina da Clara sem autorização explícita. Não iniciar a campanha V20; mudanças na PCRT e execuções científicas têm autorização e protocolo próprios.
- **Evidência antes do check.** Pendente → Em execução → Em validação → Concluída (ou Bloqueada, com motivo). Cada conclusão registra commit, teste ou evidência manual e as limitações pertinentes. Não confundir implementação com validação.

## Pontos de partida já localizados no código

| Responsabilidade | Arquivos para examinar | Risco a verificar |
|---|---|---|
| Interface e versão ativa | `index.html`, `opening.js`, `v18-controls.js`, `bancada-v20/replay.js` | Seletor, iframe e cache podem restaurar estados diferentes. |
| Atlas e entrada coclear | `bancada-v20/mapa-sdom.js`, `adaptador-v19.js`, `coclea-compartilhada.mjs`, `v19-componentes.js` | Compartilhar o desenho sem duplicar geometrias ou acoplar o motor ao render. |
| Crescimento e contagem | `bancada-v20/crescimento-v204.mjs`, `crescimento-contagem-v205.mjs` | Limites visuais e interpolação não podem encobrir ou inventar eventos. |
| Arquivo experimental | `bancada-v20/v204-resultado/manifesto.json` e dados do replay | Cobertura e tolerância do que foi exportado; confirmar o que ficou fora. |

**Próximo bloco:** 01.03–01.06, inventário funcional, referências visuais, mapa de dependências externas e critérios de aceitação. Não é uma rodada nova da V20.

## 01 — Preparação e segurança

- [x] **01.01** Criar branch exclusiva para a auditoria, sem alterar a publicação.
- [x] **01.02** Fixar o commit de produção e a última publicação bem-sucedida como linha de base.
- [ ] **01.03** Inventariar a interface, do seletor inicial à inspeção de Upros, incluindo V18, V19, atlas e V20.1–V20.5.
- [ ] **01.04** Registrar capturas, câmeras e instantes de referência para cada versão, incluindo cóclea em repouso e em atividade.
- [ ] **01.05** Mapear pontos de entrada, serviços externos, artefatos e permissões dos workflows.
- [ ] **01.06** Formalizar o contrato arquitetural e os critérios de aceitação e reversão.

## 02 — Módulos e responsabilidades

- [ ] **02.01** Mapear imports, entradas HTML, globais e ciclos entre módulos existentes.
- [ ] **02.02** Separar seleção de versões, carregamento de dados e ciclo de vida da cena.
- [ ] **02.03** Definir um contrato pequeno de visualização para versões históricas e atuais.
- [ ] **02.04** Consolidar no módulo de entrada auditiva a cóclea, os fios e a ligação com o microfone, sem duplicar a V19.
- [ ] **02.05** Dar à cabeça, ao atlas, à câmera, às camadas e às legendas proprietários explícitos.
- [ ] **02.06** Eliminar duplicações confirmadas apenas depois de provar paridade, sem apagar código histórico que ainda é usado.

## 03 — Estado e relógios

- [ ] **03.01** Inventariar fontes de estado da página principal, do iframe, do seletor e do replay.
- [ ] **03.02** Dar uma única fonte de verdade à versão ativa, à seleção padrão e às preferências persistidas.
- [ ] **03.03** Separar relógio do experimento, relógio de reprodução e relógio do áudio; documentar toda conversão.
- [ ] **03.04** Verificar os dois ouvidos contra o mesmo relógio experimental, sem igualar atrasos físicos reais.
- [ ] **03.05** Centralizar play, pausa, seek, velocidade e estado de carregamento; cancelar respostas obsoletas.
- [ ] **03.06** Separar preferências do observador de parâmetros científicos, incluindo comutação de orelhas e camadas.

## 04 — Reatividade e ciclo de vida

- [ ] **04.01** Mapear o que provoca uma atualização de controles, cena, HUD e efeitos.
- [ ] **04.02** Separar a atualização de quadro da atualização de menus, legendas e painéis.
- [ ] **04.03** Coalescer mudanças de câmera, tempo e camadas sem duplo render desnecessário.
- [ ] **04.04** Centralizar inscrições, eventos e cancelamento de animações quando a cena é trocada.
- [ ] **04.05** Auditar descarte de buffers, texturas e geometrias após trocar de versão e repetir replays.

## 05 — Componentes 3D e interface estável

- [ ] **05.01** Estabelecer contratos de montagem e atualização de seletor, player, ajustes e controles.
- [ ] **05.02** Manter foco, posição, seleção e gestos ao atualizar o DOM ou o iframe.
- [ ] **05.03** Reusar a mesma cena para dados compatíveis, sem forçar migração das visualizações históricas incompatíveis.
- [ ] **05.04** Separar desenho das camadas coclear, elétrica, feixe, Upro, Uint e Ustr.
- [ ] **05.05** Separar renderização de posições reais, interpolação visual e elementos ilustrativos.
- [ ] **05.06** Marcar os estados inspecionáveis com legenda clara e não fabricar atividade para preencher uma camada.

## 06 — Espaço, gestos e identidade visual

- [ ] **06.01** Fixar os sistemas de coordenadas, unidades, sinais, espelhamento e conversões de atlas e replay.
- [ ] **06.02** Auditar proporções e transições entre microfone, cóclea, feixe e núcleo nos dois lados.
- [ ] **06.03** Manter feixes/subfeixes e ramificação de Upros independentes; documentar o que o observador está vendo.
- [ ] **06.04** Revisar o contrato de câmera: enquadramento, foco, zoom, pan, órbita e recuperação do estado.
- [ ] **06.05** Inventariar materiais, paleta, opacidade e halos; o halo coclear só responde a incidências registradas.
- [ ] **06.06** Medir estabilidade visual em mobile, zoom alto, diferentes GPUs e modo de movimento reduzido.

## 07 — PCRT, dados e evidência

- [ ] **07.01** Separar transdução, PCRT, exportador de dados, leitor de replay e visualização; motor não importa UI.
- [ ] **07.02** Inventariar formatos, máscaras, tolerâncias, fontes e hashes dos dados gravados por versão.
- [ ] **07.03** Auditar pares de canais e carimbos temporais: origem, defasagem, magnitude e tempo de percorrimento.
- [ ] **07.04** Identificar limites herdados, filtros e amostragens; documentar escopo e nunca mudar ciência por conveniência gráfica.
- [ ] **07.05** Vincular cada parâmetro científico ao código, à hipótese, à fonte primária e ao compromisso de interpretação.
- [ ] **07.06** Exigir comparação de identidade dos dados para mudanças de UI e protocolo separado para qualquer mudança na PCRT.
- [ ] **07.07** Listar lacunas de dados brutos, exportações, checkpoints e auditoria; ausência de dados não é ausência de eventos.

## 08 — Nuvem e operação

- [ ] **08.01** Mapear GitHub Pages, Actions, insumos, versões de dependência e caminhos de publicação.
- [ ] **08.02** Separar jobs de teste da interface, publicação, geração de dados e campanha científica.
- [ ] **08.03** Validar retomada de jobs, retenção de artefatos, logs, seeds e hashes antes de autorizar nova campanha.
- [ ] **08.04** Auditar permissões mínimas, segredos, dependências remotas e tratamento de erros.
- [ ] **08.05** Registrar tempos, motivo de cada interrupção e custo do reprocessamento; sem execução na máquina da Clara sem autorização.

## 09 — PWA, cache e offline

- [ ] **09.01** Inventariar Service Worker, cabeçalhos, chaves de cache e dependências estáticas do iframe.
- [ ] **09.02** Testar primeira abertura e reabertura com aplicação instalada, sem apagar dados do usuário.
- [ ] **09.03** Validar revalidação em pausa sem perder a versão, o instante nem o modo de inspeção.
- [ ] **09.04** Confirmar compatibilidade de versões entre HTML, módulos, assets e manifestos, sem mudar URL.
- [ ] **09.05** Definir comportamento sem rede ou sem WebGL e nomear o que foi realmente testado no Safari/PWA.

## 10 — Validação e publicação

- [ ] **10.01** Montar matriz: V18, V19, V20, V20.1–V20.5; documentar expectativas de cada versão.
- [ ] **10.02** Automatizar testes de relógio, coordenadas, schema, identidade dos dados e ausência de atividade artificial.
- [ ] **10.03** Automatizar regressão de seleção, áudio, camadas, gestos, leitura e troca de versão.
- [ ] **10.04** Comparar capturas por quadro e olhar junções, espessura, silhueta e cor na câmera combinada.
- [ ] **10.05** Medir tempo de carregamento, memória e fluidez com dezenas de milhares de Upros.
- [ ] **10.06** Testar versão publicada e PWA iOS; registrar separadamente Chromium, Safari/WebKit e iPhone real.
- [ ] **10.07** Exigir evidências por tarefa, revisão do bloco, regressão aprovada e plano de rollback antes de publicar qualquer refatoração.
