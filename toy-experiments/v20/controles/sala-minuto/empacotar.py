import gzip,hashlib,json,struct
from pathlib import Path
trace=json.loads(Path("trace.json").read_text())
release=trace.pop("releases")
trace["release_count"]=len(release)
batch=14000
trace["release_parts"]=(len(release)+batch-1)//batch
assert trace["release_parts"]<=16
for i in range(trace["release_parts"]):
    buf=b"".join(struct.pack("<5d",*x) for x in release[i*batch:(i+1)*batch])
    assert [tuple(x) for x in release[i*batch:(i+1)*batch]]==list(struct.iter_unpack("<5d",buf))
    Path(f"sala-minuto-sinais-{i}.bin.gz").write_bytes(gzip.compress(buf,compresslevel=9,mtime=0))
Path("sala-minuto.json.gz").write_bytes(gzip.compress(json.dumps(trace,separators=(",",":"),allow_nan=False).encode(),compresslevel=9,mtime=0))
print({k:trace[k] for k in ("audio_s","ear_deposits","release_count","release_parts","first_target_time","its_detected")}, 'units',len(trace['units']))
