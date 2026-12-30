#!/usr/bin/env python3
"""Exporta V18 original e instrumentação APENAS de leitura para comparação Rust.
Não modifica a fonte histórica, não usa obras musicais, não cria Upros, não
escolhe campos/Uint. Sintetiza sinais acústicos elementares no microfone.
"""
import sys, pathlib, importlib.util, tempfile, struct, json, hashlib
import numpy as np
root=pathlib.Path(__file__).resolve().parents[3]
borda=root/"toy-experiments/v18/borda"
sys.path.insert(0,str(borda))
import coclea,pontos,motor,cena
out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
par=json.loads((borda/"calibracao.json").read_text())["parametros"]
P=pontos.construir()
assert len(P)==64 and sum(len(p["limiar_db"]) for p in P)==21731
# Alterações instrumentais explícitas e únicas, comparadas com o original.
src=(borda/"motor.py").read_text()
def sub(a,b):
    global src
    assert src.count(a)==1,(a,src.count(a))
    src=src.replace(a,b)
sub("ev_t, ev_k, ev_m, n_ev, cont):","ev_t, ev_k, ev_m, n_ev, cont, raw_t, raw_k, raw_pass, raw_mag, raw_n):")
sub("            cont[0] += 1\n", """            cont[0] += 1
            rj = raw_n[0]
            assert rj < raw_t.shape[0]
            raw_t[rj] = t; raw_k[rj] = k; raw_pass[rj] = 0; raw_mag[rj] = 0.0
            raw_n[0] = rj + 1
""")
sub("            cont[1] += 1\n", "            cont[1] += 1\n            raw_pass[rj] = 1; raw_mag[rj] = m\n")
sub("par = self.par; out = []","par = self.par; out = []; self.raw = []")
sub("            banda(D[b], t0,", """            raw_t = np.empty(cap); raw_k = np.empty(cap, np.int32)
            raw_pass = np.empty(cap, np.uint8); raw_mag = np.empty(cap, np.float32); raw_n = np.zeros(1, np.int64)
            banda(D[b], t0,""")
sub("ev_t, ev_k, ev_m, n_ev, self.cont[b])","ev_t, ev_k, ev_m, n_ev, self.cont[b], raw_t, raw_k, raw_pass, raw_mag, raw_n)")
sub('            m = int(n_ev[0]); assert m <= cap, "capacidade de eventos excedida"',"""            self.raw.append((raw_t[:raw_n[0]].copy(), raw_k[:raw_n[0]].copy(), raw_pass[:raw_n[0]].copy(), raw_mag[:raw_n[0]].copy()))
            m = int(n_ev[0]); assert m <= cap, "capacidade de eventos excedida" """)
# Verificar código original de Numba também roda; instrumentação em módulo próprio.
tmp=tempfile.TemporaryDirectory()
mp=pathlib.Path(tmp.name)/"motor_auditado.py";mp.write_text(src)
spec=importlib.util.spec_from_file_location("motor_auditado",mp)
audit=importlib.util.module_from_spec(spec)
sys.modules[spec.name]=audit;spec.loader.exec_module(audit)

# Sinais básicos, não música: duas pressões no microfone, graves/agudos,
# pausa e ataque, nível variável e fase distinta.
fs=48000;n=7680;t=np.arange(n)/fs
def sinal(phase,db0,db1):
    x=np.zeros(n,dtype=np.float64)
    x[:2880]=20e-6*np.sqrt(2)*10**(db0/20)*np.sin(2*np.pi*500*t[:2880]+phase)
    x[3360:]=20e-6*np.sqrt(2)*10**(db1/20)*np.sin(2*np.pi*3500*t[3360:]+phase)
    return x
mics=[sinal(0.0,72,82),sinal(.6,69,80)]
nivel=cena.nivel_reflexo(dict(esq=mics[0],dir=mics[1]))
aten=coclea.atenuacao_reflexo(nivel)
comandos=[]
chunks=[(0,1920),(1920,3840),(3840,7680)]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def u32(f,x):f.write(struct.pack("<I",int(x)))
def u64(f,x):f.write(struct.pack("<Q",int(x)))
def dbl(f,x):f.write(struct.pack("<d",float(x)))
def bytes64(f,a):f.write(np.asarray(a,dtype="<f8").tobytes())
cal_keys=["U","emax","tcU","tdU","MU","tcU3","tcG","tdG","MG","fG","tau0U","ttauU","dtauU"]
meta={"schema":"V18_PORT_1","source":{p:sha(borda/p) for p in ["motor.py","coclea.py","pontos.py","cena.py","calibracao.json"]},
      "source_implementation":"Python V18 original, post; instrumented raw capture verified bitwise",
      "pressure":"synthetic isolated tones 500/3500 Hz, pause, two ears", "calibracao":par,
      "eventos":[],"versions":{"numpy":np.__version__}}
with (out/"referencia.bin").open("wb") as f:
    f.write(b"V18BOR01")
    for k in cal_keys:dbl(f,par[k])
    u32(f,len(P))
    for p in P:
        th=coclea.limiar_pa(p["limiar_db"]).astype(np.float64)
        u32(f,len(th))
        for x,area,refr in zip(th,p["area"],p["refr"]):
            dbl(f,x);f.write(struct.pack("<B",int(area)));dbl(f,refr)
    u32(f,len(mics))
    for ear,mic in enumerate(mics):
        D=coclea.comando(mic,reflexo_db=aten);comandos.append(D)
        legacy=motor.Borda(P,par);instrument=audit.Borda(P,par)
        u32(f,len(chunks))
        for start,end in chunks:
            cmd=D[:,start:end].copy()
            t0=start/fs
            ev=legacy.rodar(cmd,t0,cap=500000)
            ev2=instrument.rodar(cmd,t0,cap=500000)
            assert np.array_equal(legacy.cont,instrument.cont)
            dbl(f,t0);u32(f,end-start)
            bytes64(f,cmd)
            raw_count=pass_count=0
            for i,((t,k,m),(t2,k2,m2),(rt,rk,rpass,rm)) in enumerate(zip(ev,ev2,instrument.raw)):
                assert np.array_equal(t.view(np.uint64),t2.view(np.uint64))
                assert np.array_equal(k,k2)
                assert np.array_equal(m.view(np.uint32),m2.view(np.uint32))
                sel=rpass==1
                assert np.array_equal(rt[sel].view(np.uint64),t.view(np.uint64))
                assert np.array_equal(rk[sel],k)
                assert np.array_equal(rm[sel].view(np.uint32),m.view(np.uint32))
                u32(f,len(rt))
                for a,b,c,d in zip(rt.view(np.uint64),rk,rpass,rm.view(np.uint32)):
                    f.write(struct.pack("<QIBI",int(a),int(b),int(c),int(d)))
                for v in legacy.cont[i]:u64(f,v)
                raw_count+=len(rt);pass_count+=int(sel.sum())
            meta["eventos"].append(dict(ear=ear,start=start,end=end,raw=raw_count,post=pass_count))
            print("V18 original e instrumentado bitwise",ear,start,end,raw_count,pass_count,flush=True)
(out/"meta.json").write_text(json.dumps(meta,indent=2))

# S132: hardware congelável (dados do modelo original, NÃO resultados)
# e fixture independente dos filtros/reflexo.
fc=coclea.centros();kernels=coclea.filtros();kappa=coclea._kappa()
sos=coclea._SOS_FASE
lf=np.log2(fc);rf=np.log2([500.,2000.,4000.])
amax=np.interp(lf,rf,[20.,10.,0.]);atraso=np.interp(lf,rf,[0.,10.,10.]);incl=np.interp(lf,rf,[.7,.5,0.])
au,ad=np.exp(-1/(cena.REFL_SUBIDA*fs)),np.exp(-1/(cena.REFL_DESCIDA*fs))
def hardware(f):
    f.write(b"V18FIL01")
    u32(f,64);u32(f,len(sos));bytes64(f,sos)
    for f0,h,k in zip(fc,kernels,kappa):
        dbl(f,f0);dbl(f,k);u32(f,len(h));bytes64(f,h)
    u32(f,int(cena.JANELA_PICO*fs));dbl(f,cena.P_REF);dbl(f,au);dbl(f,ad);dbl(f,coclea.REFL_LIMIAR)
    for x,y,z in zip(amax,atraso,incl):
        dbl(f,x);dbl(f,y);dbl(f,z)
with (out/"hardware-coclea.bin").open("wb") as f:hardware(f)
with (out/"filtro.bin").open("wb") as f:
    hardware(f)
    u32(f,len(mics));u32(f,n)
    for mic in mics:bytes64(f,mic)
    bytes64(f,nivel);bytes64(f,aten)
    for d in comandos:bytes64(f,d)
meta["hardware_coclea_sha256"]=sha(out/"hardware-coclea.bin")
(out/"meta.json").write_text(json.dumps(meta,indent=2))

with (out/"hardware-borda.bin").open("wb") as f:
    f.write(b"V18HWB01")
    for k in cal_keys:dbl(f,par[k])
    u32(f,len(P))
    for p in P:
        th=coclea.limiar_pa(p["limiar_db"]).astype(np.float64)
        u32(f,len(th))
        for x,area,refr in zip(th,p["area"],p["refr"]):
            dbl(f,x);f.write(struct.pack("<B",int(area)));dbl(f,refr)
meta["hardware_borda_sha256"]=sha(out/"hardware-borda.bin")
(out/"meta.json").write_text(json.dumps(meta,indent=2))

# S134: comparação INDEPENDENTE do particionamento histórico. A classe
# CocleaContinua da V18 usa o mesmo modelo mas FFT sobre hist+bloco.
# Não confundir diferenças da implementação com diferenças dentro da
# própria referência pela escolha de lote.
continuos=[]
for mic in mics:
    c=coclea.CocleaContinua()
    d=np.concatenate([c.processar(mic[a:b],aten[:,a:b]) for a,b in chunks],axis=1)
    continuos.append(d)
with (out/"filtro-continuo.bin").open("wb") as f:
    hardware(f);u32(f,len(mics));u32(f,n)
    for mic in mics:bytes64(f,mic)
    bytes64(f,nivel);bytes64(f,aten)
    for d in continuos:bytes64(f,d)
for ear,(a,b) in enumerate(zip(comandos,continuos)):
    print("V18 bloco x contínuo",ear,"dif_bits",np.count_nonzero(a.view(np.uint64)!=b.view(np.uint64)),
          "max_pa",np.max(np.abs(a-b)),flush=True)
