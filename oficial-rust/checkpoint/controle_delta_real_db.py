"""S552: controle de dois checkpoints físicos reais em PostgreSQL descartável, não Neon real."""
import hashlib, json, os, pathlib, tempfile, uuid
import psycopg
import persistencia as p
import delta_candidato as d
from dataclasses import replace

dsn=os.environ["TEST_DSN"]
root=pathlib.Path(__file__).parent
with psycopg.connect(dsn) as c,c.cursor() as q:
    q.execute((root/"schema.sql").read_text())
    q.execute((root/"schema_delta_candidato.sql").read_text())
    q.execute("CREATE ROLE runner LOGIN PASSWORD 'somente-teste' IN ROLE emergence_checkpoint_rw")
    q.execute("SELECT has_table_privilege('runner','emergence_checkpoint.auditoria','INSERT'),has_table_privilege('runner','emergence_checkpoint.manifesto','UPDATE'),has_table_privilege('runner','emergence_checkpoint.bloco','DELETE')")
    assert q.fetchone()==(False,False,False)
p.conn=lambda:psycopg.connect(dsn.replace("controle:somente-controle-sintetico@","runner:somente-teste@"),sslmode="disable")
directory=pathlib.Path(os.environ["V21_CHECKPOINT_DIR"])
identity={"rodada":str(uuid.UUID(hex=os.environ["V21_SESSAO_RODADA"])),"trecho":0,"versao":os.environ["GITHUB_SHA"],"configuracao":os.environ["V21_SESSAO_CFG"],"estimulo":os.environ["V21_SESSAO_ESTIMULO"]}
identidade="|".join(identity[k] for k in ("rodada","versao","configuracao","estimulo"))
MAX=512<<20
def aprovado(seq):
    with psycopg.connect(dsn) as c,c.cursor() as q:
        q.execute("SELECT sha256 FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(identity["rodada"],seq))
        h=q.fetchone()[0]
        q.execute("INSERT INTO emergence_checkpoint.auditoria(rodada,trecho,sha256,aprovada,relatorio) VALUES(%s,%s,%s,true,'controle sintético S551')",(identity["rodada"],seq,h))
        return h

def gravar_delta(meta,raw,base,delta,cap=256<<20,base_seq=0):
    rodada,seq,v,c,s,ant=p.identity(meta)
    # O chamador verificou a identidade do envelope e o SHA bruto.
    assert d.sha(raw)==delta.target_sha
    h=bytes.fromhex(delta.payload_sha);size=len(delta.payload);n=(size+p.CHUNK-1)//p.CHUNK
    with p.conn() as cx,cx.cursor() as q:
        q.execute("SELECT pg_advisory_xact_lock(hashtext('emergence_checkpoint_storage'))")
        q.execute("SELECT coalesce(sum(bytes_comprimidos),0) FROM emergence_checkpoint.manifesto")
        if not d.admissivel(int(q.fetchone()[0]),size,0,cap):raise ValueError("capacidade")
        q.execute("""INSERT INTO emergence_checkpoint.manifesto(rodada,trecho,versao,configuracao,estimulo,anterior,sha256,raw_sha256,bytes_comprimidos,bytes_originais,blocos,codec,base_trecho,base_raw_sha,janela_delta)
        VALUES(%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,'zstd-patch-v1',%s,%s,%s)""",(rodada,seq,v,c,s,ant,h,bytes.fromhex(delta.target_sha),size,len(raw),n,base_seq,bytes.fromhex(base.raw_sha),delta.window))
        for idx in range(n):
            block=delta.payload[idx*p.CHUNK:(idx+1)*p.CHUNK]
            q.execute("INSERT INTO emergence_checkpoint.bloco(rodada,trecho,ordinal,conteudo,sha256) VALUES(%s,%s,%s,%s,%s)",(rodada,seq,idx,block,hashlib.sha256(block).digest()))
    return h
def retomar_delta(meta,ancora_meta,out):
    if out.exists():raise FileExistsError("não sobrescrever")
    rodada,seq,v,c,s,ant=p.identity(meta)
    with p.conn() as cx,cx.cursor() as q:
        q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.sha256,m.raw_sha256,m.bytes_comprimidos,m.bytes_originais,m.blocos,m.codec,m.base_trecho,m.base_raw_sha,m.janela_delta,a.aprovada FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256) WHERE m.rodada=%s AND m.trecho=%s""",(rodada,seq))
        row=q.fetchone()
        if not row or row[:4]!=(v,c,s,ant) or row[9]!="zstd-patch-v1" or row[13] is not True:raise ValueError("alvo não auditado/identidade divergente")
        h,rawsha,size,raw_n,n,_,base_seq,base_sha,window,_=row[4:]
        assert p.identity(ancora_meta)[:2]==(rodada,base_seq)
        payload=bytearray()
        for i in range(n):
            q.execute("SELECT conteudo,sha256 FROM emergence_checkpoint.bloco WHERE rodada=%s AND trecho=%s AND ordinal=%s",(rodada,seq,i))
            r=q.fetchone()
            if not r or hashlib.sha256(r[0]).digest()!=r[1]:raise ValueError("bloco inválido")
            payload.extend(r[0])
        if len(payload)!=size or hashlib.sha256(payload).digest()!=h:raise ValueError("payload inválido")
    with tempfile.TemporaryDirectory(dir=out.parent) as td:
        td=pathlib.Path(td);b=td/"base";target=td/"target"
        p.restore(ancora_meta,b)
        raw=b.read_bytes()
        if hashlib.sha256(raw).digest()!=base_sha:raise ValueError("âncora divergente")
        base=d.ancora(identidade,raw,MAX)
        delta=d.Delta(identidade,base_sha.hex(),rawsha.hex(),raw_n,h.hex(),bytes(payload),window)
        target.write_bytes(d.reconstruir(identidade,base,delta,MAX))
        p.validar_envelope(target,p.identity(meta))
        os.link(target,out)

a=directory/"base.json";a.write_text(json.dumps(identity))
rawbase=directory/"agenda.bin";target=directory/"target.bin"
p.validar_envelope(rawbase,p.identity(a));p.save(a,rawbase,256<<20)
h=aprovado(0);assert h.hex()==(directory/"base.sha").read_text()
meta=directory/"target.json";meta.write_text(json.dumps({**identity,"trecho":1,"anterior":h.hex()}))
p.validar_envelope(target,p.identity(meta))
anchor=d.ancora(identidade,rawbase.read_bytes(),MAX);raw=target.read_bytes()
delta=d.codificar(identidade,anchor,raw,MAX)
hd=gravar_delta(meta,raw,anchor,delta)
try:retomar_delta(meta,a,directory/"bloqueado");raise AssertionError("alvo sem auditoria restaurado")
except ValueError:pass
assert aprovado(1)==hd
rest=directory/"rest.bin";retomar_delta(meta,a,rest)
assert rest.read_bytes()==raw
with p.conn() as c,c.cursor() as q:
    q.execute("SELECT count(*),sum(bytes_comprimidos),count(*) FILTER (WHERE codec='zstd-patch-v1') FROM emergence_checkpoint.manifesto")
    n,t,nd=q.fetchone();assert(n,nd)==(2,1)
    print(f"S552 PASS: cadeia real de dois trechos e âncora integral auditada, delta={len(delta.payload)}, total={t}, SHA original={delta.target_sha}")
