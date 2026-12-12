#!/usr/bin/env python3
"""V20.3 native V18 transduction audit, plus optional first positive incidence.
Args: historical sala-minuto/entrada.py, V18 borda dir, source MP3,
historical 6-point selection JSON, output dir, [--primeiras-incidencias].
Run with NUMBA_CACHE_DIR. Use an isolated output directory per input."""
import gzip,json,hashlib,sys,time
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from scipy.signal import windows
legacy,B,A,selection,out=map(Path,sys.argv[1:6])
out.mkdir(parents=True,exist_ok=True)
primeiras="--primeiras-incidencias" in sys.argv[6:]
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
# Each worker evolves independent cochlear bands in the original ear. The
# same microphone history is used by every worker; no time chunk resets.
from concurrent.futures import ProcessPoolExecutor
from multiprocessing import get_context
import os
start=time.perf_counter()
JOBS=int(os.environ.get("V203_WORKERS","8"))
groups=max(1,JOBS//2)
# Most of the reflective memory is an independent function of sample; generate
# on demand from the same continuously smoothed level for each ear.
reflex=[cena.nivel_reflexo({"local":m}) for m in mic]
def run_group(spec):
    side,from_band=spec
    cols=np.arange(from_band,64,groups)
    suffix="-primeiras-v1" if primeiras else ""
    name=out/f"borda-grupo-{groups}-{side}-{from_band}{suffix}.npz"
    if name.exists():
        checkpoint=np.load(name)
        return side,cols,checkpoint["mag"],checkpoint["event_counts"],checkpoint["active"].tolist(),int(checkpoint["sampled"]),checkpoint["primeiras_linhas"] if primeiras else None
    m=mic[side]
    cb=coclea.CocleaContinua()
    full=motor.Borda([p[b] for b in cols],calib)
    check=motor.Borda([subset[b] for b in cols],calib)
    mag=np.zeros((NF,len(cols)))
    event_counts=np.zeros(len(cols),np.int64)
    sampled=0; seen=[np.zeros(capacity[b],dtype=bool) for b in cols]
    if primeiras:
        first_t=[np.full(capacity[b],np.nan) for b in cols]
        first_m=[np.full(capacity[b],np.nan,dtype=np.float32) for b in cols]
        per_pt=[np.zeros(capacity[b],np.int64) for b in cols]
    for i in range(0,len(m),2*FS):
        sl=slice(i,min(i+2*FS,len(m)))
        # Keep original V18 filter coefficients, order and state for each band.
        D=cb.processar(m[sl],coclea.atenuacao_reflexo(reflex[side][sl]))[cols]
        ev=full.rodar(D,i/FS,cap=500000)
        small=check.rodar(D,i/FS,cap=18000)
        for kidx,((t,k,magn),(a,ks,z)) in enumerate(zip(ev,small)):
            b=int(cols[kidx]); mask=np.isin(k,by_band[b])
            assert np.array_equal(t[mask],a) and np.array_equal(k[mask],by_band[b][ks]) and np.array_equal(magn[mask],z)
            sampled+=int(np.count_nonzero(z>0))
            valid=magn>0; t=t[valid]; k=k[valid]; magn=magn[valid]
            event_counts[kidx]+=len(t)
            if primeiras:
                # Native events for one point are emitted in sample order.
                novel=np.flatnonzero(~seen[kidx][k])
                pts,ix=np.unique(k[novel],return_index=True)
                first_t[kidx][pts]=t[novel[ix]]
                first_m[kidx][pts]=magn[novel[ix]]
                per_pt[kidx]+=np.bincount(k,minlength=capacity[b])
            seen[kidx][k]=True
            frame=np.clip(np.floor(t*fps).astype(int),0,NF-1)
            mag[:,kidx]+=np.bincount(frame,weights=magn,minlength=NF)
    active=[int(x.sum()) for x in seen]
    print("complete",side,from_band,int(event_counts.sum()),round(time.perf_counter()-start,1),flush=True)
    temp=name.with_suffix(".tmp")
    rows=None
    extra={}
    if primeiras:
        cols_rows=[]
        for j,b in enumerate(cols):
            pts=np.flatnonzero(seen[j])
            assert len(pts)==active[j] and per_pt[j].sum()==event_counts[j]
            assert np.all(np.isfinite(first_t[j][pts]) & (first_m[j][pts]>0))
            cols_rows.append(np.column_stack((np.full(len(pts),b),pts,first_t[j][pts],first_m[j][pts],per_pt[j][pts])))
        rows=np.concatenate(cols_rows)
        extra["primeiras_linhas"]=rows
    with temp.open("wb") as f:np.savez_compressed(f,mag=mag,event_counts=event_counts,active=active,sampled=sampled,**extra)
    temp.replace(name)
    return side,cols,mag,event_counts,active,sampled,rows

expected_sample=(65662,65595)
levels=np.zeros((2,NF,64))
counts=np.zeros((2,64),np.int64)
active=np.zeros((2,64),np.int64)
sums=np.zeros(2,np.int64)
by_ear=[[],[]]
with ProcessPoolExecutor(max_workers=JOBS,mp_context=get_context("fork")) as pool:
    for side,cols,mag,ev,a,sampled,rows in pool.map(run_group,((s,b) for s in range(2) for b in range(groups))):
        levels[side][:,cols]=mag/capacity[None,cols]
        counts[side,cols]=ev
        active[side,cols]=a
        sums[side]+=sampled
        if primeiras:by_ear[side].append(rows)
assert tuple(sums)==expected_sample, sums
report=[dict(incidencias_por_faixa=counts[i].tolist(),pontos_ativos_por_faixa=active[i].tolist(),
    incidencias_totais=int(counts[i].sum()),pontos_ativos=int(active[i].sum()),faixas_ativas=int(np.count_nonzero(active[i])),
    incidencia_amostrada_piloto=int(sums[i])) for i in range(2)]
arr=np.asarray(levels)
p99=np.percentile(arr[arr>0],99)
assert p99>0
green=np.power(np.clip(arr/p99,0,1),.85).round(5).tolist()
emit("v203-transducao-todas.json.gz",{**meta,"green":green,"som":spectrum,"CAN":broadband,"audit":report,
    "green_bands":list(range(64)),"visual_only":True,"green_reference_p99":float(p99),"parity_s":audio_s})
(out/"report.json").write_text(json.dumps({**meta,"audit":report,"tempo_parede_s":time.perf_counter()-start},indent=2))
if primeiras:
    origins=[]
    for side in range(2):
        records=sorted((int(b),int(k),float(t),float(m),int(n))
                       for b,k,t,m,n in np.concatenate(by_ear[side]))
        assert len({(b,k) for b,k,*_ in records})==len(records)==report[side]["pontos_ativos"]
        assert sum(r[-1] for r in records)==report[side]["incidencias_totais"]
        assert all(0<=t<audio_s and m>0 and n>0 for _,_,t,m,n in records)
        origins.append(records)
    emit("primeiras-incidencias.json.gz",{**meta,"schema":"emergence.v20.primeiras-incidencias.v1",
         "colunas":["faixa","posicao","primeira_incidencia_s","magnitude_primeira_incidencia","total_incidencias_positivas"],
         "orelha":["esquerda","direita"],"origens":origins,"audit":report,
         "somente_auditoria":True})
print(json.dumps(report),flush=True)
