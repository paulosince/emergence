"""V18 intacta: ensaio externo sobre o WAV v4 aprovado em 29/12/2026.
O adaptador apenas prepara a entrada a 44.1 kHz esperada por cena.ler e
arquiva eventos de saída. Não altera filtros, reservas, motor ou calibração.
"""
import hashlib,json,pathlib,sys,time,subprocess
import numpy as np
from scipy.signal import resample_poly
from scipy.io import wavfile
HERE=pathlib.Path(__file__).resolve().parent
ROOT=HERE.parents[2]
V18=ROOT/"toy-experiments/v18/borda"
sys.path.insert(0,str(V18))
import cena,coclea,pontos,motor
out=HERE/"resultado-v4"; out.mkdir(exist_ok=True)
stim=HERE/"bwv565-9-notas-v4-estereo.wav"
spec=json.loads((HERE/"estimulo-v4.json").read_text())
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(stim)==spec["sha256"]["estereo"]
expected={"cena.py":"e33e8bfe2cf1837e72f14627bb9edd90e44838c1","coclea.py":"b58ccbd0583f898b7627946aa76071d03a365f4d","pontos.py":"240de93d748508f2cf4041927a6a2613267cfe4a","motor.py":"275bf73841ff82f41c0f160437dd1e08230a8bfd","calibracao.json":"2c661ee2e376f1da84f7576451fa9167c38c9e0f"}
# Verificação do blob Git para garantir que a V18 não foi modificada.
for file,blob in expected.items():
    p=V18/file
    actual=subprocess.check_output(["git","hash-object",str(p)],text=True).strip()
    assert actual==blob,(file,actual,blob)
fs,data=wavfile.read(stim)
assert fs==48000 and data.ndim==2 and data.shape[1]==2 and data.dtype==np.int16
# A V18 assume decodificação em 44.1 kHz sem informar -ar ao ffmpeg.
# Conversão explícita e de alta precisão, sem misturar canais nem clipping.
x=data.astype(np.float64)/32768
y=resample_poly(x,147,160,axis=0)
adapted=out/"entrada-44100.wav"
wavfile.write(adapted,44100,y.astype(np.float32))
# V18 resample_poly 160/147 retorna aos 48 kHz da própria simulação.
rec=np.stack(cena.ler(gravacao=str(adapted)),axis=1)
assert rec.shape==x.shape,(rec.shape,x.shape)
err=rec-x
par=json.loads((V18/"calibracao.json").read_text())["parametros"]
P=pontos.construir()
start=time.monotonic()
mic,src,nivel=cena.microfones(0,spec["duration_s"],str(adapted),cru=True)
assert all(len(v)==len(x) for v in mic.values())
ATEN=coclea.atenuacao_reflexo(nivel)
np.savez_compressed(out/"sinais.npz",esq=mic["esq"],dir=mic["dir"],nivel_reflexo=nivel,fc=coclea.centros())
metadata={"status":"ensaio observacional independente V18; não V21", "stim_sha256":sha(stim),"entrada_44100_sha256":sha(adapted),
 "v18_blobs":expected,"numpy":np.__version__,"calibracao":par,"fs":48000,
 "duracao_s":spec["duration_s"],"canais":"estéreo aprovado v4, L no alto-falante próximo, R no distante, sala V18 sem reflexões adicionais",
 "rms_erro_roundtrip_44100_por_canal":np.sqrt(np.mean(err**2,axis=0)).tolist(),
 "erro_max_roundtrip_por_canal":np.max(abs(err),axis=0).tolist(),
 "calibracao_pico_db_spl":85,"ganho_Pa_por_unidade":cena.ganho_calibracao(str(adapted)),
 "distancias_m":[float(np.linalg.norm(cena.NEAR-cena.HEAD)),float(np.linalg.norm(cena.FAR-cena.HEAD))],
 "reflexo_max_db":float(ATEN.max()),"nivel_max_db":float(nivel.max()),
 "capacidade_por_faixa":[len(p["limiar_db"]) for p in P],"centros_hz":coclea.centros().tolist(),"orelhas":{}}
for ear in ("esq","dir"):
    D=coclea.comando(mic[ear],reflexo_db=ATEN)
    bd=motor.Borda(P,par)
    # A capacidade é somente de memória; motor aborta se ultrapassado.
    ev=bd.rodar(D,0.0,cap=4_000_000)
    del D
    total=0
    earfolder=out/ear; earfolder.mkdir(exist_ok=True)
    # Arquivar por faixa para preservar a ordem de saída da V18.
    for b,(t,k,m) in enumerate(ev):
        assert len(t)==len(k)==len(m)==int(bd.cont[b,1])
        assert np.isfinite(t).all() and np.isfinite(m).all() and (k>=0).all() and (k<len(P[b]["limiar_db"])).all()
        np.savez_compressed(earfolder/f"faixa-{b:02d}.npz",t=t,k=k,m=m)
        total+=len(t)
    c=bd.cont.sum(axis=0).tolist()
    assert total==c[1] and c[0]==c[1]+c[2]
    metadata["orelhas"][ear]={"total":total,"contadores":c,"por_faixa":bd.cont.tolist()}
    print(ear,total, "segundos decorridos",round(time.monotonic()-start,1),flush=True)
    del ev,bd
(out/"incidencias.json").write_text(json.dumps(metadata,indent=2,ensure_ascii=False)+"\n")
print(json.dumps({k: v["total"] for k,v in metadata["orelhas"].items()}),flush=True)
