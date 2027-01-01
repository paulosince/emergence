"""S667: uma restauração auditada, preflight só metadados, sem escrita.
A quota publicada é 5368709120 bytes, verificada fora do job.
O teto aqui é de payload binário 20 MiB; não representa billing.
"""
import json, pathlib, sys, uuid
import persistencia_codec as p
import persistencia_delta_envelope_candidata as d
MAX=20<<20
ALVOS=[
("00000000-0000-0000-0000-000c5dfda426",5339373,2,"89aacbc757279672d78487986ccd6019d9ef874b1cea02d296226355c15a9153","40827334b75692cfa3e96260369316c3ce66b2ef1d41197b81ff50c125111a60"),
("00000000-0000-0000-0000-000c5d2be3ad",12993284,4,"7be6b61ff418c961ecb63db7224e5b86ad7c320479970bee583e400d3dd1bcd0","67ab28b7becf550cad9d2bee12cbb51acfa893cc47025512c013e7e5e324f206"),
]
def main():
    meta,out,base=map(pathlib.Path,sys.argv[1:])
    if out.exists() or base.exists():raise FileExistsError("sem segunda leitura ou sobrescrita")
    dado=json.loads(meta.read_text())
    if str(uuid.UUID(dado["rodada"]))!=ALVOS[0][0] or dado["trecho"]!=0:raise ValueError("identidade")
    total=0
    with p.conn() as c,c.cursor() as q:
        q.execute("SET TRANSACTION READ ONLY")
        for sid,size,n,sha,rawsha in ALVOS:
            q.execute("""SELECT m.bytes_comprimidos,m.blocos,m.sha256,m.raw_sha256,a.aprovada,
                     (SELECT sum(octet_length(b.conteudo)) FROM emergence_checkpoint.bloco b WHERE b.rodada=m.rodada AND b.trecho=m.trecho),
                     (SELECT count(*) FROM emergence_checkpoint.bloco b WHERE b.rodada=m.rodada AND b.trecho=m.trecho)
                     FROM emergence_checkpoint.manifesto m LEFT JOIN emergence_checkpoint.auditoria a USING(rodada,trecho,sha256)
                     WHERE m.rodada=%s AND m.trecho=0""",(uuid.UUID(sid),))
            z=q.fetchone()
            if not z or z[:2]!=(size,n) or bytes(z[2]).hex()!=sha or bytes(z[3]).hex()!=rawsha or z[4] is not True or int(z[5])!=size or z[6]!=n:
                raise ValueError("manifesto/blocos não correspondem ao orçamento auditado")
            total+=size
    if total>MAX:raise ValueError("limite binário")
    print(f"S667 preflight somente metadados: {total} bytes de payload, teto {MAX}")
    d.restore(meta= dado,out=out,base_cache=base)
if __name__=="__main__":main()
