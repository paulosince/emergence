"""Bancada geométrica da PCRT: exclusão de volume, sem aceite ou sinais."""
import json
from itertools import combinations
from pathlib import Path

def add(a,b): return tuple(x+y for x,y in zip(a,b))
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def mul(a,k): return tuple(x*k for x in a)
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def norm(a): return dot(a,a)**.5
def unit(a): return mul(a,1/norm(a))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def clamp(q): return max(0,min(1,q))

def point_segment(p,a,b):
    """Vetor apontando do segmento ao ponto mais próximo."""
    v=sub(b,a); v2=dot(v,v)
    return sub(p,add(a,mul(v,clamp(dot(sub(p,a),v)/v2)))) if v2 else sub(p,a)

def segment_distance(a,b,c,d):
    """Distância mínima entre os segmentos inteiros, não só entre pontas."""
    u,v,w=sub(b,a),sub(d,c),sub(a,c)
    uu,uv,vv=dot(u,u),dot(u,v),dot(v,v)
    den=uu*vv-uv*uv
    gaps=[norm(point_segment(p,c,d)) for p in (a,b)]+[norm(point_segment(p,a,b)) for p in (c,d)]
    if den>1e-28:
        uw,vw=dot(u,w),dot(v,w)
        s,t=(uv*vw-vv*uw)/den,(uu*vw-uv*uw)/den
        if 0<s<1 and 0<t<1: gaps.append(norm(sub(add(w,mul(u,s)),mul(v,t))))
    return min(gaps)

STEP=.006
R_SOMA=.020
R_UPRO=.0036   # parede de teste, cobre a espessura visual de perto
WALL_SOMA=.024 # envolve a membrana estilizada; verificação física, não sombreamento
EPS=1e-8
ZERO=(0.,0.,0.)
Z=(0.,0.,1.)

def trial(name,center,starts,desired,delays,enabled=True):
    paths=[[[float(t),*p]] for t,p in zip(delays,starts)]
    events=[]; shaft=[]; own=[[] for _ in paths]; turns=[None]*len(paths); until=[0]*len(paths)
    def blocker(i,a,b):
        if not enabled: return None
        if center is not None and norm(point_segment(center,a,b))<WALL_SOMA+R_UPRO+EPS:
            return ('Uint',unit(sub(a,center)),None)
        for j,c,d in shaft:
            # Segments sharing the preceding end of the same shaft are
            # naturally contiguous, not a collision between units.
            if i!=j and segment_distance(a,b,c,d)<2*R_UPRO+EPS:
                normal=point_segment(a,c,d)
                return ('Upro',unit(normal) if norm(normal)>EPS else Z,unit(sub(d,c)))
        for c,d in own[i][:-2]:
            if segment_distance(a,b,c,d)<2*R_UPRO+EPS:
                normal=point_segment(a,c,d)
                return ('Upro própria',unit(normal) if norm(normal)>EPS else Z,unit(sub(d,c)))
        return None
    for t in range(1,58):
        # Arm order is a fixture detail. Each newly occupied segment excludes
        # the later proposal. The examples below use staggered starts.
        for i,(p,v) in enumerate(zip(paths,desired)):
            if t<=delays[i] or t-delays[i]>42: continue
            a=tuple(p[-1][1:]); heading=v
            if turns[i] is not None and t<=until[i]: heading=turns[i]
            b=add(a,mul(heading,STEP)); hit=blocker(i,a,b)
            if hit:
                label,normal,obstacle_axis=hit
                # In-place heading correction: tangent plus outward clearance.
                tangent=sub(heading,mul(normal,dot(heading,normal)))
                if norm(tangent)<.06: tangent=cross(normal,obstacle_axis or Z)
                if norm(tangent)<.06: tangent=cross(normal,(1.,0.,0.))
                if norm(tangent)<.06: tangent=cross(normal,(0.,1.,0.))
                tangent=unit(tangent)
                clearance=.02 if obstacle_axis is not None and abs(dot(heading,obstacle_axis))>.94 and dot(heading,normal)<-.88 else .36
                options=(add(tangent,mul(normal,clearance)),add(mul(tangent,-1),mul(normal,clearance)),normal)
                b=a
                for q in options:
                    proposal=add(a,mul(unit(q),STEP))
                    if not blocker(i,a,proposal):
                        b=proposal; turns[i]=unit(q); until[i]=t+6; break
                events.append(dict(t_ms=t,path=i,barreira=label,acrescimo_mm=norm(sub(b,a))))
            if norm(sub(b,a))>EPS:
                p.append([float(t),*b]);shaft.append((i,a,b));own[i].append((a,b))
    return paths,events,shaft

def export(out):
    # Three independent geometric examples share one bounded fixture, not
    # one circuit. Their locations are explicitly separated.
    specs=[
        ('soma',(-.052,-.049,0.),[(-.170,-.043,0.)],[(1.,0.,0.)],[0]),
        ('perpendicular',None,[(.014,-.078,0.),(.094,-.165,0.)],[(1.,0.,0.),(0.,1.,0.)],[0,9]),
        ('oposto',None,[(-.161,.061,0.),(.160,.061,0.)],[(1.,0.,0.),(-1.,0.,0.)],[0,13])
    ]
    tr=[]; events=[]; units=[]; summary={}
    for name,center,starts,directions,delays in specs:
        paths,ev,shaft=trial(name,center,starts,directions,delays)
        _,_,plain=trial(name,center,starts,directions,delays,False)
        def mingap(segments):
            if center is not None:
                return min(norm(point_segment(center,a,b))-(WALL_SOMA+R_UPRO) for _,a,b in segments)
            return min(segment_distance(a,b,c,d_)-2*R_UPRO for (i,a,b),(j,c,d_) in combinations(segments,2) if i!=j)
        bad,good=mingap(plain),mingap(shaft)
        assert bad<0 and good>=-EPS,(name,bad,good)
        assert ev and any(e['acrescimo_mm']>0 for e in ev), (name,ev)
        for i in range(len(paths)):
            own=[(a,b) for j,a,b in shaft if j==i]
            assert all(segment_distance(*a,*b)>=2*R_UPRO-EPS
                for (k,a),(j,b) in combinations(enumerate(own),2) if j-k>=3),name
        assert all(norm(sub(tuple(p[-1][1:]),tuple(p[0][1:])))>.1 for p in paths),name
        if center is not None: units.append([0.,*center])
        events+= [dict(case=name,**{**e,'path':e['path']+len(tr)}) for e in ev]
        tr.extend(dict(points=p,case=name) for p in paths)
        summary[name]={'sem_barreira_sobreposicao_um':round(-bad*1000,3),'com_barreira_folga_minima_um':round(good*1000,3),'desvios':sum(e['acrescimo_mm']>0 for e in ev),'pausas':sum(e['acrescimo_mm']==0 for e in ev)}
    all_segments=[(i,a[1:],b[1:]) for i,track in enumerate(tr)
                  for a,b in zip(track['points'],track['points'][1:])]
    assert all(segment_distance(a,b,c,d)>=2*R_UPRO-EPS
               for (i,a,b),(j,c,d) in combinations(all_segments,2) if i!=j)
    assert all(norm(point_segment(e[1:],a,b))>=WALL_SOMA+R_UPRO-EPS
               for _,a,b in all_segments for e in units)
    # A fast step can cross the middle even when both endpoints are clear.
    assert segment_distance((-1,0,0),(1,0,0),(0,-1,0),(0,1,0))==0
    assert abs(segment_distance((-1,0,0),(1,0,0),(0,-1,.1),(0,1,.1))-.1)<1e-12
    assert segment_distance((-1,0,0),(1,0,0),(1,0,0),(2,0,0))==0
    r=dict(schema='emergence.crescimento.v1',world='local-fixture',fixture='colisao-local',
           duration_ms=58,chunk_ms=1,soma_radius_mm=R_SOMA,release=dict(radius_mm=.04,expiry_ms=2,decay_ms=2),
           focus_mm=[0,0,0],camera_span_mm=.54,paths=tr,releases=[],units=units,extensions=[],summary=summary,
           events=sorted(events,key=lambda e:e['t_ms']))
    Path(out).write_text(json.dumps(r,ensure_ascii=False,separators=(',',':'))+'\n')
    print(json.dumps(summary,indent=2))

if __name__=='__main__':
    import sys
    export(sys.argv[1] if len(sys.argv)>1 else 'colisao-local.json')
