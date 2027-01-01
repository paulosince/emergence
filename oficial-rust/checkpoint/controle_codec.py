"""Controle exclusivamente sintético em PostgreSQL de serviço GitHub Actions."""
import hashlib, json, os, pathlib, tempfile, uuid
import psycopg
import persistencia_codec as p

dsn=os.environ["TEST_DSN"]
with psycopg.connect(dsn) as c,c.cursor() as q:
    q.execute(pathlib.Path(__file__).with_name("schema.sql").read_text())
    q.execute("CREATE ROLE runner LOGIN PASSWORD 'somente-teste' IN ROLE emergence_checkpoint_rw")
    q.execute("SELECT has_table_privilege('runner','emergence_checkpoint.auditoria','INSERT'),has_table_privilege('runner','emergence_checkpoint.bloco','DELETE')")
    assert q.fetchone()==(False,False)

# Conexão local ao serviço descartável; produção exige TLS.
p.conn=lambda:psycopg.connect(dsn.replace("controle:somente-controle-sintetico@","runner:somente-teste@"),sslmode="disable")
with tempfile.TemporaryDirectory() as td:
    d=pathlib.Path(td);src=d/"s";meta=d/"m.json";out=d/"r"
    identity={"rodada":str(uuid.uuid4()),"trecho":0,"versao":"ab"*20,"configuracao":"cd"*32,"estimulo":"ef"*32}
    def fixture():
        a,b,c,e,f,g=p.identity(meta)
        header=b"V21SES01"+a.bytes+c+e+f+b.to_bytes(8,"little")+(g or bytes(32))+(10800).to_bytes(8,"little")+(512).to_bytes(8,"little")+(123).to_bytes(16,"little")
        src.write_bytes(header+bytes(range(256))*32768)
    meta.write_text(json.dumps(identity));fixture()
    try:p.save(meta,src,1);raise AssertionError("orçamento não bloqueou")
    except ValueError as e:assert "limite" in str(e)
    p.save(meta,src,1024*1024);p.save(meta,src,1024*1024)
    try:p.restore(meta,out);raise AssertionError("restaurou sem auditoria")
    except ValueError as e:assert "auditado" in str(e)
    with psycopg.connect(dsn) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=0",(identity["rodada"],));sha=q.fetchone()[0]
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,0,%s,true,'controle sintético')",(identity["rodada"],sha))
    p.restore(meta,out);assert out.read_bytes()==src.read_bytes()
    identity["trecho"]=1;identity["anterior"]=sha.hex();meta.write_text(json.dumps(identity))
    try:p.save(meta,src,1024*1024);raise AssertionError("manifesto divergente aceito")
    except ValueError as e:assert "manifesto" in str(e)
    fixture();p.save(meta,src,1024*1024,'xz');p.save(meta,src,1024*1024,'xz')
    try:p.restore(meta,d/"r2");raise AssertionError("restaurou próximo trecho sem auditoria")
    except ValueError as e:assert "auditado" in str(e)
    with psycopg.connect(dsn) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=1",(identity["rodada"],));sha=q.fetchone()[0]
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,1,%s,true,'controle sintético xz')",(identity["rodada"],sha))
    p.restore(meta,d/"r2");assert (d/"r2").read_bytes()==src.read_bytes()
    z=d/"z";p.compactar(src,z,"xz");raw=d/"raw";p.expandir(z,raw,src.stat().st_size);assert raw.read_bytes()==src.read_bytes()
    for zz in [z.read_bytes()[:-1],z.read_bytes()+b"extra",z.read_bytes()+z.read_bytes()]:
        bad=d/"bad";bad.write_bytes(zz)
        try:p.expandir(bad,raw,src.stat().st_size);raise AssertionError("XZ inválido aceito")
        except (ValueError,EOFError,p.lzma.LZMAError):pass
    try:p.expandir(z,raw,src.stat().st_size-1);raise AssertionError("tamanho inválido aceito")
    except ValueError:pass
print("S586 PASS gzip legado e XZ imutável, cadeia, auditoria, rejeições e restauração")
