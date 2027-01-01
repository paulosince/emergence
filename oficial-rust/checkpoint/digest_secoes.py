"""S575: hashes e comprimentos de seções, sem retornar payload.
Codec do checkpoint legado V21SES01/V21MOT09. Somente diagnóstico em runner.
"""
import hashlib,json,pathlib,sys
class Reader:
    def __init__(self,raw):self.raw=memoryview(raw);self.i=0
    def take(self,n):
        if n<0 or self.i+n>len(self.raw):raise ValueError("seção truncada")
        r=self.raw[self.i:self.i+n];self.i+=n;return r
    def num(self):return int.from_bytes(self.take(8),"little")
    def blob(self):return self.take(self.num())
    def opt(self,fn):
        f=int.from_bytes(self.take(1),"little")
        if f==0:return None
        if f==1:return fn()
        raise ValueError("flag inválido")
def digest(data):return None if data is None else {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
def secoes(path):
    r=Reader(path.read_bytes());header=r.take(180)
    if header[:8]!=b"V21SES01":raise ValueError("versão sessão")
    tr=r.blob();motor=r.blob()
    if r.i!=len(r.raw):raise ValueError("excesso sessão")
    s=Reader(motor);hdr=s.take(70)
    if hdr[:8]!=b"V21MOT09":raise ValueError("versão motor")
    cursor=s.opt(s.num)
    out={"sessao_header":digest(header),"coclea":digest(tr),"motor_header":digest(hdr),"motor":digest(motor),"cursor":cursor}
    for k in ["agenda","ustrs","uints"]:out[k]=digest(s.blob())
    for k in ["cpro","regional"]:out[k]=digest(s.opt(s.blob))
    out["regional_agendada"]=digest(s.opt(lambda:s.take(16)))
    out["sinais"]=digest(s.blob())
    out["onda"]=digest(s.opt(s.blob))
    out["gate"]=digest(s.blob());out["brotos"]=digest(s.blob())
    out["historicos"]=digest(s.raw[s.i:])
    out["integral"]=digest(r.raw)
    return out
if __name__=="__main__":
    src,dst=map(pathlib.Path,sys.argv[1:])
    dst.write_text(json.dumps(secoes(src),indent=2,sort_keys=True)+"\n")
