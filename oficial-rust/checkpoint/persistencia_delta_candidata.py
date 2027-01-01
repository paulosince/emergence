"""Candidato S560: transporte privado diferencial, ainda NÃO aplicado à base principal.
Usa exclusivamente URL restrita em secret separado do clone, sem registro de URL ou bytes.
A aprovação independente do owner ocorre fora dos processos runner.
"""
import hashlib, json, os, pathlib, tempfile, argparse
import persistencia as p
import delta_candidato as d

MAX=512<<20

def identidade_de(meta):
    m=json.loads(meta.read_text())
    p.identity(meta)
    return "|".join(m[k] for k in ("rodada","versao","configuracao","estimulo"))

def verificar_clone():
    with p.conn() as c,c.cursor() as q:
        q.execute("""SELECT current_user, EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema='emergence_checkpoint' AND table_name='manifesto' AND column_name='codec'),
           has_table_privilege(current_user,'emergence_checkpoint.auditoria','INSERT'),
           has_table_privilege(current_user,'emergence_checkpoint.manifesto','UPDATE'),
           has_table_privilege(current_user,'emergence_checkpoint.bloco','DELETE')""")
        if q.fetchone()!=('checkpoint_runner',True,False,False,False):
            raise ValueError('conexão candidata não tem schema e privilégios restritos esperados')

def gravar_delta(meta,raw,base,delta,cap=256<<20,base_seq=0):
    rodada,seq,v,c,s,ant=p.identity(meta)
    # O chamador verificou a identidade do envelope e o SHA bruto.
    if d.sha(raw)!=delta.target_sha or len(raw)!=delta.target_len or d.sha(delta.payload)!=delta.payload_sha or base.raw_sha!=delta.base_sha:raise ValueError('delta inválido')
    h=bytes.fromhex(delta.payload_sha);size=len(delta.payload);n=(size+p.CHUNK-1)//p.CHUNK
    with p.conn() as cx,cx.cursor() as q:
        q.execute("SELECT pg_advisory_xact_lock(hashtext('emergence_checkpoint_storage'))")
        q.execute("""SELECT codec,raw_sha256,versao,configuracao,estimulo,a.aprovada FROM emergence_checkpoint.manifesto m JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256) WHERE m.rodada=%s AND m.trecho=%s""",(rodada,base_seq))
        if q.fetchone()!=('gzip',bytes.fromhex(base.raw_sha),v,c,s,True):raise ValueError('âncora auditada divergente')
        q.execute("SELECT sha256,raw_sha256,versao,configuracao,estimulo,anterior,codec,base_trecho,base_raw_sha,janela_delta FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rodada,seq))
        old=q.fetchone()
        if old:
            if old!=(h,bytes.fromhex(delta.target_sha),v,c,s,ant,'zstd-patch-v1',base_seq,bytes.fromhex(base.raw_sha),delta.window):raise ValueError('delta já existe divergente')
            return h
        q.execute("SELECT coalesce(sum(bytes_comprimidos),0) FROM emergence_checkpoint.manifesto")
        if not d.admissivel(int(q.fetchone()[0]),size,0,cap):raise ValueError("capacidade")
        q.execute("""INSERT INTO emergence_checkpoint.manifesto(rodada,trecho,versao,configuracao,estimulo,anterior,sha256,raw_sha256,bytes_comprimidos,bytes_originais,blocos,codec,base_trecho,base_raw_sha,janela_delta)
        VALUES(%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,'zstd-patch-v1',%s,%s,%s)""",(rodada,seq,v,c,s,ant,h,bytes.fromhex(delta.target_sha),size,len(raw),n,base_seq,bytes.fromhex(base.raw_sha),delta.window))
        for idx in range(n):
            block=delta.payload[idx*p.CHUNK:(idx+1)*p.CHUNK]
            q.execute("INSERT INTO emergence_checkpoint.bloco(rodada,trecho,ordinal,conteudo,sha256) VALUES(%s,%s,%s,%s,%s)",(rodada,seq,idx,block,hashlib.sha256(block).digest()))
    return h
def retomar_delta(meta,ancora_meta,out):
    identidade=identidade_de(meta)
    if out.exists():raise FileExistsError("não sobrescrever")
    rodada,seq,v,c,s,ant=p.identity(meta)
    with p.conn() as cx,cx.cursor() as q:
        q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.sha256,m.raw_sha256,m.bytes_comprimidos,m.bytes_originais,m.blocos,m.codec,m.base_trecho,m.base_raw_sha,m.janela_delta,a.aprovada FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256) WHERE m.rodada=%s AND m.trecho=%s""",(rodada,seq))
        row=q.fetchone()
        if not row or row[:4]!=(v,c,s,ant) or row[9]!="zstd-patch-v1" or row[13] is not True:raise ValueError("alvo não auditado/identidade divergente")
        h,rawsha,size,raw_n,n,_,base_seq,base_sha,window,_=row[4:]
        if p.identity(ancora_meta)[:2]!=(rodada,base_seq) or identidade_de(ancora_meta)!=identidade:raise ValueError('identidade da âncora divergente')
        if not 0<raw_n<=MAX or not 0<size<=256<<20 or n!=(size+p.CHUNK-1)//p.CHUNK or not 10<=window<=29:raise ValueError('limites de restauração inválidos')
        payload=bytearray()
        for i in range(n):
            q.execute("SELECT conteudo,sha256 FROM emergence_checkpoint.bloco WHERE rodada=%s AND trecho=%s AND ordinal=%s",(rodada,seq,i))
            r=q.fetchone()
            if not r or hashlib.sha256(r[0]).digest()!=r[1]:raise ValueError("bloco inválido")
            payload.extend(r[0])
            if len(payload)>size:raise ValueError('payload excede manifesto')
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

def salvar_delta(meta,target,ancora_meta,anchor_path):
    if identidade_de(meta)!=identidade_de(ancora_meta):raise ValueError('identidades distintas')
    targetid=p.identity(meta);baseid=p.identity(ancora_meta)
    p.validar_envelope(target,targetid);p.validar_envelope(anchor_path,baseid)
    if not 0<target.stat().st_size<=MAX or not 0<anchor_path.stat().st_size<=MAX:raise ValueError('tamanho excede candidato')
    ident=identidade_de(meta)
    base=d.ancora(ident,anchor_path.read_bytes(),MAX);raw=target.read_bytes()
    delta=d.codificar(ident,base,raw,MAX)
    # Verificar reconstrução ANTES de persistir e preservar SHA do alvo.
    if d.reconstruir(ident,base,delta,MAX)!=raw:raise ValueError('reconstrução local diverge')
    h=gravar_delta(meta,raw,base,delta,base_seq=baseid[1])
    print(f"S560 delta persistido: {len(delta.payload)} bytes; {len(raw)} originais; SHA comprimido {h.hex()}; SHA original {delta.target_sha}")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("acao",choices=["salvar","retomar"])
    parser.add_argument("meta",type=pathlib.Path);parser.add_argument("arquivo",type=pathlib.Path)
    parser.add_argument("ancora_meta",type=pathlib.Path);parser.add_argument("--ancora-arquivo",type=pathlib.Path)
    args=parser.parse_args();verificar_clone()
    if args.acao=="salvar":
        if args.ancora_arquivo is None:raise ValueError("âncora local obrigatória")
        salvar_delta(args.meta,args.arquivo,args.ancora_meta,args.ancora_arquivo)
    else:retomar_delta(args.meta,args.ancora_meta,args.arquivo)
