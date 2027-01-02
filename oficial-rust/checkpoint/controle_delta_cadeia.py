"""S615 somente PG descartável em runner GitHub."""
import hashlib,json,os,pathlib,tempfile,uuid
import psycopg
import persistencia_codec as p
import persistencia_delta_envelope_candidata as d
DSN=os.environ["TEST_DSN"]
with psycopg.connect(DSN) as c,c.cursor() as q:
    q.execute(pathlib.Path(__file__).with_name("schema.sql").read_text())
    q.execute("CREATE ROLE runner LOGIN PASSWORD 'somente-teste' IN ROLE emergence_checkpoint_rw")
    q.execute("SELECT has_table_privilege('runner','emergence_checkpoint.auditoria','INSERT'),has_table_privilege('runner','emergence_checkpoint.bloco','DELETE')")
    assert q.fetchone()==(False,False)
p.conn=lambda:psycopg.connect(DSN.replace("controle:somente-controle-sintetico@","runner:somente-teste@"),sslmode="disable")
def aprovar(meta):
    rid,seq,*_=p.identity(meta)
    with psycopg.connect(DSN) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rid,seq))
        sha=q.fetchone()[0]
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,%s,%s,true,'controle S760')",(rid,seq,sha))
def fixture(meta,path,version,body):
    meta.write_text(json.dumps(dict(rodada=str(uuid.uuid4()),trecho=0,versao=version*20,configuracao="cd"*32,estimulo="ef"*32)))
    a,b,c,e,f,g=p.identity(meta);path.write_bytes(b"V21SES01"+a.bytes+c+e+f+b.to_bytes(8,"little")+(g or bytes(32))+(10800).to_bytes(8,"little")+(512).to_bytes(8,"little")+(123).to_bytes(16,"little")+body)
def recusa(f):
    try:f()
    except (ValueError,FileExistsError):return
    raise AssertionError("ação indevidamente aceita")
def escrever(meta,path,data,rodada,seq,prev=None,versao="ab"):
    m=dict(rodada=str(rodada),trecho=seq,versao=versao*20,configuracao="cd"*32,estimulo="ef"*32)
    if seq:m["anterior"]=prev.hex()
    meta.write_text(json.dumps(m))
    a,b,c,e,f,g=p.identity(meta)
    path.write_bytes(b"V21SES01"+a.bytes+c+e+f+b.to_bytes(8,"little")+(g or bytes(32))+(10800).to_bytes(8,"little")+(512).to_bytes(8,"little")+(123).to_bytes(16,"little")+data)
def consultar_sha(meta):
    rid,seq,*_=p.identity(meta)
    with psycopg.connect(DSN) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rid,seq));return q.fetchone()[0]
with tempfile.TemporaryDirectory() as td:
    t=pathlib.Path(td);rodada=uuid.uuid4();body=bytes(range(256))*32768
    bm=t/"b.json";base=t/"base.bin";escrever(bm,base,body,rodada,0)
    p.save(bm,base,256<<20,"xz");h0=consultar_sha(bm)
    m1=t/"m1.json";a1=t/"a1.bin";escrever(m1,a1,body+b"m1",rodada,1,h0)
    recusa(lambda:d.save(m1,a1,bm,256<<20))
    aprovar(bm)
    bad=t/"bad.json";bad_a=t/"bad.bin";escrever(bad,bad_a,body,rodada,1,b"X"*32)
    recusa(lambda:d.save(bad,bad_a,bm,256<<20))
    recusa(lambda:d.save(m1,a1,bm,1))
    h1=d.save(m1,a1,bm,256<<20);assert d.save(m1,a1,bm,256<<20)==h1
    recusa(lambda:d.restore(m1,t/"antes"))
    m2=t/"m2.json";a2=t/"a2.bin";escrever(m2,a2,body+b"m2",rodada,2,h1)
    recusa(lambda:d.save(m2,a2,bm,256<<20))
    aprovar(m1)
    recusa(lambda:d.save(m2,a2,m1,256<<20)) # delta não é base integral
    h2=d.save(m2,a2,bm,256<<20);aprovar(m2)
    d.restore(m2,t/"r2");d.restore(m1,t/"r1")
    assert p.hash_file(t/"r2")==p.hash_file(a2) and p.hash_file(t/"r1")==p.hash_file(a1)
    recusa(lambda:p.restore(m2,t/"legado"))
    other=t/"other.json";other_a=t/"other.bin";escrever(other,other_a,body,uuid.uuid4(),1,h0)
    recusa(lambda:d.save(other,other_a,bm,256<<20))
    with psycopg.connect(DSN) as c,c.cursor() as q:
        q.execute("SELECT count(*),sum(bytes_comprimidos) FROM emergence_checkpoint.manifesto")
        n,size=q.fetchone();assert n==3 and size<256<<20
print("S760 PASS dois deltas mesma cadeia, pai imediato auditado, âncora integral única, quota, identidade e restauração inversa")
