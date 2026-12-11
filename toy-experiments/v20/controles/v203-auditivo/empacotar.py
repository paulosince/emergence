import gzip,json,struct,sys
from pathlib import Path
def save(path,b):path.write_bytes(gzip.compress(b,compresslevel=9,mtime=0))
def js(obj):return json.dumps(obj,separators=(",",":"),allow_nan=False).encode()
a,b=(json.loads(Path(fn).read_text()) for fn in sys.argv[1:3])
out=Path(sys.argv[3])
n=a["end_audio_deposits"]
all_a,all_b=(x.pop("releases") for x in (a,b))
assert n==b["end_audio_deposits"] and all_a[:n]==all_b[:n]
common=all_a[:n]; chunk=16000; parts=(len(common)+chunk-1)//chunk
for i in range(parts):
    rows=common[i*chunk:(i+1)*chunk]
    buf=b"".join(struct.pack("<5d",*x) for x in rows)
    assert list(struct.iter_unpack("<5d",buf))==list(map(tuple,rows))
    save(out/f"v203r1-sinais-{i}.bin.gz",buf)
for obj,rows in zip((a,b),(all_a,all_b)):
    obj["releases"]=rows[n:]
    obj["fixture"]="v203-auditivo"
    obj["soma_radius_mm"]=.032
    obj["its"]={**obj["release"],"radius_mm":.06}
save(out/"v203r1-auditivo.json.gz",js(dict(
    schema="emergence.v20.3.v1", release_parts=parts, release_count=n,
    cases={"auditivo-com-guia":a,"auditivo-sem-guia":b})))
