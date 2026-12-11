"""3D atlas stress test of exploratory distance, not official V20."""
from collections import deque,Counter
from concurrent.futures import ProcessPoolExecutor
import base64,hashlib,json,sys
from pathlib import Path
from math import sqrt
import numpy as np
from scipy.spatial import cKDTree
from scipy.spatial.distance import cdist

sim,geom,entry,atlasfile,out=map(Path,sys.argv[1:6])
sys.path.insert(0,str(sim.resolve()))
from controle_coclear_v20 import Provisorio,AX
from episodios_ustr import EpisodiosUstr

c=Provisorio()
g=json.loads(geom.read_text());src=json.loads(entry.read_text()); atlas=json.loads(atlasfile.read_text())
assert src["events_by_ear"][0]!=src["events_by_ear"][1]
assert hashlib.sha256(atlasfile.read_bytes()).hexdigest()==g["atlas_sha256"]=="ef1f123c28bc45263e0538ab96b9e9823efd3ca0639bb2f55ae4c8f06830b5e7"
bodies=np.vstack([np.frombuffer(base64.b64decode(p),"<f4").reshape(-1,3) for p in g["ustr"]])
assert len(bodies)==213000
bodytree=cKDTree(bodies)
cores=np.array([[x,z,-y] for x,y,z in atlas["nuclei_mm"]])
axes=np.asarray(g["nucleus_axes"])[[0,2,1]]
approach=.00625/60000
local=.0008/60000
pause_grace_ms=25000 # pending, not exercised by the <1 s measuring window
probe_at=50*60*1000
events={}
assert src["source_sha"]=="afdf19832320787593789dbe9f512f715be5be01b6bce95a4cf29c4a943c0e12"
assert src["room_audio_sha"]=="44ffb7671784ac6286ac0dddbece3e49594565dd4f379c1765bae1c78541f7a6"
for side,es in enumerate(src["events_by_ear"]):
    for b,p,t,m in es: events.setdefault((side,int(b),int(p)),[]).append((t,m))
root={}
corridor_speed=.02  # mm/ms; instrumental and separate from outer growth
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
        if ident not in events:continue
        # Existing Cpro corridor is starting geometry, not a new historical claim.
        # First incidence actually reaches the end before starting blind approach.
        birth=events[ident][0][0]
        start=birth+l0/corridor_speed
        arrival=start+travel/approach
        end_initial=max(t for t,_ in events[ident])+(l0+.001)/c.velocidade+c.expiracao_sinal+1
        advanced=max(0,end_initial-start)*approach
        assert advanced<.010
        clearance=float(bodytree.query(end)[0])-advanced-c.alcance_ustr-c.glut
        # Sensor positions are no more than alcance_ustr from their bodies.
        assert clearance>0
        root[ident]=dict(trail=trail,birth=birth,end=end,edge=edge,e=e,length=l0,travel=travel,start=start,
                         arrival=arrival,clearance_mm=clearance,expired_before_ms=end_initial)

def smooth(x):
    x=max(0.0,min(1.0,x)); return x*x*(3-2*x)

def birth_frame(ustr,dest,progress):
    v=dest-ustr; length=np.linalg.norm(v)
    offset=.0002+(length-.0002)*smooth(progress)
    r=BUD_R+(R-BUD_R)*smooth((offset-GUIDE_R-BUD_R)/(length-GUIDE_R-BUD_R))
    return [*(ustr+v/length*offset),r]

def inside(p):
    return bool(np.any(np.sum(((cores-p)/axes)**2,axis=1)<=1+1e-10))


CAP=.001
# Parâmetros instrumentais herdados e explicitados; não calibrados para obter aceite.
R=.032
BUD_R=.003
PARENT_R=.00336
GUIDE_R=.01165
MARK_AGE=c.expiracao_sinal
SHAFT=.0036
BIRTH_TIME=12*c.passo
GUIDE_DECAY=c.expiracao_sinal
DRAW_UNTIL=1900
T=2200
PULSES=3
BURSTS=3
AMP=.35
def run(parameters):
    seed,mode,guide_enabled=parameters
    noise=np.random.default_rng(seed)
    project={k: [(float(t)+i*.6,AMP) for t in sorted(noise.uniform(50,DRAW_UNTIL,BURSTS)) for i in range(PULSES)] for k in root}
    glut=deque();its=deque();units=[]; state=[]; guia={}; vizinhos={}; aceita={}
    n_init=len(units)
    logs=[];pointers={};checks=0
    hit_pre=set();hit_new=set(); release_log=[]
    def field(points,batch,t):
        if not len(points) or not batch:return np.zeros(len(points))
        radius=c.glut if batch is glut else c.its
        sources=np.concatenate([p for _,p,_ in batch])
        weights=np.concatenate([m*np.exp(-(t-s)/c.expiracao_sinal) for s,_,m in batch])
        return np.maximum(1-cdist(points,sources,"sqeuclidean")/radius**2,0)**2 @ weights
    net=EpisodiosUstr(bodies,AX,offset=c.alcance_ustr,raio=c.glut,limiar_glut=c.limiar_glut,
                   limiar_its=c.limiar_its,raio_contato=c.contato,campo=field)
    for k,q in root.items():
        assert q["arrival"]<probe_at and q["expired_before_ms"]<probe_at
        want=(probe_at-q["arrival"])*local
        length=min(want,CAP)
        # Com a geometria atual, duas pontas não completam 1 µm antes das rajadas.
        pos=q["edge"]+length*q["e"]
        pointers[k]=dict(pos=pos.copy(),pre=pos.copy(),distance=q["length"]+q["travel"]+length,first=None, mark=None, out=False, heading=q["e"],
                         inputs=deque(project[k]) if mode!="silencio" else deque(),deposits=0)
    active=np.zeros(6*n_init,dtype=bool); releases=0
    verts_dirty=True
    trace_paths={k:[] for k in pointers}; its_log=[]; arrivals=[]; buds=[]
    def emit(t,j,v):
        its.append((t,np.asarray(v).reshape(-1,3),np.ones(len(v))))
        its_log.extend([[t,*a,1] for a in v.tolist()])
        state[j]["mark"]=t # estado da própria Uint, acessível no contato.
    def segdist(p,a,b):
        d=b-a
        return np.linalg.norm(p-a-d*np.clip(np.dot(p-a,d)/max(1e-30,np.dot(d,d)),0,1))
    def soma_em_caminho(center,r):
        for p in pointers.values():
            if np.linalg.norm(p["pos"]-center)<r+SHAFT:return True
            if segdist(center,p["pre"],p["pos"])<r+SHAFT:return True
        return False
    def sphere(p,q,u,r):
        d=q-p; w=p-u; a=np.dot(d,d); b=np.dot(w,d); cc=np.dot(w,w)-r*r
        if a<=0 or b>=0 or cc< -1e-10 or b*b<a*cc:return None
        h=(-b-sqrt(b*b-a*cc))/a
        return h if 0<=h<=1 else None
    for step in range(1+round(T/c.passo)):
        t=step*c.passo
        for batch in (glut,its):
            while batch and t-batch[0][0]>=c.expiracao_sinal:batch.popleft()
        # Mature newly born Uints before allowing ITS/contact. No preset targets.
        for j,u in enumerate(state):
            if u["mature"] or t-u["born"]<BIRTH_TIME-1e-9:continue
            u["mature"]=True
            emit(t,j,np.asarray([u["pos"]]))
        if verts_dirty:
            u=np.asarray(units,dtype=float).reshape(-1,3)
            vertices=(u[:,None,:]+c.contato*AX).reshape(-1,3)
            verts_dirty=False
        hot=(field(vertices,glut,t)>=c.limiar_glut) & np.repeat([u["mature"] for u in state],len(AX)).astype(bool)
        on=hot&~np.pad(active,(0,len(hot)-len(active)))
        active=hot
        for j in np.unique(np.flatnonzero(on)//len(AX)):
            hit_new.add(int(j))
            emit(t,int(j),vertices[j*6:j*6+6][on[j*6:j*6+6]])
        closed=net.passo(t,glut,its,vertices,hot);checks+=net.sensores_ultimo_passo
        new_guia={}
        if guide_enabled:
            for j in sorted(guia):
                val=guia[j]*np.exp(-c.passo/GUIDE_DECAY)
                if val<1e-3:continue
                if j not in vizinhos:
                    vizinhos[j]=sorted(bodytree.query_ball_point(bodies[j],2*c.alcance_ustr))
                vs=[v for v in vizinhos[j] if v!=j]
                # At most one territorial contact per time step. No Uint
                # address or Upro identifier is sent through this scalar field.
                new_guia[j]=new_guia.get(j,0)+.5*val
                for v in vs:
                    new_guia[v]=new_guia.get(v,0)+.5*val/max(1,len(vs))
            for j in list(new_guia):
                if new_guia[j]<1e-3:del new_guia[j]
        for ep in sorted(closed,key=lambda x:(*bodies[x.corpo],x.ponta)):
            e=AX[ep.ponta]; sensor=bodies[ep.corpo]+c.alcance_ustr*e
            target=sensor+c.cubo*e
            if ep.houve_resposta:logs.append([round(t,6),"resposta"]);continue
            if not inside(target) or net.ocupado(target,c.cubo) or soma_em_caminho(target,R) or any(np.linalg.norm(x-target)<2*R for x in units):
                logs.append([round(t,6),"ocupado"]);continue
            units.append(target);verts_dirty=True
            state.append(dict(pos=target,born=t,mature=False,mark=None))
            parent=bodies[ep.corpo]; axis=(target-parent)/np.linalg.norm(target-parent)
            if min((np.linalg.norm(o["pos"]-parent) for o in pointers.values()),default=1)<BUD_R+SHAFT:
                raise AssertionError("origem do broto sobreposta")
            track=[[probe_at+t+i*c.passo,*birth_frame(parent,target,i/12)] for i in range(13)]
            buds.append(dict(t=probe_at+t,ustr=parent.tolist(),destino=target.tolist(),quadros=track))
            logs.append([round(t,6),"nasceu Uint",sensor.tolist(),target.tolist()])
            if guide_enabled:new_guia[ep.corpo]=new_guia.get(ep.corpo,0)+1
        guia=new_guia
        guide_keys=sorted(guia)
        gp=bodies[guide_keys] if guide_keys else np.empty((0,3))
        ga=np.asarray([guia[j] for j in guide_keys])
        batch=[];magnitudes=[]
        for k,p in pointers.items():
            v=p["pos"]+c.contato*AX
            h=field(v,its,t)
            cue=bool(max(field(p["pos"][None,:],its,t).max(),h.max())>=c.limiar_its) if its else False
            if cue and p["first"] is None:p["first"]=round(t,6)
            while p["inputs"] and t-p["inputs"][0][0]>=p["distance"]/c.velocidade:
                so,m=p["inputs"].popleft()
                if k in aceita:
                    j=aceita[k]
                    arrivals.append([t,list(k),j,so,float(m)])
                    continue
                batch.append(p["pos"].copy());magnitudes.append(m);p["deposits"]+=1
                release_log.append([round(t,6),k,so,p["pos"].tolist(),m])
                if cue and p["out"] and (p["mark"] is None or t-p["mark"]>MARK_AGE):
                    p["mark"]=t
                    logs.append([t,"marca Upro",list(k)])
                p["out"]=True
            if k in aceita:continue
            relay=(np.maximum(1-cdist(v,gp,"sqeuclidean")/c.alcance_ustr**2,0)**2) @ ga if len(gp) else np.zeros(6)
            if p["first"] is None and max(relay)<=0:continue
            w=field(v,glut,t)
            d=root[k]["e"]+.25*(w[:3]-w[3:])+h[:3]-h[3:]+relay[:3]-relay[3:]
            if p.get("repulsa") is not None:
                j=p["repulsa"]; away=p["pos"]-state[j]["pos"]
                if np.linalg.norm(away)<R+2*SHAFT:d=away
                else:p["repulsa"]=None
            speed=local*c.passo
            if not np.linalg.norm(d):continue
            q=p["pos"]+speed*d/np.linalg.norm(d)
            if not inside(q):continue
            # A presented terminal remains solid. Candidate sources may be
            # found only via contact (ids below identify the contact record).
            cand=[]
            for j,u in enumerate(state):
                if not u["mature"]:continue
                f=sphere(p["pos"],q,u["pos"],R)
                if f is not None:cand.append((f,j))

            if any(np.linalg.norm(q-o["pos"])<2*SHAFT and
                   np.linalg.norm(q-o["pos"])<=np.linalg.norm(p["pos"]-o["pos"])
                   for key,o in pointers.items() if key!=k):
                continue
            if cand:
                f,j=min(cand);u=state[j]; q=p["pos"]+f*(q-p["pos"])
                logs.append([t,"contato",list(k),j,q.tolist()])
                a,b=u["mark"],p["mark"]
                ok=(a is not None and b is not None and a<=b<=t and t-a<=MARK_AGE+1e-9 and t-b<=MARK_AGE+1e-9)
                logs.append([t,"aceite" if ok else "recusa",list(k),j,q.tolist()])
                if ok: aceita[k]=j
                else:p["repulsa"]=j
            p["distance"]+=float(np.linalg.norm(q-p["pos"]));p["pos"]=q
            if step%40==0 or cand:trace_paths[k].append([probe_at+t,*q.tolist()])
        # Arrivals share the observation clock; report delivery separately
        # from firing. No assumed threshold or profile matching in this pilot.
        if batch:
            glut.append((t,np.asarray(batch),np.asarray(magnitudes)));releases+=len(batch)
    assert all(not p["inputs"] for p in pointers.values())
    assert releases+len(arrivals)==(0 if mode=="silencio" else len(root)*BURSTS*PULSES)
    if mode=="silencio":assert len(units)==n_init and not hit_pre and not hit_new and not checks
    result=dict(seed=seed,mode=mode,preexisting=n_init,responded_pre=len(hit_pre),responded_new=len(hit_new),
                chegadas=arrivals,criacao=buds,guiamento=guide_enabled,
                preexisting_xyz=[u.tolist() for u in units[:n_init]], preexisting_responded_indices=sorted(hit_pre),
                deposits=releases,counts=dict(Counter(x[1] for x in logs)),sensor_checks=checks,
                events=logs,glut=release_log,its=its_log,late_paths=list(trace_paths.values()),
                upros=[dict(origin=k,position_initial_mm=p["pre"].tolist(),position_final_mm=p["pos"].tolist(),
                            first_its_probe_ms=p["first"],deposits=p["deposits"]) for k,p in pointers.items()])
    print(seed,mode,n_init,releases,result["counts"],len(hit_pre),sum(p["first"] is not None for p in pointers.values()),flush=True)
    return result


if __name__=="__main__":
    result=run((2020,sys.argv[6] if len(sys.argv)>6 else "origem", "--sem-guia" not in sys.argv))
    init_releases=[]; paths=[]
    for k,p in zip(root,result["upros"]):
        q=root[k]
        trail=q["trail"]
        table=np.r_[0,np.linalg.norm(np.diff(trail,axis=0),axis=1).cumsum()]
        def position(t):
            if t<=q["start"]:
                l=np.clip((t-q["birth"])*corridor_speed,0,table[-1])
                return [float(np.interp(l,table,trail[:,j])) for j in range(3)]
            x=min((t-q["start"])*approach,q["travel"])
            y=np.clip((t-q["arrival"])*local,0,CAP)
            return (q["end"]+(x+y)*q["e"]).tolist()
        # Actual points evaluated on the exact piecewise path, including waypoints.
        tlist=[q["birth"]+x/corridor_speed for x in table]
        tlist+=np.linspace(q["birth"],q["start"],65).tolist()
        tlist+=np.linspace(q["start"],q["arrival"],550).tolist()
        tlist +=[min(probe_at,q["arrival"]+CAP/local),probe_at]
        points=[[float(t),*position(t)] for t in sorted(set(tlist))]
        points.extend(result["late_paths"][len(paths)])
        points.append([probe_at+T,*p["position_final_mm"]])
        paths.append(dict(side=k[0],band=k[1],point=k[2],points=points))
        for event_t,m in events[k]:
            # Travel time along the moving path; piecewise speeds below conduction speed.
            l=(event_t-q["birth"])*corridor_speed
            t=(c.velocidade*event_t-corridor_speed*q["birth"])/(c.velocidade-corridor_speed)
            if t>q["start"]:
                t=(c.velocidade*event_t+q["length"]-approach*q["start"])/(c.velocidade-approach)
            init_releases.append([float(t),*position(t),m])
    distances=bodytree.query(np.array([x[1:4] for x in init_releases]))[0]
    assert distances.min()>c.glut+c.alcance_ustr
    units=[[probe_at+x[0],*x[3]] for x in result["events"] if x[1]=="nasceu Uint"]
    field=[[probe_at+x[0],*x[3],x[4]] for x in result["glut"]]
    assert len(init_releases)==sum(map(len,src["events_by_ear"]))
    defs=dict(radius_mm=c.glut,expiry_ms=c.expiracao_sinal,decay_ms=c.expiracao_sinal)
    focus=cores[0].tolist() # start at left anatomical nucleus, not derived from successful contacts
    trace=dict(schema="emergence.crescimento.v1",duration_ms=probe_at+T,release=defs,
        focus_mm=focus,paths=paths,releases=sorted(init_releases+field),units=units,
        its_releases=[[probe_at+x[0],*x[1:]] for x in result["its"]],
        eventos_locais=result["events"], criacao=result["criacao"], chegadas_uint=result["chegadas"], guiamento=result["guiamento"], resumo=result["counts"],
        audio_s=src["audio_s"],green=src["green"],green_bands=src["green_bands"],green_fps=src["green_fps"],
        meta={k:v for k,v in src.items() if k not in ("events","events_by_ear","green")},
        atlas_sha256=g["atlas_sha256"],cochlea_sha256=g["cochlea_sha256"],
        corridor_speed_mm_ms=corridor_speed,post_cpro_mm_min=approach*60000,local_mm_min=local*60000,cap_um=CAP*1000,
        end_audio_deposits=len(init_releases),ear_deposits=list(map(len,src["events_by_ear"])),ear_upros=[sum(k[0]==i for k in root) for i in (0,1)],near_release_count=len(field),
        first_target_time=next((u[0] for u in units),None),its_detected=sum(p["first_its_probe_ms"] is not None for p in result["upros"]),
        auditoria=dict(
            approach_minutes_range=[min(x["arrival"] for x in root.values())/60000,max(x["arrival"] for x in root.values())/60000],
            max_local_growth_um=(T*local)*1000,
            collision_scope="ponta e corpo maduro; não valida colisão entre hastes inteiras",
            phase_start_ms=probe_at,
            model_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
            closest_gap_um=(max(0,min(
              np.linalg.norm(np.asarray(point[1:])-np.asarray(unit[1:]))-R
              for path in paths for point in path["points"] for unit in units
              if point[0]>=unit[0]+BIRTH_TIME))*1000 if units else None)))
    out.write_text(json.dumps(trace,separators=(",",":"),allow_nan=False))
    print({k:trace[k] for k in ('end_audio_deposits','ear_deposits','ear_upros','near_release_count','first_target_time','its_detected')},flush=True)

