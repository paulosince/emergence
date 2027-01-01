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
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,%s,%s,true,'controle S615')",(rid,seq,sha))
def fixture(meta,path,version,body):
    meta.write_text(json.dumps(dict(rodada=str(uuid.uuid4()),trecho=0,versao=version*20,configuracao="cd"*32,estimulo="ef"*32)))
    a,b,c,e,f,g=p.identity(meta);path.write_bytes(b"V21SES01"+a.bytes+c+e+f+b.to_bytes(8,"little")+(g or bytes(32))+(10800).to_bytes(8,"little")+(512).to_bytes(8,"little")+(123).to_bytes(16,"little")+body)
def recusa(f):
    try:f()
    except (ValueError,FileExistsError):return
    raise AssertionError("ação indevidamente aceita")
with tempfile.TemporaryDirectory() as td:
    t=pathlib.Path(td);base=t/"base";bm=t/"base.json";target=t/"target";tm=t/"target.json"
    body=bytes(range(256))*32768;fixture(bm,base,"ab",body);fixture(tm,target,"ac",body[:400000]+b"x"*2000+body[402000:])
    p.save(bm,base,256<<20,"xz")
    recusa(lambda:d.save(tm,target,bm)) # base não auditada
    aprovar(bm)
    recusa(lambda:d.save(tm,target,bm,1))
    h=d.save(tm,target,bm);assert d.save(tm,target,bm)==h
    recusa(lambda:d.restore(tm,t/"r"))
    aprovar(tm)
    d.restore(tm,t/"r");assert p.hash_file(t/"r")==p.hash_file(target)
    recusa(lambda:p.restore(tm,t/"legado")) # codec antigo é fail-closed
    p.restore(bm,t/"b2");assert p.hash_file(t/"b2")==p.hash_file(base)
    recusa(lambda:d.save(bm,base,bm)) # auto referência
    # Recursão em âncora delta deve ser recusada, sem gravação.
    t2=t/"t2";m2=t/"m2";fixture(m2,t2,"ad",body+b"extra")
    recusa(lambda:d.save(m2,t2,tm))
    # S640: medir formato no protocolo PostgreSQL, não estimar
    # egress de toda conexão (TLS/metadados não estão incluídos).
    with p.conn() as c,c.cursor() as q:
        rid,seq,*_=p.identity(bm)
        q.execute("SET bytea_output='hex'")
        query="SELECT conteudo FROM emergence_checkpoint.bloco WHERE rodada=%s AND trecho=%s AND ordinal=0"
        q.execute(query,(rid,seq),binary=False)
        wire_text=q.pgresult.get_value(0,0);text_bytes=q.fetchone()[0]
        q.execute(query,(rid,seq),binary=True)
        wire_bin=q.pgresult.get_value(0,0);bin_bytes=q.fetchone()[0]
        assert text_bytes==bin_bytes and wire_bin==bin_bytes
        assert len(wire_text)==2*len(wire_bin)+2
        print(f"S640 payload bytea texto={len(wire_text)}, binário={len(wire_bin)}; dados equivalentes")
    cache=t/"base-cache"
    d.restore(tm,t/"cache1",base_cache=cache);assert p.hash_file(cache)==p.hash_file(base)
    original=p.restore
    def sem_redownload(*args,**kwargs):raise AssertionError("S640 redownload da base")
    p.restore=sem_redownload
    d.restore(tm,t/"cache2",base_cache=cache);assert p.hash_file(t/"cache2")==p.hash_file(target)
    assert d.save(tm,target,bm,base_cache=cache)==h
    corrupt=t/"cache-invalido";corrupt.write_bytes(cache.read_bytes()+b"x")
    recusa(lambda:d.restore(tm,t/"corrupt-out",base_cache=corrupt))
    recusa(lambda:p.validar_base_cache(tm,target)) # cache delta nunca é âncora integral
    p.restore=original
    print("S640 cache revalidado no banco (hash dos blocos/manifesto), duas operações sem novo download e recusas corretas")
    with psycopg.connect(DSN) as c,c.cursor() as q:
        q.execute("SELECT count(*),sum(bytes_comprimidos) FROM emergence_checkpoint.manifesto")
        n,size=q.fetchone();assert n==2 and size<256<<20
print("S640 PASS schema legado intacto, âncora XZ e delta imutável auditados, quota e seis recusas; restauração exata")
