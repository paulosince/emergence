# Atlas científico vivo · EMERGENCE V21
Publicação estática independente do motor, para GitHub Pages. Autoria do programa CLEAR: Paulo Rogério da Silva.

## Atualizações
- `dados.json` é a fonte editorial única. Cada painel tem ID estável, etapa, status, corte, pergunta, decisão, evidência, limite, métricas, esquema e links de certificado.
- **Edições são imutáveis**: preserve os painéis referenciados por uma edição histórica. Se precisar corrigir um painel, crie novo ID e referencie no novo corte; identifique erratas. Acrescente painéis para marcos efetivos, não para cada compilação.
- Acrescente uma edição em `editions`, com data/hora BRT, lista de IDs na sequência desejada, o commit exato do diário usado e nota. Atualize `defaultEdition`. O seletor retém a edição de 31/12/2026 10h41 (16 painéis), que serviu de base à versão web, e a edição de 13h02 (20 painéis).
- Status: `decisao` regra aprovada; `instrumental` bancada/controle; `certificado` prova verificada; `fisico` evento efetivamente executado; `pendente` hipótese/validação indeterminada. PASS do workflow não prova resultado físico.
- Edite texto, métricas e links no JSON; não é preciso modificar CSS/JS. `visual.type` aceita flow, cube, network, voxel, bundle, disc, collision, converge, coincidence, timeline, bars e roadmap. Todos os desenhos são esquemas, não escala física.
- Use links públicos do diário/Actions ou relatórios versionados, não dados de conversa privada. Evite alegações de consciência, experiência, reconhecimento, representação ou rodada oficial sem demonstração.
- `index.html`, `atlas.css`, `atlas.js` são independentes do frontend e do core Rust.
- O Pages do repositório já publica `main`. A pasta própria `atlas-v21/` não altera o motor, a página raiz ou branches de auditoria.

## Validação
`node atlas-v21/validate.mjs` verifica o JSON, as referências das edições e links. O workflow atlas-v21 valida código, renderização, busca, filtros e edições separadamente no GitHub Actions; não executa o motor.
