#!/usr/bin/env python3
"""Compara a nova auditoria com os dois registros históricos independentes."""
import gzip,json,struct,sys
from pathlib import Path
import numpy as np
path,old,pulses=map(Path,sys.argv[1:4])
data=json.loads(gzip.decompress(path.read_bytes()))
green=json.loads(gzip.decompress(old.read_bytes()))
assert data["somente_auditoria"] is True
assert data["room_audio_sha"]==green["room_audio_sha"]
assert data["audit"]==green["audit"]
assert data["mic_sha256"]==green["mic_sha256"]
assert data["borda_sha256"]==green["borda_sha256"]
lookup=[{(b,k):(t,m,c) for b,k,t,m,c in rows} for rows in data["origens"]]
raw=gzip.decompress(pulses.read_bytes())
length,=struct.unpack_from("<I",raw)
meta=json.loads(raw[4:4+length])
assert meta["room_audio_sha"]==data["room_audio_sha"]
o=length+4
for key,n in meta["origins"]:
    side,b,k=map(int,key.split(":"))
    t,m,c=lookup[side][b,k]
    assert c==n
    prev,mag=struct.unpack_from("<df",raw,o)
    assert t*1e3==prev and m==mag,(key,t,m,prev,mag)
    o+=12*n
assert o==len(raw)
report=[]
for i,rows in enumerate(data["origens"]):
    t=np.array([r[2] for r in rows])
    bands={}
    for b,k,*_ in rows:
        bands[b]=bands.get(b,0)+1
    report.append({"orelha":data["orelha"][i],"posicoes":len(rows),"faixas":len(bands),"maximo_na_faixa":max(bands.values()),
                   "primeira_s":float(t.min()),"mediana_s":float(np.median(t)),"ultima_s":float(t.max()),
                   "ate_100_ms":int(np.sum(t<=.1)),"ate_1_s":int(np.sum(t<=1))})
print(json.dumps(report,indent=2,ensure_ascii=False))
