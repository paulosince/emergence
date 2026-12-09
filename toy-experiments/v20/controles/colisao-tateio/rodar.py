"""Bancada tátil geométrica; não há ligação, marca ou guia global."""
import argparse,json,math,random
from itertools import combinations
from pathlib import Path
def add(a,b):return tuple(x+y for x,y in zip(a,b))
def sub(a,b):return tuple(x-y for x,y in zip(a,b))
def mul(a,k):return tuple(x*k for x in a)
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def norm(a):return math.sqrt(dot(a,a))
def unit(a):return mul(a,1/norm(a))
def clamp(q):return max(0,min(1,q))
def point_segment(p,a,b):
    v=sub(b,a);v2=dot(v,v)
    return sub(p,add(a,mul(v,clamp(dot(sub(p,a),v)/v2)))) if v2 else sub(p,a)
def segment_distance(a,b,c,d):
    u,v,w=sub(b,a),sub(d,c),sub(a,c)
    uu,uv,vv=dot(u,u),dot(u,v),dot(v,v);den=uu*vv-uv*uv
    gaps=[norm(point_segment(p,c,d)) for p in (a,b)]+[norm(point_segment(p,a,b)) for p in (c,d)]
    if den>1e-28:
        uw,vw=dot(u,w),dot(v,w)
        s,t=(uv*vw-vv*uw)/den,(uu*vw-uv*uw)/den
        if 0<s<1 and 0<t<1:gaps.append(norm(sub(add(w,mul(u,s)),mul(v,t))))
    return min(gaps)
DT,STEP=.5,.003
R_SOMA,R_SKIN,R_UPRO=.020,.022,.0036
EPS=1.e-8
SURFACE=R_SKIN+R_UPRO
PATH_NAMES=['soma','perpendicular','perpendicular','oposto','oposto']
CENTER=(-.052,-.049,0.)
STARTS=[(-.170,-.043,0.),(.014,-.078,0.),(.094,-.165,0.),(-.161,.061,0.),(.160,.061,0.)]
HEADS=[(1.,0.,0.),(1.,0.,0.),(0.,1.,0.),(1.,0.,0.),(-1.,0.,0.)]
DELAYS=[0.,0.,9.,0.,13.]
DURATION=58.
TURN_SCALES=(.16,.31,.50,.75,1.0)
def random_heading(h,rng,sd):
    return unit(add(h,tuple(rng.gauss(0,sd) for _ in range(3))))
def bbox_near(a,b,c,d,gap):
    return all(max(min(x,y),min(z,w))-min(max(x,y),max(z,w))<gap for x,y,z,w in zip(a,b,c,d))
def summary(paths,events):
    result={}
    for case in dict.fromkeys(PATH_NAMES):
        ii=[i for i,n in enumerate(PATH_NAMES) if n==case]
        e=[v for v in events if v['path'] in ii]
        p=[paths[i] for i in ii]
        result[case]={'bloqueios':len(e),'desvios':sum(v['acao']=='desviou' for v in e),
            'pausas':sum(v['acao']=='pausou' for v in e),
            'passos_curtos':sum(v['acao']=='aproximou' for v in e),
            'pontos':sum(len(x) for x in p),
            'extensao_z_um':round(1000*(max(q[3] for x in p for q in x)-min(q[3] for x in p for q in x)),4)}
    return result

def runner(seed):
    rng=[random.Random(seed+10_007*i) for i in range(len(STARTS))]
    paths=[[[t,*p]] for t,p in zip(DELAYS,STARTS)]
    headings=HEADS.copy()
    occupied=[]; own=[[] for _ in STARTS]; length=[0.]*len(STARTS); ticks=[]; events=[]
    def blocked(i,a,b):
        if norm(point_segment(CENTER,a,b))<SURFACE+EPS:return 'Uint'
        for j,c,d,k in occupied:
            if i==j and length[i]-k<=3.15*STEP:continue # same contiguous shaft
            if bbox_near(a,b,c,d,2*R_UPRO+EPS) and segment_distance(a,b,c,d)<2*R_UPRO+EPS:return 'Upro própria' if j==i else 'Upro'
        return None
    for frame in range(1,round(DURATION/DT)+1):
        t=frame*DT
        for i,start in enumerate(DELAYS):
            if not start<t<=start+42:continue
            a=tuple(paths[i][-1][1:]);h=headings[i]
            first=random_heading(h,rng[i],.020)
            goal=add(a,mul(first,STEP))
            hit=blocked(i,a,goal); what=None; rejected=0
            heading=first
            if hit:
                rejected=1
                # First approach the physical surface by shorter touch-only checks,
                # not by a remote boundary distance or normal.
                lo,hi=0.,1.
                for _ in range(12):
                    mid=(lo+hi)/2
                    if blocked(i,a,add(a,mul(first,mid*STEP))):hi=mid
                    else:lo=mid
                if lo>=.38:
                    goal=add(a,mul(first,lo*STEP));what='aproximou'
                else:
                    what='pausou';goal=a
                    for sd in TURN_SCALES:
                        # Random candidates are isotropic about previous heading.
                        for _ in range(10):
                            heading=random_heading(h,rng[i],sd)
                            for gain in (1.,.65,.40):
                                q=add(a,mul(heading,STEP*gain))
                                if not blocked(i,a,q):
                                    goal=q;what='desviou';break
                                rejected+=1
                            if what=='desviou':break
                        if what=='desviou':break
                events.append(dict(t_ms=t,path=i,case=PATH_NAMES[i],barreira=hit,acao=what,
                    tentativas_rejeitadas=rejected,acrescimo_mm=norm(sub(goal,a)),position=list(goal)))
            d=norm(sub(goal,a))
            if d>EPS:
                length[i]+=d;headings[i]=heading
                occupied.append((i,a,goal,length[i]))
                own[i].append(occupied[-1])
                paths[i].append([t,*goal])
            else:ticks.append([t,i])
    def gseg(x,y):return segment_distance(*x[1:3],*y[1:3])-2*R_UPRO
    distances=[gseg(x,y) for x,y in combinations(occupied,2) if x[0]!=y[0]]
    dskin=min(norm(point_segment(CENTER,a,b))-SURFACE for _,a,b,_ in occupied)
    assert min(distances)>=-EPS, 'cross-path penetration'
    assert dskin>=-EPS, 'skin penetration'
    for i,p in enumerate(own):
        # The amount of shared tissue ignored is measured along this shaft.
        for j,x in enumerate(p):
            base=p[j-1][3] if j else 0.
            assert all(gseg(y,x)>=-EPS for y in p[:j] if base-y[3]>3.15*STEP)
    measurements=summary(paths,events)
    for case,x in measurements.items():
        assert x['desvios']>0,case
        assert x['extensao_z_um']>5,case
        assert all(norm(sub(tuple(p[-1][1:]),tuple(p[0][1:])))>.065 for i,p in enumerate(paths) if PATH_NAMES[i]==case)
        pairs=[gseg(y,z) for y,z in combinations(occupied,2) if y[0]!=z[0] and PATH_NAMES[y[0]]==PATH_NAMES[z[0]]==case]
        x['com_barreira_folga_minima_um']=round((dskin if case=='soma' else min(pairs))*1000,6)
        x['sem_barreira_sobreposicao_um']=round(1000*(
            SURFACE-norm(point_segment(CENTER,STARTS[0],add(STARTS[0],mul(HEADS[0],84*STEP)))) if case=='soma' else 2*R_UPRO),6)
    assert segment_distance((-1,0,0),(1,0,0),(0,-1,0),(0,1,0))==0
    assert abs(segment_distance((-1,0,0),(1,0,0),(0,-1,.1),(0,1,.1))-.1)<1e-12
    return dict(schema='emergence.crescimento.v1',world='local-fixture',fixture='colisao-tateio',
        duration_ms=DURATION,chunk_ms=DT,soma_radius_mm=R_SOMA,skin_radius_mm=R_SKIN,upro_radius_mm=R_UPRO,
        skin=dict(center_mm=CENTER,outer_radius_mm=R_SKIN,thickness_mm=R_SKIN-R_SOMA),
        seed=seed,focus_mm=[0,0,0],camera_span_mm=.55, paths=[dict(points=p,case=n) for n,p in zip(PATH_NAMES,paths)],
        units=[[0.,*CENTER]],release=dict(radius_mm=.04,expiry_ms=2,decay_ms=2),releases=[],extensions=[],
        events=events,summary=measurements,pauses=ticks,audit=dict(
        between_tracks_min_um=min(distances)*1000, skin_min_um=dskin*1000,
        checked_segment_pairs=len(distances), n_segments=len(occupied)))
if __name__=='__main__':
    cli=argparse.ArgumentParser();cli.add_argument('--seed',type=int,default=701);args=cli.parse_args()
    result=runner(args.seed)
    f=Path(__file__).with_name('colisao-tateio.json')
    f.write_text(json.dumps(result,ensure_ascii=False,separators=(',',':'))+'\n')
    print(json.dumps({'summary':result['summary'],'audit':result['audit']},ensure_ascii=False,indent=2))
