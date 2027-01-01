-- S551: migração CANDIDATA exclusivamente no PostgreSQL descartável de teste.
-- Mantém manifesto/bloco/auditoria e a quota global existente. Nenhuma
-- aplicação ao Neon real nesta bancada. Uma âncora é um checkpoint integral
-- já auditado; deltas não podem referenciar deltas ou outras rodadas.
ALTER TABLE emergence_checkpoint.manifesto
  ADD COLUMN codec text NOT NULL DEFAULT 'gzip',
  ADD COLUMN base_trecho bigint,
  ADD COLUMN base_raw_sha bytea,
  ADD COLUMN janela_delta integer,
  ADD CONSTRAINT checkpoint_codec_guard CHECK (
    (codec='gzip' AND base_trecho IS NULL AND base_raw_sha IS NULL AND janela_delta IS NULL)
    OR (codec='zstd-patch-v1' AND base_trecho IS NOT NULL AND base_trecho>=0 AND base_trecho<trecho
        AND base_raw_sha IS NOT NULL AND octet_length(base_raw_sha)=32 AND janela_delta BETWEEN 10 AND 29)
  ),
  ADD CONSTRAINT checkpoint_raw_unique UNIQUE(rodada,trecho,raw_sha256),
  ADD CONSTRAINT checkpoint_base_fk FOREIGN KEY(rodada,base_trecho,base_raw_sha)
    REFERENCES emergence_checkpoint.manifesto(rodada,trecho,raw_sha256);
CREATE FUNCTION emergence_checkpoint.guardar_delta_candidato() RETURNS trigger
LANGUAGE plpgsql SET search_path=pg_catalog,emergence_checkpoint AS $$
BEGIN
  IF NEW.codec='zstd-patch-v1' AND NOT EXISTS(
    SELECT 1 FROM emergence_checkpoint.manifesto m
    JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
    WHERE m.rodada=NEW.rodada AND m.trecho=NEW.base_trecho
      AND m.raw_sha256=NEW.base_raw_sha AND m.codec='gzip'
      AND m.versao=NEW.versao AND m.configuracao=NEW.configuracao AND m.estimulo=NEW.estimulo AND a.aprovada
  ) THEN RAISE EXCEPTION 'âncora integral não auditada, ou identidade divergente'; END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER checkpoint_delta_guard BEFORE INSERT ON emergence_checkpoint.manifesto
FOR EACH ROW EXECUTE FUNCTION emergence_checkpoint.guardar_delta_candidato();
