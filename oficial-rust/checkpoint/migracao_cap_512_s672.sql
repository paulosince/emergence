CREATE OR REPLACE FUNCTION emergence_checkpoint.guardar_manifesto()
 RETURNS trigger
 LANGUAGE plpgsql
 SET search_path TO 'pg_catalog', 'emergence_checkpoint'
AS $function$
BEGIN
  PERFORM pg_advisory_xact_lock(hashtext('emergence_checkpoint_storage'));
  IF (SELECT coalesce(sum(bytes_comprimidos),0) FROM emergence_checkpoint.manifesto)+NEW.bytes_comprimidos>536870912 THEN
    RAISE EXCEPTION 'limite operacional de armazenamento';
  END IF;
  IF NEW.trecho>0 AND NOT EXISTS (
    SELECT 1 FROM emergence_checkpoint.manifesto m
    JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
    WHERE m.rodada=NEW.rodada AND m.trecho=NEW.trecho-1 AND m.sha256=NEW.anterior AND
      m.versao=NEW.versao AND m.configuracao=NEW.configuracao AND m.estimulo=NEW.estimulo AND a.aprovada
  ) THEN RAISE EXCEPTION 'anterior não auditado ou identidade divergente'; END IF;
  IF NEW.blocos<>(NEW.bytes_comprimidos+4194303)/4194304 THEN RAISE EXCEPTION 'quantidade de blocos inválida'; END IF;
  RETURN NEW;
END $function$
;
