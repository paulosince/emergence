# Atlas científico vivo · EMERGENCE V21
A publicação estática é somente a interface. Os dados científicos e as edições residem exclusivamente no PostgreSQL do projeto Neon do atlas, com autenticação Google e RLS. A lista de leitores autorizados fica no banco, nunca no repositório. A API não libera conteúdo a usuários anônimos ou a contas não autorizadas. O arquivo editorial anteriormente publicado foi retirado da árvore atual; o histórico público do Git não se torna privado retroativamente.

## Atualizações
- Inserir novos painéis e edições diretamente no PostgreSQL (esquema atlas). Não incluir conteúdo de pesquisa em JSON ou arquivos no repositório público.
- Preservar painéis e edições históricas. Corrigir por novo ID e nova edição, nunca reescrever um corte anterior. Atualizar a referência de edição padrão em transação.
- A interface conserva o formato original de objetos e o status da evidência, com consulta ao RPC carregar, sem senha ou credenciais no frontend.
- A publicação de código permite apenas a identidade visual e fixtures sintéticas. Não guardar dados de pesquisa em fixture, print ou artefato do CI.
- A abertura por artigo só após decisão do autor e alteração auditada de políticas.

## Validação
No GitHub Actions: teste de sessão simulada, negação, desktop/mobile, edição, filtros e busca com fixtures fictícias, além de prova HTTP de que a API não serve dados sem identidade.
