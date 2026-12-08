"""V20 post-Cpro control + isolated local formation test.
The local fixture is prepositioned, never evidence of full-route traversal.
"""
from collections import deque
from pathlib import Path
from time import perf_counter
import base64,json,sys
import numpy as np
from scipy.spatial import cKDTree
from scipy.spatial.distance import cdist
ROOT=Path(__file__).parent
def run(sim, geometry, entrada, atlas_file):
    sys.path.insert(0,str(sim))
    from controle_coclear_v20 import Provisorio, AX
    from episodios_ustr import EpisodiosUstr
    from percorrimento_local import PontaLivre
    c=Provisorio()
    # Upper caps on velocity in mm/ms, not conduction velocity.
    v_approach=6.25/60_000_000
    v_local=.8/60_000_000
    g=json.loads(geometry.read_text())
    source=json.loads(entrada.read_text())
    atlas=json.loads(atlas_file.read_text())
    bodies=np.vstack([np.frombuffer(base64.b64decode(p),'<f4').reshape(-1,3) for p in g['ustr']])
    assert len(bodies)==213_000
    regions=np.asarray([(x,z,-y) for x,y,z in atlas['nuclei_mm']])
    axes=np.asarray(g["nucleus_axes"])
    # Atlas eixos returns [lateral, posterior, superior]; map to Three axes.
    axes=axes[[0,2,1]]
    center_tree=cKDTree(bodies)
    def inside(p):
        return np.any(np.sum(((regions-p)/axes)**2,axis=1)<=1+1e-12)
    events={}
    for b,p,t,m in source['events']:
        events.setdefault((int(b),int(p)),[]).append((t,m))
    roots={}
    for side,paths in enumerate(g['positions']):
        for pr in paths:
            xyz=np.array([pr['origin'],*pr['guide']])
            end=xyz[-1]
            e=np.array([1.-2.*side,0,0])
            cy,cz=((end-regions[side])/axes)[1:]
            contact=regions[side].copy()
            contact[0]-=e[0]*axes[0]*np.sqrt(1-cy**2-cz**2)
            contact[1:]=end[1:]
            length=np.linalg.norm(np.diff(xyz,axis=0),axis=1).sum()
            # Conservative lower bound for the nearest cardinal detector minus
            # compact glutamate radius. Spherical detector bound first.
            md=float(center_tree.query(end)[0])
            ids=center_tree.query_ball_point(end,md+2*c.alcance_ustr+1e-8)
            sensors=(bodies[ids,None,:]+c.alcance_ustr*AX).reshape(-1,3)
            clearance=max(0,float(np.linalg.norm(sensors-end,axis=1).min()-c.glut))
            roots[(side,pr['band'],pr['point'])]=(end,length,e,contact,clearance)
    def post_cpro():
        paths=[];releases=[]
        for key,(end,length,e,contact,clearance) in sorted(roots.items()):
            # Fixture: accelerated corridor already constructed. Preserve its
            # actual physical length for conduction from the real origin.
            p=PontaLivre(end,c.velocidade,c.pulso,c.ganho,comprimento=length)
            for t,m in events[key[1:]]:p.incidiu_na_origem(t,m)
            coords=[[0.,*p.posicao]]
            horizon=max(t for t,_ in events[key[1:]])+length/c.velocidade+c.pulso+c.passo*3
            for step in range(1+int(horizon/c.passo)):
                t=step*c.passo
                for origin,m in p.chegou_na_ponta(t):
                    releases.append([t,*p.posicao,m,list(key),origin])
                before,after=p.avancar(t,c.passo,e,v_approach*c.passo)
                if not np.array_equal(before,after):coords.append([t+c.passo,*after])
            paths.append(dict(origin=list(key),distance_to_surface_um=np.linalg.norm(contact-end)*1000,
                min_mm_to_glut_support=clearance,advance_um=float(np.linalg.norm(p.posicao-end)*1000),
                points=coords))
        # The bound holds along every path, so the field is zero at every Ustr sensor.
        assert all(k['advance_um']*.001<k['min_mm_to_glut_support'] for k in paths)
        return paths,releases
    def local(with_sound):
        # Separate fixture at the lateral surface, on the continuation of
        # each real Cpro's entry direction, not a target or the original run.
        glut=deque();its=deque();units=[];logs=[];sensors=0; episodes=0;rise=0
        def field(points,rastros,t):
            if not len(points) or not rastros:return np.zeros(len(points))
            r=c.glut if rastros is glut else c.its
            src=np.concatenate([p for _,p,_ in rastros])
            weights=np.concatenate([m*np.exp(-(t-s)/c.expiracao_sinal) for s,_,m in rastros])
            return (np.maximum(1-cdist(points,src,'sqeuclidean')/r**2,0)**2)@weights
        net=EpisodiosUstr(bodies,AX,offset=c.alcance_ustr,raio=c.glut,
                      limiar_glut=c.limiar_glut,limiar_its=c.limiar_its,
                      raio_contato=c.contato,campo=field)
        tracks={}
        for k,(end,length,e,contact,clearance) in roots.items():
            p=PontaLivre(contact,c.velocidade,c.pulso,c.ganho,comprimento=length+float(np.linalg.norm(contact-end)))
            if with_sound:
                for t,m in events[k[1:]]:p.incidiu_na_origem(t,m)
            tracks[k]=p,[[0.,*p.posicao]],e.copy()
        horizon=max(t for E in events.values() for t,_ in E)+max(p.comprimento for p,_,_ in tracks.values())/c.velocidade+c.pulso+2*c.expiracao_sinal
        hot_ant=np.empty(0,dtype=bool)
        deposits=[]
        for step in range(1+int(horizon/c.passo)):
            t=step*c.passo
            for f in [glut,its]:
                while f and t-f[0][0]>=c.expiracao_sinal:f.popleft()
            neu=np.asarray(units,dtype=float).reshape(-1,3)
            pontos=(neu[:,None,:]+c.contato*AX).reshape(-1,3)
            hot=field(pontos,glut,t)>=c.limiar_glut
            activated=hot & ~np.pad(hot_ant,(0,len(hot)-len(hot_ant)))
            hot_ant=hot
            if activated.any():
                its.append((t,pontos[activated],np.ones(int(activated.sum()))))
                rise+=int(activated.sum())
            closed=net.passo(t,glut,its,pontos,hot)
            episodes+=len(closed);sensors+=net.sensores_ultimo_passo
            # Simultaneous episode closure: prioritize coordinates (not audit IDs)
            # to avoid two constitutions occupying the same spatial quantum.
            for ep in sorted(closed,key=lambda x:(*bodies[x.corpo],x.ponta)):
                e=AX[ep.ponta]; sense=bodies[ep.corpo]+c.alcance_ustr*e
                candidate=sense+c.cubo*e
                if ep.houve_resposta:
                    logs.append([t,'resposta_local',sense.tolist()]);continue
                if not inside(candidate) or net.ocupado(candidate,c.cubo) or any(np.linalg.norm(x-candidate)<c.cubo for x in units):
                    logs.append([t,'sem_espaco',sense.tolist()]);continue
                units.append(candidate)
                logs.append([t,'nasceu Uint',sense.tolist(),candidate.tolist()])
            batch=[];weights=[]
            for k,(p,coords,e) in tracks.items():
                for origin,m in p.chegou_na_ponta(t):
                    batch.append(p.posicao.copy());weights.append(m)
                    deposits.append([t,*p.posicao,m,list(k),origin])
                if not p.pulsos:continue
                sense=p.posicao+c.contato*AX
                gl=field(sense,glut,t);it=field(sense,its,t)
                d=e+.25*(gl[:3]-gl[3:])+it[:3]-it[3:]
                before,after=p.avancar(t,c.passo,d,v_local*c.passo)
                if not np.array_equal(before,after):coords.append([t+c.passo,*after])
            if batch:glut.append((t,np.asarray(batch),np.asarray(weights)))
        return dict(paths=[dict(origin=list(k),points=x) for k,(_,x,_) in tracks.items()],releases=deposits,
            episodes=episodes,checks=sensors,units=len(units),its_active_sites=rise,log=logs)
    t=perf_counter()
    approach,deposits=post_cpro()
    local_silence=local(False);local_music=local(True)
    assert local_silence['units']==0 and not local_silence['releases']
    assert all(not inside(a[1:4]) for a in deposits)
    out=dict(approach=approach,approach_releases=deposits,local_music=local_music,local_silence=local_silence,
        runtime_s=perf_counter()-t,assumptions=dict(approach='preconstructed Cpro, bell 20 ms and approved velocity cap',
        local='tips prepositioned at lateral surface in extended Cpro direction; no accept/connect/expansion',
        speeds_um_per_min=[6.25,.8],music='six origins per side, Mozart sampled 222–1022 ms',support_radius_mm=c.glut,dt_ms=c.passo))
    print(json.dumps(dict(advance=[min(x['advance_um'] for x in approach),max(x['advance_um'] for x in approach)],
        distance=[min(x['distance_to_surface_um'] for x in approach),max(x['distance_to_surface_um'] for x in approach)],
        min_reach_um=min(x['min_mm_to_glut_support'] for x in approach)*1000,
        releases=len(deposits),local={k:v for k,v in local_music.items() if isinstance(v,int)},runtime_s=out['runtime_s'])))
    return out
if __name__=='__main__':
    sim,geom,entry,atlas_file,out=map(Path,sys.argv[1:])
    out.write_text(json.dumps(run(sim.resolve(),geom,entry,atlas_file),separators=(',',':'),allow_nan=False))
