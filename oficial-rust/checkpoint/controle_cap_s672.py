"""S672: somente PostgreSQL descartável, sem material real.
Manifestos de tamanho declarado permitem testar a fronteira de quota
sem criar centenas de MiB de blobs no runner. S503 testa blocos/auditoria.
"""
import os,pathlib,uuid
import psycopg
D=pathlib.Path(__file__).parent
OLD=256<<20
NEW=512<<20
schema=(D/"schema.sql").read_text()
assert schema.count(str(NEW))==1
with psycopg.connect(os.environ["TEST_DSN"]) as c,c.cursor() as q:
    q.execute(schema.replace(str(NEW),str(OLD)))
    def inserir(rid,size,seq=0,anterior=None):
        q.execute("""INSERT INTO emergence_checkpoint.manifesto
        (rodada,trecho,versao,configuracao,estimulo,anterior,sha256,raw_sha256,bytes_comprimidos,bytes_originais,blocos)
        VALUES(%s,%s,%s,%s,%s,%s,%s,%s,%s,1,%s)""",
           (rid,seq,b'v'*20,b'c'*32,b'e'*32,anterior,b's'*32,b'r'*32,size,(size+4194303)//4194304))
    def recusar(text,f):
        try:
            with c.transaction():f()
        except psycopg.errors.RaiseException as e:
            assert text in str(e),str(e)
        else:raise AssertionError("guarda indevida")
    a=uuid.uuid4();inserir(a,OLD-1)
    recusar("limite operacional",lambda:inserir(uuid.uuid4(),2))
    q.execute("SELECT rodada,bytes_comprimidos,sha256 FROM emergence_checkpoint.manifesto")
    antes=q.fetchall()
    q.execute((D/"migracao_cap_512_s672.sql").read_text())
    q.execute("SELECT rodada,bytes_comprimidos,sha256 FROM emergence_checkpoint.manifesto")
    assert q.fetchall()==antes
    recusar("anterior não auditado",lambda:inserir(a,1,1,b's'*32))
    inserir(uuid.uuid4(),NEW-(OLD-1))
    q.execute("SELECT sum(bytes_comprimidos),count(*) FROM emergence_checkpoint.manifesto")
    assert q.fetchone()==(NEW,2)
    recusar("limite operacional",lambda:inserir(uuid.uuid4(),1))
    q.execute("SELECT sum(bytes_comprimidos),count(*) FROM emergence_checkpoint.manifesto")
    assert q.fetchone()==(NEW,2)
    q.execute("SELECT pg_get_functiondef('emergence_checkpoint.guardar_manifesto()'::regprocedure)")
    assert f">{NEW}" in "".join(q.fetchone()[0].split())
    q.execute("SELECT has_table_privilege('emergence_checkpoint_rw','emergence_checkpoint.auditoria','INSERT'),has_table_privilege('emergence_checkpoint_rw','emergence_checkpoint.bloco','DELETE')")
    assert q.fetchone()==(False,False)
print("S672 migração 256→512 MiB: bytes antigos intactos, igualdade admitida, +1 recusado, cadeia e privilégios preservados (manifestos instrumentais)")
