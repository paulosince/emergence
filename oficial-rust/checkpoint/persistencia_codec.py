"""Transporte de snapshots, não motor nem autorização de rodada.
Executar exclusivamente no GitHub Actions autorizado. Sem registrar URL/bytes.
Manifesto JSON contém hashes hex e identidade, sem credenciais.
"""
import argparse, gzip, lzma, hashlib, json, os, pathlib, tempfile, uuid, struct
import psycopg
from psycopg import sql

CHUNK = 4 * 1024 * 1024
MAX_RAW = 1024 * 1024 * 1024

def identity(path):
    m = json.loads(path.read_text())
    def hb(k, n):
        x = bytes.fromhex(m[k])
        if len(x) != n or not any(x): raise ValueError("identidade inválida: " + k)
        return x
    seq = int(m["trecho"])
    if seq < 0: raise ValueError("trecho inválido")
    prev = None if seq == 0 else hb("anterior", 32)
    if not seq and m.get("anterior"): raise ValueError("anterior no trecho zero")
    return (uuid.UUID(m["rodada"]), seq, hb("versao",20), hb("configuracao",32), hb("estimulo",32), prev)

def validar_envelope(path, ident):
    """V21SES01: impedir manifesto divergente do conteúdo Rust, mesmo com SHA válido."""
    with path.open("rb") as f: b=f.read(180)
    if len(b)!=180 or b[:8]!=b"V21SES01": raise ValueError("envelope da sessão inválido")
    rodada,seq,versao,cfg,stim,prev=ident
    # magic(8), rodada(16), versao(20), cfg(32), estimulo(32), seq(8), anterior(32), limite(8), cursor(8), tempo(16)
    if (b[8:24],b[24:44],b[44:76],b[76:108],int.from_bytes(b[108:116],"little"),b[116:148]) != (rodada.bytes,versao,cfg,stim,seq,prev or bytes(32)):
        raise ValueError("manifesto não corresponde à sessão Rust")
    if int.from_bytes(b[148:156],"little")!=10800: raise ValueError("limite do trecho divergente")

def conn():
    return psycopg.connect(os.environ["EMERGENCE_CHECKPOINT_DATABASE_URL"], sslmode="require")

def hash_file(p):
    h=hashlib.sha256(); n=0
    with p.open("rb") as f:
        while data := f.read(CHUNK):
            n += len(data); h.update(data)
    return h.digest(),n

def compactar(path, z, codec="gzip"):
    if codec not in ("gzip","xz","xz9"): raise ValueError("codec inválido")
    with path.open("rb") as f,z.open("wb") as out:
        g = gzip.GzipFile(fileobj=out,mode="wb",filename="",mtime=0) if codec=="gzip" else lzma.LZMAFile(out,"wb",format=lzma.FORMAT_XZ,preset=9 if codec=="xz9" else 6,check=lzma.CHECK_CRC64)
        with g:
            while data := f.read(CHUNK): g.write(data)

def expandir(z, raw, raw_n):
    """Formato por assinatura, sempre sob hashes e tamanho do manifesto.
    XZ único, sem bytes finais, memória de dicionário limitada."""
    with z.open("rb") as f:
        magic=f.read(6)
    total=0
    with raw.open("wb") as out:
        def escrever(data):
            nonlocal total
            total+=len(data)
            if total>raw_n: raise ValueError("expansão além do manifesto")
            out.write(data)
        if magic[:2]==b"\x1f\x8b":
            with gzip.open(z,"rb") as f:
                while data:=f.read(CHUNK): escrever(data)
        elif magic==b"\xfd7zXZ\x00":
            dec=lzma.LZMADecompressor(format=lzma.FORMAT_XZ,memlimit=256*1024*1024)
            with z.open("rb") as f:
                while not dec.eof:
                    data=f.read(CHUNK) if dec.needs_input else b""
                    if dec.needs_input and not data: raise ValueError("XZ truncado")
                    escrever(dec.decompress(data,max_length=CHUNK))
                if dec.unused_data or f.read(1): raise ValueError("XZ com dados finais ou concatenação")
        else: raise ValueError("codec de checkpoint não reconhecido")
    if total!=raw_n: raise ValueError("tamanho original divergente")

def save(meta, path, cap, codec='gzip'):
    rodada,seq,versao,cfg,stim,prev=identity(meta)
    validar_envelope(path,(rodada,seq,versao,cfg,stim,prev))
    raw_sha,raw_n=hash_file(path)
    if not 0<raw_n<=MAX_RAW: raise ValueError("limite operacional: snapshot original")
    with tempfile.TemporaryDirectory() as d:
        z=pathlib.Path(d)/"checkpoint.gz"
        compactar(path,z,codec)
        recuperado=pathlib.Path(d)/"prova"
        expandir(z,recuperado,raw_n)
        if hash_file(recuperado)!=(raw_sha,raw_n): raise ValueError("codec divergente antes da persistência")
        sha,size=hash_file(z); chunks=(size+CHUNK-1)//CHUNK
        with conn() as c,c.cursor() as q:
            # Um lock compartilhado por todos os writers do schema evita corrida no orçamento.
            q.execute("SELECT pg_advisory_xact_lock(hashtext('emergence_checkpoint_storage'))")
            q.execute("SELECT sha256, raw_sha256, versao, configuracao, estimulo, anterior FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rodada,seq))
            old=q.fetchone()
            if old:
                if old != (sha,raw_sha,versao,cfg,stim,prev): raise ValueError("trecho já existe com estado diferente")
                print("Checkpoint já persistido com o mesmo hash; sem duplicar."); return
            if seq:
                q.execute("""SELECT m.sha256,m.versao,m.configuracao,m.estimulo,a.aprovada
                    FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
                    WHERE m.rodada=%s AND m.trecho=%s""",(rodada,seq-1))
                if q.fetchone()!=(prev,versao,cfg,stim,True): raise ValueError("anterior não auditado ou identidade divergente")
            q.execute("SELECT coalesce(sum(bytes_comprimidos),0) FROM emergence_checkpoint.manifesto")
            if int(q.fetchone()[0])+size>cap: raise ValueError("limite operacional de armazenamento; nenhum byte persistido")
            q.execute("""INSERT INTO emergence_checkpoint.manifesto(rodada,trecho,versao,configuracao,estimulo,anterior,sha256,raw_sha256,bytes_comprimidos,bytes_originais,blocos)
              VALUES(%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s)""",(rodada,seq,versao,cfg,stim,prev,sha,raw_sha,size,raw_n,chunks))
            with z.open("rb") as f:
                for i in range(chunks):
                    data=f.read(CHUNK)
                    q.execute("INSERT INTO emergence_checkpoint.bloco(rodada,trecho,ordinal,conteudo,sha256) VALUES(%s,%s,%s,%s,%s)",(rodada,seq,i,data,hashlib.sha256(data).digest()))
                if f.read(1): raise ValueError("quantidade de blocos inconsistente")
        print(f"Checkpoint imutável persistido: {size} bytes comprimidos, {raw_n} originais, SHA256 {sha.hex()}. Aguardar auditoria.")

def validar_base_cache(meta, raw):
    """S640: revalidar âncora integral já baixada nesta VM.
    Não confiar em cache por nome; verificar blobs dentro do banco,
    sem enviar seu conteúdo, e hash bruto/identidade do arquivo.
    """
    rodada,seq,v,c,s,prev=identity(meta)
    with conn() as cx,cx.cursor() as q:
        q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.raw_sha256,m.bytes_originais,
            m.sha256,m.bytes_comprimidos,m.blocos,a.aprovada,
            count(b.ordinal),min(b.ordinal),max(b.ordinal),sum(octet_length(b.conteudo)),
            bool_and(sha256(b.conteudo)=b.sha256),sha256(string_agg(b.conteudo,''::bytea ORDER BY b.ordinal)),
            (SELECT substring(z.conteudo FROM 1 FOR 6) FROM emergence_checkpoint.bloco z
               WHERE z.rodada=m.rodada AND z.trecho=m.trecho AND z.ordinal=0)
            FROM emergence_checkpoint.manifesto m JOIN emergence_checkpoint.bloco b USING(rodada,trecho)
            JOIN emergence_checkpoint.auditoria a ON a.rodada=m.rodada AND a.trecho=m.trecho AND a.sha256=m.sha256
            WHERE m.rodada=%s AND m.trecho=%s GROUP BY m.rodada,m.trecho,a.aprovada""",(rodada,seq))
        row=q.fetchone()
    if not row or row[:4]!=(v,c,s,prev) or row[9] is not True:
        raise ValueError("cache base não auditado ou identidade divergente")
    rawsha,raw_n,sha,n,k=row[4:9]
    count,first,last,size,ok,concat,magic=row[10:]
    if not 0<raw_n<=MAX_RAW or not 0<k or (count,first,last,int(size or 0),ok,concat)!=(k,0,k-1,n,True,sha):
        raise ValueError("blocos da base divergentes")
    if not (magic[:2]==b"\x1f\x8b" or magic==b"\xfd7zXZ\x00"):
        raise ValueError("cache não é âncora integral gzip/XZ")
    if hash_file(raw)!=(rawsha,raw_n):raise ValueError("cache bruto divergente")
    validar_envelope(raw,(rodada,seq,v,c,s,prev))

def restore(meta, output):
    rodada,seq,versao,cfg,stim,prev=identity(meta)
    if output.exists(): raise FileExistsError("não sobrescrever checkpoint local")
    with tempfile.TemporaryDirectory(dir=output.parent) as td:
        z=pathlib.Path(td)/"z"; raw=pathlib.Path(td)/"raw"
        with conn() as c,c.cursor() as q:
            q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.sha256,m.raw_sha256,m.bytes_comprimidos,m.bytes_originais,m.blocos,a.aprovada
                FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
                WHERE m.rodada=%s AND m.trecho=%s""",(rodada,seq))
            row=q.fetchone()
            if not row or row[:4]!=(versao,cfg,stim,prev) or row[9] is not True: raise ValueError("checkpoint não auditado ou identidade divergente")
            sha,rawsha,size,raw_n,chunks=row[4:9]
            if not 0<raw_n<=MAX_RAW: raise ValueError("snapshot original fora do limite")
            with z.open("wb") as f:
                for i in range(chunks):
                    q.execute("SELECT conteudo,sha256 FROM emergence_checkpoint.bloco WHERE rodada=%s AND trecho=%s AND ordinal=%s",(rodada,seq,i),binary=True)
                    x=q.fetchone()
                    if not x or hashlib.sha256(x[0]).digest()!=x[1]: raise ValueError("bloco ausente ou inválido")
                    f.write(x[0])
            if hash_file(z)!=(sha,size): raise ValueError("SHA ou tamanho comprimido divergente")
            expandir(z,raw,raw_n)
            if hash_file(raw)!=(rawsha,raw_n): raise ValueError("SHA ou tamanho original divergente")
            validar_envelope(raw,(rodada,seq,versao,cfg,stim,prev))
            os.link(raw,output)  # publicação atômica, sem sobrescrever arquivo existente
        print(f"Checkpoint auditado restaurado: SHA256 {sha.hex()}.")

if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("acao",choices=["salvar","retomar"]);p.add_argument("manifesto",type=pathlib.Path);p.add_argument("arquivo",type=pathlib.Path)
    p.add_argument("--limite-bytes",type=int,default=512*1024*1024)
    p.add_argument("--codec",choices=["gzip","xz","xz9"],default="gzip")
    a=p.parse_args()
    if a.acao=="salvar":
        if not 0<a.limite_bytes<=512*1024*1024: raise ValueError("limite inválido")
        save(a.manifesto,a.arquivo,a.limite_bytes,a.codec)
    else: restore(a.manifesto,a.arquivo)
