"""S537 diagnóstico somente no runner: blocos content-defined, identidade SHA256.
Nenhuma alteração da persistência; nenhuma saída de dados brutos."""
import hashlib, lzma, os, pathlib, time
p=pathlib.Path(os.environ["RUNNER_TEMP"])/"s537-blocos"
cache={}
def measure(name):
    data=(p/f"{name}.bin").read_bytes()
    out=hashlib.sha256()
    extent=0; new=0; reused=0; own=0; blocks=0
    start=time.monotonic()
    for line in (p/f"{name}.ix").read_text().splitlines():
        a,n=map(int,line.split())
        assert a==extent and 0<n<=4*1024*1024 and a+n<=len(data)
        block=data[a:a+n]; key=hashlib.sha256(block).digest()
        if key not in cache:
            cache[key]=lzma.compress(block,preset=3)
            new+=len(cache[key])
        else: reused+=1
        recovered=lzma.decompress(cache[key])
        assert recovered==block
        out.update(recovered)
        own+=len(cache[key]);blocks+=1;extent+=n
    assert extent==len(data) and out.digest()==hashlib.sha256(data).digest()
    print(f"S537 {name}: raw={len(data)}, blocos={blocks}, reutilizados={reused}, bytes individuais={own}, bytes novos={new}, total_unicos={sum(map(len,cache.values()))}, tempo={time.monotonic()-start:.2f}s, reconstrução integral idêntica")
    return len(data),own,new
before=measure("antes");after=measure("depois")
print(f"S537 diferença física observada: dois snapshots, bytes novos segundo={after[2]}, total de payloads únicos={sum(map(len,cache.values()))}; não extrapolar a 3h")
