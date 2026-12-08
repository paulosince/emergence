"""Single acoustic presentation in 2×2×3 m room with first reflections."""
import hashlib,json,sys,subprocess
from pathlib import Path
import numpy as np
from scipy.signal import correlate,correlation_lags
from scipy.io import wavfile
B=Path(sys.argv[1]); A=Path(sys.argv[2]); select=Path(sys.argv[3]); sys.path.insert(0,str(B))
import cena,coclea,pontos,motor
FS=cena.FS
dt=60.0
FADE=3.0
tail=.10
sel=sorted({(int(b),int(p)) for b,p,*_ in json.loads(select.read_text())["events"]})
raw=subprocess.check_output(["ffmpeg","-v","error","-i",str(A),"-t",str(dt),"-ar",str(FS),"-ac","2","-f","f32le","-"])
mono=np.frombuffer(raw,dtype="<f4").reshape(-1,2).astype(float).mean(axis=1)
assert len(mono)==round(dt*FS)
envelope=np.ones(len(mono))
envelope[-round(FADE*FS):]=.5*(1+np.cos(np.linspace(0,np.pi,round(FADE*FS))))
x=np.pad(mono*envelope,(0,round(tail*FS)))
def room(x,pos):
    ans=[]
    for ang in cena.EARS.values():
        y=np.zeros_like(x)
        for a in (0.,2.):
            for yy,z,w in [(1,.355,1),(-1,.355,.26),(3,.355,.26),(1,-.355,.26),(1,5.645,.26)]:
                v=np.array([a,yy,z])-pos;d=np.linalg.norm(v)
                rel=(np.degrees(np.arctan2(v[0],v[1]))-ang+180)%360-180
                y+=w*cena.atrasar(cena.sombra(x,rel),d/cena.C+cena.woodworth(rel))/(d*np.sqrt(2))
        ans.append(y)
    return ans
N=6000
def rms(v):
    cs=np.r_[0,np.cumsum(v*v)]
    return np.sqrt(np.max(np.maximum(0,cs[N:]-cs[:-N]))/N)
cal=np.pad(mono[:3*FS],(0,round(tail*FS)))
gain=cena.P_REF*10**(85/20)/max(map(rms,room(cal,np.array([1.,1.,.355]))))
mic=np.asarray(room(x,np.array([.6,1.,.355])))*gain
def sha(x):return hashlib.sha256(x).hexdigest()
p=pontos.construir(); calib=json.loads((B/'calibracao.json').read_text())['parametros']
events=[];counts=[];levels=[]
by_band={b:np.array([k for bb,k in sel if bb==b],dtype=int) for b in range(64)}
subset=[{k:p[b][k][by_band[b]] for k in ("limiar_db","area","refr")} for b in range(64)]
# Each point owns its state in the V18 kernel. Confirm exact parity on the first
# 250 ms with the full transducer, then execute only the predeclared points.
for v in mic:
    cb=coclea.CocleaContinua(); bo=motor.Borda(subset,calib)
    n=int(np.ceil(len(v)/FS*60))+1
    ll=np.zeros((n,64)); lines=[]; cc=np.zeros(64,dtype=int)
    atenuacao=coclea.atenuacao_reflexo(cena.nivel_reflexo({'local':v}))
    step=2*FS
    for i in range(0,len(v),step):
        sl=slice(i,min(i+step,len(v)))
        D=cb.processar(v[sl],atenuacao[:,sl]); ev=bo.rodar(D,i/FS,cap=18000)
        if i==0:
            full=motor.Borda(p,calib).rodar(D[:,:FS//4],0.,cap=500000)
            check=motor.Borda(subset,calib).rodar(D[:,:FS//4],0.,cap=18000)
            for b,k in sel:
                t,ps,m=full[b]; u,qs,z=check[b]; f=ps==k; h=qs==np.flatnonzero(by_band[b]==k)[0]
                assert np.array_equal(t[f],u[h]) and np.array_equal(m[f],z[h]), (b,k)
        for b,(ts,ps,ms) in enumerate(ev):
            cc[b]+=len(ts)
            z=np.minimum(n-1,(ts*60).astype(int)); ll[:,b]+=np.bincount(z,weights=ms,minlength=n)
            lines.extend([[b,int(by_band[b][k]),float(t*1000),float(m)] for k,t,m in zip(ps,ts,ms) if m>0])
    lines.sort(key=lambda t:t[2]);events.append(lines)
    counts.append(cc.tolist());levels.append(ll)
    print('ear',len(lines),sum(counts[-1]),flush=True)
assert events[0]!=events[1]
c=correlate(*mic,method='fft');l=correlation_lags(len(x),len(x));valid=np.flatnonzero(abs(l)<FS*.025); delay=l[valid][c[valid].argmax()]*1000/FS
wave=np.rint(mic.T/np.max(np.abs(mic))*.85*32767).astype('<i2')
wavfile.write('sala.wav',FS,wave)
mags=np.asarray(levels)
level=np.clip(np.log1p(mags)/np.log1p(mags.max()),0,1).round(4)
d=dict(obra="Rondó alla turca",excerpt_s=[0,dt],source_sha=sha(A.read_bytes()),source_fade_s=FADE,scope="seis pontos por cóclea",parity_first_s=.25,events_by_ear=events,events=[*events[0],*events[1]],
    counts=counts,positions_m=dict(head=[.6,1,.355],left=[0,1,.355],right=[2,1,.355]),mic_sha256=[sha(v.tobytes()) for v in mic],
    rms_db=[20*np.log10(rms(y)/cena.P_REF) for y in mic],delay_xcorr_E_minus_D_ms=delay,green=level[:, :, [b for b in range(64) if len(by_band[b])]].tolist(),green_bands=[b for b in range(64) if len(by_band[b])],green_fps=60,
    audio_s=len(x)/FS,room_audio_sha=sha(Path('sala.wav').read_bytes()))
Path('sala.json').write_text(json.dumps(d,separators=(',',':'),allow_nan=False))
print(d['rms_db'],delay,len(x)/FS)
