"""S615: candidato de transporte diferencial no schema legado.
Não executar contra o banco real antes da prova e autorização aplicável.
Dependência está dentro de payload imutável assinado pelo SHA do manifesto.
Não altera tabelas, cap, permissões, nem autoriza experimento.
"""
import argparse,hashlib,json,pathlib,tempfile
import persistencia_codec as p
import delta_envelope_candidato as d

def verificar_vinculo_alvo(target_id,base_id):
    rid,seq,v,c,s,prev=target_id
    br,bs,bv,bc,best,bprev=base_id
    if seq==0:
        if prev is not None or (rid,seq)==(br,bs):raise ValueError("identidade delta derivada inválida")
    elif (rid,v,c,s)!=(br,bv,bc,best) or not bs<seq or prev is None:
        raise ValueError("âncora da mesma cadeia anterior obrigatória")

def verificar_pai(q,target_id):
    rid,seq,v,c,s,prev=target_id
    if seq:
        q.execute("""SELECT m.sha256,m.versao,m.configuracao,m.estimulo,a.aprovada
             FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
             WHERE m.rodada=%s AND m.trecho=%s""",(rid,seq-1))
        if q.fetchone()!=(prev,v,c,s,True):raise ValueError("pai imediato não auditado ou divergente")

def save(meta,target,base_meta,cap=512<<20,base_cache=None,expected_sha=None):
    rid,seq,v,c,s,prev=p.identity(meta)
    alvo_id=p.identity(meta);base_id=p.identity(base_meta)
    verificar_vinculo_alvo(alvo_id,base_id)
    if not 0<cap<=512<<20:raise ValueError("cap fora do limite")
    with tempfile.TemporaryDirectory() as td:
        td=pathlib.Path(td);base=td/"base";patch=td/"patch";recon=td/"recon"
        if base_cache is None:p.restore(base_meta,base)
        else:
            base=base_cache
            if base.exists():p.validar_base_cache(base_meta,base)
            else:p.restore(base_meta,base)
        # âncora integral auditada, rejeita delta recursivo
        d.encode(base_meta,base,meta,target,patch)
        blob=patch.read_bytes();rawsha,raw_n=p.hash_file(target)
        d.decode(blob,base_meta,base,meta,recon,rawsha,raw_n)
        if p.hash_file(recon)!=(rawsha,raw_n):raise ValueError("prova divergente")
        header,bsha,bn,_,_,_,_=d.parse(blob)
        baseid=p.identity(base_meta);br,bs,bv,bc,best,bprev=baseid
        sha=hashlib.sha256(blob).digest();size=len(blob);n=(size+p.CHUNK-1)//p.CHUNK
        if expected_sha is not None and sha!=expected_sha:raise ValueError("delta diverge da prova anterior; nenhum byte persistido")
        with p.conn() as cx,cx.cursor() as q:
            q.execute("SELECT pg_advisory_xact_lock(hashtext('emergence_checkpoint_storage'))")
            verificar_pai(q,alvo_id)
            q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.raw_sha256,m.bytes_originais,a.aprovada
                         FROM emergence_checkpoint.manifesto m JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
                         WHERE m.rodada=%s AND m.trecho=%s""",(br,bs))
            if q.fetchone()!=(bv,bc,best,bprev,bsha,bn,True):raise ValueError("âncora não auditada/divergente")
            q.execute("SELECT sha256,raw_sha256,versao,configuracao,estimulo,anterior FROM emergence_checkpoint.manifesto WHERE rodada=%s AND trecho=%s",(rid,seq))
            old=q.fetchone()
            if old:
                if old!=(sha,rawsha,v,c,s,prev):raise ValueError("alvo existente divergente")
                return sha
            q.execute("SELECT coalesce(sum(bytes_comprimidos),0) FROM emergence_checkpoint.manifesto")
            if int(q.fetchone()[0])+size>cap:raise ValueError("limite operacional")
            q.execute("""INSERT INTO emergence_checkpoint.manifesto(rodada,trecho,versao,configuracao,estimulo,anterior,sha256,raw_sha256,bytes_comprimidos,bytes_originais,blocos)
               VALUES(%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s)""",(rid,seq,v,c,s,prev,sha,rawsha,size,raw_n,n))
            for i in range(n):
                z=blob[i*p.CHUNK:(i+1)*p.CHUNK]
                q.execute("INSERT INTO emergence_checkpoint.bloco(rodada,trecho,ordinal,conteudo,sha256) VALUES(%s,%s,%s,%s,%s)",(rid,seq,i,z,hashlib.sha256(z).digest()))
        print(f"S615 delta persistido: {size} bytes, {raw_n} originais, SHA {sha.hex()} rawSHA {rawsha.hex()}")
        return sha

def restore(meta,out,base_cache=None):
    rid,seq,v,c,s,prev=p.identity(meta)
    alvo_id=p.identity(meta)
    if out.exists():raise FileExistsError("não sobrescrever")
    with p.conn() as cx,cx.cursor() as q:
        verificar_pai(q,alvo_id)
        q.execute("""SELECT m.versao,m.configuracao,m.estimulo,m.anterior,m.sha256,m.raw_sha256,m.bytes_comprimidos,m.bytes_originais,m.blocos,a.aprovada
                    FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
                    WHERE m.rodada=%s AND m.trecho=%s""",(rid,seq))
        row=q.fetchone()
        if not row or row[:4]!=(v,c,s,prev) or row[-1] is not True:raise ValueError("alvo não auditado/identidade divergente")
        sha,rawsha,size,raw_n,n=row[4:9]
        if not 0<size<=256<<20 or not 0<raw_n<=d.MAX_RAW or n!=(size+p.CHUNK-1)//p.CHUNK:raise ValueError("limite")
        data=bytearray()
        for i in range(n):
            q.execute("SELECT conteudo,sha256 FROM emergence_checkpoint.bloco WHERE rodada=%s AND trecho=%s AND ordinal=%s",(rid,seq,i),binary=True)
            z=q.fetchone()
            if not z or hashlib.sha256(z[0]).digest()!=z[1]:raise ValueError("bloco inválido")
            data.extend(z[0])
            if len(data)>size:raise ValueError("excesso")
        if len(data)!=size or hashlib.sha256(data).digest()!=sha:raise ValueError("SHA comprimido divergente")
    blob=bytes(data)
    bm,*_=d.parse(blob)
    with tempfile.TemporaryDirectory(dir=out.parent) as td:
        td=pathlib.Path(td);bmeta=td/"base.json";base=td/"base"
        bmeta.write_text(json.dumps(bm))
        verificar_vinculo_alvo(alvo_id,p.identity(bmeta))
        if base_cache is None:p.restore(bmeta,base)
        else:
            base=base_cache
            if base.exists():p.validar_base_cache(bmeta,base)
            else:p.restore(bmeta,base)
        d.decode(blob,bmeta,base,meta,out,rawsha,raw_n)
    print(f"S615 delta auditado restaurado: SHA {sha.hex()}")

if __name__=="__main__":
    ap=argparse.ArgumentParser();ap.add_argument("acao",choices=["salvar","retomar"]);ap.add_argument("meta",type=pathlib.Path);ap.add_argument("arquivo",type=pathlib.Path);ap.add_argument("--base-meta",type=pathlib.Path);ap.add_argument("--base-cache",type=pathlib.Path)
    a=ap.parse_args()
    if a.acao=="salvar":
        if a.base_meta is None:raise ValueError("âncora obrigatória")
        save(a.meta,a.arquivo,a.base_meta,base_cache=a.base_cache)
    else:restore(a.meta,a.arquivo,base_cache=a.base_cache)
