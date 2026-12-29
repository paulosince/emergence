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
# Vivaldi: quatro compassos iniciais (solo, incluso tutti apenas como
# parte do violino principal). Nota aguda descendente, repetição do
# Sol grave; leitura própria da primeira edição, p. 8.
ev=[];vi_notes=[];t=0.
cc(ev,0,7,100);cc(ev,0,10,64);cc(ev,0,11,100)
for bar,high in enumerate((67,65,63,62)):
    # 12 semicolcheias nos primeiros 3 compassos; no quarto, 8
    # semicolcheias, uma colcheia e pausa de colcheia.
    seq=[(high,1)]+[(55,1)]*(11 if bar<3 else 7)
    if bar==3:seq.append((55,2))
    for j,(pitch,units) in enumerate(seq):
        bpm=156+9*math.sin(math.pi*(bar+j/12)/4)
        if bar==3 and j>=5:bpm-=10*(j-4)/5
        dt=60/bpm/4*units
        vel=(99-(bar*2)) if j==0 else (82+int(5*math.cos(2*math.pi*j/4))+int(3*math.sin(.7*j+bar)))
        hold=dt*(.94 if j%4 else .91)
        onoff(ev,pitch,t,hold,vel);vi_notes.append({"pitch":pitch,"inicio_s":t,"duracao_s":hold,"vel":vel,"compasso":bar+1})
        t+=dt
    if bar==3:t+=2*60/160/4
# Pausa com fermata depois da quarta frase, seguida apenas de silêncio
# e cauda acústica. A parte do violino principal é isolada.
vfile=H/"vivaldi-verao-presto.mid";midi_save(vfile,40,ev,t+.45)
v=render("vivaldi-verao-presto",vfile,t)
v.update({"compositor":"Antonio Vivaldi","obra":"L'estate RV315 op.8 no.2 III Presto","edicao":"Amsterdam, Michel-Charles Le Cène, 1725, plate 520, Violino Principale p.8, BnF AC E6-20 (1)","partitura":"https://commons.wikimedia.org/wiki/File:Il_cimento_dell%27armonia_e_delle_inventione_._Concerti_a_4_e_5_consacrati_all%27illustrissimo_signore_il_Signor_Venceslao_conte_di_Marzin..._da_Antonio_Vivaldi..._Opera_ottava._Libro_primo_-_bpt6k320397r_(22_of_40).jpg","notas":vi_notes,"midi_sha256":sha(vfile)})
# Debussy: edição Fromont 1905, fonte explicitamente PD no Mutopia.
MUTOPIA="https://www.mutopiaproject.org/ftp/DebussyC/L75/debussy_Ste_Bergamesq_Clair/debussy_Ste_Bergamesq_Clair.mid"
source=H/"debussy-mutopia-fonte.mid"
req=urllib.request.Request(MUTOPIA,headers={"User-Agent":"EMERGENCE-research-score/1.0"})
source.write_bytes(urllib.request.urlopen(req,timeout=45).read());assert source.read_bytes()[:4]==b"MThd"
sm=mido.MidiFile(source);score=[];active={};tick=0
for msg in mido.merge_tracks(sm.tracks):
    tick+=msg.time
    if msg.type=="note_on" and msg.velocity>0:
        active.setdefault((msg.channel,msg.note),[]).append((tick,msg.velocity))
    elif msg.type=="note_off" or (msg.type=="note_on" and msg.velocity==0):
        q=active.get((msg.channel,msg.note),[])
        if q:
            st,vel=q.pop(0);score.append((msg.note,st,tick,vel,msg.channel))
# Four complete 9/8 measures, no new notes after the boundary.
endtick=18*sm.ticks_per_beat
score=sorted([e for e in score if e[1]<endtick],key=lambda e:(e[1],e[0]))
assert len(score)>10
# Own rubato: smooth phrase-level changes, 8th note time grid with
# gradual acceleration and slowing. Retain notated attack relationships.
edges=[0.]
for k in range(36):
    u=k/35
    dotted_bpm=54+9*math.sin(math.pi*u)**2-3*u
    edges.append(edges[-1]+60/dotted_bpm/3)
def warp(tick):
    x=tick/sm.ticks_per_beat*2
    if x>=36:return edges[-1]+(x-36)*(edges[-1]-edges[-2])
    j=int(x);return edges[j]+(x-j)*(edges[j+1]-edges[j])
ev=[];pnotes=[];cc(ev,0,7,100);cc(ev,0,10,64);cc(ev,0,64,100)
for bar in range(1,4):
    when=edges[bar*9]
    cc(ev,when-.045,64,0);cc(ev,when+.035,64,100)
for n,st,en,vel,ch in score:
    start=warp(st);end=warp(min(en,endtick))
    # Top notes slightly more present; accompaniment very soft (pp).
    same=[p[0] for p in score if p[1]==st]
    top=max(same);delay=0.008 if n==top and len(same)>1 else .0
    vv=round(41+7*math.sin(math.pi*min(1,st/endtick))**2+ (7 if n==top else 0))
    hold=max(.07,end-start-delay-.012)
    onoff(ev,n,start+delay,hold,vv);pnotes.append({"pitch":n,"inicio_s":start+delay,"duracao_s":hold,"vel":vv,"tick_fonte":st})
end=edges[-1];cc(ev,end+.20,64,0)
pfile=H/"debussy-clair-de-lune.mid";midi_save(pfile,0,ev,end+.35)
p=render("debussy-clair-de-lune",pfile,end+.20)
p.update({"compositor":"Claude Debussy","obra":"Suite bergamasque, Clair de lune L75","edicao":"Paris E. Fromont 1905, transcrição Mutopia Public Domain ID 1778","partitura":"https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1778","fonte_midi_sha256":sha(source),"midi_sha256":sha(pfile),"notas":pnotes})
meta={"status":"candidatos a aprovação auditiva; nenhum teste V18","instrumentos":"FluidR3 GM SoundFont; versões renderizadas localmente no runner GitHub; sem gravação musical externa","vivaldi":v,"debussy":p}
(H/"estimulos.json").write_text(json.dumps(meta,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({k:{x:v[x] for x in ("duracao_s","sha256","rms_diferenca_canais")} for k,v in (("vivaldi",v),("debussy",p))},ensure_ascii=False),flush=True)
