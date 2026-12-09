"""Bancada instrumental em mm e ms: NÃO é replay anatômico."""
from pathlib import Path
import json
from corredor import Corredor,R_SKIN,R_SHAFT,SEED
from collections import deque,Counter
import numpy as np

# Local equivalents of the historical test's propagation and field parameters.
# No bell pulse contributes to growth in this bench.
from types import SimpleNamespace
C=SimpleNamespace(passo=.1,velocidade=.3,glut=.04,its=.06,contato=.02,
                  limiar_glut=.16,limiar_its=.12,expiracao_sinal=2.)
class PontaLivre:
    def __init__(self, posicao):
        self.posicao=posicao.copy()
        self.comprimento=0.
        self.fila=deque()
    def incidiu_na_origem(self,t,m):
        self.fila.append((t,m))
    def chegou_na_ponta(self,t):
        while self.fila:
            src,m=self.fila[0]
            if src>t or (t-src)*C.velocidade+1e-12<self.comprimento:break
            yield self.fila.popleft()

AX=np.vstack((np.eye(3),-np.eye(3)))
EX=.006 # mm/ms, velocidade instrumental da espinha
TOQUE=.004 # tolerância de geometria ainda provisória
MARCA=16. # ms, duração provisória, duas marcas independentes
PROPRIA=18. # ms, memória instrumental de liberação
CHUNK_FRAMES=6
GROWTH=.009 # mm/ms, só nesta bancada
SONDA=.02 # mm, amostragem cardinal
PULSOS=np.arange(0.,33.,1.1)
CENTRO=np.array([.150,.040,0.])
PONTOS=CENTRO+C.contato*AX
INICIAIS=[np.array([0.,0.,0.]),np.array([.004,.040,0.])]
BASES=[np.array([1.,.10,0.]),np.array([1.,-.12,0.])]

def campo(amostras, dados, t, r):
    if not dados or not len(amostras):return np.zeros(len(amostras))
    tmp=np.asarray(dados)
    q=tmp[:,1:4]
    d2=((amostras[:,None,:]-q[None,:,:])**2).sum(axis=2)
    kernel=np.maximum(1-d2/(r*r),0)**2
    assert (tmp[:,0]<=t+1e-9).all()
    return kernel@(tmp[:,4]*np.exp(-(t-tmp[:,0])/C.expiracao_sinal))

def simulate(*,gire=True,extension=True,its_enabled=True,collision=True,seed=SEED):
    corridor=Corredor(CENTRO,collision,seed)
    models=[PontaLivre(o) for o in INICIAIS]
    F=[deque((t,1.) for t in PULSOS),deque((t+.35,.81) for t in PULSOS)]
    traces=[[[None,*m.posicao.tolist()]] for m in models]
    extensions=[[] for _ in AX]; ext=np.zeros(len(AX))
    mark_u=np.full(len(AX),-np.inf);mark_p=np.full(2,-np.inf)
    hot_u=np.zeros(len(AX),dtype=bool); hot_p=np.zeros(2,dtype=bool)
    last=np.full(2,-np.inf); linked={}
    g,k=deque(),deque(); releases=[];its_releases=[]
    audit=[]; turn=[[],[]]; advances=[[],[]]; movements=[[],[]]
    duration=64.
    def log(t,kind,**kw):audit.append(dict(t_ms=round(t,6),type=kind,**kw))
    for frame in range(round(duration/C.passo)):
        t=round(frame*C.passo,8)
        for fifo in (g,k):
            while fifo and t-fifo[0][0]>=C.expiracao_sinal:fifo.popleft()
        # All receptor reads see only releases of previous steps.
        endpoint=PONTOS+ext[:,None]*AX
        sensed=campo(endpoint,g,t,C.glut)
        rec=sensed>=C.limiar_glut
        new=rec&~hot_u&(t-mark_u>=MARCA)
        hot_u=rec
        for j in np.flatnonzero(new):
            if not its_enabled:continue
            mark_u[j]=t
            # The receptor that encountered glutamate is the point of own ITS release.
            row=[t,*endpoint[j].tolist(),1.]
            k.append(row);its_releases.append(row)
            log(t,'ITS liberado',receptor=int(j),position=endpoint[j].tolist(),glutamate=float(sensed[j]))
        # Detection/decay is evaluated every .1ms; each extension commit is explicit.
        for j in np.flatnonzero(rec):
            if not extension or ext[j]>=.035:continue
            if not extensions[j]:extensions[j].append([t,*endpoint[j].tolist()])
            ext[j]=min(.035,ext[j]+EX*C.passo)
            extensions[j].append([round(t+C.passo,8),*(PONTOS[j]+ext[j]*AX[j]).tolist()])
        deposits=[]
        motion=[]
        for i,p in enumerate(models):
            if i in linked:continue
            if not np.isfinite(last[i]) and F[i] and F[i][0][0]<=t and traces[i][0][0] is None:traces[i][0][0]=round(F[i][0][0],8)
            while F[i] and F[i][0][0]<=t+1e-9:
                ts,m=F[i].popleft();p.incidiu_na_origem(ts,m)
            # Treat newly released ITS as visible to Upro on the next step, not this one.
            k_read=[x for x in k if x[0]<t]
            points=p.posicao+SONDA*AX
            sig_g=campo(points,g,t,C.glut)
            sig_k=campo(points,k_read,t,C.its)
            sees_its=max(sig_k)>=C.limiar_its
            if sees_its and not hot_p[i] and 0<t-last[i]<=PROPRIA and t-mark_p[i]>=MARCA:
                mark_p[i]=t;log(t,'Upro marcada',path=i,position=p.posicao.tolist(),its=float(max(sig_k)))
            hot_p[i]=sees_its
            for src,m in p.chegou_na_ponta(t):
                row=[t,*p.posicao.tolist(),m];deposits.append(row)
                log(t,'ponta livre libera glutamato',path=i,origin_ms=src,position=p.posicao.tolist(),magnitude=m)
                last[i]=t
            steering=.25*(sig_g[:3]-sig_g[3:])+(sig_k[:3]-sig_k[3:]) if gire else np.zeros(3)
            d=BASES[i]+steering
            if (frame+1)%CHUNK_FRAMES or traces[i][0][0] is None:continue
            motion.append((i,p.posicao.copy(),d))
        g.extend(deposits);releases.extend(deposits)
        for i,a,d in motion:
            p=models[i]
            trecho=GROWTH*CHUNK_FRAMES*C.passo
            b,hit,action,attempts=corridor.choose(i,a,d,p.comprimento,trecho)
            when=round(t+C.passo,8)
            if hit is not None:
                log(when,'barreira local',path=i,barreira=hit,acao=action,
                    position=b.tolist(),tentativas_rejeitadas=attempts,acrescimo_mm=float(np.linalg.norm(b-a)))
            if np.linalg.norm(b-a)<=1e-13:continue
            vlocal=b-a if collision else d
            angle=float(np.degrees(np.arccos(np.clip(np.dot(vlocal,BASES[i])/np.linalg.norm(vlocal)/np.linalg.norm(BASES[i]),-1,1))))
            turn[i].append(angle)
            # Read only physical geometry and local marks; do not give the tip a target ID.
            tips=PONTOS+ext[:,None]*AX
            v=b-a
            f=np.clip(((tips-a)@v)/np.dot(v,v),0,1)
            contact_points=a+f[:,None]*v
            dist=np.linalg.norm(tips-contact_points,axis=1)
            when=round(t+C.passo,8)
            for j in np.flatnonzero(dist<=TOQUE):
                valid=bool(mark_u[j]<mark_p[i] and when-mark_u[j]<MARCA and when-mark_p[i]<MARCA)
                log(when,'contato local',path=i,receptor=int(j),distance_mm=float(dist[j]),accepted=valid)
            rank=np.flatnonzero((dist<=TOQUE)&(mark_u<mark_p[i])&(when-mark_u<MARCA)&(when-mark_p[i]<MARCA))
            if len(rank)==1:
                j=rank[0];b=contact_points[j]
                linked[i]=int(j)
                log(when,'aceite local',path=i,receptor=int(j),position=b.tolist(),mark_uint=float(mark_u[j]),mark_upro=float(mark_p[i]))
            p.posicao=b.copy()
            p.comprimento+=float(np.linalg.norm(b-a))
            corridor.commit(i,a,b,p.comprimento)
            traces[i].append([when,*b.tolist()])
            movements[i].append([t,when,*a.tolist(),*b.tolist()])
    stats={x:y for x,y in Counter(e['type'] for e in audit).items()}
    return dict(schema='emergence.crescimento.v1',fixture='exploracao-local-colisao',duration_ms=duration,dt_ms=C.passo,chunk_ms=CHUNK_FRAMES*C.passo,soma_radius_mm=C.contato,skin_radius_mm=R_SKIN,shaft_radius_mm=R_SHAFT,seed=seed,
     growth_geometry=corridor.audit(),
     release=dict(radius_mm=C.glut,decay_ms=C.expiracao_sinal,expiry_ms=C.expiracao_sinal),
     its=dict(radius_mm=C.its,decay_ms=C.expiracao_sinal,expiry_ms=C.expiracao_sinal),
     paths=[dict(side=i,band=None,point=None,points=trail,steps=movements[i],max_turn_deg=max(turn[i],default=0.)) for i,trail in enumerate(traces)],
     releases=releases,its_releases=its_releases,extensions=[dict(unit=0,receptor=j,points=pts,length_mm=float(ext[j])) for j,pts in enumerate(extensions) if pts],
     units=[[0.,*CENTRO.tolist()]],audit=audit,summary=stats,
     controls=dict(steering=gire,extension=extension,its=its_enabled,collision=collision))
if __name__=='__main__':
    W=Path(__file__).resolve().parent
    runs={}
    ref=simulate(collision=False)
    for label,configuration in [('principal',{}),('sem-curva',{'gire':False}),('sem-espinha',{'extension':False}),('sem-its',{'its_enabled':False})]:
        r=simulate(**configuration)
        counts=Counter((e['barreira'],e['acao']) for e in r['audit'] if e['type']=='barreira local')
        runs[label]={'counts':{f'{b}/{a}':c for (b,a),c in counts.items()},'summary':r['summary'],'geometry':r['growth_geometry']}
        if label=='principal':
            r.update(focus_mm=[.15,.02,0],world='local-fixture',camera_span_mm=.33)
            (W/'traco-completo.json').write_text(json.dumps(r,allow_nan=False,separators=(',',':'))+'\n')
            r['events']=[e for e in r.pop('audit') if e['type']=='barreira local']
            for p in r['paths']:del p['steps']
            (W/'exploracao-local-colisao.json').write_text(json.dumps(r,allow_nan=False,separators=(',',':'))+'\n')
    runs['controle-sem-barreira']={'summary':ref['summary'],'geometry':ref['growth_geometry']}
    (W/'resumo.json').write_text(json.dumps(runs,indent=2,ensure_ascii=False)+'\n')
    print(json.dumps(runs,indent=2,ensure_ascii=False))
