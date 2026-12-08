"""Add passive trace export; assert exact parity with the hosted benchmark counts."""
from pathlib import Path
import argparse
import gzip
import json
from collections import deque
import numpy as np
import piloto_vm as b
parser=argparse.ArgumentParser()
parser.add_argument("--scene",type=Path,required=True)
parser.add_argument("--out",type=Path,required=True)
args=parser.parse_args()
c, pts, steps = b.load(args.scene)
quiet=np.empty((0,3)); cold=np.empty(0,dtype=bool)
fixture=b.stress(pts,c)
cases={}
for name,data in [("sintetico",fixture),("original",pts)]:
    bins=b.snapshots(data); trail=deque(); started={}; detected=[]; positions=[]; position_index={}
    detector=b.EpisodiosUstr(c,b.AX,offset=b.OFFSET,raio=b.R,limiar_glut=b.LIMIAR,limiar_its=.12,raio_contato=.02,campo=b.field)
    total=0
    for t in range(steps):
        while trail and t-trail[0][0]>=b.EXP:trail.popleft()
        if t in bins:trail.append((t,bins[t][:,:3],bins[t][:,3]))
        changes=detector.passo(t,trail,(),quiet,cold);total+=detector.sensores_ultimo_passo
        for e in changes:
            key=e.corpo,e.ponta
            if key not in position_index:
                position_index[key]=len(positions);positions.append((c[e.corpo]+b.OFFSET*b.AX[e.ponta]).tolist())
            detected.append([started.pop(key),t,position_index[key]])
        for key in detector._abertos:
            if key not in started:started[key]=t
    assert not started and not trail
    assert (len(detected),total)==((6833,4098408) if name=="sintetico" else (0,0))
    center=(c[53250].astype(float).tolist() if name=="sintetico" else pts[pts[:,1]<0,1:4].mean(axis=0).tolist())
    cases[name]=dict(schema='emergence.crescimento.v1', duration_ms=round((steps-1)*b.DT,7),
            pilotSensor=True,paths=[],units=[],releases=data.tolist(),
            release=dict(radius_mm=b.R,expiry_ms=b.EXP*b.DT,decay_ms=b.EXP*b.DT),
            focus_mm=center,positions=positions, intervals=detected,tick_ms=b.DT)
    print(name,len(detected),len(positions),total,flush=True)
out=dict(schema="emergence.piloto-vm.v1",run=48097689561, cases=cases)
args.out.write_bytes(gzip.compress(json.dumps(out,separators=(',',':'),allow_nan=False).encode(),mtime=0))
