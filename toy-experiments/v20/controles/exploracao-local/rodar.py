"""Bancada instrumental em mm e ms: NÃO é replay anatômico."""
from pathlib import Path
import json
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

def simulate(*,gire=True,extension=True,its_enabled=True):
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
            a=p.posicao.copy()
            trecho=GROWTH*CHUNK_FRAMES*C.passo
            p.posicao+=trecho*d/np.linalg.norm(d)
            p.comprimento+=trecho
            b=p.posicao.copy()
            if np.linalg.norm(b-a)>1e-13:
                theta=float(np.degrees(np.arccos(np.clip(np.dot(d,BASES[i])/np.linalg.norm(d)/np.linalg.norm(BASES[i]),-1,1))))
                turn[i].append(theta)
                advances[i].append([t,round(t+C.passo,8),*a.tolist(),*b.tolist(),theta])
                motion.append((i,a,b))
        g.extend(deposits);releases.extend(deposits)
        for i,a,b in motion:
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
                j=rank[0];b=contact_points[j];models[i].posicao=b.copy()
                models[i].comprimento-=float(np.linalg.norm(v)-np.linalg.norm(b-a))
                linked[i]=int(j)
                log(when,'aceite local',path=i,receptor=int(j),position=b.tolist(),mark_uint=float(mark_u[j]),mark_upro=float(mark_p[i]))
            traces[i].append([when,*b.tolist()])
            movements[i].append([t,when,*a.tolist(),*b.tolist()])
    stats={x:y for x,y in Counter(e['type'] for e in audit).items()}
    return dict(schema='emergence.crescimento.v1',fixture='bancada local instrumental: Uint existente e entradas sintéticas; não atlas, não áudio, não campanha V20',duration_ms=duration,dt_ms=C.passo,chunk_ms=CHUNK_FRAMES*C.passo,soma_radius_mm=C.contato,
     release=dict(radius_mm=C.glut,decay_ms=C.expiracao_sinal,expiry_ms=C.expiracao_sinal),
     its=dict(radius_mm=C.its,decay_ms=C.expiracao_sinal,expiry_ms=C.expiracao_sinal),
     paths=[dict(side=i,band=None,point=None,points=trail,steps=movements[i],max_turn_deg=max(turn[i],default=0.)) for i,trail in enumerate(traces)],
     releases=releases,its_releases=its_releases,extensions=[dict(unit=0,receptor=j,points=pts,length_mm=float(ext[j])) for j,pts in enumerate(extensions) if pts],
     units=[[0.,*CENTRO.tolist()]],audit=audit,summary=stats,
     controls=dict(steering=gire,extension=extension,its=its_enabled))
if __name__=='__main__':
    W=Path(__file__).resolve().parent
    for tag,kwargs in [('principal',{}),('sem-curva',{'gire':False}),('sem-espinha',{'extension':False}),('sem-its',{'its_enabled':False})]:
        r=simulate(**kwargs)
        print(tag,r['summary'],[round(p['max_turn_deg'],1) for p in r['paths']],[(e['receptor'],round(e['length_mm'],5)) for e in r['extensions']],flush=True)
        (W/(tag+'.json')).write_text(json.dumps(r,allow_nan=False,separators=(',',':')))
        for p in r['paths']:del p['steps']
        r.pop('audit')
        r.update(focus_mm=[.15,.02,0],world='local-fixture',camera_span_mm=.33)
        (W/(tag+'-replay.json')).write_text(json.dumps(r,allow_nan=False,separators=(',',':')))
