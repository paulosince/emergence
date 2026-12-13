"""V20.4: 60 s do Rondó Mutopia em sala, antes de qualquer seleção."""
import hashlib
import sys
import subprocess
from pathlib import Path
import numpy as np

if len(sys.argv) != 4:
    raise SystemExit("Uso: pressao-mozart.py BORDA RONDO_MUTOPIA.ogg MIC_PA.npy")
B,A,saida = map(Path,sys.argv[1:])
if hashlib.sha1(A.read_bytes()).hexdigest() != "4b45833ed0f64f0903f28f004677a972509d88b7":
    raise ValueError("Fonte do Rondó Mutopia não confere com a publicação")
sys.path.insert(0,str(B.resolve()))
import cena

FS=cena.FS
dt=60.0
FADE=3.0
tail=.10
raw=subprocess.check_output(["ffmpeg","-v","error","-i",str(A),"-t",str(dt),"-ar",str(FS),"-ac","2","-f","f32le","-"])
mono=np.frombuffer(raw,dtype="<f4").reshape(-1,2).astype(float).mean(axis=1)
if len(mono)!=round(dt*FS):raise ValueError("Áudio mais curto que a apresentação original")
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
assert np.isfinite(mic).all() and not np.array_equal(mic[0],mic[1])
import json
from scipy.signal import correlate, correlation_lags
cc=correlate(mic[0],mic[1],method="fft")
lags=correlation_lags(*map(len,mic))
near=np.flatnonzero(np.abs(lags)<FS*.025)
meta=dict(obra="Rondó alla turca, K.331",gravacao="Mutopia/Wikimedia, sintetizada",
          fonte="https://commons.wikimedia.org/wiki/File:Rondo_Alla_Turka.ogg",
          fonte_sha256=sha(A.read_bytes()),excerto_s=[0,dt],fade_s=FADE,cauda_s=tail,
          robo_m=[.6,1.,.355],caixas_m=[[0.,1.,.355],[2.,1.,.355]],
          distancia_m=[.6,1.4],mic_sha256=[sha(v.tobytes()) for v in mic],
          pico_rms_db=[20*np.log10(rms(v)/cena.P_REF) for v in mic],
          atraso_xcorr_E_menos_D_ms=float(1000*lags[near[np.argmax(cc[near])]]/FS))
saida.with_name("sala-v20.4.json").write_text(json.dumps(meta,indent=2,allow_nan=False)+"\n")
print(json.dumps(meta),flush=True)
with saida.open("xb") as f:np.save(f,mic,allow_pickle=False)
