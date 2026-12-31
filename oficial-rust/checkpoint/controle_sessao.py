"""S504: sessão Rust sintética existente, transporte via PostgreSQL da VM."""
import json, os, pathlib, uuid
import psycopg
import persistencia as p
dsn=os.environ["TEST_DSN"]
with psycopg.connect(dsn) as c,c.cursor() as q:q.execute(pathlib.Path(__file__).with_name("schema.sql").read_text())
# Teste descartável; a conexão de produção usa role restrito e TLS.
p.conn=lambda:psycc()
def psycc(): return psycopg.connect(dsn,sslmode="disable")
d=pathlib.Path(os.environ["V21_CHECKPOINT_DIR"])
m={"rodada":str(uuid.UUID(bytes=bytes([1])*16)),"trecho":0,"versao":"02"*20,"configuracao":"51"*32,"estimulo":"03"*32}
mf=d/"manifesto.json";mf.write_text(json.dumps(m))
p.save(mf,d/"agenda.bin",128*1024*1024)
with psycopg.connect(dsn) as c,c.cursor() as q:
    q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=0",(m["rodada"],));x=q.fetchone()[0]
    q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,0,%s,true,'controle S501 sintético auditado')",(m["rodada"],x))
p.restore(mf,d/"retomada.bin")
assert p.hash_file(d/"retomada.bin")==p.hash_file(d/"agenda.bin")
# Não substituir no filesystem original até comparar ambos SHA.
(d/"agenda.bin").rename(d/"agenda.original.bin");(d/"retomada.bin").rename(d/"agenda.bin")
print("S504 envelope Rust conferido antes e após transporte PostgreSQL")
