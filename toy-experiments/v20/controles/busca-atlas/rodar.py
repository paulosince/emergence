"""3D atlas stress test of exploratory distance, not official V20."""
from collections import deque,Counter
from concurrent.futures import ProcessPoolExecutor
import base64,hashlib,json,sys
from pathlib import Path
import numpy as np
from scipy.spatial import cKDTree
from scipy.spatial.distance import cdist

sim,geom,entry,atlasfile,out=map(Path,sys.argv[1:])
sys.path.insert(0,str(sim.resolve()))
from controle_coclear_v20 import Provisorio,AX
from episodios_ustr import EpisodiosUstr

c=Provisorio()
g=json.loads(geom.read_text());src=json.loads(entry.read_text()); atlas=json.loads(atlasfile.read_text())
assert hashlib.sha256(entry.read_bytes()).hexdigest()=="ed5f19739f1b284ed951125c3ba0ccf28b24cdf504c026ab07645a38984bd965"
assert hashlib.sha256(atlasfile.read_bytes()).hexdigest()==g["atlas_sha256"]=="ef1f123c28bc45263e0538ab96b9e9823efd3ca0639bb2f55ae4c8f06830b5e7"
bodies=np.vstack([np.frombuffer(base64.b64decode(p),"<f4").reshape(-1,3) for p in g["ustr"]])
assert len(bodies)==213000
bodytree=cKDTree(bodies)
cores=np.array([[x,z,-y] for x,y,z in atlas["nuclei_mm"]])
axes=np.asarray(g["nucleus_axes"])[[0,2,1]]
approach=.00625/60000
local=.0008/60000
pause_grace_ms=25000 # pending, not exercised by the <1 s measuring window
replay_at=50*60*1000
events={}
for b,p,t,m in src["events"]:events.setdefault((int(b),int(p)),[]).append((t,m))
root={}
for side,origins in enumerate(g["positions"]):
    for o in origins:
        trail=np.asarray([o["origin"],*o["guide"]])
        end=trail[-1]
        e=np.array([1-2*side,0,0])
        y,z=((end-cores[side])/axes)[1:]
        edge=end.copy()
        edge[0]=cores[side,0]-e[0]*axes[0]*np.sqrt(1-y*y-z*z)
        l0=float(np.linalg.norm(np.diff(trail,axis=0),axis=1).sum())
        travel=float(np.linalg.norm(edge-end))
        ident=(side,o["band"],o["point"])
        # Existing Cpro corridor is starting geometry, not a new historical claim.
        # First incidence actually reaches the end before starting blind approach.
        start=events[ident[1:]][0][0]+l0/c.velocidade
        arrival=start+travel/approach
        end_initial=max(t for t,_ in events[ident[1:]])+(l0+.001)/c.velocidade+c.expiracao_sinal+1
        advanced=max(0,end_initial-start)*approach
        assert advanced<.001
        clearance=float(bodytree.query(end)[0])-advanced-c.alcance_ustr-c.glut
        # Sensor positions are no more than alcance_ustr from their bodies.
        assert clearance>0
        root[ident]=dict(end=end,edge=edge,e=e,length=l0,travel=travel,start=start,
                         arrival=arrival,clearance_mm=clearance,expired_before_ms=end_initial)

def inside(p):
    return bool(np.any(np.sum(((cores-p)/axes)**2,axis=1)<=1+1e-10))

def run(parameters):
    cap,play=parameters
    glut=deque();its=deque();units=[];logs=[];pointers={};checks=0
    def field(points,batch,t):
        if not len(points) or not batch:return np.zeros(len(points))
        radius=c.glut if batch is glut else c.its
        sources=np.concatenate([p for _,p,_ in batch])
        weights=np.concatenate([m*np.exp(-(t-s)/c.expiracao_sinal) for s,_,m in batch])
        return np.maximum(1-cdist(points,sources,"sqeuclidean")/radius**2,0)**2 @ weights
    net=EpisodiosUstr(bodies,AX,offset=c.alcance_ustr,raio=c.glut,limiar_glut=c.limiar_glut,
                   limiar_its=c.limiar_its,raio_contato=c.contato,campo=field)
    for k,q in root.items():
        assert q["arrival"]<replay_at
        want=(replay_at-q["arrival"])*local
        length=min(want,cap*.001) if cap is not None else want
        # All fields and queues are empty in this interval; advance exactly up
        # to physical boundary, local distance cap or second presentation.
        pos=q["edge"]+length*q["e"]
        pointers[k]=dict(pos=pos.copy(),pre=pos.copy(),blind=length,
             distance=q["length"]+q["travel"]+length,first=None,seen=False,paused=cap is not None and length>=cap*.001,
             inputs=deque(events[k[1:]]) if play else deque(),deposits=0,its_reached=0)
    active=np.empty(0,dtype=bool); releases=0
    last=max(events[k][-1][0] for k in events)+max(p["distance"] for p in pointers.values())/c.velocidade+6*c.expiracao_sinal
    for step in range(1+int(last/c.passo)):
        t=step*c.passo
        for batch in (glut,its):
            while batch and t-batch[0][0]>=c.expiracao_sinal:batch.popleft()
        u=np.asarray(units,dtype=float).reshape(-1,3)
        vertices=(u[:,None,:]+c.contato*AX).reshape(-1,3)
        hot=field(vertices,glut,t)>=c.limiar_glut
        on=hot&~np.pad(active,(0,len(hot)-len(active)))
        active=hot
        if on.any():its.append((t,vertices[on],np.ones(int(on.sum()))))
        closed=net.passo(t,glut,its,vertices,hot);checks+=net.sensores_ultimo_passo
        for ep in sorted(closed,key=lambda x:(*bodies[x.corpo],x.ponta)):
            e=AX[ep.ponta]; sensor=bodies[ep.corpo]+c.alcance_ustr*e; target=sensor+c.cubo*e
            if ep.houve_resposta:logs.append([t,"resposta"]);continue
            if not inside(target) or net.ocupado(target,c.cubo) or any(np.linalg.norm(x-target)<c.cubo for x in units):
                logs.append([t,"ocupado"]);continue
            units.append(target);logs.append([t,"nasceu Uint",sensor.tolist(),target.tolist()])
        batch=[];magnitudes=[]
        for k,p in pointers.items():
            while p["inputs"] and (t-p["inputs"][0][0])*c.velocidade>=p["distance"]:
                so,m=p["inputs"].popleft()
                batch.append(p["pos"].copy());magnitudes.append(m);p["deposits"]+=1
            base=root[k]["e"];v=p["pos"]+c.contato*AX
            h=field(v,its,t);w=field(v,glut,t)
            # Only ITS is an actionable first target clue here. A tip's own
            # glutamate is not accepted as evidence of another target.
            cue=bool(max(field(p["pos"][None,:],its,t).max(),h.max())>=c.limiar_its)
            if cue and not p["seen"]:
                p["seen"]=True;p["first"]=round(t,6)
            if cue:p["its_reached"]+=1
            # No time for a loss-of-support pause after first detection in this
            # window, and no target/contact or acceptance routine is active.
            available=local*c.passo
            if not p["seen"] and cap is not None:available=min(available,max(0,cap*.001-p["blind"]))
            if available>0:
                d=base+.25*(w[:3]-w[3:])+h[:3]-h[3:]
                p["pos"]+=available*d/np.linalg.norm(d);p["distance"]+=available
                if not p["seen"]:p["blind"]+=available
        if batch:
            glut.append((t,np.asarray(batch),np.asarray(magnitudes)))
            releases+=len(batch)
    assert all(not p["inputs"] for p in pointers.values())
    if not play:assert not units and not releases and not logs and checks==0
    result=dict(cap_um=cap,replay=play,glut_deposits=releases,counts=dict(Counter(x[1] for x in logs)),checks=checks,
                units=[{"replay_ms":round(t,6),"sensor_mm":s,"uint_mm":u} for t,kind,*a in logs if kind=="nasceu Uint" for s,u in [a]],
       upros=[dict(ear=k[0],band=k[1],point=k[2],at_replay_mm=p["pre"].tolist(),end_mm=p["pos"].tolist(),prepaused=p["paused"],
               added_during_replay_um=round(np.linalg.norm(p["pos"]-p["pre"])*1000,8),first_its_replay_ms=p["first"],deposits=p["deposits"]) for k,p in pointers.items()])
    print(cap,play,releases,result["counts"],sum(p["seen"] for p in pointers.values()),flush=True)
    return result

if __name__=="__main__":
    cases=[(.5,False),(None,True),(0.,True),(.5,True),(1.,True),(2.,True),(4.,True)]
    with ProcessPoolExecutor(max_workers=3) as pool:
        output=list(pool.map(run,cases))
    out.write_text(json.dumps(dict(awake_probe_ms=replay_at,positions=213000,grace_not_reached_ms=pause_grace_ms,
        initial_segment_sha256=g["cochlea_sha256"],approach=[dict(ear=k[0],band=k[1],point=k[2],arrival_min=v["arrival"]/60000,
        distance_um=v["travel"]*1000,clearance_um=v["clearance_mm"]*1000) for k,v in root.items()],conditions=output),
        ensure_ascii=False,indent=2,allow_nan=False)+"\n")
