#!/usr/bin/env python3
"""V20.3 visual-only audit: native V18 transduction over all points.
Args: historical sala-minuto/entrada.py, V18 borda dir, source MP3,
historical 6-point selection JSON, output dir. Run with NUMBA_CACHE_DIR."""
import gzip,json,hashlib,sys,time
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from scipy.signal import windows
legacy,B,A,selection,out=map(Path,sys.argv[1:6])
out.mkdir(parents=True,exist_ok=True)
def sha(x):return hashlib.sha256(x).hexdigest()
# Reuse historical room/fade/calibration verbatim, without its sampled runner.
source=legacy.read_text().split("p=pontos.construir();",1)[0]
assert "mic=np.asarray(room" in source
ns={"__name__":"v203_acoustics"}
argv=sys.argv
sys.argv=[str(legacy),str(B),str(A),str(selection)]
try:exec(compile(source,str(legacy),"exec"),ns)
finally:sys.argv=argv
cena,coclea,pontos,motor,mic,FS,sel=(ns[k] for k in ("cena","coclea","pontos","motor","mic","FS","sel"))
assert FS==48000
assert sha(A.read_bytes())=="afdf19832320787593789dbe9f512f715be5be01b6bce95a4cf29c4a943c0e12"
wav=out/"sala.wav"
wavfile.write(wav,FS,np.rint(mic.T/np.max(np.abs(mic))*.85*32767).astype("<i2"))
room=sha(wav.read_bytes())
assert room=="44ffb7671784ac6286ac0dddbece3e49594565dd4f379c1765bae1c78541f7a6"
p=pontos.construir()
capacity=np.array([len(b["limiar_db"]) for b in p])
assert len(capacity)==64 and capacity.sum()==21731
fps=60
audio_s=mic.shape[1]/FS
NF=int(np.ceil(audio_s*fps))
meta=dict(schema="emergence.v20.3.transducao.v1",green_fps=fps,audio_s=audio_s,
    source_sha=sha(A.read_bytes()),room_audio_sha=room, source_fade_s=3,
    mic_sha256=[sha(v.tobytes()) for v in mic],capacidade_por_faixa=capacity.tolist(),
    legacy_sha256=sha(legacy.read_bytes()),borda_sha256={f:sha((B/f).read_bytes())
      for f in ("cena.py","coclea.py","pontos.py","motor.py","calibracao.json")},
    positions_m={"head":[.6,1,.355],"left":[0,1,.355],"right":[2,1,.355]})
def emit(filename,data):
    payload=json.dumps(data,separators=(",",":"),allow_nan=False).encode()
    (out/filename).write_bytes(gzip.compress(payload,compresslevel=9,mtime=0))

# Exact microphone pressure replay, projected to 64 ERB bands using the V18
# observer's Hann-window STFT; this orange/purple layer is NOT incidences.
fc=coclea.centros()
# V18 centers are on the ERB-rate axis.
erb=lambda h:21.4*np.log10(1+.00437*h)
inv=lambda e:(10**(e/21.4)-1)/.00437
ec=erb(fc)
edges=inv(np.r_[ec[0]-(ec[1]-ec[0])/2,(ec[:-1]+ec[1:])/2,ec[-1]+(ec[-1]-ec[-2])/2])
NFFT=4096; win=windows.hann(NFFT,sym=True)
fgrp=np.searchsorted(edges,np.fft.rfftfreq(NFFT,1/FS),side="right")-1
keep=(fgrp>=0)&(fgrp<64)
frames=(np.arange(NF)+.5)*FS/fps
spectrum=[]; broadband=[]
for v in mic:
    x=np.pad(v,(NFFT//2,NFFT//2+1))
    db=np.empty((NF,64)); spl=np.empty(NF)
    for j in range(0,NF,128):
        take=np.rint(frames[j:j+128]).astype(int)[:,None]+np.arange(NFFT)[None,:]
        power=2*np.abs(np.fft.rfft(x[take]*win,axis=-1))**2/(NFFT*np.sum(win*win))
        dose=np.asarray([np.bincount(fgrp[keep],weights=row[keep],minlength=64) for row in power])
        db[j:j+len(power)]=10*np.log10(dose+1e-30)-20*np.log10(cena.P_REF)
        spl[j:j+len(power)]=10*np.log10(power.sum(axis=1)+1e-30)-20*np.log10(cena.P_REF)
    spectrum.append(np.rint(np.clip(db,0,90)*255/90).astype(np.uint8).ravel().tolist())
    broadband.extend(np.rint(np.clip(spl,0,90)*255/90).astype(np.uint8).tolist())
emit("v203-som-real.json.gz",{**meta,"som":spectrum,"CAN":broadband})
print("WAV equal and measured 64-band microphone data ready",flush=True)

calib=json.loads((B/"calibracao.json").read_text())["parametros"]
by_band={b:np.array([k for bb,k in sel if bb==b],dtype=int) for b in range(64)}
subset=[{k:p[b][k][by_band[b]] for k in ("limiar_db","area","refr")} for b in range(64)]
levels=[];report=[];start=time.perf_counter()
for side,m in enumerate(mic):
    cb=coclea.CocleaContinua()
    full=motor.Borda(p,calib); check=motor.Borda(subset,calib)
    at=coclea.atenuacao_reflexo(cena.nivel_reflexo({"local":m}))
    mag=np.zeros((NF,64)); event_counts=np.zeros(64,np.int64); sampled=0
    dose_counts=np.zeros((NF,64),np.int64)
    seen=[np.zeros(k,dtype=bool) for k in capacity]
    for i in range(0,len(m),2*FS):
        sl=slice(i,min(i+2*FS,len(m)))
        D=cb.processar(m[sl],at[:,sl])
        ev=full.rodar(D,i/FS,cap=500000)
        small=check.rodar(D,i/FS,cap=18000)
        for b,(t,k,magn) in enumerate(ev):
            mask=np.isin(k,by_band[b])
            a,ks,z=small[b]
            assert np.array_equal(t[mask],a) and np.array_equal(k[mask],by_band[b][ks]) and np.array_equal(magn[mask],z)
            sampled+=int(np.count_nonzero(z>0))
            valid=magn>0
            t=t[valid]; k=k[valid]; magn=magn[valid]
            event_counts[b]+=len(t);seen[b][k]=True
            frame=np.clip(np.floor(t*fps).astype(int),0,NF-1)
            mag[:,b]+=np.bincount(frame,weights=magn,minlength=NF)
            dose_counts[:,b]+=np.bincount(frame,minlength=NF)
        if i%(10*FS)==0:
            print(side,i/FS,int(event_counts.sum()),round(time.perf_counter()-start,1),flush=True)
    active=[int(x.sum()) for x in seen]
    assert sampled==[65662,65595][side],sampled
    report.append(dict(incidencias_por_faixa=event_counts.tolist(),pontos_ativos_por_faixa=active,
        incidencias_totais=int(event_counts.sum()),pontos_ativos=sum(active),faixas_ativas=int(np.count_nonzero(active)),
        incidencia_amostrada_piloto=sampled))
    levels.append(mag/capacity[None,:])
arr=np.asarray(levels)
p99=np.percentile(arr[arr>0],99)
assert p99>0
green=np.power(np.clip(arr/p99,0,1),.85).round(5).tolist()
emit("v203-transducao-todas.json.gz",{**meta,"green":green,"som":spectrum,"CAN":broadband,"audit":report,
    "green_bands":list(range(64)),"visual_only":True,"green_reference_p99":float(p99),"parity_s":audio_s})
(out/"report.json").write_text(json.dumps({**meta,"audit":report,"tempo_parede_s":time.perf_counter()-start},indent=2))
print(json.dumps(report),flush=True)
