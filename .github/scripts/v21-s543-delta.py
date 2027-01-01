"""S543: ensaio de delta por base real, sem alteração de persistência.
Apenas logs agregados, arquivos privados transitórios ao runner."""
import hashlib, os, pathlib, subprocess, time
p=pathlib.Path(os.environ["RUNNER_TEMP"])/"s537-blocos"
a=p/"antes.bin"; b=p/"depois.bin"
def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").digest()
ha,hb=sha(a),sha(b)
assert ha!=hb, "os dois estados físicos devem ser distintos"
window=max(a.stat().st_size,b.stat().st_size).bit_length()
assert window<=29, "estado fora do orçamento de janela deste controle"
longopt=f"--long={window}"
for level in ("-3","-9","-15"):
    patch=p/("delta"+level+".zst"); raw=p/("restaurado"+level+".bin")
    start=time.monotonic()
    subprocess.run(["zstd","-q",level,longopt,"--patch-from="+str(a),str(b),"-o",str(patch)],check=True)
    enc=time.monotonic()-start
    start=time.monotonic()
    subprocess.run(["zstd","-q","-d",longopt,"--patch-from="+str(a),str(patch),"-o",str(raw)],check=True)
    dec=time.monotonic()-start
    assert raw.stat().st_size==b.stat().st_size and sha(raw)==hb
    # Comparar também byte a byte sem depender da probabilidade de colisão.
    with raw.open("rb") as x,b.open("rb") as y:
        while True:
            u,v=x.read(1<<20),y.read(1<<20)
            assert u==v
            if not u:break
    print(f"S543 {level}: base={a.stat().st_size}, alvo={b.stat().st_size}, delta={patch.stat().st_size}, codificação={enc:.3f}s, decodificação={dec:.3f}s, bytes integrais idênticos")
    patch.unlink();raw.unlink()
assert sha(a)==ha and sha(b)==hb
print("S543 bases e alvos intactos; delta depende da base, não extrapolar para 3h.")
