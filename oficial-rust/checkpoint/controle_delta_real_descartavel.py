"""S618: estados reais já auditados, somente PostgreSQL descartável GH."""
import sys,pathlib,os,psycopg
import persistencia_codec as p
import persistencia_delta_envelope_candidata as d
DSN=os.environ["TEST_DSN"]
with psycopg.connect(DSN) as c,c.cursor() as q:
    q.execute(pathlib.Path(__file__).with_name("schema.sql").read_text())
    q.execute("CREATE ROLE runner LOGIN PASSWORD 'somente-teste' IN ROLE emergence_checkpoint_rw")
    q.execute("SELECT has_table_privilege('runner','emergence_checkpoint.auditoria','INSERT'),has_table_privilege('runner','emergence_checkpoint.bloco','DELETE')")
    assert q.fetchone()==(False,False)
p.conn=lambda:psycopg.connect(DSN.replace("controle:somente-controle-sintetico@","runner:somente-teste@"),sslmode="disable")
def audit(meta):
    rid,seq,*_=p.identity(meta)
    with psycopg.connect(DSN) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rid,seq))
        sha=q.fetchone()[0]
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,%s,%s,true,'controle descartável S618')",(rid,seq,sha))
def recusa(f):
    try:f()
    except (ValueError,FileExistsError):return
    raise AssertionError("ação indevida")
t=pathlib.Path(sys.argv[1]);bm=t/"base.json";tm=t/"target.json";base=t/"base.bin";target=t/"target.bin"
p.save(bm,base,256<<20,"xz");audit(bm)
with p.conn() as c,c.cursor() as q:
    q.execute("SELECT sum(bytes_comprimidos) FROM emergence_checkpoint.manifesto");n=int(q.fetchone()[0])
# Cap deste CONTROLE reproduz o saldo atual; não modifica tabela nem produção.
h=d.save(tm,target,bm,n+7540132)
recusa(lambda:d.restore(tm,t/"r"))
audit(tm);d.restore(tm,t/"r")
assert p.hash_file(t/"r")==p.hash_file(target)
with p.conn() as c,c.cursor() as q:
    q.execute("SELECT count(*),sum(bytes_comprimidos) FROM emergence_checkpoint.manifesto")
    count,total=q.fetchone();assert count==2 and int(total)-n<=7540132
print(f"S618 PASS alvo real reconstituído em PG descartável, bytes adicionais={int(total)-n}; nenhuma gravação Neon")
