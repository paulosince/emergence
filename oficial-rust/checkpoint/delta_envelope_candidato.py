"""S614: envelope diferencial autocontido para o transporte de snapshots.
Não altera schema, não escreve no banco, não autoriza uma rodada.
A identidade física do alvo e da âncora permanece distinta; o patch
é uma operação de bytes, nunca uma prova de equivalência de motores.
"""
import argparse, hashlib, json, pathlib, struct, subprocess, tempfile, uuid
import persistencia_codec as p
MAGIC=b"V21DIF01"
# base: rodada, trecho, versão, cfg, estímulo, anterior, SHA bruto, tamanho;
# alvo: SHA bruto, tamanho; janela zstd, tamanho payload e SHA payload.
FMT=struct.Struct("<8s16sQ20s32s32s32s32sQ32sQBQ32s")
MAX_RAW=512<<20
CAP=256<<20

def header(base_meta, base, alvo, patch, window):
    rid,seq,vs,cfg,stim,prev=p.identity(base_meta)
    bh,bn=p.hash_file(base);th,tn=p.hash_file(alvo);ph,pn=p.hash_file(patch)
    return FMT.pack(MAGIC,rid.bytes,seq,vs,cfg,stim,prev or bytes(32),bh,bn,th,tn,window,pn,ph)
def parse(blob):
    if len(blob)<FMT.size:raise ValueError("header truncado")
    fields=FMT.unpack(blob[:FMT.size]);magic,rid,seq,vs,cfg,stim,prev,bsha,bn,tsha,tn,window,pn,ph=fields
    if magic!=MAGIC or not 0<bn<=MAX_RAW or not 0<tn<=MAX_RAW or not 0<pn<=CAP or len(blob)!=FMT.size+pn:raise ValueError("limites/envelope inválidos")
    if window!=max(bn,tn).bit_length() or window>29:raise ValueError("janela inválida")
    if (seq==0)!= (prev==bytes(32)):raise ValueError("identidade anterior inválida")
    if hashlib.sha256(blob[FMT.size:]).digest()!=ph:raise ValueError("SHA payload inválido")
    meta=dict(rodada=str(uuid.UUID(bytes=rid)),trecho=seq,versao=vs.hex(),configuracao=cfg.hex(),estimulo=stim.hex())
    if seq:meta["anterior"]=prev.hex()
    return meta,bsha,bn,tsha,tn,window,blob[FMT.size:]
def encode(base_meta,base,target_meta,target,out):
    p.validar_envelope(base,p.identity(base_meta));p.validar_envelope(target,p.identity(target_meta))
    if p.identity(base_meta)[4]!=p.identity(target_meta)[4]:raise ValueError("estímulo distinto")
    if p.identity(base_meta)[:2]==p.identity(target_meta)[:2]:raise ValueError("auto-referência")
    bn=base.stat().st_size;tn=target.stat().st_size;window=max(bn,tn).bit_length()
    if not 0<bn<=MAX_RAW or not 0<tn<=MAX_RAW or window>29:raise ValueError("limite")
    with tempfile.TemporaryDirectory() as td:
        patch=pathlib.Path(td)/"patch"
        subprocess.run(["zstd","-q","-9",f"--long={window}","--patch-from="+str(base),str(target),"-o",str(patch)],check=True)
        out.write_bytes(header(base_meta,base,target,patch,window)+patch.read_bytes())
def decode(blob,expected_base_meta,base,target_meta,out,expected_target_sha,expected_target_len):
    meta,bsha,bn,tsha,tn,window,payload=parse(blob)
    if meta!=json.loads(expected_base_meta.read_text()):raise ValueError("identidade âncora divergente")
    if p.identity(expected_base_meta)[:2]==p.identity(target_meta)[:2] or p.identity(expected_base_meta)[4]!=p.identity(target_meta)[4]:raise ValueError("dependência inválida")
    if p.hash_file(base)!=(bsha,bn) or (tsha,tn)!=(expected_target_sha,expected_target_len):raise ValueError("SHA/tamanho de manifesto divergente")
    p.validar_envelope(base,p.identity(expected_base_meta))
    if out.exists():raise FileExistsError("não sobrescrever")
    with tempfile.TemporaryDirectory(dir=out.parent) as td:
        td=pathlib.Path(td);patch=td/"patch";raw=td/"raw";patch.write_bytes(payload)
        proc=subprocess.Popen(["zstd","-q","-d","-c",f"--long={window}","--patch-from="+str(base),str(patch)],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
        try:
            n=0
            with raw.open("wb") as f:
                while chunk:=proc.stdout.read(p.CHUNK):
                    n+=len(chunk)
                    if n>tn:raise ValueError("expansão excessiva")
                    f.write(chunk)
            if proc.wait(timeout=30)!=0 or n!=tn:raise ValueError("descompressão inválida")
        finally:
            if proc.poll() is None:proc.kill();proc.wait()
            proc.stdout.close()
        if p.hash_file(raw)!=(tsha,tn):raise ValueError("alvo reconstruído divergente")
        p.validar_envelope(raw,p.identity(target_meta))
        import os
        os.link(raw,out)
if __name__=="__main__":
    ap=argparse.ArgumentParser();ap.add_argument("base_meta",type=pathlib.Path);ap.add_argument("base",type=pathlib.Path);ap.add_argument("target_meta",type=pathlib.Path);ap.add_argument("target",type=pathlib.Path);ap.add_argument("directory",type=pathlib.Path)
    a=ap.parse_args();patch=a.directory/"patch.bin";out=a.directory/"restaurado.bin"
    encode(a.base_meta,a.base,a.target_meta,a.target,patch);blob=patch.read_bytes();hs,n=p.hash_file(a.target)
    decode(blob,a.base_meta,a.base,a.target_meta,out,hs,n)
    assert p.hash_file(out)==(hs,n)
    for bad in (blob[:FMT.size-1],blob[:-1],blob[:8]+bytes([blob[8]^1])+blob[9:],blob[:FMT.size-1]+bytes([blob[FMT.size-1]^1])+blob[FMT.size:]):
        try:decode(bad,a.base_meta,a.base,a.target_meta,a.directory/"negativo.bin",hs,n)
        except (ValueError,FileExistsError):pass
        else:raise AssertionError("corrupção indevidamente aceita")
        assert not (a.directory/"negativo.bin").exists()
    print(f"S614 envelope diferencial {len(blob)} bytes, alvo original {n}; SHA {hs.hex()}; reconstrução exata; quatro corrupções rejeitadas. Somente leitura.")
