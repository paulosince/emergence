# Atlas científico vivo · EMERGENCE V21
Publicação estática independente do motor. Autoria do programa CLEAR: Paulo Rogério da Silva.

## Acesso restrito até a publicação
- A página é só a casca: os dados não ficam nela. Depois do login com Google (Neon Auth), ela lê os dados do PostgreSQL pela Data API do Neon, no projeto `emergence-atlas`, banco `atlas`, esquema `atlas`. Mesmo esquema do IoViaggio.
- Quem decide o acesso é o banco, por permissões por linha: só lê quem entrou com uma conta Google de e-mail verificado que esteja na tabela `atlas.leitor`. Hoje: `paulo.silva.research@gmail.com`. Sem login, ou com outro e-mail, o banco devolve nada.
- Esquema e permissões: `db/migrations/202612311420_atlas_v21.sql`. Para liberar outra pessoa, acrescente o e-mail em `atlas.leitor`. Para abrir a todos quando os artigos saírem, troque as políticas por leitura pública numa migração nova.
- `dados.json` continua sendo a fonte editorial e é copiado para o banco pelo workflow `atlas-v21-publicar-dados` (precisa do segredo `ATLAS_DATABASE_URL`) ou à mão: `node atlas-v21/db/gerar-sql.mjs | psql "$ATLAS_DATABASE_URL"`.
- Atenção: enquanto este repositório for público, `dados.json`, o diário experimental e os resultados das Actions continuam abertos no GitHub, com ou sem login na página.

## Atualizações
- `dados.json` é a fonte editorial única. Cada painel tem ID estável, etapa, status, corte, pergunta, decisão, evidência, limite, métricas, esquema e links de certificado.
- **Edições são imutáveis**: preserve os painéis referenciados por uma edição histórica. Se precisar corrigir um painel, crie novo ID e referencie no novo corte; identifique erratas. Acrescente painéis para marcos efetivos, não para cada compilação.
- Acrescente uma edição em `editions`, com data/hora BRT, lista de IDs na sequência desejada, o commit exato do diário usado e nota. Atualize `defaultEdition`. O seletor retém a edição de 31/12/2026 10h41 (16 painéis), que serviu de base à versão web, e a edição de 13h02 (20 painéis).
- Status: `decisao` regra aprovada; `instrumental` bancada/controle; `certificado` prova verificada; `fisico` evento efetivamente executado; `pendente` hipótese/validação indeterminada. PASS do workflow não prova resultado físico.
- Edite texto, métricas e links no JSON; não é preciso modificar CSS/JS. `visual.type` aceita flow, cube, network, voxel, bundle, disc, collision, converge, coincidence, timeline, bars e roadmap. Todos os desenhos são esquemas, não escala física.
- Use links públicos do diário/Actions ou relatórios versionados, não dados de conversa privada. Evite alegações de consciência, experiência, reconhecimento, representação ou rodada oficial sem demonstração.
- `index.html`, `atlas.css`, `atlas.js` são independentes do frontend e do core Rust.
- A pasta própria `atlas-v21/` não altera o motor, a página raiz ou branches de auditoria.

## Validação
`node atlas-v21/validate.mjs` verifica o JSON, as referências das edições e links. `node --test atlas-v21/tests/*.test.mjs` testa o acesso e a cópia para o banco. O workflow atlas-v21 valida código, login, acesso negado, renderização, busca, filtros e edições no GitHub Actions, com o SDK do Neon simulado; não executa o motor.
