"""Matriz de estímulos sintéticos não musicais para calibrar o cubo auditivo.
V18 preservada: filtros, pontos, reservas e motor sem alterações. Cena
original, uma fonte próxima, dois microfones em relógio comum. A pressão
de entrada tem nível físico PRESCRITO; não normalizamos cada estímulo a
85 dB, o que apagaria a variável intensidade.
"""
import array,hashlib,itertools,json,pathlib,sys
import numpy as np
from scipy.io import wavfile
H=pathlib.Path(__file__).resolve().parent
ROOT=H.parents[2];V18=ROOT/"toy-experiments/v18/borda";sys.path.insert(0,str(V18))
import cena,coclea,pontos,motor
import subprocess
EXPECTED={"cena.py":"e33e8bfe2cf1837e72f14627bb9edd90e44838c1","coclea.py":"b58ccbd0583f898b7627946aa76071d03a365f4d","pontos.py":"240de93d748508f2cf4041927a6a2613267cfe4a","motor.py":"275bf73841ff82f41c0f160437dd1e08230a8bfd","calibracao.json":"2c661ee2e376f1da84f7576451fa9167c38c9e0f"}
for f,s in EXPECTED.items():assert subprocess.check_output(["git","hash-object",str(V18/f)],text=True).strip()==s
OUT=H/"aquisicao";OUT.mkdir(exist_ok=True)
SR=48000;PRE=.05;POST=.08;CAP=64
TONS=(220.,330.,440.)
PROFILES={"seno":[(1,1.)],"harmonico":[(1,1.),(2,.6),(3,.35),(4,.18),(5,.12)],"sem_fundamental":[(2,.6),(3,.35),(4,.18),(5,.12)]}
LEVELS=(65.,75.,85.);DURS=(.25,.55)
CASES=[dict(id=i,f0=f,timbre=t,nivel_db=lev,duracao_s=dur) for i,(f,t,lev,dur) in enumerate(itertools.product(TONS,PROFILES,LEVELS,DURS))]
PROPS=("R","I","L","M","N","P")
TRIPLES=list(itertools.combinations(range(6),3));BINS=64;NAMES=["".join(PROPS[i] for i in trip) for trip in TRIPLES]
# Bordas congeladas, agrupáveis por fatores de 2 para 32 e 16 bins.
# I em escala log (0,2 a 40 ms), os demais em escalas lineares.
IE=np.geomspace(.2,40.,BINS+1)
par=json.loads((V18/"calibracao.json").read_text())["parametros"];P=pontos.construir();caps=[len(p["limiar_db"]) for p in P];base=np.r_[0,np.cumsum(caps)]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def source(c):
    n=round((PRE+c["duracao_s"]+POST)*SR);x=np.zeros(n);t=np.arange(round(c["duracao_s"]*SR))/SR
    ramp=.010;env=np.minimum(np.minimum(t/ramp,(c["duracao_s"]-t)/ramp),1).clip(0,1);env=env*env*(3-2*env)
    y=sum(a*np.sin(2*np.pi*h*c["f0"]*t) for h,a in PROFILES[c["timbre"]])*env
    x[round(PRE*SR):round(PRE*SR)+len(t)]=y
    # Calibração física a partir da regra RMS 125 ms da V18,
    # intensidade prescrita por condição, uma fonte próxima.
    o=cena.ouvidos([(x,cena.NEAR)])
    W=round(.125*SR);rms={}
    for k,v in o.items():
        cs=np.r_[0,np.cumsum(v*v)];rms[k]=float(np.sqrt(np.maximum((cs[W:]-cs[:-W])/W,0)).max())
    g=cena.P_REF*10**(c["nivel_db"]/20)/max(rms.values())
    mic={k:v*g for k,v in o.items()}
    spl={k:20*np.log10(r*g/cena.P_REF) for k,r in rms.items()}
    assert abs(max(spl.values())-c["nivel_db"])<1e-8
    return x*g,mic,spl
def near(a,b):
    j=np.searchsorted(b,a);lo=np.maximum(j-1,0);hi=np.minimum(j,len(b)-1)
    return np.where(abs(a-b[lo])<=abs(a-b[hi]),lo,hi)
def mutual(a,b):
    if len(a)==0 or len(b)==0:return np.empty(0,np.int64),np.empty(0)
    j=near(a,b);rev=near(b,a);ii=np.flatnonzero(rev[j]==np.arange(len(a)));d=(b[j[ii]]-a[ii])*1000
    valid=np.abs(d)<=1.;return ii[valid],d[valid]
def recruitment(points,nms,cap):
    # Fração de pontos distintos com >=1 incidência nos 10 ms anteriores,
    # excluindo o próprio bucket atual; não confundir com magnitude.
    change=np.zeros(nms+12,np.int32)
    for t,m in points:
        if not len(t):continue
        start=np.clip(np.floor(t*1000).astype(int)+1,0,nms+1)
        # União de intervalos de ocupação por ponto, sem dupla contagem.
        split=np.flatnonzero(np.diff(start)>10)+1
        first=np.r_[0,split];last=np.r_[split-1,len(start)-1]
        np.add.at(change,start[first],1);np.add.at(change,start[last]+10,-1)
    return np.cumsum(change)[:nms]/cap
def binlin(v,a,b):return np.clip(np.floor((v-a)/(b-a)*BINS).astype(np.int64),0,BINS-1).astype(np.uint8)
def run(c):
    d=OUT/f"caso-{c['id']:02d}";d.mkdir(exist_ok=True)
    x,mic,spl=source(c);wavfile.write(d/"fonte.wav",SR,x.astype(np.float32))
    nivel=cena.nivel_reflexo(mic);aten=coclea.atenuacao_reflexo(nivel)
    per={};raw_t=[];raw_k=[];raw_m=[];raw_b=[];raw_e=[];summary_ear={}
    for e,ear in enumerate(("esq","dir")):
        bd=motor.Borda(P,par);D=coclea.comando(mic[ear],reflexo_db=aten);events=bd.rodar(D,0.,cap=2_000_000);del D
        total=sum(len(t) for t,k,m in events)
        assert int(bd.cont[:,1].sum())==total
        for b,(t,k,m) in enumerate(events):
            o=np.lexsort((t,k));ts=t[o];ms=m[o];ks=k[o]
            cuts=np.searchsorted(ks,np.arange(caps[b]+1))
            per[e,b]=[(ts[cuts[p]:cuts[p+1]],ms[cuts[p]:cuts[p+1]]) for p in range(caps[b])]
            raw_t.append(t);raw_k.append(k.astype(np.uint16));raw_m.append(m)
            raw_b.append(np.full(len(t),b,np.uint8));raw_e.append(np.full(len(t),e,np.uint8))
        summary_ear[ear]={"total":total,"contadores":bd.cont.sum(axis=0).tolist()}
        del events,bd
    t=np.concatenate(raw_t);k=np.concatenate(raw_k);m=np.concatenate(raw_m);b=np.concatenate(raw_b);e=np.concatenate(raw_e)
    assert len(t)==sum(v["total"] for v in summary_ear.values())
    np.savez_compressed(d/"incidencias.npz",t=t,k=k,m=m,b=b,e=e)
    # Janela temporal fixa após onset, igual para ambas as durações.
    early=(t>=PRE+.020)&(t<PRE+.120);late=(t>=PRE+.120)&(t<PRE+.220)
    def fixed(mask):
        y=m[mask]; family=(base[b[mask]]+k[mask])*2+e[mask]
        return {"incidencias":int(mask.sum()),"origens":int(np.unique(family).size),
                "M_media":float(y.mean()) if len(y) else None,"M_mediana":float(np.median(y)) if len(y) else None}
    early_stats=fixed(early);late_stats=fixed(late)
    # Retain observations of active emission duration anchored to local
    # gap, not to the ground-truth stimulus boundaries.
    nms=int(np.ceil(len(x)/SR*1000))+1
    feats=[];fam=[];anchor_totals=0
    for b in range(64):
        for e in (0,1):
            N=recruitment(per[e,b],nms,caps[b])
            for p,(a,mags) in enumerate(per[e,b]):
                if len(a)<2:continue
                dt=np.r_[np.nan,np.diff(a)*1000];valid=(dt>=IE[0])&(dt<IE[-1])
                ix0=np.arange(len(a));first=np.maximum.accumulate(np.where(np.r_[True,np.diff(a)>.025],ix0,0));persistence=a-a[first]
                # Fixed set of candidate destination origins per anchor,
                # no musical labels: opposite ear same band and relative
                # rank in a different band in both ears, ±4 by point rank.
                off=4 if p%2==0 else -4;bb=b+off
                if not 0<=bb<64:bb=b-off
                q=min(caps[bb]-1,int((p+.5)*caps[bb]/caps[b]))
                dest=[(1-e,b,p),(e,bb,q),(1-e,bb,q)]
                used=[]
                for te,tb,tk in dest:
                    ix,lag=mutual(a,per[te,tb][tk][0]);ok=valid[ix];ix=ix[ok];lag=lag[ok]
                    if not len(ix):continue
                    used.append(ix)
                    # Each row is one tested relation; each origin family
                    # contributes at most once per projected voxel below.
                    A=np.column_stack((np.full(len(ix),b,np.uint8),
                      np.clip(np.searchsorted(IE,dt[ix],side="right")-1,0,BINS-1).astype(np.uint8),
                      binlin(lag,-1,1),binlin(mags[ix],0,1),
                      binlin(N[np.clip(np.floor(a[ix]*1000).astype(int),0,nms-1)],0,1),
                      binlin(persistence[ix],0,.7)))
                    feats.append(A);fam.append(np.full(len(ix),base[b]+p,np.int64))
                if used:anchor_totals+=len(np.unique(np.concatenate(used)))
    features=np.concatenate(feats,axis=0) if feats else np.empty((0,6),np.uint8)
    origins=np.concatenate(fam) if fam else np.empty(0,np.int64)
    assert len(features)==len(origins)
    # Compare every triplet on exact same retained observations.
    hist=np.empty((len(TRIPLES),BINS,BINS,BINS),np.uint16)
    for j,(a,b,c2) in enumerate(TRIPLES):
        ix=(features[:,a].astype(np.int64)*BINS+features[:,b])*BINS+features[:,c2]
        keys=np.unique(origins*(BINS**3)+ix)
        h=np.bincount(keys%(BINS**3),minlength=BINS**3)
        assert h.max(initial=0)<=sum(caps)
        hist[j]=h.reshape(BINS,BINS,BINS)
    np.savez_compressed(d/"tripletos.npz",hist=hist)
    info={**c,"fs":SR,"source_sha":sha(d/"fonte.wav"),"inc_sha":sha(d/"incidencias.npz"),"componentes_hz":[h*c["f0"] for h,_ in PROFILES[c["timbre"]]],
          "nivel_dos_ouvidos_db":spl,"incidencias":len(t),"ancoras":anchor_totals,"relacoes":len(features),"orelhas":summary_ear,
          "early_100ms":early_stats,"late_100ms":late_stats,
          "duracao_atividade_observada_s":float(t.max()-t.min()) if len(t) else 0,
          "tripletos":NAMES,"eixos":{"R":"faixa ERB","I":"intervalo intraorigem, log 0,2–40ms","L":"defasagem interorigem ±1ms","M":"magnitude repassada 0–1","N":"fração recrutada últimos 10ms, banda/orelha","P":"persistência após lacuna de >25ms, 0–0,7s"},
          "origem_familia":"faixa e índice; duas orelhas conservadas no dado bruto","cand":"mesma faixa ou outra faixa ±4 por paridade; posição relativa de ponto; ambas orelhas; pares mutuamente próximos",
          "v18_blobs":EXPECTED,"numpy":np.__version__}
    (d/"caso.json").write_text(json.dumps(info,ensure_ascii=False,indent=2)+"\n")
    print(c["id"],len(t),anchor_totals,len(features),early_stats,flush=True)
    del per,features,origins,hist,t,k,m,b,e
if __name__=="__main__":
    shard=int(sys.argv[1]);shards=int(sys.argv[2])
    for c in CASES:
        if c["id"]%shards==shard:run(c)
