"""V18 intacta; mesmos seis atributos e bordas do estudo calibrado.
Bach, Beethoven e Vivaldi, cada qual inicializado independentemente.
Resultados observacionais; nenhuma Uint ou classe é inserida no motor.
"""
import itertools,hashlib,json,pathlib,sys,time,subprocess,math
import numpy as np
from scipy.signal import resample_poly
from scipy.io import wavfile
from scipy.stats import spearmanr
from scipy.ndimage import gaussian_filter,label,find_objects
from scipy.spatial import cKDTree
from skimage.feature import peak_local_max
H=pathlib.Path(__file__).resolve().parent
ROOT=H.parents[2];V18=ROOT/"toy-experiments/v18/borda";sys.path.insert(0,str(V18))
import cena,coclea,pontos,motor
EXPECTED={"cena.py":"e33e8bfe2cf1837e72f14627bb9edd90e44838c1","coclea.py":"b58ccbd0583f898b7627946aa76071d03a365f4d","pontos.py":"240de93d748508f2cf4041927a6a2613267cfe4a","motor.py":"275bf73841ff82f41c0f160437dd1e08230a8bfd","calibracao.json":"2c661ee2e376f1da84f7576451fa9167c38c9e0f"}
for f,h in EXPECTED.items():assert subprocess.check_output(["git","hash-object",str(V18/f)],text=True).strip()==h
NAME=sys.argv[1]
assert NAME=="voz"
FILES={"voz":("claudia-vargas-neuromat-60s.wav","8c5c4a1454bc638e10b67ba5c9573c23a0645f48856d264c7f99c8671f8f6650"),"bach":("bwv565-9-notas-v4-estereo.wav","980d3470f1126276b9612c0383db948fbdc2a601a4ad97fd020d28ca34f9f65a"),"beethoven":("Beethoven-Fur-Elise-com-rubato.mp3","4b3d186f4aa9688b35acbeaf08e5bb4c2430801b48b2abff154e95c229f364cf"),"vivaldi":("vivaldi-verao-presto-v2.wav","2db6b58ab2d63634a5a6ec4a577371ec99103db9826a9ec773a67ebe703c1e0e")}
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
fname,hash0=FILES[NAME];src=H/fname;assert sha(src)==hash0
out=H/f"resultado-{NAME}";out.mkdir(exist_ok=True)
pr=json.loads(subprocess.check_output(["ffprobe","-v","error","-show_streams","-show_format","-of","json",str(src)]))
st=next(s for s in pr["streams"] if s["codec_type"]=="audio");original_fs=int(st["sample_rate"]);nch=int(st["channels"]);assert nch in (1,2)
raw=subprocess.check_output(["ffmpeg","-v","error","-i",str(src),"-f","f32le","-acodec","pcm_f32le","-ac","2","-"])
x=np.frombuffer(raw,np.float32).reshape(-1,2).astype(np.float64)
def resamp(x,old,new):
    g=math.gcd(old,new);return resample_poly(x,new//g,old//g,axis=0) if old!=new else x
a=resamp(x,original_fs,44100);adapted=out/f"{NAME}-entrada-44100.wav";wavfile.write(adapted,44100,a.astype(np.float32))
ref=resamp(x,original_fs,48000);actual=np.stack(cena.ler(gravacao=str(adapted)),axis=1);n=min(len(ref),len(actual));err=actual[:n]-ref[:n]
mic,signal,nivel=cena.microfones(None,None,str(adapted),cru=True);assert all(len(v)==len(actual) for v in mic.values())
par=json.loads((V18/"calibracao.json").read_text())["parametros"];P=pontos.construir();caps=[len(p["limiar_db"]) for p in P];base=np.r_[0,np.cumsum(caps)]
ATEN=coclea.atenuacao_reflexo(nivel);per={};counts={};SR=48000;nms=int(np.ceil(len(actual)/SR*1000))+1
np.savez_compressed(out/"sinais.npz",esq=mic["esq"],dir=mic["dir"],nivel_reflexo=nivel)
for e,ear in enumerate(("esq","dir")):
    D=coclea.comando(mic[ear],reflexo_db=ATEN);bd=motor.Borda(P,par);ev=bd.rodar(D,0.,cap=4_000_000);del D
    folder=out/ear;folder.mkdir(exist_ok=True);total=0
    for b,(t,k,m) in enumerate(ev):
        assert len(t)==len(k)==len(m)==int(bd.cont[b,1])
        np.savez_compressed(folder/f"faixa-{b:02d}.npz",t=t,k=k,m=m)
        o=np.lexsort((t,k));ts=t[o];ms=m[o];ks=k[o];cuts=np.searchsorted(ks,np.arange(caps[b]+1))
        per[e,b]=[(ts[cuts[p]:cuts[p+1]],ms[cuts[p]:cuts[p+1]]) for p in range(caps[b])]
        total+=len(t)
    counts[ear]={"incidencias":total,"contadores":bd.cont.sum(axis=0).tolist()};del ev,bd
    print("V18",NAME,ear,total,flush=True)
PROPS=("R","I","L","M","N","P");TRIPLES=list(itertools.combinations(range(6),3));BINS=64;NAMES=["".join(PROPS[i] for i in trip) for trip in TRIPLES];IE=np.geomspace(.2,40.,BINS+1)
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

# Groups allocated in advance from a common 0.25 s grid, truncated to full windows.
# Compare identical first 7 s in all works and the complete remaining windows separately.
W=.25;nw=int(len(actual)/SR/W);assert nw>=28
# build one matrix at a time using sparse rows, then dense support per window
# (uint16 valid: at most 21731 bilateral families).
# Preserve six-variable observations and family identity, not labels.
parts=[];families=[];times=[];anchor_totals=0
for b in range(64):
    for e in (0,1):
        N=recruitment(per[e,b],nms,caps[b])
        for p,(a,mags) in enumerate(per[e,b]):
            if len(a)<2:continue
            dt=np.r_[np.nan,np.diff(a)*1000];valid=(dt>=IE[0])&(dt<IE[-1]);ix0=np.arange(len(a))
            first=np.maximum.accumulate(np.where(np.r_[True,np.diff(a)>.025],ix0,0));persistence=a-a[first]
            off=4 if p%2==0 else -4;bb=b+off
            if not 0<=bb<64:bb=b-off
            q=min(caps[bb]-1,int((p+.5)*caps[bb]/caps[b]));used=[]
            for te,tb,tk in [(1-e,b,p),(e,bb,q),(1-e,bb,q)]:
                ix,lag=mutual(a,per[te,tb][tk][0]);ok=valid[ix];ix=ix[ok];lag=lag[ok]
                if not len(ix):continue
                used.append(ix)
                A=np.column_stack((np.full(len(ix),b,np.uint8),np.clip(np.searchsorted(IE,dt[ix],side="right")-1,0,BINS-1).astype(np.uint8),binlin(lag,-1,1),binlin(mags[ix],0,1),binlin(N[np.clip(np.floor(a[ix]*1000).astype(int),0,nms-1)],0,1),binlin(persistence[ix],0,.7)))
                parts.append(A);families.append(np.full(len(ix),base[b]+p,np.uint16));times.append(a[ix].astype(np.float64))
            if used:anchor_totals+=len(np.unique(np.concatenate(used)))
    print("features band",b,flush=True) if b%16==0 else None
del per
A=np.concatenate(parts);F=np.concatenate(families);T=np.concatenate(times);del parts,families,times
assert len(A)==len(F)==len(T)
# Window assignment uses a shared global clock. No per-window reset of motor or feature history.
wi=np.floor(T/W).astype(np.int32);mask=(wi>=0)&(wi<nw);A=A[mask];F=F[mask];T=T[mask];wi=wi[mask];del T
# Group by window once to keep the same per-origin 64-bin support estimator
# without giant (window * origin * voxel) sort on a 60 s recording.
order=np.argsort(wi,kind="stable");wi=wi[order];A=A[order];F=F[order];del order
cuts=np.searchsorted(wi,np.arange(nw+1));assert cuts[-1]==len(A)
# Acoustic comparison is independent analysis of the actual source signal, not constitutive rules:
# spectral distribution, pitch-class/chroma (a coarse proxy, not identity labels), level and envelope.
# FFT each 25 ms frame inside 250 ms, 48 kHz stereo signal pooled in power, no phase cancellation.
def acoustic(win):
    block=actual[round(win*W*SR):round((win+1)*W*SR)]
    nfft=8192;frame=1200;hop=600;wins=np.hanning(frame)[:,None];freq=np.fft.rfftfreq(nfft,1/SR)
    sk=[];rms=[]
    for i in range(0,len(block)-frame+1,hop):
        v=block[i:i+frame];p=(abs(np.fft.rfft(v*wins,nfft,axis=0))**2).mean(axis=1);sk.append(p);rms.append(np.sqrt(np.mean(v*v)))
    pow=np.mean(sk,axis=0);good=(freq>=45)&(freq<=8000);pv=pow[good];fv=freq[good]
    edges=np.geomspace(45,8000,65);bands=np.histogram(fv,bins=edges,weights=pv)[0];bands/=max(bands.sum(),1e-30)
    # Chroma across peaks, using local maxima and weighted energy; proxy only, especially chords.
    peaks=np.flatnonzero((pv[1:-1]>pv[:-2])&(pv[1:-1]>=pv[2:]))+1
    chrom=np.zeros(12)
    if len(peaks):
        q=np.rint(69+12*np.log2(fv[peaks]/440)).astype(int)%12
        np.add.at(chrom,q,pv[peaks]);chrom/=max(chrom.sum(),1e-30)
    rms=np.asarray(rms)
    return bands,chrom,20*np.log10(max(np.sqrt(np.mean(block*block)),1e-10)),float(np.std(rms)/max(rms.mean(),1e-10)),float((rms>=max(rms.max(initial=0)*.1,1e-8)).mean())
ac=[acoustic(i) for i in range(nw)]
B=np.stack([a[0] for a in ac]);C=np.stack([a[1] for a in ac]);stats=np.array([a[2:] for a in ac])
active=(stats[:,0]>=stats[:,0].max()-45)&(np.bincount(wi,minlength=nw)>0)
def sims(V):return np.sqrt(V)@np.sqrt(V).T
targets={"espectro":1-sims(B),"chroma":1-sims(C),"nivel":abs(stats[:,0,None]-stats[:,0]),"variacao_envelope":abs(stats[:,1,None]-stats[:,1]),"ocupacao_temporal":abs(stats[:,2,None]-stats[:,2])}
# Metric: Spearman between histogram distance & independently measured acoustic
# contrast. Exclude immediate neighbouring windows to reduce autocorrelation.
# Same seven seconds and full excerpt reported separately. Not classification accuracy.
def score(D,subset):
    j,k=np.triu_indices(nw,k=2);keep=subset[j]&subset[k]
    if keep.sum()<6:return {}
    return {x:float(spearmanr(D[j[keep],k[keep]],M[j[keep],k[keep]]).statistic) if np.ptp(M[j[keep],k[keep]])>0 and np.ptp(D[j[keep],k[keep]])>0 else None for x,M in targets.items()}
full=active;common=active&(np.arange(nw)<28)
# Independently collect exact score phrase windows for Vivaldi. For repeated notes
# compare bars by temporal-relative position, not by listener labels in the motor.
extra=[]
if NAME=="vivaldi":
    vm=json.loads((H/"vivaldi-v2.json").read_text());notes=vm["notas"]
    starts=[min(n["inicio_s"] for n in notes if n["compasso"]==c) for c in range(1,9)]
    ends=[max(n["inicio_s"]+n["duracao_s"] for n in notes if n["compasso"]==c) for c in range(1,9)]
    extra=[(s,e) for s,e in zip(starts,ends)]
rows=[];pool=[];path_hist=out/"hist";path_hist.mkdir(exist_ok=True)
for q,tri in enumerate(TRIPLES):
    a,b,c=tri;hs=np.empty((nw,64,64,64),np.uint16)
    for w,(lo,hi) in enumerate(zip(cuts[:-1],cuts[1:])):
        z=A[lo:hi];sf=F[lo:hi].astype(np.int64)
        idx=(z[:,a].astype(np.int64)*64+z[:,b])*64+z[:,c]
        keys=np.unique(sf*64**3+idx)
        hs[w]=np.bincount(keys%64**3,minlength=64**3).reshape(64,64,64).astype(np.uint16)
    # Audit equivalence to prior global unique-key expression on all of the first
    # four complete windows for every triplet, identical integer support arrays.
    n0=cuts[4];z=A[:n0];idx=(z[:,a].astype(np.int64)*64+z[:,b])*64+z[:,c]
    keys=np.unique(F[:n0].astype(np.int64)*(4*64**3)+wi[:n0].astype(np.int64)*64**3+idx)
    truth=np.bincount(keys%(4*64**3),minlength=4*64**3).reshape(4,64,64,64)
    assert np.array_equal(truth,hs[:4]),(NAME,NAMES[q],"support mismatch")
    np.savez_compressed(path_hist/f"{NAMES[q]}.npz",hist=hs)
    curves=[]
    for res in (16,32,64):
        n=64//res;h=hs if res==64 else hs.reshape(nw,res,n,res,n,res,n).sum(axis=(2,4,6),dtype=np.uint32)
        flat=h.reshape(nw,-1).astype(np.float32);flat=np.sqrt(flat/np.maximum(flat.sum(axis=1,keepdims=True),1))
        D=1-np.clip(flat@flat.T,0,1)
        record={"eixos":NAMES[q],"resolucao":res,"comum_7s":score(D,common),"integral":score(D,full)}
        if extra:
            V=[]
            for lo,hi in extra:
                ms=(T>=lo)&(T<hi)
                keys2=np.unique(F[ms].astype(np.int64)*64**3+idx[ms]);v=np.bincount(keys2%64**3,minlength=64**3).reshape(64,64,64)
                if res!=64:v=v.reshape(res,n,res,n,res,n).sum(axis=(1,3,5))
                v=v.ravel().astype(np.float32);V.append(np.sqrt(v/max(v.sum(),1)))
            V=np.stack(V);sm=V@V.T
            matched=[float(sm[i,i+4]) for i in range(4)]
            others=[float(sm[i,j+4]) for i in range(4) for j in range(4) if i!=j]
            record["vivaldi_barras_transpostas"]={"pares":matched,"mesma_posicao_media":float(np.mean(matched)),"outra_posicao_media":float(np.mean(others))}
        rows.append(record)
        if res==32:pool.append(h.astype(np.float32)[active].sum(axis=0))
    print("triplet",NAMES[q],flush=True)
# Structural coverage at prior recommended densities, same geometry only.
grid=(np.indices((32,32,32)).reshape(3,-1).T+.5)/32;structures=[]
for name,z in zip(NAMES,pool):
    d=gaussian_filter(z,sigma=1.);positive=z>0
    if not positive.any():continue
    thr=float(np.quantile(d[positive],.75));mask=(d>=thr)&(d>0)
    cc,_=label(mask);p=peak_local_max(d,min_distance=2,threshold_abs=thr,labels=mask,exclude_border=False)
    seen=set(cc[tuple(p.T)].tolist()) if len(p) else set()
    extra_peaks=[]
    for i,sl in enumerate(find_objects(cc),1):
        if i not in seen and sl is not None:
            v=np.where(cc[sl]==i,d[sl],-1);extra_peaks.append(np.array(np.unravel_index(v.argmax(),v.shape))+np.array([s.start for s in sl]))
    if extra_peaks:p=np.vstack([p,np.array(extra_peaks)])
    if not len(p):continue
    peaks=(p+.5)/32
    for side in (12,13):
        for seed in (18,29,43,71,101):
            rng=np.random.default_rng(seed);sub=np.indices((side,side,side)).reshape(3,-1).T
            pts=(sub+rng.random((len(sub),3)))/side;kd=cKDTree(pts);dist=kd.query(peaks)[0];gdist=kd.query(grid)[0]
            new=[]
            for pp,dd in zip(peaks,dist):
                if dd>.08 and (not new or np.linalg.norm(np.asarray(new)-pp,axis=1).min()>.08):new.append(pp)
            structures.append({"eixos":name,"N":side**3,"seed":seed,"picos":len(p),"cobertura":float((dist<=.08).mean()),"dominio":float((gdist<=.08).mean()),"ocupacao_proxy":float((gdist<=.015).mean()),"novas":len(new)})
meta={"status":"observacional V18, sem Uints pré-instaladas; não é V21","obra":NAME,"hash_stim":hash0,"fs_original":original_fs,"canais_original":nch,"duracao_s":len(actual)/SR,"v18_blobs":EXPECTED,"roundtrip_rms":np.sqrt(np.mean(err**2,axis=0)).tolist(),"roundtrip_max":np.max(abs(err),axis=0).tolist(),"amostras_referencia":len(ref),"amostras_adaptadas":len(actual),"calibracao_pico_db_spl":85,"orelhas":counts,"ancoras":anchor_totals,"relacoes_janelas_completas":len(A),"janelas":nw,"janelas_ativas":int(active.sum()),"rows":rows,"ustr":structures,"acustica":stats.tolist(),"window_s":W,"note":"Rank de correlação observacional não comparável numericamente à acurácia factorial; chroma é proxy musical, não identidade fonêmica. Entrada de fala nativamente mono decodificada aos dois canais para manter montagem de dois alto-falantes da cena musical; não isolamento causal do tipo sonoro. Histograma por janela usa mesma álgebra de cardinalidade, verificou equivalência exata com expressão anterior nas primeiras quatro janelas de todos os 20 tripletos."}
(out/"resultado.json").write_text(json.dumps(meta,ensure_ascii=False,allow_nan=False,indent=2)+"\n")
print("COMPLETE",NAME,counts,len(A),flush=True)
