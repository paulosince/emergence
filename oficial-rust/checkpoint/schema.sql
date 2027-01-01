-- S503 — esquema privado de checkpoint, não exposto pela Data API do Atlas.
-- Aplicação posterior somente no banco autorizado e com a capacidade conferida.
-- A credencial do runner deve herdar emergence_checkpoint_rw, jamais neon_superuser.
CREATE SCHEMA IF NOT EXISTS emergence_checkpoint;
REVOKE ALL ON SCHEMA emergence_checkpoint FROM PUBLIC;
DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname='emergence_checkpoint_rw') THEN
    CREATE ROLE emergence_checkpoint_rw NOLOGIN;
  END IF;
END $$;
CREATE TABLE IF NOT EXISTS emergence_checkpoint.manifesto (
  rodada uuid NOT NULL, trecho bigint NOT NULL CHECK(trecho>=0),
  versao bytea NOT NULL CHECK(octet_length(versao)=20),
  configuracao bytea NOT NULL CHECK(octet_length(configuracao)=32),
  estimulo bytea NOT NULL CHECK(octet_length(estimulo)=32),
  anterior bytea CHECK(anterior IS NULL OR octet_length(anterior)=32),
  sha256 bytea NOT NULL CHECK(octet_length(sha256)=32),
  raw_sha256 bytea NOT NULL CHECK(octet_length(raw_sha256)=32),
  bytes_comprimidos bigint NOT NULL CHECK(bytes_comprimidos>0),
  bytes_originais bigint NOT NULL CHECK(bytes_originais>0),
  blocos integer NOT NULL CHECK(blocos>0),
  criado_em timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY(rodada,trecho), UNIQUE(rodada,trecho,sha256),
  CHECK((trecho=0)=(anterior IS NULL))
);
CREATE TABLE IF NOT EXISTS emergence_checkpoint.bloco (
  rodada uuid NOT NULL, trecho bigint NOT NULL, ordinal integer NOT NULL CHECK(ordinal>=0),
  conteudo bytea NOT NULL CHECK(octet_length(conteudo)>0 AND octet_length(conteudo)<=4194304),
  sha256 bytea NOT NULL CHECK(sha256=pg_catalog.sha256(conteudo)),
  PRIMARY KEY(rodada,trecho,ordinal),
  FOREIGN KEY(rodada,trecho) REFERENCES emergence_checkpoint.manifesto(rodada,trecho)
);
-- O auditor (dono autorizado) escreve este registro, não o runner.
-- Auditoria explícita separada do snapshot; ausência/rejeição bloqueia retomada.
CREATE TABLE IF NOT EXISTS emergence_checkpoint.auditoria (
  rodada uuid NOT NULL, trecho bigint NOT NULL, sha256 bytea NOT NULL,
  aprovada boolean NOT NULL, relatorio text NOT NULL CHECK(length(relatorio)>0),
  auditado_em timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY(rodada,trecho),
  FOREIGN KEY(rodada,trecho,sha256) REFERENCES emergence_checkpoint.manifesto(rodada,trecho,sha256)
);
REVOKE ALL ON ALL TABLES IN SCHEMA emergence_checkpoint FROM PUBLIC;
GRANT USAGE ON SCHEMA emergence_checkpoint TO emergence_checkpoint_rw;
GRANT SELECT, INSERT ON emergence_checkpoint.manifesto, emergence_checkpoint.bloco TO emergence_checkpoint_rw;
GRANT SELECT ON emergence_checkpoint.auditoria TO emergence_checkpoint_rw;
ALTER TABLE emergence_checkpoint.manifesto ENABLE ROW LEVEL SECURITY;
ALTER TABLE emergence_checkpoint.bloco ENABLE ROW LEVEL SECURITY;
ALTER TABLE emergence_checkpoint.auditoria ENABLE ROW LEVEL SECURITY;
CREATE POLICY checkpoint_manifesto_rw ON emergence_checkpoint.manifesto TO emergence_checkpoint_rw USING (true) WITH CHECK (true);
CREATE POLICY checkpoint_bloco_rw ON emergence_checkpoint.bloco TO emergence_checkpoint_rw USING (true) WITH CHECK (true);
CREATE POLICY checkpoint_auditoria_leitura ON emergence_checkpoint.auditoria FOR SELECT TO emergence_checkpoint_rw USING (true);

-- Capacidade operacional aprovada em 01/01/2027: 512 MiB de payload
-- comprimido (não é orçamento de faturamento nem parâmetro da física).
-- Falha fechada antes da escrita; não apagar snapshot anterior.
CREATE FUNCTION emergence_checkpoint.guardar_manifesto() RETURNS trigger
LANGUAGE plpgsql SET search_path=pg_catalog,emergence_checkpoint AS $$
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
END $$;
CREATE TRIGGER checkpoint_manifesto_guard BEFORE INSERT ON emergence_checkpoint.manifesto FOR EACH ROW EXECUTE FUNCTION emergence_checkpoint.guardar_manifesto();
CREATE FUNCTION emergence_checkpoint.guardar_bloco() RETURNS trigger
LANGUAGE plpgsql SET search_path=pg_catalog,emergence_checkpoint AS $$
DECLARE tam bigint; qtd integer;
BEGIN
  SELECT bytes_comprimidos,blocos INTO tam,qtd FROM emergence_checkpoint.manifesto WHERE rodada=NEW.rodada AND trecho=NEW.trecho;
  IF NOT FOUND OR NEW.ordinal>=qtd OR octet_length(NEW.conteudo)<>least(4194304::bigint,tam-NEW.ordinal::bigint*4194304) THEN
    RAISE EXCEPTION 'bloco fora do manifesto';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER checkpoint_bloco_guard BEFORE INSERT ON emergence_checkpoint.bloco FOR EACH ROW EXECUTE FUNCTION emergence_checkpoint.guardar_bloco();
