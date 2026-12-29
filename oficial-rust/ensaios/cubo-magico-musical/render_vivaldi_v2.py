"""Candidatos auditivos: Vivaldi RV315 Presto e Debussy Clair de lune.
Partituras públicas identificadas: Vivaldi, Le Cène 1725, p.8 (partie
Violino Principale); Debussy, Fromont 1905, transcrição Mutopia 1778 PD.
Render próprio por SoundFont de instrumentos, não gravações de terceiros.
Nenhuma incidência V18 é gerada até aprovação.
"""
import json,pathlib,hashlib,math,subprocess,urllib.request
import numpy as np
from scipy.io import wavfile
import mido
H=pathlib.Path(__file__).resolve().parent
SR=48000;TPB=1000
SF="/usr/share/sounds/sf2/FluidR3_GM.sf2"
assert pathlib.Path(SF).exists(),SF
def sha(p):return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
def midi_save(file,program,events,end):
    m=mido.MidiFile(type=0,ticks_per_beat=TPB);track=mido.MidiTrack();m.tracks.append(track)
    track.append(mido.MetaMessage("set_tempo",tempo=1_000_000,time=0))
    track.append(mido.Message("program_change",program=program,channel=0,time=0))
    prev=0
    for t,priority,msg in sorted(events,key=lambda e:(e[0],e[1])):
        tick=max(prev,round(t*1000));track.append(msg.copy(time=tick-prev));prev=tick
    track.append(mido.MetaMessage("end_of_track",time=max(0,round(end*1000)-prev)))
    m.save(file)
def onoff(events,n,start,dur,velocity):
    events.append((start,1,mido.Message("note_on",note=n,velocity=velocity,channel=0)))
    events.append((start+dur,0,mido.Message("note_off",note=n,velocity=0,channel=0)))
def cc(events,t,c,v):events.append((t,-1,mido.Message("control_change",control=c,value=v,channel=0)))
def render(name,midi,expected_end):
    tmp=H/(name+"-raw.wav");out=H/(name+".wav")
    subprocess.run(["fluidsynth","-ni","-F",str(tmp),"-r",str(SR),"-g","0.85","-R","1","-C","0",SF,str(midi)],check=True)
    fs,a=wavfile.read(tmp);assert fs==SR and a.ndim==2 and a.shape[1]==2
    x=a.astype(np.float64)
    if np.issubdtype(a.dtype,np.integer):x/=float(np.iinfo(a.dtype).max)
    # Final complete natural sample/reverb release; smooth the last
    # fraction only, never cut while a sounding note is held.
    tail=2.5;cap=round((expected_end+tail)*SR)
    if len(x)<cap:x=np.pad(x,((0,cap-len(x)),(0,0)))
    x=x[:cap];nfade=round(.45*SR)
    u=np.linspace(0,1,nfade);x[-nfade:]*=(.5+.5*np.cos(np.pi*u))[:,None]
    peak=np.max(abs(x));assert peak>0
    x*=.88/peak
    wavfile.write(out,SR,np.rint(x*32767).astype(np.int16))
    tmp.unlink()
    return {"sha256":sha(out),"duracao_s":len(x)/SR,"canais":2,"fs":SR,"peak_fraction":float(np.max(abs(x))),"rms_diferenca_canais":float(np.sqrt(np.mean((x[:,0]-x[:,1])**2)))}
# V2: first four bars exactly as approved, then the same written
# motif a fifth higher, following the original Le Cène p.8 line 2.
# Both four-bar phrases are transcribed from the 1725 first edition.
ev=[];vi_notes=[];t=0.
cc(ev,0,7,100);cc(ev,0,10,64);cc(ev,0,11,100)
for phrase,shift in enumerate((0,7)):
    if phrase==0: phrase_start=t
    else: phrase_start=t
    for bar,high in enumerate((67,65,63,62)):
        seq=[(high+shift,1)]+[(55+shift,1)]*(11 if bar<3 else 7)
        if bar==3:seq.append((55+shift,2))
        for j,(pitch,units) in enumerate(seq):
            bpm=156+9*math.sin(math.pi*(bar+j/12)/4)
            if bar==3 and j>=5:bpm-=10*(j-4)/5
            dt=60/bpm/4*units
            vel=(99-(bar*2)) if j==0 else (82+int(5*math.cos(2*math.pi*j/4))+int(3*math.sin(.7*j+bar)))
            hold=dt*(.94 if j%4 else .91)
            onoff(ev,pitch,t,hold,vel);vi_notes.append({"pitch":pitch,"inicio_s":t,"duracao_s":hold,"vel":vel,"compasso":phrase*4+bar+1,"frase":phrase+1})
            t+=dt
        if bar==3:t+=2*60/160/4
    # Fermata/rest in the first edition between phrases.
    if phrase==0:
        t+=.72
        second_start=t
vfile=H/"vivaldi-verao-presto-v2.mid";midi_save(vfile,40,ev,t+.45)
v=render("vivaldi-verao-presto-v2",vfile,t)
v.update({"compositor":"Antonio Vivaldi","obra":"L'estate RV315 op.8 no.2 III Presto","edicao":"Amsterdam, Michel-Charles Le Cène, 1725, plate 520, Violino Principale p.8, linhas 1 e 2, BnF AC E6-20 (1)","partitura":"partitura-p22.jpg","notas":vi_notes,"midi_sha256":sha(vfile),"frase_2_inicio_s":second_start,"transposicao_semitons":7,"ataques":len(vi_notes),"status":"audicao v2; transducao V18 ainda nao executada"})
assert len(vi_notes)==90
assert all(b["pitch"]-a["pitch"]==7 for a,b in zip(vi_notes[:45],vi_notes[45:]))
(H/"vivaldi-v2.json").write_text(json.dumps(v,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({k:v[k] for k in ("duracao_s","sha256","rms_diferenca_canais","frase_2_inicio_s","ataques","transposicao_semitons")},ensure_ascii=False),flush=True)
