"""Exporta somente as 12 origens do piloto, com tempo nativo em ms."""
import gzip,json,sys,struct
from pathlib import Path

src=json.loads(Path(sys.argv[1]).read_text())
expected="44ffb7671784ac6286ac0dddbece3e49594565dd4f379c1765bae1c78541f7a6"
assert src["room_audio_sha"]==expected
totals=[len(x) for x in src["events_by_ear"]]
assert totals==[65662,65595]
by={}
for side,rows in enumerate(src["events_by_ear"]):
    for b,p,t,m in rows:
        v=by.setdefault(f"{side}:{b}:{p}",[])
        assert not v or t>=v[-2]
        v.extend((t,m))
assert len(by)==12
header=json.dumps(dict(room_audio_sha=expected,velocity_mm_ms=.3,
    origins=[(key,len(v)//2) for key,v in by.items()]),separators=(",",":"),allow_nan=False).encode()
raw=struct.pack("<I",len(header))+header+b"".join(
    struct.pack("<df",v[i],v[i+1]) for v in by.values() for i in range(0,len(v),2))
Path(sys.argv[2]).write_bytes(gzip.compress(raw,mtime=0))
