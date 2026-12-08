"""Measure V20's real local-detector primitive, not an official formation run."""
import argparse
import gzip
import json
import os
from pathlib import Path
import platform
import resource
import subprocess
import sys
import time
from collections import defaultdict, deque

import numpy as np
from scipy.spatial.distance import cdist

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "simulacao"))
from episodios_ustr import EpisodiosUstr

AX = np.vstack((np.eye(3), -np.eye(3)))
DT = .1   # ms; same observation tick as archived growth control
R = .04   # mm
OFFSET = .06
EXP = 20  # 2 ms in ticks
LIMIAR = .16

NODE = """
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import {resolve} from 'node:path';
const root=process.argv[1], url=x=>pathToFileURL(resolve(root,x)).href;
const a=JSON.parse(readFileSync(new URL(url('mapa-sdom.json'))));
const {ustrIniciais}=await import(url('ustr-iniciais.js'));
for(const pts of ustrIniciais(a)){
 const p=new Float32Array(pts.length);
 for(let i=0;i<pts.length;i+=3){p[i]=pts[i];p[i+1]=pts[i+2];p[i+2]=-pts[i+1];}
 process.stdout.write(Buffer.from(p.buffer));
}
"""

def load(scene):
    coords = np.frombuffer(subprocess.check_output(
        ["node", "--input-type=module", "-e", NODE, str(scene)]), dtype="<f4").reshape(-1,3)
    assert len(coords) == 213_000
    with gzip.open(scene / "crescimento-mozart.json.gz", "rt") as f:
        trace = json.load(f)
    points = np.asarray(trace["releases"], dtype=float)
    assert trace["dt_ms"] == DT and len(points) == 1814
    assert trace["release"]["expiry_ms"] == EXP * DT
    assert trace["release"]["radius_mm"] == R
    return coords, points, round(trace["duration_ms"]/DT)+1

def field(pts, trail, tick):
    if not len(pts) or not trail:
        return np.zeros(len(pts))
    source = np.concatenate([q for _,q,_ in trail])
    mass = np.concatenate([m*np.exp(-(tick-i)/EXP) for i,_,m in trail])
    return np.maximum(1-cdist(pts,source,"sqeuclidean")/R**2,0)**2 @ mass

def snapshots(points):
    by=defaultdict(list)
    for row in points:
        tick=round(row[0]/DT)
        by[tick].append(row[1:])
    return {k:np.asarray(v) for k,v in by.items()}

def stress(points, coords):
    # Placement is deliberately artificial to exercise near-field work.
    # Keep archived deposit times and masses; do not claim these are Upro paths.
    z = points.copy()
    for src,center in zip((z[:,1]<0,z[:,1]>0),(coords[53_250],coords[159_750])):
        q = z[src,1:4]
        z[src,1:4] = center + .03 * (q - q.mean(axis=0))
    return z

def run(coords, steps, bins, sparse):
    start0=time.perf_counter()
    detector = EpisodiosUstr(coords, AX, offset=OFFSET, raio=R,
                              limiar_glut=LIMIAR,limiar_its=.12,raio_contato=.02,campo=field)
    init_s=time.perf_counter()-start0
    tested=set()
    if sparse:
        for t in bins:tested.update(range(t,t+EXP+1))
    seq=sorted(tested) if sparse else range(steps)
    trail=deque()
    sensor_steps=0
    maximum=0
    result=[]
    empty=np.empty((0,3)); cold=np.empty(0,dtype=bool)
    start=time.perf_counter()
    for tick in seq:
        while trail and tick-trail[0][0]>=EXP:
            trail.popleft()
        arr = bins.get(tick)
        if arr is not None:
            trail.append((tick,arr[:,:3],arr[:,3]))
        closed=detector.passo(tick,trail,(),empty,cold)
        n=detector.sensores_ultimo_passo
        sensor_steps+=n;maximum=max(maximum,n)
        result.extend((tick,e.corpo,e.ponta,e.houve_resposta) for e in closed)
    assert not trail and not detector._abertos
    return dict(clock_steps=len(seq),sensor_evaluations=sensor_steps,peak_sensors_per_tick=maximum,
                episodes=len(result),index_s=init_s,elapsed_s=time.perf_counter()-start), sorted(result)

def idle_clock(coords, span):
    # After the archived burst and its expiries, there are no unfinished
    # episodes in this isolated detector. This is NOT a growth-enabled tail.
    detector = EpisodiosUstr(coords, AX, offset=OFFSET, raio=R,
        limiar_glut=LIMIAR,limiar_its=.12,raio_contato=.02,campo=field)
    empty=np.empty((0,3)); cold=np.empty(0,dtype=bool)
    start=time.perf_counter()
    count=0
    for tick in range(span):
        count+=len(detector.passo(tick,(),(),empty,cold))
    fixed=time.perf_counter()-start
    start=time.perf_counter()
    assert not detector._abertos and detector.sensores_ultimo_passo==0
    assert not count and not detector.passo(span,(),(),empty,cold)
    return {"fixed_ticks":span,"fixed_s":fixed,"sparse_checks":1,
            "sparse_s":time.perf_counter()-start,"new_episodes":count,
            "growth_active":False}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--scene",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    args=p.parse_args()
    total0=time.perf_counter()
    coords, points, steps=load(args.scene)
    rows={}
    for label,src in (("archive_original",points),("synthetic_near_field",stress(points,coords))):
        bins=snapshots(src)
        fixed,ev1=run(coords,steps,bins,False)
        sparse,ev2=run(coords,steps,bins,True)
        assert ev1==ev2 and fixed["sensor_evaluations"]==sparse["sensor_evaluations"]
        rows[label]={"fixed":fixed,"sparse":sparse,"identical_results":True}
    assert rows["archive_original"]["fixed"]["episodes"]==0
    assert rows["synthetic_near_field"]["fixed"]["episodes"]>0
    ticks40min=round(40*60*1e3/DT)
    idle=idle_clock(coords,ticks40min)
    out={"scope":"local Ustr glutamate detector, no tracks generated, no formation/acceptance run",
         "runner":{"os":platform.platform(),"logical_cpus":os.cpu_count(),"python":platform.python_version(),
                   "ci":os.environ.get("GITHUB_ACTIONS")=="true"},
         "population":len(coords),"deposits_each":len(points),"recorded_window_ms":(steps-1)*DT,
         "tick_ms":DT,"forty_min_fixed_grid_intervals":ticks40min,
         "elapsed_s":time.perf_counter()-total0,"max_rss_mib":resource.getrusage(resource.RUSAGE_SELF).ru_maxrss/1024,
         "idle_clock_only":idle,"cases":rows}
    args.out.write_text(json.dumps(out,indent=2)+"\n")
    print(json.dumps(out,indent=2),flush=True)
if __name__=="__main__":main()
