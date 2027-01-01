"""S548: candidato de armazenamento diferencial, fora da persistência do motor.
Cada delta referencia uma única âncora integral imutável; nenhuma cadeia de
deltas, nenhuma eliminação automática. Só a reconstrução exata é admissível.
O ensaio é sintético e não estima economia de uma rodada real.
"""
from dataclasses import dataclass, replace
from pathlib import Path
import hashlib, lzma, subprocess, tempfile, unittest

def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()

@dataclass(frozen=True)
class Anchor:
    identity: str
    raw_sha: str
    raw_len: int
    payload_sha: str
    payload: bytes

@dataclass(frozen=True)
class Delta:
    identity: str
    base_sha: str
    target_sha: str
    target_len: int
    payload_sha: str
    payload: bytes
    window: int

def admissivel(occupied: int, payload: int, reserva: int, cap: int) -> bool:
    return all(isinstance(x,int) and x>=0 for x in (occupied,payload,reserva,cap)) and occupied+payload+reserva<=cap

def ancora(identity: str, raw: bytes, max_raw: int) -> Anchor:
    if not identity or not 0<len(raw)<=max_raw: raise ValueError("identidade ou tamanho inválidos")
    payload=lzma.compress(raw,preset=3)
    return Anchor(identity,sha(raw),len(raw),sha(payload),payload)

def ler_ancora(a: Anchor, identity: str, max_raw: int) -> bytes:
    if a.identity!=identity or not 0<a.raw_len<=max_raw or sha(a.payload)!=a.payload_sha:raise ValueError("âncora inválida")
    dec=lzma.LZMADecompressor()
    raw=dec.decompress(a.payload,max_length=a.raw_len+1)
    if not dec.eof or dec.unused_data or len(raw)!=a.raw_len or sha(raw)!=a.raw_sha:raise ValueError("âncora corrompida")
    return raw

def codificar(identity: str, base: Anchor, target: bytes, max_raw: int) -> Delta:
    if not 0<len(target)<=max_raw:raise ValueError("alvo inválido")
    raw=ler_ancora(base,identity,max_raw)
    window=max(len(raw),len(target)).bit_length()
    if window>29:raise ValueError("janela fora de orçamento do candidato")
    with tempfile.TemporaryDirectory() as d:
        d=Path(d);a=d/"base.bin";b=d/"alvo.bin";p=d/"patch.zst"
        a.write_bytes(raw);b.write_bytes(target)
        subprocess.run(["zstd","-q","-9",f"--long={window}","--patch-from="+str(a),str(b),"-o",str(p)],check=True,capture_output=True)
        payload=p.read_bytes()
    return Delta(identity,base.raw_sha,sha(target),len(target),sha(payload),payload,window)

def reconstruir(identity: str, base: Anchor | None, d: Delta, max_raw: int) -> bytes:
    if base is None:raise ValueError("âncora ausente")
    if d.identity!=identity or base.identity!=identity or d.base_sha!=base.raw_sha or not 0<d.target_len<=max_raw or sha(d.payload)!=d.payload_sha:
        raise ValueError("identidade, base, payload ou tamanho divergem")
    raw=ler_ancora(base,identity,max_raw)
    if max(len(raw),d.target_len).bit_length()!=d.window or d.window>29:raise ValueError("janela inválida")
    with tempfile.TemporaryDirectory() as td:
        td=Path(td);a=td/"base.bin";p=td/"patch.zst"
        a.write_bytes(raw);p.write_bytes(d.payload)
        # Ler no máximo tamanho declarado + 1. Excesso é falha,
        # não se aceita uma descompressão potencialmente ilimitada.
        proc=subprocess.Popen(["zstd","-q","-d","-c",f"--long={d.window}","--patch-from="+str(a),str(p)],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
        try:
            decoded=proc.stdout.read(d.target_len+1)
            if len(decoded)!=d.target_len:raise ValueError("tamanho restaurado divergente")
            if proc.wait(timeout=30)!=0:raise ValueError("decodificação falhou")
        finally:
            if proc.poll() is None:proc.kill();proc.wait()
            proc.stdout.close()
    if sha(decoded)!=d.target_sha:raise ValueError("SHA do alvo diverge")
    return decoded

class Controle(unittest.TestCase):
    def test_random_access_e_corrupcao(self):
        max_raw=4<<20
        b=bytes((i*37+i//19)%256 for i in range(2<<20))
        a=ancora("controle-A",b,max_raw)
        states=[b[:100_000]+bytes([n])*4096+b[104096:]+bytes([n])*17 for n in range(1,5)]
        ds=[codificar("controle-A",a,x,max_raw) for x in states]
        for i in (3,0,2,1):
            self.assertEqual(reconstruir("controle-A",a,ds[i],max_raw),states[i])
        d=ds[0]
        for base,manifesto,identity in [
            (None,d,"controle-A"),(ancora("controle-A",b+b"x",max_raw),d,"controle-A"),
            (replace(a,payload=a.payload[:-1]),d,"controle-A"),
            (a,replace(d,payload=d.payload[:-1]),"controle-A"),
            (a,replace(d,target_sha="0"*64),"controle-A"),
            (a,replace(d,target_len=d.target_len+1),"controle-A"),
            (a,replace(d,window=29),"controle-A"),
            (a,d,"controle-B")
        ]:
            with self.assertRaises(ValueError):reconstruir(identity,base,manifesto,max_raw)
        self.assertEqual(ler_ancora(a,"controle-A",max_raw),b)
        self.assertTrue(admissivel(len(a.payload),sum(len(x.payload) for x in ds),4096,256<<20))
        self.assertFalse(admissivel(256<<20,1,0,256<<20))
        self.assertFalse(admissivel(5,-1,0,256<<20))
        print("S548 PASS: quatro estados restaurados fora de ordem desde uma âncora; oito rejeições de corrupção/identidade e guardas de quota")

if __name__=="__main__":
    unittest.main()
