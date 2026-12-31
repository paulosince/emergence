# Persistência de checkpoint (S503)

Controle de infraestrutura, NÃO execução oficial. O esquema do checkpoint fica fora do esquema Atlas exposto por API. Não executar migração em produção antes de medir o checkpoint real, conferir a franquia e escolher o banco autorizado. Não armazenar dados oficiais em artifacts públicos.

- O runner usa exclusivamente `EMERGENCE_CHECKPOINT_DATABASE_URL` como GitHub Actions secret, TLS obrigatório, credencial dedicada membro de `emergence_checkpoint_rw`, sem admin, update, delete, autorização de auditoria ou acesso ao Atlas. Não colocar URL/senha em arquivos.
- O proprietário/auditor valida cada snapshot antes de inserir uma linha de auditoria. O runner não consegue liberar sozinho um checkpoint. O SHA do snapshot e a identidade imutável encadeiam os trechos.
- Orçamento inicial de 256 MiB de payload comprimido, guarda no servidor; se insuficiente, pausar e conferir capacidade/custo, sem excluir registros antigos ou alterar dinâmica. 256 MiB é limite operacional conservador, não condição científica.
- `python persistencia.py salvar manifesto.json checkpoint.bin` grava em uma transação; `retomar` valida identidade, auditoria, blocos e ambos os hashes antes de publicar arquivo. Manifesto: rodada UUID, trecho zero-based, versao SHA Git 40 hex, configuracao e estimulo SHA256, anterior SHA256 comprimido do trecho anterior (ausente no zero).
- Workflow de controle só usa PostgreSQL descartável dentro da VM GitHub e bytes sintéticos. Falha de armazenamento/auditoria nunca modifica o motor ou autoriza rodada.
