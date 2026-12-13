"""Reproduz as pressões em Pa do Rondó V20.3, antes de qualquer seleção."""
import hashlib
import sys
import subprocess
from pathlib import Path
import numpy as np

if len(sys.argv) != 4:
    raise SystemExit("Uso: pressao-mozart.py BORDA RONDO_INTEGRO.mp3 MIC_PA.npy")
B,A,saida = map(Path,sys.argv[1:])
if hashlib.sha256(A.read_bytes()).hexdigest() != "afdf19832320787593789dbe9f512f715be5be01b6bce95a4cf29c4a943c0e12":
    raise ValueError("Áudio não é a gravação integral de referência do Rondó")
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
expected=["cb992a473e31e664b7c639450de06e1759cb161b9bfda7369ba98cbc9da95406","2ab50d2acac6aa417fd6b35b6e7fffadd2fc31a8cdbb8fe1d37d9eadf99d7f1a"]
got=[sha(v.tobytes()) for v in mic]
print(got,flush=True)
if got!=expected:raise ValueError("Reprodução não corresponde às pressões aprovadas.")
with saida.open("xb") as f:np.save(f,mic,allow_pickle=False)
